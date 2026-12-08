use crate::mshtml::htmlstyle::get_nsstyle_attr;
use crate::mshtml::htmlstyle::get_nsstyle_attr_var;
use crate::mshtml::htmlstyle::set_nsstyle_attr;
use crate::mshtml::htmlstyle::set_nsstyle_attr_var;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    static mut __wine_dbch___default: __wine_debug_channel;
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int;
}

const __WINE_DBCL_TRACE: u32 = 3;

unsafe extern "system" fn HTMLStyle2_QueryInterface(iface: *mut IHTMLStyle2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);

    return IHTMLStyle_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface), riid, ppv);
}

unsafe extern "system" fn HTMLStyle2_AddRef(iface: *mut IHTMLStyle2) -> ULONG {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);

    return IHTMLStyle_AddRef(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}

unsafe extern "system" fn HTMLStyle2_Release(iface: *mut IHTMLStyle2) -> ULONG {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);

    return IHTMLStyle_Release(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}

unsafe extern "system" fn HTMLStyle2_GetTypeInfoCount(iface: *mut IHTMLStyle2, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLStyle2_GetTypeInfo(iface: *mut IHTMLStyle2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLStyle2_GetIDsOfNames(iface: *mut IHTMLStyle2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLStyle2_Invoke(
    iface: *mut IHTMLStyle2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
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
unsafe extern "system" fn HTMLStyle2_put_tableLayout(mut iface: *mut IHTMLStyle2, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_tableLayout\0" as *const u8 as *const ::core::ffi::c_char,
            82 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_TABLE_LAYOUT,
        v as LPCWSTR,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle2_get_tableLayout(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);

    return get_nsstyle_attr((*This).nsstyle, STYLEID_TABLE_LAYOUT, p, 0);
}

unsafe extern "system" fn HTMLStyle2_put_borderCollapse(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_get_borderCollapse(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0".as_ptr() as *const i8,
            b"HTMLStyle2_get_borderCollapse\0".as_ptr() as *const i8,
            106i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_direction(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_direction\0" as *const u8 as *const ::core::ffi::c_char,
            114 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_nsstyle_attr((*This).nsstyle, STYLEID_DIRECTION, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle2_get_direction(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_get_direction\0" as *const u8 as *const ::core::ffi::c_char,
            123 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_DIRECTION, p, 0);
}
unsafe extern "system" fn HTMLStyle2_put_behavior(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_behavior\0" as *const u8 as *const ::core::ffi::c_char,
            131 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_behavior(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_setExpression(
    iface: *mut IHTMLStyle2,
    propname: BSTR,
    expression: BSTR,
    language: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_setExpression\0" as *const u8 as *const ::core::ffi::c_char,
            145 as ::core::ffi::c_int,
            b"(%p)->(%s %s %s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(propname as *const WCHAR),
            debugstr_w(expression as *const WCHAR),
            debugstr_w(language as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_getExpression(
    iface: *mut IHTMLStyle2,
    propname: BSTR,
    expression: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_getExpression\0" as *const u8 as *const i8,
            152i32,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(propname as *const u16),
            expression,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_removeExpression(iface: *mut IHTMLStyle2, propname: BSTR, pfSuccess: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0" as *const u8 as *const i8,
            b"HTMLStyle2_removeExpression\0" as *const u8 as *const i8,
            159 as i32,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(propname as *const WCHAR),
            pfSuccess,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_position(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);

    return set_nsstyle_attr((*This).nsstyle, STYLEID_POSITION, v, 0);
}

unsafe extern "system" fn HTMLStyle2_get_position(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_get_position\0" as *const u8 as *const ::core::ffi::c_char,
            176 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_POSITION, p, 0);
}

unsafe extern "system" fn HTMLStyle2_put_unicodeBidi(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    let _ = v;
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_unicodeBidi(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_put_bottom(iface: *mut IHTMLStyle2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);

    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_BOTTOM, &raw mut v, ATTR_FIX_PX);
}

unsafe extern "system" fn HTMLStyle2_get_bottom(mut iface: *mut IHTMLStyle2, mut p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_get_bottom\0" as *const u8 as *const ::core::ffi::c_char,
            208 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BOTTOM, p, 0);
}
unsafe extern "system" fn HTMLStyle2_put_right(mut iface: *mut IHTMLStyle2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_right\0" as *const u8 as *const ::core::ffi::c_char,
            217 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_RIGHT, &raw mut v, 0);
}

unsafe extern "system" fn HTMLStyle2_get_right(iface: *mut IHTMLStyle2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);

    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_RIGHT, p, 0);
}

unsafe extern "system" fn HTMLStyle2_put_pixelBottom(
    mut iface: *mut IHTMLStyle2,
    mut v: LONG,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*core::ptr::addr_of_mut!(__wine_dbch___default)).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_pixelBottom\0" as *const u8 as *const ::core::ffi::c_char,
            234 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_pixelBottom(
    iface: *mut IHTMLStyle2,
    p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLStyle2_get_pixelBottom\0" as *const u8 as *const core::ffi::c_char,
            241 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_pixelRight(iface: *mut IHTMLStyle2, v: LONG) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    let _ = (This, v);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_pixelRight(iface: *mut IHTMLStyle2, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_posBottom(iface: *mut IHTMLStyle2, v: f32) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_put_posBottom\0" as *const u8 as *const i8,
            262 as i32,
            b"(%p)->(%f)\n\0" as *const u8 as *const i8,
            This,
            v as f64,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_posBottom(iface: *mut IHTMLStyle2, p: *mut f32) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_get_posBottom\0" as *const u8 as *const i8,
            269i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_posRight(iface: *mut IHTMLStyle2, v: f32) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_put_posRight\0" as *const u8 as *const i8,
            276i32,
            b"(%p)->(%f)\n\0" as *const u8 as *const i8,
            This,
            v as f64,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_posRight(iface: *mut IHTMLStyle2, p: *mut f32) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_imeMode(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_put_imeMode\0" as *const u8 as *const i8,
            290 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_imeMode(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_rubyAlign(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_rubyAlign\0" as *const u8 as *const ::core::ffi::c_char,
            304 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_rubyAlign(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_rubyPosition(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_put_rubyPosition\0" as *const u8 as *const i8,
            318i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_rubyPosition(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0".as_ptr() as *const i8,
            b"HTMLStyle2_get_rubyPosition\0".as_ptr() as *const i8,
            325,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_rubyOverhang(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_rubyOverhang(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_get_rubyOverhang\0" as *const u8 as *const ::core::ffi::c_char,
            339 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_put_layoutGridChar(mut iface: *mut IHTMLStyle2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0".as_ptr() as *const i8,
            b"HTMLStyle2_put_layoutGridChar\0".as_ptr() as *const i8,
            346 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_layoutGridChar(iface: *mut IHTMLStyle2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_get_layoutGridChar\0" as *const u8 as *const i8,
            353i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_put_layoutGridLine(iface: *mut IHTMLStyle2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0".as_ptr() as *const i8,
            b"HTMLStyle2_put_layoutGridLine\0".as_ptr() as *const i8,
            360 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_get_layoutGridLine(iface: *mut IHTMLStyle2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_put_layoutGridMode(
    mut iface: *mut IHTMLStyle2,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_layoutGridMode\0" as *const u8 as *const ::core::ffi::c_char,
            374 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_layoutGridMode(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_layoutGridType(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_put_layoutGridType\0" as *const u8 as *const i8,
            388 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_layoutGridType(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0".as_ptr() as *const i8,
            b"HTMLStyle2_get_layoutGridType\0".as_ptr() as *const i8,
            395i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_put_layoutGrid(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                .as_ptr() as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_layoutGrid\0".as_ptr() as *const ::core::ffi::c_char,
            402 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0".as_ptr() as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_layoutGrid(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_get_layoutGrid\0" as *const u8 as *const ::core::ffi::c_char,
            409 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_wordBreak(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_get_wordBreak(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0".as_ptr() as *const core::ffi::c_char,
            b"HTMLStyle2_get_wordBreak\0".as_ptr() as *const core::ffi::c_char,
            423i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_lineBreak(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_lineBreak\0" as *const u8 as *const ::core::ffi::c_char,
            430 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_lineBreak(
    iface: *mut IHTMLStyle2,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLStyle2_get_lineBreak\0" as *const u8 as *const core::ffi::c_char,
            437 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_put_textJustify(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_textJustify\0" as *const u8 as *const ::core::ffi::c_char,
            444 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_textJustify(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0".as_ptr() as *const i8,
            b"HTMLStyle2_get_textJustify\0".as_ptr() as *const i8,
            451i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_textJustifyTrim(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle2_put_textJustifyTrim\0" as *const u8 as *const i8,
            458 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_textJustifyTrim(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_put_textKashida(mut iface: *mut IHTMLStyle2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_textKashida\0" as *const u8 as *const ::core::ffi::c_char,
            472i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_textKashida(iface: *mut IHTMLStyle2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    let _ = This;
    let _ = p;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle2_put_textAutospace(
    mut iface: *mut IHTMLStyle2,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_textAutospace\0" as *const u8 as *const ::core::ffi::c_char,
            486 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_textAutospace(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_put_overflowX(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_overflowX\0" as *const u8 as *const ::core::ffi::c_char,
            501 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_OVERFLOW_X,
        v as LPCWSTR,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle2_get_overflowX(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);

    return get_nsstyle_attr((*This).nsstyle, STYLEID_OVERFLOW_X, p, 0);
}

unsafe extern "system" fn HTMLStyle2_put_overflowY(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_overflowY\0" as *const u8 as *const ::core::ffi::c_char,
            519 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_OVERFLOW_Y,
        v as LPCWSTR,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle2_get_overflowY(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if (*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0".as_ptr() as *const i8,
            b"HTMLStyle2_get_overflowY\0".as_ptr() as *const i8,
            528i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_OVERFLOW_Y, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle2_put_accelerator(iface: *mut IHTMLStyle2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle2.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle2_put_accelerator\0" as *const u8 as *const ::core::ffi::c_char,
            536 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle2_get_accelerator(iface: *mut IHTMLStyle2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle2(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLStyle2_Init(This: *mut HTMLStyle) {
    (*This).IHTMLStyle2_iface.lpVtbl = core::ptr::addr_of!(HTMLStyle2Vtbl);
}

// COM vtable tables — generated from htmlstyle2.c by vtbl_gen.py
/// htmlstyle2.c:547 `static const IHTMLStyle2Vtbl HTMLStyle2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyle2Vtbl: IHTMLStyle2Vtbl = IHTMLStyle2Vtbl {
    QueryInterface: Some(HTMLStyle2_QueryInterface),
    AddRef: Some(HTMLStyle2_AddRef),
    Release: Some(HTMLStyle2_Release),
    GetTypeInfoCount: Some(HTMLStyle2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyle2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyle2_GetIDsOfNames),
    Invoke: Some(HTMLStyle2_Invoke),
    put_tableLayout: Some(HTMLStyle2_put_tableLayout),
    get_tableLayout: Some(HTMLStyle2_get_tableLayout),
    put_borderCollapse: Some(HTMLStyle2_put_borderCollapse),
    get_borderCollapse: Some(HTMLStyle2_get_borderCollapse),
    put_direction: Some(HTMLStyle2_put_direction),
    get_direction: Some(HTMLStyle2_get_direction),
    put_behavior: Some(HTMLStyle2_put_behavior),
    get_behavior: Some(HTMLStyle2_get_behavior),
    setExpression: Some(HTMLStyle2_setExpression),
    getExpression: Some(HTMLStyle2_getExpression),
    removeExpression: Some(HTMLStyle2_removeExpression),
    put_position: Some(HTMLStyle2_put_position),
    get_position: Some(HTMLStyle2_get_position),
    put_unicodeBidi: Some(HTMLStyle2_put_unicodeBidi),
    get_unicodeBidi: Some(HTMLStyle2_get_unicodeBidi),
    put_bottom: Some(HTMLStyle2_put_bottom),
    get_bottom: Some(HTMLStyle2_get_bottom),
    put_right: Some(HTMLStyle2_put_right),
    get_right: Some(HTMLStyle2_get_right),
    put_pixelBottom: Some(HTMLStyle2_put_pixelBottom),
    get_pixelBottom: Some(HTMLStyle2_get_pixelBottom),
    put_pixelRight: Some(HTMLStyle2_put_pixelRight),
    get_pixelRight: Some(HTMLStyle2_get_pixelRight),
    put_posBottom: Some(HTMLStyle2_put_posBottom),
    get_posBottom: Some(HTMLStyle2_get_posBottom),
    put_posRight: Some(HTMLStyle2_put_posRight),
    get_posRight: Some(HTMLStyle2_get_posRight),
    put_imeMode: Some(HTMLStyle2_put_imeMode),
    get_imeMode: Some(HTMLStyle2_get_imeMode),
    put_rubyAlign: Some(HTMLStyle2_put_rubyAlign),
    get_rubyAlign: Some(HTMLStyle2_get_rubyAlign),
    put_rubyPosition: Some(HTMLStyle2_put_rubyPosition),
    get_rubyPosition: Some(HTMLStyle2_get_rubyPosition),
    put_rubyOverhang: Some(HTMLStyle2_put_rubyOverhang),
    get_rubyOverhang: Some(HTMLStyle2_get_rubyOverhang),
    put_layoutGridChar: Some(HTMLStyle2_put_layoutGridChar),
    get_layoutGridChar: Some(HTMLStyle2_get_layoutGridChar),
    put_layoutGridLine: Some(HTMLStyle2_put_layoutGridLine),
    get_layoutGridLine: Some(HTMLStyle2_get_layoutGridLine),
    put_layoutGridMode: Some(HTMLStyle2_put_layoutGridMode),
    get_layoutGridMode: Some(HTMLStyle2_get_layoutGridMode),
    put_layoutGridType: Some(HTMLStyle2_put_layoutGridType),
    get_layoutGridType: Some(HTMLStyle2_get_layoutGridType),
    put_layoutGrid: Some(HTMLStyle2_put_layoutGrid),
    get_layoutGrid: Some(HTMLStyle2_get_layoutGrid),
    put_wordBreak: Some(HTMLStyle2_put_wordBreak),
    get_wordBreak: Some(HTMLStyle2_get_wordBreak),
    put_lineBreak: Some(HTMLStyle2_put_lineBreak),
    get_lineBreak: Some(HTMLStyle2_get_lineBreak),
    put_textJustify: Some(HTMLStyle2_put_textJustify),
    get_textJustify: Some(HTMLStyle2_get_textJustify),
    put_textJustifyTrim: Some(HTMLStyle2_put_textJustifyTrim),
    get_textJustifyTrim: Some(HTMLStyle2_get_textJustifyTrim),
    put_textKashida: Some(HTMLStyle2_put_textKashida),
    get_textKashida: Some(HTMLStyle2_get_textKashida),
    put_textAutospace: Some(HTMLStyle2_put_textAutospace),
    get_textAutospace: Some(HTMLStyle2_get_textAutospace),
    put_overflowX: Some(HTMLStyle2_put_overflowX),
    get_overflowX: Some(HTMLStyle2_get_overflowX),
    put_overflowY: Some(HTMLStyle2_put_overflowY),
    get_overflowY: Some(HTMLStyle2_get_overflowY),
    put_accelerator: Some(HTMLStyle2_put_accelerator),
    get_accelerator: Some(HTMLStyle2_get_accelerator),
};
