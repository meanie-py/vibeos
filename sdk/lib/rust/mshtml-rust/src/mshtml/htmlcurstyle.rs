use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::htmlstyle::get_nsstyle_attr;
use crate::mshtml::htmlstyle::get_nsstyle_attr_var;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLCurrentStyle_iface_tids: [tid_t; 5] = [
    IHTMLCurrentStyle_tid,
    IHTMLCurrentStyle2_tid,
    IHTMLCurrentStyle3_tid,
    IHTMLCurrentStyle4_tid,
    NULL_tid,
];

static mut HTMLCurrentStyle_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLCurrentStyle_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLCurrentStyle_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLCurrentStyle {
    pub dispex: DispatchEx,
    pub IHTMLCurrentStyle_iface: IHTMLCurrentStyle,
    pub IHTMLCurrentStyle2_iface: IHTMLCurrentStyle2,
    pub IHTMLCurrentStyle3_iface: IHTMLCurrentStyle3,
    pub IHTMLCurrentStyle4_iface: IHTMLCurrentStyle4,
    pub ref_: LONG,
    pub nsstyle: *mut nsIDOMCSSStyleDeclaration,
    pub elem: *mut HTMLElement,
}
unsafe extern "C" fn impl_from_IHTMLCurrentStyle2(
    iface: *mut IHTMLCurrentStyle2,
) -> *mut HTMLCurrentStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLCurrentStyle, IHTMLCurrentStyle2_iface)) as *mut HTMLCurrentStyle
}

unsafe extern "C" fn impl_from_IHTMLCurrentStyle3(
    iface: *mut IHTMLCurrentStyle3,
) -> *mut HTMLCurrentStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLCurrentStyle, IHTMLCurrentStyle3_iface)) as *mut HTMLCurrentStyle
}

unsafe extern "C" fn impl_from_IHTMLCurrentStyle4(
    iface: *mut IHTMLCurrentStyle4,
) -> *mut HTMLCurrentStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLCurrentStyle, IHTMLCurrentStyle4_iface)) as *mut HTMLCurrentStyle
}

unsafe extern "system" fn HTMLCurrentStyle_QueryInterface(iface: *mut IHTMLCurrentStyle, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = (&raw mut (*This).IHTMLCurrentStyle_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLCurrentStyle, riid) != 0 {
        *ppv = (&raw mut (*This).IHTMLCurrentStyle_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLCurrentStyle2, riid) != 0 {
        *ppv = (&raw mut (*This).IHTMLCurrentStyle2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLCurrentStyle3, riid) != 0 {
        *ppv = (&raw mut (*This).IHTMLCurrentStyle3_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLCurrentStyle4, riid) != 0 {
        *ppv = (&raw mut (*This).IHTMLCurrentStyle4_iface) as *mut ::core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("unsupported %s\n", debugstr_mshtml_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLCurrentStyle_AddRef(iface: *mut IHTMLCurrentStyle) -> ULONG {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLCurrentStyle_Release(iface: *mut IHTMLCurrentStyle) -> ULONG {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        if !(*This).nsstyle.is_null() {
            nsIDOMCSSStyleDeclaration_Release((*This).nsstyle);
        }
        IHTMLElement_Release(core::ptr::addr_of_mut!((*(*This).elem).IHTMLElement_iface));
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLCurrentStyle_GetTypeInfoCount(iface: *mut IHTMLCurrentStyle, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLCurrentStyle_GetTypeInfo(iface: *mut IHTMLCurrentStyle, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLCurrentStyle_GetIDsOfNames(iface: *mut IHTMLCurrentStyle, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLCurrentStyle_Invoke(iface: *mut IHTMLCurrentStyle, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLCurrentStyle_get_position(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_position\0" as *const u8
                as *const ::core::ffi::c_char,
            144 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_POSITION,
        p,
        0,
    );
}
unsafe extern "system" fn HTMLCurrentStyle_get_styleFloat(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                .as_ptr() as *const i8,
            b"HTMLCurrentStyle_get_styleFloat\0".as_ptr() as *const i8,
            152i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle_get_color(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_color\0" as *const u8 as *const i8,
            159 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_COLOR, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_backgroundColor(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BACKGROUND_COLOR, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_fontFamily(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);

    return get_nsstyle_attr((*This).nsstyle, STYLEID_FONT_FAMILY, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_fontStyle(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_FONT_STYLE, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_fontVariant(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_FONT_VARIANT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_fontWeight(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_fontWeight\0" as *const u8
                as *const ::core::ffi::c_char,
            196 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_FONT_WEIGHT,
        p,
        ATTR_STR_TO_INT,
    );
}

unsafe extern "system" fn HTMLCurrentStyle_get_fontSize(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_FONT_SIZE, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_backgroundImage(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BACKGROUND_IMAGE, p, 0);
}
unsafe extern "system" fn HTMLCurrentStyle_get_backgroundPositionX(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_backgroundPositionX\0" as *const u8
                as *const ::core::ffi::c_char,
            217 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_backgroundPositionY(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_backgroundRepeat(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BACKGROUND_REPEAT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderLeftColor(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_LEFT_COLOR, p, 0);
}
unsafe extern "system" fn HTMLCurrentStyle_get_borderTopColor(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_borderTopColor\0" as *const u8
                as *const ::core::ffi::c_char,
            245 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_TOP_COLOR, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderRightColor(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_RIGHT_COLOR, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderBottomColor(
    iface: *mut IHTMLCurrentStyle,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_borderBottomColor\0" as *const u8 as *const i8,
            259 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_BOTTOM_COLOR,
        p,
        0,
    );
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderTopStyle(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BORDER_TOP_STYLE, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderRightStyle(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BORDER_RIGHT_STYLE, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderBottomStyle(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_borderBottomStyle\0" as *const u8 as *const i8,
            280 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BORDER_BOTTOM_STYLE, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderLeftStyle(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_borderLeftStyle\0" as *const u8
                as *const ::core::ffi::c_char,
            287 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BORDER_LEFT_STYLE, p, 0);
}
unsafe extern "system" fn HTMLCurrentStyle_get_borderTopWidth(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_borderTopWidth\0" as *const u8 as *const i8,
            294 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_TOP_WIDTH,
        p,
        0,
    );
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderRightWidth(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_RIGHT_WIDTH, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderBottomWidth(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_BOTTOM_WIDTH, p, 0);
}
unsafe extern "system" fn HTMLCurrentStyle_get_borderLeftWidth(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_borderLeftWidth\0" as *const u8
                as *const ::core::ffi::c_char,
            315 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_LEFT_WIDTH, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_left(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_left\0" as *const u8 as *const ::core::ffi::c_char,
            322 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_LEFT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_top(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_TOP, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_width(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_WIDTH, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_height(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_HEIGHT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_paddingLeft(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_PADDING_LEFT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_paddingTop(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_PADDING_TOP, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_paddingRight(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_paddingRight\0" as *const u8
                as *const ::core::ffi::c_char,
            364 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_PADDING_RIGHT, p, 0);
}
unsafe extern "system" fn HTMLCurrentStyle_get_paddingBottom(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle_get_paddingBottom\0".as_ptr() as *const i8,
            371 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_PADDING_BOTTOM, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_textAlign(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_textAlign\0" as *const u8
                as *const ::core::ffi::c_char,
            378 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_TEXT_ALIGN, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_textDecoration(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_textDecoration\0" as *const u8
                as *const ::core::ffi::c_char,
            385 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_TEXT_DECORATION,
        p,
        0,
    );
}

unsafe extern "system" fn HTMLCurrentStyle_get_display(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_display\0" as *const u8 as *const ::core::ffi::c_char,
            393 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_DISPLAY, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_visibility(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);

    return get_nsstyle_attr((*This).nsstyle, STYLEID_VISIBILITY, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_zIndex(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_Z_INDEX, p, ATTR_STR_TO_INT);
}

unsafe extern "system" fn HTMLCurrentStyle_get_letterSpacing(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_letterSpacing\0" as *const u8
                as *const ::core::ffi::c_char,
            417 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_LETTER_SPACING, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLCurrentStyle_get_lineHeight(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_LINE_HEIGHT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_textIndent(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_TEXT_INDENT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_verticalAlign(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_VERTICAL_ALIGN, p, 0);
}
unsafe extern "system" fn HTMLCurrentStyle_get_backgroundAttachment(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_backgroundAttachment\0" as *const u8 as *const i8,
            445i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_marginTop(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle_get_marginTop\0".as_ptr() as *const i8,
            452i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_TOP, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_marginRight(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_RIGHT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_marginBottom(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_BOTTOM, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_marginLeft(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_marginLeft\0" as *const u8 as *const i8,
            473 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_LEFT, p, 0 as DWORD);
}
unsafe extern "system" fn HTMLCurrentStyle_get_clear(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_clear\0" as *const u8 as *const i8,
            480 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_listStyleType(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_listStylePosition(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_listStylePosition\0" as *const u8
                as *const ::core::ffi::c_char,
            494 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle_get_listStyleImage(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_listStyleImage\0" as *const u8
                as *const ::core::ffi::c_char,
            501 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_clipTop(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle_get_clipRight(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_clipBottom(
    iface: *mut IHTMLCurrentStyle,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_clipBottom\0" as *const u8 as *const i8,
            522 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_clipLeft(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0" as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_clipLeft\0" as *const u8 as *const i8,
            529 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_overflow(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_OVERFLOW, p, 0);
}
unsafe extern "system" fn HTMLCurrentStyle_get_pageBreakBefore(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0" as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_pageBreakBefore\0" as *const u8 as *const i8,
            543 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_pageBreakAfter(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle_get_cursor(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_cursor\0" as *const u8 as *const ::core::ffi::c_char,
            557 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_CURSOR, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_tableLayout(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle_get_tableLayout\0".as_ptr() as *const i8,
            564i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderCollapse(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle_get_borderCollapse\0".as_ptr() as *const i8,
            571i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle_get_direction(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_direction\0" as *const u8 as *const i8,
            578 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_behavior(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_getAttribute(
    iface: *mut IHTMLCurrentStyle,
    strAttributeName: BSTR,
    lFlags: LONG,
    AttributeValue: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle_getAttribute\0" as *const u8 as *const i8,
            593 as i32,
            b"(%p)->(%s %x %p)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(strAttributeName as *const WCHAR),
            lFlags,
            AttributeValue,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_unicodeBidi(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_right(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_RIGHT, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_bottom(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_bottom\0" as *const u8 as *const ::core::ffi::c_char,
            614 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BOTTOM, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_imeMode(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle_get_imeMode\0".as_ptr() as *const i8,
            621 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_rubyAlign(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_rubyPosition(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0" as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_rubyPosition\0" as *const u8 as *const i8,
            635i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_rubyOverhang(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_textAutospace(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_textAutospace\0" as *const u8
                as *const ::core::ffi::c_char,
            649 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_lineBreak(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_wordBreak(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_textJustify(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0" as *const u8 as *const i8,
            b"HTMLCurrentStyle_get_textJustify\0" as *const u8 as *const i8,
            670 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_textJustifyTrim(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int)
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_FIXME as core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLCurrentStyle_get_textJustifyTrim\0" as *const u8
                as *const core::ffi::c_char,
            677 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_textKashida(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_blockDirection(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle_get_blockDirection\0".as_ptr() as *const i8,
            691i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle_get_layoutGridChar(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_layoutGridChar\0" as *const u8 as *const ::core::ffi::c_char,
            698 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_layoutGridLine(iface: *mut IHTMLCurrentStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle_get_layoutGridLine\0".as_ptr() as *const i8,
            705i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_layoutGridMode(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_FIXME as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_layoutGridMode\0" as *const u8
                as *const ::core::ffi::c_char,
            712 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_layoutGridType(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderStyle(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_borderStyle\0" as *const u8
                as *const ::core::ffi::c_char,
            726 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BORDER_STYLE, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderColor(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BORDER_COLOR, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_borderWidth(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_BORDER_WIDTH, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_padding(
    iface: *mut IHTMLCurrentStyle,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_PADDING, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLCurrentStyle_get_margin(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    return get_nsstyle_attr((*This).nsstyle, STYLEID_MARGIN, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle_get_accelerator(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_overflowX(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_overflowY(
    mut iface: *mut IHTMLCurrentStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_overflowY\0" as *const u8
                as *const ::core::ffi::c_char,
            775 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle_get_textTransform(iface: *mut IHTMLCurrentStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle_get_textTransform\0" as *const u8
                as *const ::core::ffi::c_char,
            782 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_TEXT_TRANSFORM, p, 0);
}
unsafe extern "system" fn HTMLCurrentStyle2_QueryInterface(iface: *mut IHTMLCurrentStyle2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);

    return IHTMLCurrentStyle_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface), riid, ppv);
}
unsafe extern "system" fn HTMLCurrentStyle2_AddRef(iface: *mut IHTMLCurrentStyle2) -> ULONG {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);

    return IHTMLCurrentStyle_AddRef(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface));
}

unsafe extern "system" fn HTMLCurrentStyle2_Release(iface: *mut IHTMLCurrentStyle2) -> ULONG {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    return IHTMLCurrentStyle_Release(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface));
}
unsafe extern "system" fn HTMLCurrentStyle2_GetTypeInfoCount(iface: *mut IHTMLCurrentStyle2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLCurrentStyle2_GetTypeInfo(iface: *mut IHTMLCurrentStyle2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLCurrentStyle2_GetIDsOfNames(iface: *mut IHTMLCurrentStyle2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLCurrentStyle2_Invoke(
    iface: *mut IHTMLCurrentStyle2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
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

unsafe extern "system" fn HTMLCurrentStyle2_get_layoutFlow(
    mut iface: *mut IHTMLCurrentStyle2,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_layoutFlow\0" as *const u8
                as *const ::core::ffi::c_char,
            941 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle2_get_wordWrap(
    mut iface: *mut IHTMLCurrentStyle2,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_wordWrap\0" as *const u8
                as *const ::core::ffi::c_char,
            948 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_textUnderlinePosition(
    iface: *mut IHTMLCurrentStyle2,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle2_get_textUnderlinePosition\0" as *const u8
                as *const i8,
            955 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle2_get_hasLayout(
    mut iface: *mut IHTMLCurrentStyle2,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    *p = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn HTMLCurrentStyle2_get_scrollbarBaseColor(
    mut iface: *mut IHTMLCurrentStyle2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_FIXME as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_scrollbarBaseColor\0" as *const u8
                as *const ::core::ffi::c_char,
            972 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle2_get_scrollbarFaceColor(iface: *mut IHTMLCurrentStyle2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle2_get_scrollbarFaceColor\0".as_ptr() as *const i8,
            979 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_scrollbar3dLightColor(iface: *mut IHTMLCurrentStyle2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_scrollbar3dLightColor\0" as *const u8 as *const ::core::ffi::c_char,
            986 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_scrollbarShadowColor(iface: *mut IHTMLCurrentStyle2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle2_get_scrollbarHighlightColor(
    mut iface: *mut IHTMLCurrentStyle2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_scrollbarHighlightColor\0" as *const u8
                as *const ::core::ffi::c_char,
            1000 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_scrollbarDarkShadowColor(
    iface: *mut IHTMLCurrentStyle2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle2_get_scrollbarDarkShadowColor\0" as *const u8 as *const i8,
            1007 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_scrollbarArrowColor(iface: *mut IHTMLCurrentStyle2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_scrollbarArrowColor\0" as *const u8
                as *const ::core::ffi::c_char,
            1014 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_scrollbarTrackColor(iface: *mut IHTMLCurrentStyle2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle2_get_writingMode(
    mut iface: *mut IHTMLCurrentStyle2,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_writingMode\0" as *const u8
                as *const ::core::ffi::c_char,
            1028 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_zoom(
    iface: *mut IHTMLCurrentStyle2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_zoom\0" as *const u8 as *const ::core::ffi::c_char,
            1035 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle2_get_filter(iface: *mut IHTMLCurrentStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);

    if !(*(*This).elem).filter.is_null() {
        *p = SysAllocString((*(*This).elem).filter);
        if (*p).is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        *p = core::ptr::null_mut();
    }

    return S_OK;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_textAlignLast(iface: *mut IHTMLCurrentStyle2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    DPRINT1!("FIXME: (%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle2_get_textKashidaSpace(
    iface: *mut IHTMLCurrentStyle2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLCurrentStyle2_get_textKashidaSpace\0" as *const u8 as *const i8,
            1066i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle2_get_isBlock(iface: *mut IHTMLCurrentStyle2, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle2_get_isBlock\0" as *const u8 as *const ::core::ffi::c_char,
            1073 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle3_QueryInterface(iface: *mut IHTMLCurrentStyle3, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);

    return IHTMLCurrentStyle_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface), riid, ppv);
}
unsafe extern "system" fn HTMLCurrentStyle3_AddRef(iface: *mut IHTMLCurrentStyle3) -> ULONG {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);

    return IHTMLCurrentStyle_AddRef(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface));
}

unsafe extern "system" fn HTMLCurrentStyle3_Release(iface: *mut IHTMLCurrentStyle3) -> ULONG {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
    return IHTMLCurrentStyle_Release(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface));
}
unsafe extern "system" fn HTMLCurrentStyle3_GetTypeInfoCount(iface: *mut IHTMLCurrentStyle3, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLCurrentStyle3_GetTypeInfo(iface: *mut IHTMLCurrentStyle3, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLCurrentStyle3_GetIDsOfNames(iface: *mut IHTMLCurrentStyle3, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLCurrentStyle3_Invoke(
    iface: *mut IHTMLCurrentStyle3,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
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
unsafe extern "system" fn HTMLCurrentStyle3_get_textOverflow(
    mut iface: *mut IHTMLCurrentStyle3,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle3_get_textOverflow\0" as *const u8
                as *const ::core::ffi::c_char,
            1159 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle3_get_minHeight(iface: *mut IHTMLCurrentStyle3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0" as *const u8 as *const i8,
            b"HTMLCurrentStyle3_get_minHeight\0" as *const u8 as *const i8,
            1166 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle3_get_wordSpacing(iface: *mut IHTMLCurrentStyle3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCurrentStyle3_get_whiteSpace(iface: *mut IHTMLCurrentStyle3, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle3(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0".as_ptr() as *const i8,
            b"HTMLCurrentStyle3_get_whiteSpace\0".as_ptr() as *const i8,
            1181 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_WHITE_SPACE, p, 0);
}

unsafe extern "system" fn HTMLCurrentStyle4_QueryInterface(iface: *mut IHTMLCurrentStyle4, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);

    return IHTMLCurrentStyle_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface), riid, ppv);
}
unsafe extern "system" fn HTMLCurrentStyle4_AddRef(iface: *mut IHTMLCurrentStyle4) -> ULONG {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);

    return IHTMLCurrentStyle_AddRef(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface));
}
unsafe extern "system" fn HTMLCurrentStyle4_Release(mut iface: *mut IHTMLCurrentStyle4) -> ULONG {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
    return IHTMLCurrentStyle_Release(core::ptr::addr_of_mut!((*This).IHTMLCurrentStyle_iface));
}

unsafe extern "system" fn HTMLCurrentStyle4_GetTypeInfoCount(iface: *mut IHTMLCurrentStyle4, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLCurrentStyle4_GetTypeInfo(iface: *mut IHTMLCurrentStyle4, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLCurrentStyle4_GetIDsOfNames(
    mut iface: *mut IHTMLCurrentStyle4,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLCurrentStyle4_Invoke(
    iface: *mut IHTMLCurrentStyle4,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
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

unsafe extern "system" fn HTMLCurrentStyle4_msInterpolationMode(iface: *mut IHTMLCurrentStyle4, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle4_msInterpolationMode\0" as *const u8
                as *const ::core::ffi::c_char,
            1254 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle4_get_maxHeight(
    iface: *mut IHTMLCurrentStyle4,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                .as_ptr() as *const core::ffi::c_char,
            b"HTMLCurrentStyle4_get_maxHeight\0".as_ptr() as *const core::ffi::c_char,
            1261 as core::ffi::c_int,
            b"(%p)->(%p)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle4_get_minWidth(iface: *mut IHTMLCurrentStyle4, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle4_get_minWidth\0" as *const u8
                as *const ::core::ffi::c_char,
            1268 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCurrentStyle4_get_maxWidth(
    mut iface: *mut IHTMLCurrentStyle4,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLCurrentStyle = impl_from_IHTMLCurrentStyle4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcurstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCurrentStyle4_get_maxWidth\0" as *const u8
                as *const ::core::ffi::c_char,
            1275 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLCurrentStyle_Create(
    elem: *mut HTMLElement,
    p: *mut *mut IHTMLCurrentStyle,
) -> HRESULT {
    let mut nsstyle: *mut nsIDOMCSSStyleDeclaration = core::ptr::null_mut();
    let mut nsview: *mut nsIDOMWindow = core::ptr::null_mut();
    let mut nsempty_str: nsAString = core::mem::zeroed();
    let mut ret: *mut HTMLCurrentStyle = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if (*(*elem).node.doc).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetDefaultView((*(*elem).node.doc).nsdoc, &raw mut nsview);
    if NS_FAILED(nsres) != 0 {
        ERR!("GetDefaultView failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsAString_Init(&raw mut nsempty_str, core::ptr::null());
    nsres = nsIDOMWindow_GetComputedStyle(
        nsview,
        (*elem).nselem as *mut nsIDOMElement,
        &raw mut nsempty_str,
        &raw mut nsstyle,
    );
    nsAString_Finish(&raw mut nsempty_str);
    nsIDOMWindow_Release(nsview);
    if NS_FAILED(nsres) != 0 {
        ERR!("GetComputedStyle failed: %08x\n", nsres);
        return E_FAIL;
    }

    if nsstyle.is_null() {
        ERR!("GetComputedStyle returned NULL nsstyle\n");
        return E_FAIL;
    }

    ret = heap_alloc_zero(core::mem::size_of::<HTMLCurrentStyle>() as size_t)
        as *mut HTMLCurrentStyle;
    if ret.is_null() {
        nsIDOMCSSStyleDeclaration_Release(nsstyle);
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLCurrentStyle_iface.lpVtbl = &raw const HTMLCurrentStyleVtbl;
    (*ret).IHTMLCurrentStyle2_iface.lpVtbl = &raw const HTMLCurrentStyle2Vtbl;
    (*ret).IHTMLCurrentStyle3_iface.lpVtbl = &raw const HTMLCurrentStyle3Vtbl;
    (*ret).IHTMLCurrentStyle4_iface.lpVtbl = &raw const HTMLCurrentStyle4Vtbl;
    (*ret).ref_ = 1 as LONG;
    (*ret).nsstyle = nsstyle;

    init_dispex(
        &raw mut (*ret).dispex,
        &raw mut (*ret).IHTMLCurrentStyle_iface as *mut IUnknown,
        &raw mut HTMLCurrentStyle_dispex,
    );

    IHTMLElement_AddRef(&raw mut (*elem).IHTMLElement_iface);
    (*ret).elem = elem;

    *p = &raw mut (*ret).IHTMLCurrentStyle_iface;
    return S_OK;
}

// COM vtable tables — generated from htmlcurstyle.c by vtbl_gen.py
/// htmlcurstyle.c:786 `static const IHTMLCurrentStyleVtbl HTMLCurrentStyleVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLCurrentStyleVtbl: IHTMLCurrentStyleVtbl = IHTMLCurrentStyleVtbl {
    QueryInterface: Some(HTMLCurrentStyle_QueryInterface),
    AddRef: Some(HTMLCurrentStyle_AddRef),
    Release: Some(HTMLCurrentStyle_Release),
    GetTypeInfoCount: Some(HTMLCurrentStyle_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLCurrentStyle_GetTypeInfo),
    GetIDsOfNames: Some(HTMLCurrentStyle_GetIDsOfNames),
    Invoke: Some(HTMLCurrentStyle_Invoke),
    get_position: Some(HTMLCurrentStyle_get_position),
    get_styleFloat: Some(HTMLCurrentStyle_get_styleFloat),
    get_color: Some(HTMLCurrentStyle_get_color),
    get_backgroundColor: Some(HTMLCurrentStyle_get_backgroundColor),
    get_fontFamily: Some(HTMLCurrentStyle_get_fontFamily),
    get_fontStyle: Some(HTMLCurrentStyle_get_fontStyle),
    get_fontVariant: Some(HTMLCurrentStyle_get_fontVariant),
    get_fontWeight: Some(HTMLCurrentStyle_get_fontWeight),
    get_fontSize: Some(HTMLCurrentStyle_get_fontSize),
    get_backgroundImage: Some(HTMLCurrentStyle_get_backgroundImage),
    get_backgroundPositionX: Some(HTMLCurrentStyle_get_backgroundPositionX),
    get_backgroundPositionY: Some(HTMLCurrentStyle_get_backgroundPositionY),
    get_backgroundRepeat: Some(HTMLCurrentStyle_get_backgroundRepeat),
    get_borderLeftColor: Some(HTMLCurrentStyle_get_borderLeftColor),
    get_borderTopColor: Some(HTMLCurrentStyle_get_borderTopColor),
    get_borderRightColor: Some(HTMLCurrentStyle_get_borderRightColor),
    get_borderBottomColor: Some(HTMLCurrentStyle_get_borderBottomColor),
    get_borderTopStyle: Some(HTMLCurrentStyle_get_borderTopStyle),
    get_borderRightStyle: Some(HTMLCurrentStyle_get_borderRightStyle),
    get_borderBottomStyle: Some(HTMLCurrentStyle_get_borderBottomStyle),
    get_borderLeftStyle: Some(HTMLCurrentStyle_get_borderLeftStyle),
    get_borderTopWidth: Some(HTMLCurrentStyle_get_borderTopWidth),
    get_borderRightWidth: Some(HTMLCurrentStyle_get_borderRightWidth),
    get_borderBottomWidth: Some(HTMLCurrentStyle_get_borderBottomWidth),
    get_borderLeftWidth: Some(HTMLCurrentStyle_get_borderLeftWidth),
    get_left: Some(HTMLCurrentStyle_get_left),
    get_top: Some(HTMLCurrentStyle_get_top),
    get_width: Some(HTMLCurrentStyle_get_width),
    get_height: Some(HTMLCurrentStyle_get_height),
    get_paddingLeft: Some(HTMLCurrentStyle_get_paddingLeft),
    get_paddingTop: Some(HTMLCurrentStyle_get_paddingTop),
    get_paddingRight: Some(HTMLCurrentStyle_get_paddingRight),
    get_paddingBottom: Some(HTMLCurrentStyle_get_paddingBottom),
    get_textAlign: Some(HTMLCurrentStyle_get_textAlign),
    get_textDecoration: Some(HTMLCurrentStyle_get_textDecoration),
    get_display: Some(HTMLCurrentStyle_get_display),
    get_visibility: Some(HTMLCurrentStyle_get_visibility),
    get_zIndex: Some(HTMLCurrentStyle_get_zIndex),
    get_letterSpacing: Some(HTMLCurrentStyle_get_letterSpacing),
    get_lineHeight: Some(HTMLCurrentStyle_get_lineHeight),
    get_textIndent: Some(HTMLCurrentStyle_get_textIndent),
    get_verticalAlign: Some(HTMLCurrentStyle_get_verticalAlign),
    get_backgroundAttachment: Some(HTMLCurrentStyle_get_backgroundAttachment),
    get_marginTop: Some(HTMLCurrentStyle_get_marginTop),
    get_marginRight: Some(HTMLCurrentStyle_get_marginRight),
    get_marginBottom: Some(HTMLCurrentStyle_get_marginBottom),
    get_marginLeft: Some(HTMLCurrentStyle_get_marginLeft),
    get_clear: Some(HTMLCurrentStyle_get_clear),
    get_listStyleType: Some(HTMLCurrentStyle_get_listStyleType),
    get_listStylePosition: Some(HTMLCurrentStyle_get_listStylePosition),
    get_listStyleImage: Some(HTMLCurrentStyle_get_listStyleImage),
    get_clipTop: Some(HTMLCurrentStyle_get_clipTop),
    get_clipRight: Some(HTMLCurrentStyle_get_clipRight),
    get_clipBottom: Some(HTMLCurrentStyle_get_clipBottom),
    get_clipLeft: Some(HTMLCurrentStyle_get_clipLeft),
    get_overflow: Some(HTMLCurrentStyle_get_overflow),
    get_pageBreakBefore: Some(HTMLCurrentStyle_get_pageBreakBefore),
    get_pageBreakAfter: Some(HTMLCurrentStyle_get_pageBreakAfter),
    get_cursor: Some(HTMLCurrentStyle_get_cursor),
    get_tableLayout: Some(HTMLCurrentStyle_get_tableLayout),
    get_borderCollapse: Some(HTMLCurrentStyle_get_borderCollapse),
    get_direction: Some(HTMLCurrentStyle_get_direction),
    get_behavior: Some(HTMLCurrentStyle_get_behavior),
    getAttribute: Some(HTMLCurrentStyle_getAttribute),
    get_unicodeBidi: Some(HTMLCurrentStyle_get_unicodeBidi),
    get_right: Some(HTMLCurrentStyle_get_right),
    get_bottom: Some(HTMLCurrentStyle_get_bottom),
    get_imeMode: Some(HTMLCurrentStyle_get_imeMode),
    get_rubyAlign: Some(HTMLCurrentStyle_get_rubyAlign),
    get_rubyPosition: Some(HTMLCurrentStyle_get_rubyPosition),
    get_rubyOverhang: Some(HTMLCurrentStyle_get_rubyOverhang),
    get_textAutospace: Some(HTMLCurrentStyle_get_textAutospace),
    get_lineBreak: Some(HTMLCurrentStyle_get_lineBreak),
    get_wordBreak: Some(HTMLCurrentStyle_get_wordBreak),
    get_textJustify: Some(HTMLCurrentStyle_get_textJustify),
    get_textJustifyTrim: Some(HTMLCurrentStyle_get_textJustifyTrim),
    get_textKashida: Some(HTMLCurrentStyle_get_textKashida),
    get_blockDirection: Some(HTMLCurrentStyle_get_blockDirection),
    get_layoutGridChar: Some(HTMLCurrentStyle_get_layoutGridChar),
    get_layoutGridLine: Some(HTMLCurrentStyle_get_layoutGridLine),
    get_layoutGridMode: Some(HTMLCurrentStyle_get_layoutGridMode),
    get_layoutGridType: Some(HTMLCurrentStyle_get_layoutGridType),
    get_borderStyle: Some(HTMLCurrentStyle_get_borderStyle),
    get_borderColor: Some(HTMLCurrentStyle_get_borderColor),
    get_borderWidth: Some(HTMLCurrentStyle_get_borderWidth),
    get_padding: Some(HTMLCurrentStyle_get_padding),
    get_margin: Some(HTMLCurrentStyle_get_margin),
    get_accelerator: Some(HTMLCurrentStyle_get_accelerator),
    get_overflowX: Some(HTMLCurrentStyle_get_overflowX),
    get_overflowY: Some(HTMLCurrentStyle_get_overflowY),
    get_textTransform: Some(HTMLCurrentStyle_get_textTransform),
};

/// htmlcurstyle.c:1077 `static const IHTMLCurrentStyle2Vtbl HTMLCurrentStyle2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLCurrentStyle2Vtbl: IHTMLCurrentStyle2Vtbl = IHTMLCurrentStyle2Vtbl {
    QueryInterface: Some(HTMLCurrentStyle2_QueryInterface),
    AddRef: Some(HTMLCurrentStyle2_AddRef),
    Release: Some(HTMLCurrentStyle2_Release),
    GetTypeInfoCount: Some(HTMLCurrentStyle2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLCurrentStyle2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLCurrentStyle2_GetIDsOfNames),
    Invoke: Some(HTMLCurrentStyle2_Invoke),
    get_layoutFlow: Some(HTMLCurrentStyle2_get_layoutFlow),
    get_wordWrap: Some(HTMLCurrentStyle2_get_wordWrap),
    get_textUnderlinePosition: Some(HTMLCurrentStyle2_get_textUnderlinePosition),
    get_hasLayout: Some(HTMLCurrentStyle2_get_hasLayout),
    get_scrollbarBaseColor: Some(HTMLCurrentStyle2_get_scrollbarBaseColor),
    get_scrollbarFaceColor: Some(HTMLCurrentStyle2_get_scrollbarFaceColor),
    get_scrollbar3dLightColor: Some(HTMLCurrentStyle2_get_scrollbar3dLightColor),
    get_scrollbarShadowColor: Some(HTMLCurrentStyle2_get_scrollbarShadowColor),
    get_scrollbarHighlightColor: Some(HTMLCurrentStyle2_get_scrollbarHighlightColor),
    get_scrollbarDarkShadowColor: Some(HTMLCurrentStyle2_get_scrollbarDarkShadowColor),
    get_scrollbarArrowColor: Some(HTMLCurrentStyle2_get_scrollbarArrowColor),
    get_scrollbarTrackColor: Some(HTMLCurrentStyle2_get_scrollbarTrackColor),
    get_writingMode: Some(HTMLCurrentStyle2_get_writingMode),
    get_zoom: Some(HTMLCurrentStyle2_get_zoom),
    get_filter: Some(HTMLCurrentStyle2_get_filter),
    get_textAlignLast: Some(HTMLCurrentStyle2_get_textAlignLast),
    get_textKashidaSpace: Some(HTMLCurrentStyle2_get_textKashidaSpace),
    get_isBlock: Some(HTMLCurrentStyle2_get_isBlock),
};

/// htmlcurstyle.c:1186 `static const IHTMLCurrentStyle3Vtbl HTMLCurrentStyle3Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLCurrentStyle3Vtbl: IHTMLCurrentStyle3Vtbl = IHTMLCurrentStyle3Vtbl {
    QueryInterface: Some(HTMLCurrentStyle3_QueryInterface),
    AddRef: Some(HTMLCurrentStyle3_AddRef),
    Release: Some(HTMLCurrentStyle3_Release),
    GetTypeInfoCount: Some(HTMLCurrentStyle3_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLCurrentStyle3_GetTypeInfo),
    GetIDsOfNames: Some(HTMLCurrentStyle3_GetIDsOfNames),
    Invoke: Some(HTMLCurrentStyle3_Invoke),
    get_textOverflow: Some(HTMLCurrentStyle3_get_textOverflow),
    get_minHeight: Some(HTMLCurrentStyle3_get_minHeight),
    get_wordSpacing: Some(HTMLCurrentStyle3_get_wordSpacing),
    get_whiteSpace: Some(HTMLCurrentStyle3_get_whiteSpace),
};

/// htmlcurstyle.c:1279 `static const IHTMLCurrentStyle4Vtbl HTMLCurrentStyle4Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLCurrentStyle4Vtbl: IHTMLCurrentStyle4Vtbl = IHTMLCurrentStyle4Vtbl {
    QueryInterface: Some(HTMLCurrentStyle4_QueryInterface),
    AddRef: Some(HTMLCurrentStyle4_AddRef),
    Release: Some(HTMLCurrentStyle4_Release),
    GetTypeInfoCount: Some(HTMLCurrentStyle4_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLCurrentStyle4_GetTypeInfo),
    GetIDsOfNames: Some(HTMLCurrentStyle4_GetIDsOfNames),
    Invoke: Some(HTMLCurrentStyle4_Invoke),
    get_msInterpolationMode: Some(HTMLCurrentStyle4_msInterpolationMode),
    get_maxHeight: Some(HTMLCurrentStyle4_get_maxHeight),
    get_minWidth: Some(HTMLCurrentStyle4_get_minWidth),
    get_maxWidth: Some(HTMLCurrentStyle4_get_maxWidth),
};
