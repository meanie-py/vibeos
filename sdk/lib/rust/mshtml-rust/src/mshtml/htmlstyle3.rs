use crate::mshtml::dispex::dispex_get_dprop_ref;
use crate::mshtml::htmlstyle::get_nsstyle_attr;
use crate::mshtml::htmlstyle::get_nsstyle_attr_var;
use crate::mshtml::htmlstyle::set_nsstyle_attr;
use crate::mshtml::htmlstyle::set_nsstyle_attr_var;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: core::ffi::c_int, format: *const core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut zoomW: [WCHAR; 5] = [
    'z' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

unsafe extern "system" fn HTMLStyle3_QueryInterface(iface: *mut IHTMLStyle3, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);

    return IHTMLStyle_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface), riid, ppv);
}

unsafe extern "system" fn HTMLStyle3_AddRef(iface: *mut IHTMLStyle3) -> ULONG {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);

    return IHTMLStyle_AddRef(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}

unsafe extern "system" fn HTMLStyle3_Release(iface: *mut IHTMLStyle3) -> ULONG {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);

    return IHTMLStyle_Release(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}

unsafe extern "system" fn HTMLStyle3_GetTypeInfoCount(iface: *mut IHTMLStyle3, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLStyle3_GetTypeInfo(iface: *mut IHTMLStyle3, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLStyle3_GetIDsOfNames(iface: *mut IHTMLStyle3, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLStyle3_Invoke(iface: *mut IHTMLStyle3, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLStyle3_put_layoutFlow(
    mut iface: *mut IHTMLStyle3,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle3_put_layoutFlow\0" as *const u8 as *const ::core::ffi::c_char,
            81 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_layoutFlow(iface: *mut IHTMLStyle3, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_zoom(iface: *mut IHTMLStyle3, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    let mut var: *mut VARIANT = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if V_VT(core::ptr::addr_of_mut!(v)) != VT_I4 || V_I4(core::ptr::addr_of_mut!(v)) != 1 {
        WARN!("stub for %s\n", debugstr_variant(core::ptr::addr_of_mut!(v)));
    }

    hres = dispex_get_dprop_ref(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of!(zoomW) as *const WCHAR,
        TRUE,
        core::ptr::addr_of_mut!(var),
    );
    if hres < 0 {
        return hres;
    }

    return VariantChangeType(
        var as *mut VARIANTARG,
        core::ptr::addr_of_mut!(v),
        0,
        VT_BSTR,
    );
}
unsafe extern "system" fn HTMLStyle3_get_zoom(
    mut iface: *mut IHTMLStyle3,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    let mut var: *mut VARIANT = ::core::ptr::null_mut::<VARIANT>();
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle3_get_zoom\0" as *const u8 as *const ::core::ffi::c_char,
            120 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    hres = dispex_get_dprop_ref(
        &raw mut (*This).dispex,
        &raw const zoomW as *const WCHAR,
        FALSE,
        &raw mut var,
    );
    if hres == DISP_E_UNKNOWNNAME {
        (*p).n1.n2.vt = VT_BSTR as VARTYPE;
        (*p).n1.n2.n3.bstrVal = ::core::ptr::null_mut::<OLECHAR>();
        return S_OK;
    }
    if hres < 0 {
        return hres;
    }
    return VariantCopy(p as *mut VARIANTARG, var);
}

unsafe extern "system" fn HTMLStyle3_put_wordWrap(iface: *mut IHTMLStyle3, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int)
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle3_put_wordWrap\0" as *const u8 as *const ::core::ffi::c_char,
            138 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_WORD_WRAP,
        v as LPCWSTR,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle3_get_wordWrap(iface: *mut IHTMLStyle3, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0" as *const u8 as *const i8,
            b"HTMLStyle3_get_wordWrap\0" as *const u8 as *const i8,
            147 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_WORD_WRAP, p, 0);
}
unsafe extern "system" fn HTMLStyle3_put_textUnderlinePosition(iface: *mut IHTMLStyle3, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    let _ = This;
    let _ = v;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_textUnderlinePosition(iface: *mut IHTMLStyle3, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_scrollbarBaseColor(iface: *mut IHTMLStyle3, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle3_put_scrollbarBaseColor\0" as *const u8 as *const ::core::ffi::c_char,
            169 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_scrollbarBaseColor(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_scrollbarFaceColor(iface: *mut IHTMLStyle3, v: VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_scrollbarFaceColor(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_scrollbar3dLightColor(iface: *mut IHTMLStyle3, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_scrollbar3dLightColor(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_scrollbarShadowColor(iface: *mut IHTMLStyle3, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_scrollbarShadowColor(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0" as *const u8 as *const i8,
            b"HTMLStyle3_get_scrollbarShadowColor\0" as *const u8 as *const i8,
            218i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_scrollbarHighlightColor(iface: *mut IHTMLStyle3, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_scrollbarHighlightColor(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle3_get_scrollbarHighlightColor\0" as *const u8 as *const ::core::ffi::c_char,
            232 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle3_put_scrollbarDarkShadowColor(iface: *mut IHTMLStyle3, v: VARIANT) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0".as_ptr() as *const i8,
            b"HTMLStyle3_put_scrollbarDarkShadowColor\0".as_ptr() as *const i8,
            239i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_scrollbarDarkShadowColor(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_scrollbarArrowColor(iface: *mut IHTMLStyle3, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle3_put_scrollbarArrowColor\0" as *const u8 as *const ::core::ffi::c_char,
            253 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_scrollbarArrowColor(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    let _ = This;
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_scrollbarTrackColor(iface: *mut IHTMLStyle3, v: VARIANT) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle3_put_scrollbarTrackColor\0" as *const u8 as *const ::core::ffi::c_char,
            267 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle3_get_scrollbarTrackColor(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_writingMode(iface: *mut IHTMLStyle3, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int & ((1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLStyle3_put_writingMode\0" as *const u8 as *const core::ffi::c_char,
            281 as core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_writingMode(iface: *mut IHTMLStyle3, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_textAlignLast(mut iface: *mut IHTMLStyle3, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle3_put_textAlignLast\0" as *const u8 as *const ::core::ffi::c_char,
            295 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_textAlignLast(iface: *mut IHTMLStyle3, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_put_textKashidaSpace(iface: *mut IHTMLStyle3, v: VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle3_get_textKashidaSpace(iface: *mut IHTMLStyle3, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle3(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLStyle4(
    iface: *mut IHTMLStyle4,
) -> *mut HTMLStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyle, IHTMLStyle4_iface)) as *mut HTMLStyle
}
unsafe extern "system" fn HTMLStyle4_QueryInterface(iface: *mut IHTMLStyle4, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);

    return IHTMLStyle_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface), riid, ppv);
}
unsafe extern "system" fn HTMLStyle4_AddRef(iface: *mut IHTMLStyle4) -> ULONG {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);

    return IHTMLStyle_AddRef(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}

unsafe extern "system" fn HTMLStyle4_Release(iface: *mut IHTMLStyle4) -> ULONG {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);

    return IHTMLStyle_Release(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}

unsafe extern "system" fn HTMLStyle4_GetTypeInfoCount(
    iface: *mut IHTMLStyle4,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLStyle4_GetTypeInfo(iface: *mut IHTMLStyle4, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLStyle4_GetIDsOfNames(iface: *mut IHTMLStyle4, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLStyle4_Invoke(
    iface: *mut IHTMLStyle4,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);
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

unsafe extern "system" fn HTMLStyle4_put_textOverflow(iface: *mut IHTMLStyle4, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle4_put_textOverflow\0" as *const u8 as *const ::core::ffi::c_char,
            423 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle4_get_textOverflow(iface: *mut IHTMLStyle4, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle4_put_minHeight(mut iface: *mut IHTMLStyle4, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle4_put_minHeight\0" as *const u8 as *const ::core::ffi::c_char,
            438 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_MIN_HEIGHT, &raw mut v, 0);
}

unsafe extern "system" fn HTMLStyle4_get_minHeight(iface: *mut IHTMLStyle4, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle4(iface);

    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MIN_HEIGHT, p, 0);
}

unsafe extern "C" fn impl_from_IHTMLStyle5(
    iface: *mut IHTMLStyle5,
) -> *mut HTMLStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyle, IHTMLStyle5_iface)) as *mut HTMLStyle
}
unsafe extern "system" fn HTMLStyle5_QueryInterface(iface: *mut IHTMLStyle5, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);

    return IHTMLStyle_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface), riid, ppv);
}

unsafe extern "system" fn HTMLStyle5_AddRef(iface: *mut IHTMLStyle5) -> ULONG {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);

    return IHTMLStyle_AddRef(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}
unsafe extern "system" fn HTMLStyle5_Release(iface: *mut IHTMLStyle5) -> ULONG {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);

    return IHTMLStyle_Release(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}

unsafe extern "system" fn HTMLStyle5_GetTypeInfoCount(iface: *mut IHTMLStyle5, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLStyle5_GetTypeInfo(iface: *mut IHTMLStyle5, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLStyle5_GetIDsOfNames(iface: *mut IHTMLStyle5, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn HTMLStyle5_Invoke(
    iface: *mut IHTMLStyle5,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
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

unsafe extern "system" fn HTMLStyle5_put_msInterpolationMode(iface: *mut IHTMLStyle5, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle5_put_msInterpolationMode\0" as *const u8 as *const ::core::ffi::c_char,
            525 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle5_get_msInterpolationMode(iface: *mut IHTMLStyle5, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle5_put_maxHeight(iface: *mut IHTMLStyle5, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle5_put_maxHeight\0" as *const u8 as *const ::core::ffi::c_char,
            540 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_MAX_HEIGHT,
        core::ptr::addr_of_mut!(v),
        ATTR_FIX_PX as DWORD,
    );
}
unsafe extern "system" fn HTMLStyle5_get_maxHeight(iface: *mut IHTMLStyle5, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    if (*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0" as *const u8 as *const i8,
            b"HTMLStyle5_get_maxHeight\0" as *const u8 as *const i8,
            549 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(p),
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MAX_HEIGHT, p, 0);
}
unsafe extern "system" fn HTMLStyle5_put_minWidth(iface: *mut IHTMLStyle5, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);

    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_MIN_WIDTH, core::ptr::addr_of_mut!(v) as *mut _, ATTR_FIX_PX);
}

unsafe extern "system" fn HTMLStyle5_get_minWidth(
    iface: *mut IHTMLStyle5,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle5_get_minWidth\0" as *const u8 as *const i8,
            567i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MIN_WIDTH, p, 0);
}
unsafe extern "system" fn HTMLStyle5_put_maxWidth(iface: *mut IHTMLStyle5, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLStyle5_put_maxWidth\0" as *const u8 as *const core::ffi::c_char,
            576 as core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_MAX_WIDTH,
        core::ptr::addr_of_mut!(v),
        ATTR_FIX_PX,
    );
}

unsafe extern "system" fn HTMLStyle5_get_maxWidth(
    iface: *mut IHTMLStyle5,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle5(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle5_get_maxWidth\0" as *const u8 as *const ::core::ffi::c_char,
            585 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MAX_WIDTH, p, 0);
}

unsafe extern "C" fn impl_from_IHTMLStyle6(
    iface: *mut IHTMLStyle6,
) -> *mut HTMLStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyle, IHTMLStyle6_iface)) as *mut HTMLStyle
}

unsafe extern "system" fn HTMLStyle6_QueryInterface(
    iface: *mut IHTMLStyle6,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);

    return IHTMLStyle_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface), riid, ppv);
}

unsafe extern "system" fn HTMLStyle6_AddRef(iface: *mut IHTMLStyle6) -> ULONG {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);

    return IHTMLStyle_AddRef(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}
unsafe extern "system" fn HTMLStyle6_Release(iface: *mut IHTMLStyle6) -> ULONG {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);

    return IHTMLStyle_Release(core::ptr::addr_of_mut!((*This).IHTMLStyle_iface));
}

unsafe extern "system" fn HTMLStyle6_GetTypeInfoCount(iface: *mut IHTMLStyle6, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLStyle6_GetTypeInfo(
    iface: *mut IHTMLStyle6,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLStyle6_GetIDsOfNames(iface: *mut IHTMLStyle6, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLStyle6_Invoke(
    iface: *mut IHTMLStyle6,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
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

unsafe extern "system" fn HTMLStyle6_put_content(iface: *mut IHTMLStyle6, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_put_content\0" as *const u8 as *const ::core::ffi::c_char,
            667 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_get_content(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_put_contentSide(
    mut iface: *mut IHTMLStyle6,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle6_put_contentSide\0" as *const u8 as *const i8,
            681i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_get_contentSide(
    iface: *mut IHTMLStyle6,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_put_counterIncrement(iface: *mut IHTMLStyle6, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0" as *const u8 as *const i8,
            b"HTMLStyle6_put_counterIncrement\0" as *const u8 as *const i8,
            695 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_get_counterIncrement(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLStyle6_get_counterIncrement\0" as *const u8 as *const core::ffi::c_char,
            702 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_put_counterReset(
    mut iface: *mut IHTMLStyle6,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_put_counterReset\0" as *const u8 as *const ::core::ffi::c_char,
            709 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_get_counterReset(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_get_counterReset\0" as *const u8 as *const ::core::ffi::c_char,
            716 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_put_outline(iface: *mut IHTMLStyle6, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_put_outline\0" as *const u8 as *const ::core::ffi::c_char,
            724 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_nsstyle_attr((*This).nsstyle, STYLEID_OUTLINE, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle6_get_outline(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle6_get_outline\0" as *const u8 as *const i8,
            733 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_OUTLINE, p, ATTR_NO_NULL as DWORD);
}

unsafe extern "system" fn HTMLStyle6_put_outlineWidth(iface: *mut IHTMLStyle6, v: VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_get_outlineWidth(
    iface: *mut IHTMLStyle6,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle6_get_outlineWidth\0" as *const u8 as *const i8,
            748i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_put_outlineStyle(iface: *mut IHTMLStyle6, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if ((*__wine_dbch___default).flags as c_int & ((1 as c_int) << (__WINE_DBCL_FIXME as c_int))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0" as *const u8 as *const c_char,
            b"HTMLStyle6_put_outlineStyle\0" as *const u8 as *const c_char,
            755 as c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_get_outlineStyle(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_put_outlineColor(
    mut iface: *mut IHTMLStyle6,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle6_put_outlineColor\0" as *const u8 as *const i8,
            769 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_get_outlineColor(
    iface: *mut IHTMLStyle6,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLStyle6_get_outlineColor\0" as *const u8 as *const core::ffi::c_char,
            776 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_put_boxSizing(iface: *mut IHTMLStyle6, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);

    return set_nsstyle_attr((*This).nsstyle, STYLEID_BOX_SIZING, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle6_get_boxSizing(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);

    return get_nsstyle_attr((*This).nsstyle, STYLEID_BOX_SIZING, p, 0);
}
unsafe extern "system" fn HTMLStyle6_put_boxSpacing(
    mut iface: *mut IHTMLStyle6,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_put_boxSpacing\0" as *const u8 as *const ::core::ffi::c_char,
            801 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_get_boxSpacing(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_put_orphans(
    mut iface: *mut IHTMLStyle6,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle6_put_orphans\0" as *const u8 as *const i8,
            815 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_get_orphans(iface: *mut IHTMLStyle6, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_put_windows(
    mut iface: *mut IHTMLStyle6,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_put_windows\0" as *const u8 as *const ::core::ffi::c_char,
            829 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_get_windows(iface: *mut IHTMLStyle6, p: *mut VARIANT) -> HRESULT {
    let _ = p;
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_put_pageBreakInside(
    iface: *mut IHTMLStyle6,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_put_pageBreakInside\0" as *const u8 as *const ::core::ffi::c_char,
            843 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_get_pageBreakInside(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_put_emptyCells(iface: *mut IHTMLStyle6, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_get_emptyCells(
    mut iface: *mut IHTMLStyle6,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_get_emptyCells\0" as *const u8 as *const ::core::ffi::c_char,
            864 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_put_msBlockProgression(
    mut iface: *mut IHTMLStyle6,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_put_msBlockProgression\0" as *const u8 as *const ::core::ffi::c_char,
            871 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_get_msBlockProgression(
    mut iface: *mut IHTMLStyle6,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_get_msBlockProgression\0" as *const u8 as *const ::core::ffi::c_char,
            878 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle6_put_quotes(mut iface: *mut IHTMLStyle6, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle3.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle6_put_quotes\0" as *const u8 as *const ::core::ffi::c_char,
            885 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle6_get_quotes(iface: *mut IHTMLStyle6, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle6(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLStyle3_Init(This: *mut HTMLStyle) {
    (*This).IHTMLStyle3_iface.lpVtbl = core::ptr::addr_of!(HTMLStyle3Vtbl);
    (*This).IHTMLStyle4_iface.lpVtbl = core::ptr::addr_of!(HTMLStyle4Vtbl);
    (*This).IHTMLStyle5_iface.lpVtbl = core::ptr::addr_of!(HTMLStyle5Vtbl);
    (*This).IHTMLStyle6_iface.lpVtbl = core::ptr::addr_of!(HTMLStyle6Vtbl);
}

// COM vtable tables — generated from htmlstyle3.c by vtbl_gen.py
/// htmlstyle3.c:320 `static const IHTMLStyle3Vtbl HTMLStyle3Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyle3Vtbl: IHTMLStyle3Vtbl = IHTMLStyle3Vtbl {
    QueryInterface: Some(HTMLStyle3_QueryInterface),
    AddRef: Some(HTMLStyle3_AddRef),
    Release: Some(HTMLStyle3_Release),
    GetTypeInfoCount: Some(HTMLStyle3_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyle3_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyle3_GetIDsOfNames),
    Invoke: Some(HTMLStyle3_Invoke),
    put_layoutFlow: Some(HTMLStyle3_put_layoutFlow),
    get_layoutFlow: Some(HTMLStyle3_get_layoutFlow),
    put_zoom: Some(HTMLStyle3_put_zoom),
    get_zoom: Some(HTMLStyle3_get_zoom),
    put_wordWrap: Some(HTMLStyle3_put_wordWrap),
    get_wordWrap: Some(HTMLStyle3_get_wordWrap),
    put_textUnderlinePosition: Some(HTMLStyle3_put_textUnderlinePosition),
    get_textUnderlinePosition: Some(HTMLStyle3_get_textUnderlinePosition),
    put_scrollbarBaseColor: Some(HTMLStyle3_put_scrollbarBaseColor),
    get_scrollbarBaseColor: Some(HTMLStyle3_get_scrollbarBaseColor),
    put_scrollbarFaceColor: Some(HTMLStyle3_put_scrollbarFaceColor),
    get_scrollbarFaceColor: Some(HTMLStyle3_get_scrollbarFaceColor),
    put_scrollbar3dLightColor: Some(HTMLStyle3_put_scrollbar3dLightColor),
    get_scrollbar3dLightColor: Some(HTMLStyle3_get_scrollbar3dLightColor),
    put_scrollbarShadowColor: Some(HTMLStyle3_put_scrollbarShadowColor),
    get_scrollbarShadowColor: Some(HTMLStyle3_get_scrollbarShadowColor),
    put_scrollbarHighlightColor: Some(HTMLStyle3_put_scrollbarHighlightColor),
    get_scrollbarHighlightColor: Some(HTMLStyle3_get_scrollbarHighlightColor),
    put_scrollbarDarkShadowColor: Some(HTMLStyle3_put_scrollbarDarkShadowColor),
    get_scrollbarDarkShadowColor: Some(HTMLStyle3_get_scrollbarDarkShadowColor),
    put_scrollbarArrowColor: Some(HTMLStyle3_put_scrollbarArrowColor),
    get_scrollbarArrowColor: Some(HTMLStyle3_get_scrollbarArrowColor),
    put_scrollbarTrackColor: Some(HTMLStyle3_put_scrollbarTrackColor),
    get_scrollbarTrackColor: Some(HTMLStyle3_get_scrollbarTrackColor),
    put_writingMode: Some(HTMLStyle3_put_writingMode),
    get_writingMode: Some(HTMLStyle3_get_writingMode),
    put_textAlignLast: Some(HTMLStyle3_put_textAlignLast),
    get_textAlignLast: Some(HTMLStyle3_get_textAlignLast),
    put_textKashidaSpace: Some(HTMLStyle3_put_textKashidaSpace),
    get_textKashidaSpace: Some(HTMLStyle3_get_textKashidaSpace),
};

/// htmlstyle3.c:452 `static const IHTMLStyle4Vtbl HTMLStyle4Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyle4Vtbl: IHTMLStyle4Vtbl = IHTMLStyle4Vtbl {
    QueryInterface: Some(HTMLStyle4_QueryInterface),
    AddRef: Some(HTMLStyle4_AddRef),
    Release: Some(HTMLStyle4_Release),
    GetTypeInfoCount: Some(HTMLStyle4_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyle4_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyle4_GetIDsOfNames),
    Invoke: Some(HTMLStyle4_Invoke),
    put_textOverflow: Some(HTMLStyle4_put_textOverflow),
    get_textOverflow: Some(HTMLStyle4_get_textOverflow),
    put_minHeight: Some(HTMLStyle4_put_minHeight),
    get_minHeight: Some(HTMLStyle4_get_minHeight),
};

/// htmlstyle3.c:590 `static const IHTMLStyle5Vtbl HTMLStyle5Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyle5Vtbl: IHTMLStyle5Vtbl = IHTMLStyle5Vtbl {
    QueryInterface: Some(HTMLStyle5_QueryInterface),
    AddRef: Some(HTMLStyle5_AddRef),
    Release: Some(HTMLStyle5_Release),
    GetTypeInfoCount: Some(HTMLStyle5_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyle5_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyle5_GetIDsOfNames),
    Invoke: Some(HTMLStyle5_Invoke),
    put_msInterpolationMode: Some(HTMLStyle5_put_msInterpolationMode),
    get_msInterpolationMode: Some(HTMLStyle5_get_msInterpolationMode),
    put_maxHeight: Some(HTMLStyle5_put_maxHeight),
    get_maxHeight: Some(HTMLStyle5_get_maxHeight),
    put_minWidth: Some(HTMLStyle5_put_minWidth),
    get_minWidth: Some(HTMLStyle5_get_minWidth),
    put_maxWidth: Some(HTMLStyle5_put_maxWidth),
    get_maxWidth: Some(HTMLStyle5_get_maxWidth),
};

/// htmlstyle3.c:896 `static const IHTMLStyle6Vtbl HTMLStyle6Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyle6Vtbl: IHTMLStyle6Vtbl = IHTMLStyle6Vtbl {
    QueryInterface: Some(HTMLStyle6_QueryInterface),
    AddRef: Some(HTMLStyle6_AddRef),
    Release: Some(HTMLStyle6_Release),
    GetTypeInfoCount: Some(HTMLStyle6_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyle6_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyle6_GetIDsOfNames),
    Invoke: Some(HTMLStyle6_Invoke),
    put_content: Some(HTMLStyle6_put_content),
    get_content: Some(HTMLStyle6_get_content),
    put_captionSide: Some(HTMLStyle6_put_contentSide),
    get_captionSide: Some(HTMLStyle6_get_contentSide),
    put_counterIncrement: Some(HTMLStyle6_put_counterIncrement),
    get_counterIncrement: Some(HTMLStyle6_get_counterIncrement),
    put_counterReset: Some(HTMLStyle6_put_counterReset),
    get_counterReset: Some(HTMLStyle6_get_counterReset),
    put_outline: Some(HTMLStyle6_put_outline),
    get_outline: Some(HTMLStyle6_get_outline),
    put_outlineWidth: Some(HTMLStyle6_put_outlineWidth),
    get_outlineWidth: Some(HTMLStyle6_get_outlineWidth),
    put_outlineStyle: Some(HTMLStyle6_put_outlineStyle),
    get_outlineStyle: Some(HTMLStyle6_get_outlineStyle),
    put_outlineColor: Some(HTMLStyle6_put_outlineColor),
    get_outlineColor: Some(HTMLStyle6_get_outlineColor),
    put_boxSizing: Some(HTMLStyle6_put_boxSizing),
    get_boxSizing: Some(HTMLStyle6_get_boxSizing),
    put_borderSpacing: Some(HTMLStyle6_put_boxSpacing),
    get_borderSpacing: Some(HTMLStyle6_get_boxSpacing),
    put_orphans: Some(HTMLStyle6_put_orphans),
    get_orphans: Some(HTMLStyle6_get_orphans),
    put_widows: Some(HTMLStyle6_put_windows),
    get_widows: Some(HTMLStyle6_get_windows),
    put_pageBreakInside: Some(HTMLStyle6_put_pageBreakInside),
    get_pageBreakInside: Some(HTMLStyle6_get_pageBreakInside),
    put_emptyCells: Some(HTMLStyle6_put_emptyCells),
    get_emptyCells: Some(HTMLStyle6_get_emptyCells),
    put_msBlockProgression: Some(HTMLStyle6_put_msBlockProgression),
    get_msBlockProgression: Some(HTMLStyle6_get_msBlockProgression),
    put_quotes: Some(HTMLStyle6_put_quotes),
    get_quotes: Some(HTMLStyle6_get_quotes),
};
