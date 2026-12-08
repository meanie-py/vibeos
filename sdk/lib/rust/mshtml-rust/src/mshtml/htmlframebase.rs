use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlwindow::HTMLOuterWindow_Create;
use crate::mshtml::htmlwindow::nswindow_to_window;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: core::ffi::c_int, fmt: *const core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut autoW: [WCHAR; 5] = [
    'a' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut yesW: [WCHAR; 4] = [
    'y' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut noW: [WCHAR; 3] = [
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut pxW: [WCHAR; 3] = [
    'p' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];
#[no_mangle]
pub unsafe extern "C" fn set_frame_doc(frame: *mut HTMLFrameBase, nsdoc: *mut nsIDOMDocument) -> HRESULT {
    let mut nswindow: *mut nsIDOMWindow = core::ptr::null_mut();
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT = S_OK;

    if !(*frame).content_window.is_null() {
        return S_OK;
    }

    nsres = nsIDOMDocument_GetDefaultView(nsdoc, core::ptr::addr_of_mut!(nswindow));
    if NS_FAILED(nsres) || nswindow.is_null() {
        return E_FAIL;
    }

    window = nswindow_to_window(nswindow);
    if window.is_null() {
        hres = HTMLOuterWindow_Create(
            (*(*frame).element.node.doc).basedoc.doc_obj,
            nswindow,
            (*(*frame).element.node.doc).basedoc.window,
            core::ptr::addr_of_mut!(window),
        );
    }
    nsIDOMWindow_Release(nswindow);
    if hres < 0 {
        return hres;
    }

    (*frame).content_window = window;
    (*window).frame_element = frame;
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLFrameBase(
    iface: *mut IHTMLFrameBase,
) -> *mut HTMLFrameBase {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLFrameBase, IHTMLFrameBase_iface)) as *mut HTMLFrameBase
}
unsafe extern "system" fn HTMLFrameBase_QueryInterface(iface: *mut IHTMLFrameBase, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLFrameBase_AddRef(iface: *mut IHTMLFrameBase) -> ULONG {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLFrameBase_Release(iface: *mut IHTMLFrameBase) -> ULONG {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLFrameBase_GetTypeInfoCount(iface: *mut IHTMLFrameBase, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);

    return IDispatchEx_GetTypeInfoCount(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        pctinfo,
    );
}

unsafe extern "system" fn HTMLFrameBase_GetTypeInfo(iface: *mut IHTMLFrameBase, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);

    return IDispatchEx_GetTypeInfo(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLFrameBase_GetIDsOfNames(
    iface: *mut IHTMLFrameBase,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLFrameBase_Invoke(
    iface: *mut IHTMLFrameBase,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);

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
unsafe extern "system" fn HTMLFrameBase_put_src(iface: *mut IHTMLFrameBase, v: BSTR) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    if (*This).content_window.is_null()
        || (*This).element.node.doc.is_null()
        || (*(*This).element.node.doc).basedoc.window.is_null()
    {
        let mut nsstr: nsAString = core::mem::zeroed();
        let mut nsres: nsresult = 0;

        nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
        if !(*This).nsframe.is_null() {
            nsres = nsIDOMHTMLFrameElement_SetSrc((*This).nsframe, core::ptr::addr_of_mut!(nsstr));
        } else {
            nsres = nsIDOMHTMLIFrameElement_SetSrc((*This).nsiframe, core::ptr::addr_of_mut!(nsstr));
        }
        nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
        if NS_FAILED(nsres) {
            ERR!("SetSrc failed: %08x\n", nsres);
            return E_FAIL;
        }

        return S_OK;
    }

    return navigate_url(
        (*This).content_window,
        v as *const WCHAR,
        (*(*(*This).element.node.doc).basedoc.window).uri,
        BINDING_NAVIGATED as DWORD,
    );
}

unsafe extern "system" fn HTMLFrameBase_get_src(iface: *mut IHTMLFrameBase, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = nsAString { v: core::ptr::null_mut(), d1: core::ptr::null_mut(), d2: 0, d3: core::ptr::null_mut() };
    let mut nsres: nsresult;

    if (*This).nsframe.is_null() && (*This).nsiframe.is_null() {
        ERR!("No attached frame object\n");
        return E_UNEXPECTED;
    }

    nsAString_Init(&mut nsstr as *mut nsAString, core::ptr::null());
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_GetSrc((*This).nsframe, &mut nsstr as *mut nsAString);
    } else {
        nsres = nsIDOMHTMLIFrameElement_GetSrc((*This).nsiframe, &mut nsstr as *mut nsAString);
    }
    return return_nsstr(nsres, &mut nsstr as *mut nsAString, p);
}
unsafe extern "system" fn HTMLFrameBase_put_name(iface: *mut IHTMLFrameBase, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nsframe.is_null() && (*This).nsiframe.is_null() {
        ERR!("No attached ns frame object\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(name_str), v as *const PRUnichar);
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_SetName((*This).nsframe, core::ptr::addr_of_mut!(name_str));
    } else {
        nsres = nsIDOMHTMLIFrameElement_SetName((*This).nsiframe, core::ptr::addr_of_mut!(name_str));
    }
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    if NS_FAILED(nsres) != 0 {
        ERR!("SetName failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLFrameBase_get_name(iface: *mut IHTMLFrameBase, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nsframe.is_null() && (*This).nsiframe.is_null() {
        ERR!("No attached ns frame object\n");
        return E_UNEXPECTED;
    }

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null::<PRUnichar>());
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_GetName((*This).nsframe, core::ptr::addr_of_mut!(nsstr));
    } else {
        nsres = nsIDOMHTMLIFrameElement_GetName((*This).nsiframe, core::ptr::addr_of_mut!(nsstr));
    }
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}
unsafe extern "system" fn HTMLFrameBase_put_border(
    mut iface: *mut IHTMLFrameBase,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFrameBase_put_border\0" as *const u8 as *const ::core::ffi::c_char,
            213 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFrameBase_get_border(
    mut iface: *mut IHTMLFrameBase,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFrameBase_get_border\0" as *const u8 as *const ::core::ffi::c_char,
            220 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameBase_put_frameBorder(iface: *mut IHTMLFrameBase, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nsframe.is_null() && (*This).nsiframe.is_null() {
        ERR!("No attached ns frame object\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(&raw mut nsstr, v as *const PRUnichar);
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_SetFrameBorder((*This).nsframe, &raw mut nsstr);
    } else {
        nsres = nsIDOMHTMLIFrameElement_SetFrameBorder((*This).nsiframe, &raw mut nsstr);
    }
    nsAString_Finish(&raw mut nsstr);
    if NS_FAILED(nsres) {
        ERR!("SetFrameBorder failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLFrameBase_get_frameBorder(iface: *mut IHTMLFrameBase, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nsframe.is_null() && (*This).nsiframe.is_null() {
        ERR!("No attached ns frame object\n");
        return E_UNEXPECTED;
    }

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null::<PRUnichar>());
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_GetFrameBorder((*This).nsframe, core::ptr::addr_of_mut!(nsstr));
    } else {
        nsres = nsIDOMHTMLIFrameElement_GetFrameBorder((*This).nsiframe, core::ptr::addr_of_mut!(nsstr));
    }
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}
unsafe extern "system" fn HTMLFrameBase_put_frameSpacing(
    mut iface: *mut IHTMLFrameBase,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFrameBase_put_frameSpacing\0" as *const u8
                as *const ::core::ffi::c_char,
            275 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameBase_get_frameSpacing(
    iface: *mut IHTMLFrameBase,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLFrameBase_get_frameSpacing\0" as *const u8 as *const core::ffi::c_char,
            282 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameBase_put_marginWidth(iface: *mut IHTMLFrameBase, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let nsres: nsresult;

    if V_VT(&raw mut v) != VT_BSTR {
        return E_NOTIMPL;
    }

    nsAString_InitDepend(&raw mut nsstr, V_BSTR(&raw mut v));
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_SetMarginWidth((*This).nsframe, &raw mut nsstr);
    } else {
        nsres = nsIDOMHTMLIFrameElement_SetMarginWidth((*This).nsiframe, &raw mut nsstr);
    }
    nsAString_Finish(&raw mut nsstr);
    return if NS_SUCCEEDED(nsres) { S_OK } else { E_FAIL };
}
unsafe extern "system" fn HTMLFrameBase_get_marginWidth(iface: *mut IHTMLFrameBase, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;

    nsAString_Init(&raw mut nsstr, core::ptr::null_mut());
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_GetMarginWidth((*This).nsframe, &raw mut nsstr);
    } else {
        nsres = nsIDOMHTMLIFrameElement_GetMarginWidth((*This).nsiframe, &raw mut nsstr);
    }
    if NS_SUCCEEDED(nsres) {
        let mut str: *const PRUnichar = core::ptr::null();
        let mut end: *const PRUnichar = core::ptr::null();

        nsAString_GetData(&raw mut nsstr, &raw mut str);

        if *str != 0 {
            let mut ret: BSTR = core::ptr::null_mut();

            end = strstrW(str, &raw const pxW as *const WCHAR);
            if end.is_null() {
                end = str.offset(strlenW(str) as isize);
            }
            ret = SysAllocStringLen(str, end.offset_from(str) as UINT);
            if !ret.is_null() {
                (*p).n1.n2.vt = VT_BSTR as VARTYPE;
                (*p).n1.n2.n3.bstrVal = ret;
            } else {
                hres = E_OUTOFMEMORY;
            }
        } else {
            (*p).n1.n2.vt = VT_BSTR as VARTYPE;
            (*p).n1.n2.n3.bstrVal = core::ptr::null_mut();
        }
    } else {
        ERR!("GetMarginWidth failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(&raw mut nsstr);
    return hres;
}

unsafe extern "system" fn HTMLFrameBase_put_marginHeight(iface: *mut IHTMLFrameBase, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if V_VT(core::ptr::addr_of_mut!(v)) != VT_BSTR {
        return E_NOTIMPL;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), V_BSTR(core::ptr::addr_of_mut!(v)));
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_SetMarginHeight((*This).nsframe, core::ptr::addr_of_mut!(nsstr));
    } else {
        nsres = nsIDOMHTMLIFrameElement_SetMarginHeight((*This).nsiframe, core::ptr::addr_of_mut!(nsstr));
    }
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    return if NS_SUCCEEDED(nsres) != 0 {
        S_OK
    } else {
        E_FAIL
    };
}

unsafe extern "system" fn HTMLFrameBase_get_marginHeight(
    mut iface: *mut IHTMLFrameBase,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;
    nsAString_Init(&raw mut nsstr, core::ptr::null_mut::<PRUnichar>());
    if !(*This).nsframe.is_null() {
        nsres = nsIDOMHTMLFrameElement_GetMarginHeight((*This).nsframe, &raw mut nsstr);
    } else {
        nsres = nsIDOMHTMLIFrameElement_GetMarginHeight((*This).nsiframe, &raw mut nsstr);
    }
    if NS_SUCCEEDED(nsres) != 0 {
        let mut str: *const PRUnichar = core::ptr::null();
        let mut end: *const PRUnichar = core::ptr::null();
        nsAString_GetData(&raw mut nsstr, &raw mut str);
        if *str != 0 {
            let mut ret: BSTR = core::ptr::null_mut();
            end = strstrW(str, &raw const pxW as *const PRUnichar);
            if end.is_null() {
                end = str.offset(strlenW(str) as isize);
            }
            ret = SysAllocStringLen(str, end.offset_from(str) as UINT);
            if !ret.is_null() {
                (*p).n1.n2.vt = VT_BSTR as VARTYPE;
                (*p).n1.n2.n3.bstrVal = ret;
            } else {
                hres = E_OUTOFMEMORY;
            }
        } else {
            (*p).n1.n2.vt = VT_BSTR as VARTYPE;
            (*p).n1.n2.n3.bstrVal = core::ptr::null_mut();
        }
    } else {
        ERR!("SetMarginHeight failed: %08x\n", nsres);
        hres = E_FAIL;
    }
    nsAString_Finish(&raw mut nsstr);
    return hres;
}

unsafe extern "system" fn HTMLFrameBase_put_noResize(iface: *mut IHTMLFrameBase, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFrameBase_get_noResize(
    mut iface: *mut IHTMLFrameBase,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFrameBase_get_noResize\0" as *const u8 as *const ::core::ffi::c_char,
            430 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFrameBase_put_scrolling(
    mut iface: *mut IHTMLFrameBase,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if !(strcmpiW(v as *const WCHAR, core::ptr::addr_of!(yesW) as *const WCHAR) == 0
        || strcmpiW(v as *const WCHAR, core::ptr::addr_of!(noW) as *const WCHAR) == 0
        || strcmpiW(v as *const WCHAR, core::ptr::addr_of!(autoW) as *const WCHAR) == 0)
    {
        return E_INVALIDARG;
    }

    if !(*This).nsframe.is_null() {
        nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
        nsres = nsIDOMHTMLFrameElement_SetScrolling((*This).nsframe, core::ptr::addr_of_mut!(nsstr));
    } else if !(*This).nsiframe.is_null() {
        nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
        nsres = nsIDOMHTMLIFrameElement_SetScrolling((*This).nsiframe, core::ptr::addr_of_mut!(nsstr));
    } else {
        ERR!("No attached ns frame object\n");
        return E_UNEXPECTED;
    }
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));

    if NS_FAILED(nsres) {
        ERR!("SetScrolling failed: 0x%08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLFrameBase_get_scrolling(
    iface: *mut IHTMLFrameBase,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut strdata: *const PRUnichar = core::ptr::null();
    let mut nsres: nsresult = 0;

    if !(*This).nsframe.is_null() {
        nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
        nsres = nsIDOMHTMLFrameElement_GetScrolling((*This).nsframe, core::ptr::addr_of_mut!(nsstr));
    } else if !(*This).nsiframe.is_null() {
        nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
        nsres = nsIDOMHTMLIFrameElement_GetScrolling((*This).nsiframe, core::ptr::addr_of_mut!(nsstr));
    } else {
        ERR!("No attached ns frame object\n");
        return E_UNEXPECTED;
    }

    if NS_FAILED(nsres) {
        ERR!("GetScrolling failed: 0x%08x\n", nsres);
        nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
        return E_FAIL;
    }

    nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(strdata));

    if *strdata != 0 {
        *p = SysAllocString(strdata as *const OLECHAR);
    } else {
        *p = SysAllocString(core::ptr::addr_of!(autoW) as *const OLECHAR);
    }

    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));

    return if !(*p).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "C" fn impl_from_IHTMLFrameBase2(
    iface: *mut IHTMLFrameBase2,
) -> *mut HTMLFrameBase {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLFrameBase, IHTMLFrameBase2_iface)) as *mut HTMLFrameBase
}
unsafe extern "system" fn HTMLFrameBase2_QueryInterface(iface: *mut IHTMLFrameBase2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLFrameBase2_AddRef(iface: *mut IHTMLFrameBase2) -> ULONG {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLFrameBase2_Release(iface: *mut IHTMLFrameBase2) -> ULONG {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLFrameBase2_GetTypeInfoCount(iface: *mut IHTMLFrameBase2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameBase2_GetTypeInfo(
    iface: *mut IHTMLFrameBase2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameBase2_GetIDsOfNames(
    mut iface: *mut IHTMLFrameBase2,
    mut riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameBase2_Invoke(
    iface: *mut IHTMLFrameBase2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const i8,
            b"HTMLFrameBase2_Invoke\0" as *const u8 as *const i8,
            585 as i32,
            b"(%p)\n\0" as *const u8 as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFrameBase2_get_contentWindow(iface: *mut IHTMLFrameBase2, p: *mut *mut IHTMLWindow2) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);

    if !(*This).content_window.is_null() {
        IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*(*This).content_window).base.IHTMLWindow2_iface));
        *p = core::ptr::addr_of_mut!((*(*This).content_window).base.IHTMLWindow2_iface);
    } else {
        WARN!("NULL content window\n");
        *p = core::ptr::null_mut();
    }
    return S_OK;
}

unsafe extern "system" fn HTMLFrameBase2_put_onload(iface: *mut IHTMLFrameBase2, v: VARIANT) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    return set_node_event(core::ptr::addr_of_mut!((*This).element.node), EVENTID_LOAD, core::ptr::addr_of_mut!(v));
}
unsafe extern "system" fn HTMLFrameBase2_get_onload(iface: *mut IHTMLFrameBase2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);

    return get_node_event(&raw mut (*This).element.node, EVENTID_LOAD, p);
}
unsafe extern "system" fn HTMLFrameBase2_put_onreadystatechange(
    iface: *mut IHTMLFrameBase2,
    v: VARIANT,
) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFrameBase2_put_onreadystatechange\0" as *const u8
                as *const ::core::ffi::c_char,
            626 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFrameBase2_get_onreadystatechange(iface: *mut IHTMLFrameBase2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0" as *const u8 as *const i8,
            b"HTMLFrameBase2_get_onreadystatechange\0" as *const u8 as *const i8,
            633 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFrameBase2_get_readyState(iface: *mut IHTMLFrameBase2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);

    if (*This).content_window.is_null() || (*(*(*This).content_window).base.inner_window).doc.is_null() {
        return E_FAIL;
    }

    return IHTMLDocument2_get_readyState(core::ptr::addr_of_mut!((*(*(*(*This).content_window).base.inner_window).doc).basedoc.IHTMLDocument2_iface), p);
}

unsafe extern "system" fn HTMLFrameBase2_put_allowTransparency(
    iface: *mut IHTMLFrameBase2,
    v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const i8,
            b"HTMLFrameBase2_put_allowTransparency\0" as *const u8 as *const i8,
            655 as i32,
            b"(%p)->(%x) semi-stub\n\0" as *const u8 as *const i8,
            This,
            v as i32,
        );
    }
    return S_OK;
}
unsafe extern "system" fn HTMLFrameBase2_get_allowTransparency(
    iface: *mut IHTMLFrameBase2,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLFrameBase = impl_from_IHTMLFrameBase2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframebase.c\0"
                as *const u8 as *const i8,
            b"HTMLFrameBase2_get_allowTransparency\0" as *const u8 as *const i8,
            664 as i32,
            b"(%p)->(%p) semi-stub\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    *p = VARIANT_TRUE;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLFrameBase_QI(
    This: *mut HTMLFrameBase,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLFrameBase), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLFrameBase_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLFrameBase2), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLFrameBase2_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLFrameBase_destructor(This: *mut HTMLFrameBase) {
    if !(*This).content_window.is_null() {
        (*(*This).content_window).frame_element = core::ptr::null_mut();
    }
    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).element.node));
}
#[no_mangle]
pub unsafe extern "C" fn HTMLFrameBase_Init(
    This: *mut HTMLFrameBase,
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    dispex_data: *mut dispex_static_data_t,
) {
    let mut nsres: nsresult = 0;

    (*This).IHTMLFrameBase_iface.lpVtbl = core::ptr::addr_of!(HTMLFrameBaseVtbl);
    (*This).IHTMLFrameBase2_iface.lpVtbl = core::ptr::addr_of!(HTMLFrameBase2Vtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*This).element), doc, nselem, dispex_data);

    nsres = nsIDOMHTMLElement_QueryInterface(
        nselem,
        core::ptr::addr_of!(IID_nsIDOMHTMLFrameElement),
        core::ptr::addr_of_mut!((*This).nsframe) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) {
        (*This).nsframe = core::ptr::null_mut();
        nsres = nsIDOMHTMLElement_QueryInterface(
            nselem,
            core::ptr::addr_of!(IID_nsIDOMHTMLIFrameElement),
            core::ptr::addr_of_mut!((*This).nsiframe) as *mut *mut core::ffi::c_void,
        );
        assert(nsres == NS_OK);
    } else {
        (*This).nsiframe = core::ptr::null_mut();
    }
}

// COM vtable tables — generated from htmlframebase.c by vtbl_gen.py
/// htmlframebase.c:503 `static const IHTMLFrameBaseVtbl HTMLFrameBaseVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLFrameBaseVtbl: IHTMLFrameBaseVtbl = IHTMLFrameBaseVtbl {
    QueryInterface: Some(HTMLFrameBase_QueryInterface),
    AddRef: Some(HTMLFrameBase_AddRef),
    Release: Some(HTMLFrameBase_Release),
    GetTypeInfoCount: Some(HTMLFrameBase_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLFrameBase_GetTypeInfo),
    GetIDsOfNames: Some(HTMLFrameBase_GetIDsOfNames),
    Invoke: Some(HTMLFrameBase_Invoke),
    put_src: Some(HTMLFrameBase_put_src),
    get_src: Some(HTMLFrameBase_get_src),
    put_name: Some(HTMLFrameBase_put_name),
    get_name: Some(HTMLFrameBase_get_name),
    put_border: Some(HTMLFrameBase_put_border),
    get_border: Some(HTMLFrameBase_get_border),
    put_frameBorder: Some(HTMLFrameBase_put_frameBorder),
    get_frameBorder: Some(HTMLFrameBase_get_frameBorder),
    put_frameSpacing: Some(HTMLFrameBase_put_frameSpacing),
    get_frameSpacing: Some(HTMLFrameBase_get_frameSpacing),
    put_marginWidth: Some(HTMLFrameBase_put_marginWidth),
    get_marginWidth: Some(HTMLFrameBase_get_marginWidth),
    put_marginHeight: Some(HTMLFrameBase_put_marginHeight),
    get_marginHeight: Some(HTMLFrameBase_get_marginHeight),
    put_noResize: Some(HTMLFrameBase_put_noResize),
    get_noResize: Some(HTMLFrameBase_get_noResize),
    put_scrolling: Some(HTMLFrameBase_put_scrolling),
    get_scrolling: Some(HTMLFrameBase_get_scrolling),
};

/// htmlframebase.c:670 `static const IHTMLFrameBase2Vtbl HTMLFrameBase2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLFrameBase2Vtbl: IHTMLFrameBase2Vtbl = IHTMLFrameBase2Vtbl {
    QueryInterface: Some(HTMLFrameBase2_QueryInterface),
    AddRef: Some(HTMLFrameBase2_AddRef),
    Release: Some(HTMLFrameBase2_Release),
    GetTypeInfoCount: Some(HTMLFrameBase2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLFrameBase2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLFrameBase2_GetIDsOfNames),
    Invoke: Some(HTMLFrameBase2_Invoke),
    get_contentWindow: Some(HTMLFrameBase2_get_contentWindow),
    put_onload: Some(HTMLFrameBase2_put_onload),
    get_onload: Some(HTMLFrameBase2_get_onload),
    put_onreadystatechange: Some(HTMLFrameBase2_put_onreadystatechange),
    get_onreadystatechange: Some(HTMLFrameBase2_get_onreadystatechange),
    get_readyState: Some(HTMLFrameBase2_get_readyState),
    put_allowTransparency: Some(HTMLFrameBase2_put_allowTransparency),
    get_allowTransparency: Some(HTMLFrameBase2_get_allowTransparency),
};
