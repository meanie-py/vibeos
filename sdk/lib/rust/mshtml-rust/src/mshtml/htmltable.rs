use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlelemcol::create_collection_from_htmlcol;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlbody::nscolor_to_str;
use crate::mshtml::htmlbody::variant_to_nscolor;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    static __wine_dbch___default: *mut __wine_debug_channel;
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
    fn debugstr_variant(v: *const VARIANT) -> *const i8;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLTable_cpc: [cpc_entry_t; 3] = unsafe {
    [
        cpc_entry_t {
            riid: &raw const DIID_HTMLTableEvents,
            desc: ::core::ptr::null::<cp_static_data_t>() as *mut cp_static_data_t,
        },
        cpc_entry_t {
            riid: &raw const DIID_HTMLElementEvents2,
            desc: &raw const HTMLElementEvents2_data as *mut cp_static_data_t,
        },
        cpc_entry_t {
            riid: ::core::ptr::null::<IID>(),
            desc: ::core::ptr::null::<cp_static_data_t>() as *mut cp_static_data_t,
        },
    ]
};

static mut HTMLTable_iface_tids: [tid_t; 10] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLTable_tid,
    IHTMLTable2_tid,
    IHTMLTable3_tid,
    NULL_tid,
];

static mut HTMLTable_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLTable_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLTable_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLTable {
    pub element: HTMLElement,
    pub IHTMLTable_iface: IHTMLTable,
    pub IHTMLTable2_iface: IHTMLTable2,
    pub IHTMLTable3_iface: IHTMLTable3,
    pub nstable: *mut nsIDOMHTMLTableElement,
}

pub type PHTMLTable = *mut HTMLTable;

const __WINE_DBCL_FIXME: u32 = 0;

unsafe extern "C" fn impl_from_IHTMLTable2(
    iface: *mut IHTMLTable2,
) -> *mut HTMLTable {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTable, IHTMLTable2_iface)) as *mut HTMLTable
}

unsafe extern "C" fn impl_from_IHTMLTable3(
    iface: *mut IHTMLTable3,
) -> *mut HTMLTable {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTable, IHTMLTable3_iface)) as *mut HTMLTable
}

unsafe extern "C" fn var2str(p: *const VARIANT, nsstr: *mut nsAString) -> HRESULT {
    let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut ret: BOOL = 0;
    let mut hres: HRESULT = 0;
    match V_VT(p) {
        VT_BSTR => {
            return if nsAString_Init(nsstr, V_BSTR(p)) != 0 {
                S_OK
            } else {
                E_OUTOFMEMORY
            };
        }
        VT_R8 => {
            hres = VarBstrFromR8(V_R8(p), 0, 0, core::ptr::addr_of_mut!(str));
        }
        VT_R4 => {
            hres = VarBstrFromR4(V_R4(p), 0, 0, core::ptr::addr_of_mut!(str));
        }
        VT_I4 => {
            hres = VarBstrFromI4(V_I4(p), 0, 0, core::ptr::addr_of_mut!(str));
        }
        _ => {
            FIXME!("unsupported arg %s\n", debugstr_variant(p));
            return E_NOTIMPL;
        }
    }
    if hres < 0 {
        return hres;
    }
    ret = nsAString_Init(nsstr, str as *const PRUnichar);
    SysFreeString(str);
    return if ret != 0 {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "C" fn nsstr_to_truncated_bstr(
    nsstr: *const nsAString,
    ret_ptr: *mut BSTR,
) -> HRESULT {
    let mut str: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut ptr: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut end: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut ret: BSTR = core::ptr::null_mut::<OLECHAR>();

    nsAString_GetData(nsstr, core::ptr::addr_of_mut!(str));

    ptr = str;
    while isdigitW(*ptr) != 0 {
        ptr = ptr.offset(1);
    }
    if *ptr == '.' as PRUnichar {
        let fresh15 = ptr;
        ptr = ptr.offset(1);
        end = fresh15;
        while isdigitW(*ptr) != 0 {
            ptr = ptr.offset(1);
        }
        if *ptr != 0 {
            end = core::ptr::null::<PRUnichar>();
        }
    }

    ret = if !end.is_null() {
        SysAllocStringLen(
            str as *const OLECHAR,
            end.offset_from(str) as core::ffi::c_longlong as UINT,
        )
    } else {
        SysAllocString(str as *const OLECHAR)
    };

    *ret_ptr = ret;
    return if !ret.is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}
unsafe extern "system" fn HTMLTable_QueryInterface(
    iface: *mut IHTMLTable,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);

    return IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLTable_AddRef(iface: *mut IHTMLTable) -> ULONG {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTable_Release(iface: *mut IHTMLTable) -> ULONG {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLTable_GetTypeInfoCount(iface: *mut IHTMLTable, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLTable_GetTypeInfo(iface: *mut IHTMLTable, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLTable_GetIDsOfNames(iface: *mut IHTMLTable, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLTable_Invoke(iface: *mut IHTMLTable, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return IDispatchEx_Invoke(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLTable_put_cols(iface: *mut IHTMLTable, v: LONG) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    DPRINT1!("(%p)->(%d)\n", This, v);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_cols(iface: *mut IHTMLTable, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTable_put_border(iface: *mut IHTMLTable, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0".as_ptr() as *const i8,
            b"HTMLTable_put_border\0".as_ptr() as *const i8,
            168i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_border(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_put_frame(iface: *mut IHTMLTable, v: BSTR) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), v as *const PRUnichar);
    nsres = nsIDOMHTMLTableElement_SetFrame((*This).nstable, core::ptr::addr_of_mut!(str));
    nsAString_Finish(core::ptr::addr_of_mut!(str));

    if NS_FAILED(nsres) {
        ERR!("SetFrame(%s) failed: %08x\n", debugstr_w(v), nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLTable_get_frame(iface: *mut IHTMLTable, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_Init(core::ptr::addr_of_mut!(str), core::ptr::null());
    nsres = nsIDOMHTMLTableElement_GetFrame((*This).nstable, core::ptr::addr_of_mut!(str));

    return return_nsstr(nsres, core::ptr::addr_of_mut!(str), p);
}

unsafe extern "system" fn HTMLTable_put_rules(iface: *mut IHTMLTable, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_put_rules\0" as *const u8 as *const ::core::ffi::c_char,
            215 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_rules(iface: *mut IHTMLTable, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_put_cellSpacing(mut iface: *mut IHTMLTable, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut buf: [WCHAR; 64] = [0; 64];
    let mut nsres: nsresult = 0;

    match V_VT(&raw mut v) {
        VT_BSTR => {
            nsAString_InitDepend(&raw mut nsstr, V_BSTR(&raw mut v));
        }
        VT_I4 => {
            static formatW: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
            sprintfW(
                &raw mut buf as *mut WCHAR,
                &raw const formatW as *const WCHAR,
                V_I4(&raw mut v),
            );
            nsAString_InitDepend(&raw mut nsstr, &raw mut buf as *mut WCHAR);
        }
        _ => {
            FIXME!("unsupported arg %s\n", debugstr_variant(&raw mut v));
            return E_NOTIMPL;
        }
    }

    nsres = nsIDOMHTMLTableElement_SetCellSpacing((*This).nstable, &raw mut nsstr);
    nsAString_Finish(&raw mut nsstr);
    if NS_FAILED(nsres) {
        ERR!("SetCellSpacing failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTable_get_cellSpacing(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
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
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_get_cellSpacing\0" as *const u8 as *const ::core::ffi::c_char,
            266 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTableElement_GetCellSpacing((*This).nstable, core::ptr::addr_of_mut!(nsstr));
    *V_VT(p) = VT_BSTR as VARTYPE;
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), V_BSTR(p));
}

unsafe extern "system" fn HTMLTable_put_cellPadding(iface: *mut IHTMLTable, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    let mut nsres: nsresult = 0;

    hres = var2str(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(val));
    if hres < 0 {
        return hres;
    }

    nsres = nsIDOMHTMLTableElement_SetCellPadding((*This).nstable, core::ptr::addr_of_mut!(val));
    nsAString_Finish(core::ptr::addr_of_mut!(val));
    if NS_FAILED(nsres) {
        ERR!("Set Width(%s) failed, err = %08x\n", debugstr_variant(core::ptr::addr_of_mut!(v)), nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTable_get_cellPadding(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_Init(core::ptr::addr_of_mut!(val), core::ptr::null_mut());
    nsres = nsIDOMHTMLTableElement_GetCellPadding((*This).nstable, core::ptr::addr_of_mut!(val));
    return return_nsstr_variant(nsres, core::ptr::addr_of_mut!(val), p);
}

unsafe extern "system" fn HTMLTable_put_background(mut iface: *mut IHTMLTable, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_put_background\0" as *const u8 as *const ::core::ffi::c_char,
            313 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_background(iface: *mut IHTMLTable, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_get_background\0" as *const u8 as *const ::core::ffi::c_char,
            320 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_put_bgColor(iface: *mut IHTMLTable, v: VARIANT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if variant_to_nscolor(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(val)) == 0 {
        return S_OK;
    }

    nsres = nsIDOMHTMLTableElement_SetBgColor((*This).nstable, core::ptr::addr_of_mut!(val));
    nsAString_Finish(core::ptr::addr_of_mut!(val));
    if NS_FAILED(nsres) != 0 {
        ERR!("Set BgColor(%s) failed!\n", debugstr_variant(core::ptr::addr_of_mut!(v)));
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTable_get_bgColor(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut strColor: nsAString = core::mem::zeroed::<nsAString>();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    let mut color: *const PRUnichar = core::ptr::null::<PRUnichar>();

    TRACE!("(%p)->(%p)\n", This, p);

    nsAString_Init(core::ptr::addr_of_mut!(strColor), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTableElement_GetBgColor((*This).nstable, core::ptr::addr_of_mut!(strColor));

    if NS_SUCCEEDED(nsres) != 0 {
        nsAString_GetData(core::ptr::addr_of_mut!(strColor), core::ptr::addr_of_mut!(color));
        *V_VT(p) = VT_BSTR as VARTYPE;
        hres = nscolor_to_str(color as LPCWSTR, V_BSTR(p));
    } else {
        ERR!("SetBgColor failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(strColor));
    return hres;
}
unsafe extern "system" fn HTMLTable_put_borderColor(
    mut iface: *mut IHTMLTable,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_put_borderColor\0" as *const u8 as *const ::core::ffi::c_char,
            374 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_borderColor(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTable_put_borderColorLight(iface: *mut IHTMLTable, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_put_borderColorLight\0" as *const u8 as *const ::core::ffi::c_char,
            388 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_borderColorLight(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*core::ptr::addr_of_mut!(__wine_dbch___default)).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0".as_ptr() as *const i8,
            b"HTMLTable_get_borderColorLight\0".as_ptr() as *const i8,
            395,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_put_borderColorDark(iface: *mut IHTMLTable, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_put_borderColorDark\0" as *const u8 as *const ::core::ffi::c_char,
            402 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_borderColorDark(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_put_align(mut iface: *mut IHTMLTable, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(val), v as *const PRUnichar);

    nsres = nsIDOMHTMLTableElement_SetAlign((*This).nstable, core::ptr::addr_of_mut!(val));
    nsAString_Finish(core::ptr::addr_of_mut!(val));
    if NS_FAILED(nsres) {
        ERR!("Set Align(%s) failed!\n", debugstr_w(v as *const WCHAR));
        return E_FAIL;
    }
    return S_OK;
}
unsafe extern "system" fn HTMLTable_get_align(mut iface: *mut IHTMLTable, mut p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut val: nsAString = nsAString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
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
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTable_get_align\0" as *const u8 as *const core::ffi::c_char,
            438 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(val), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTableElement_GetAlign((*This).nstable, core::ptr::addr_of_mut!(val));

    return return_nsstr(nsres, core::ptr::addr_of_mut!(val), p);
}

unsafe extern "system" fn HTMLTable_refresh(iface: *mut IHTMLTable) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0".as_ptr() as *const i8,
            b"HTMLTable_refresh\0".as_ptr() as *const i8,
            449i32,
            b"(%p)\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_rows(iface: *mut IHTMLTable, p: *mut *mut IHTMLElementCollection) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut nscol: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLTableElement_GetRows((*This).nstable, &mut nscol);
    if NS_FAILED(nsres) {
        ERR!("GetRows failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = create_collection_from_htmlcol((*This).element.node.doc, nscol);

    nsIDOMHTMLCollection_Release(nscol);
    return S_OK;
}

unsafe extern "system" fn HTMLTable_put_width(iface: *mut IHTMLTable, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut hres: HRESULT;
    let mut nsres: nsresult;

    hres = var2str(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(val));

    if hres < 0 {
        ERR!(
            "Set Width(%s) failed when initializing a nsAString, err = %08x\n",
            debugstr_variant(core::ptr::addr_of_mut!(v)),
            hres
        );
        return hres;
    }

    nsres = nsIDOMHTMLTableElement_SetWidth((*This).nstable, core::ptr::addr_of_mut!(val));
    nsAString_Finish(core::ptr::addr_of_mut!(val));

    if NS_FAILED(nsres) != 0 {
        ERR!(
            "Set Width(%s) failed, err = %08x\n",
            debugstr_variant(core::ptr::addr_of_mut!(v)),
            nsres
        );
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLTable_get_width(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut val: nsAString = core::mem::zeroed();
    let mut bstr: BSTR = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsAString_Init(core::ptr::addr_of_mut!(val), core::ptr::null_mut());
    nsres = nsIDOMHTMLTableElement_GetWidth((*This).nstable, core::ptr::addr_of_mut!(val));
    if NS_FAILED(nsres) != 0 {
        ERR!("Get Width failed!\n");
        nsAString_Finish(core::ptr::addr_of_mut!(val));
        return E_FAIL;
    }

    hres = nsstr_to_truncated_bstr(core::ptr::addr_of_mut!(val), core::ptr::addr_of_mut!(bstr));
    nsAString_Finish(core::ptr::addr_of_mut!(val));

    *V_VT(p) = VT_BSTR;
    *V_BSTR(p) = bstr;
    return hres;
}

unsafe extern "system" fn HTMLTable_put_height(iface: *mut IHTMLTable, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTable_put_height\0" as *const u8 as *const core::ffi::c_char,
            527 as core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_height(mut iface: *mut IHTMLTable, mut p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_get_height\0" as *const u8 as *const ::core::ffi::c_char,
            534 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_put_dataPageSize(iface: *mut IHTMLTable, v: LONG) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    DPRINT1!("(%p)->(%d)\n", This, v);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_dataPageSize(iface: *mut IHTMLTable, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_nextPage(iface: *mut IHTMLTable) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_previousPage(iface: *mut IHTMLTable) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_tHead(
    iface: *mut IHTMLTable,
    p: *mut *mut IHTMLTableSection,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable_get_tHead\0" as *const u8 as *const ::core::ffi::c_char,
            569 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_tFoot(iface: *mut IHTMLTable, p: *mut *mut IHTMLTableSection) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_tBodies(iface: *mut IHTMLTable, p: *mut *mut IHTMLElementCollection) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut nscol: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLTableElement_GetTBodies((*This).nstable, core::ptr::addr_of_mut!(nscol));
    if NS_FAILED(nsres) {
        ERR!("GetTBodies failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = create_collection_from_htmlcol((*This).element.node.doc, nscol);

    nsIDOMHTMLCollection_Release(nscol);
    return S_OK;
}

unsafe extern "system" fn HTMLTable_get_caption(
    iface: *mut IHTMLTable,
    p: *mut *mut IHTMLTableCaption,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTable_get_caption\0" as *const u8 as *const core::ffi::c_char,
            603 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTable_createTHead(
    mut iface: *mut IHTMLTable,
    mut head: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0".as_ptr() as *const i8,
            b"HTMLTable_createTHead\0".as_ptr() as *const i8,
            610 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            head,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_deleteTHead(iface: *mut IHTMLTable) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    DPRINT1!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_createTFoot(iface: *mut IHTMLTable, foot: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_deleteTFoot(mut iface: *mut IHTMLTable) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0".as_ptr() as *const i8,
            b"HTMLTable_deleteTFoot\0".as_ptr() as *const i8,
            631,
            b"(%p)\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_createCaption(
    iface: *mut IHTMLTable,
    caption: *mut *mut IHTMLTableCaption,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int)
        & ((1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTable_createCaption\0" as *const u8 as *const core::ffi::c_char,
            638 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            caption,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTable_deleteCaption(iface: *mut IHTMLTable) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_insertRow(iface: *mut IHTMLTable, index: LONG, row: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIDOMHTMLTableElement_InsertRow((*This).nstable, index, core::ptr::addr_of_mut!(nselem));
    if (nsres as u32 & 0x80000000u32) != 0 {
        ERR!("Insert Row at %d failed: %08x\n", index, nsres);
        return E_FAIL;
    }

    hres = HTMLTableRow_Create((*This).element.node.doc, nselem, core::ptr::addr_of_mut!(elem));
    nsIDOMHTMLElement_Release(nselem);
    if hres < 0 {
        ERR!("Create TableRow failed: %08x\n", hres);
        return hres;
    }

    *row = core::ptr::addr_of_mut!((*elem).IHTMLElement_iface) as *mut IDispatch;
    return S_OK;
}

unsafe extern "system" fn HTMLTable_deleteRow(iface: *mut IHTMLTable, index: LONG) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    let mut nsres: nsresult = 0;
    nsres = nsIDOMHTMLTableElement_DeleteRow((*This).nstable, index);
    if NS_FAILED(nsres) {
        ERR!("Delete Row failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLTable_get_readyState(iface: *mut IHTMLTable, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTable_put_onreadystatechange(iface: *mut IHTMLTable, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable_get_onreadystatechange(iface: *mut IHTMLTable, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0".as_ptr() as *const i8,
            b"HTMLTable_get_onreadystatechange\0".as_ptr() as *const i8,
            706,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable2_QueryInterface(
    iface: *mut IHTMLTable2,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable2(iface);

    return IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLTable2_AddRef(iface: *mut IHTMLTable2) -> ULONG {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable2(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTable2_Release(iface: *mut IHTMLTable2) -> ULONG {
    let This: *mut HTMLTable = impl_from_IHTMLTable2(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLTable2_GetTypeInfoCount(iface: *mut IHTMLTable2, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLTable2_GetTypeInfo(
    iface: *mut IHTMLTable2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable2(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLTable2_GetIDsOfNames(
    iface: *mut IHTMLTable2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable2(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLTable2_Invoke(
    iface: *mut IHTMLTable2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable2(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface,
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
unsafe extern "system" fn HTMLTable2_firstPage(iface: *mut IHTMLTable2) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable2_lastPage(iface: *mut IHTMLTable2) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTable2_cells(
    mut iface: *mut IHTMLTable2,
    mut p: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const i8,
            b"HTMLTable2_cells\0" as *const u8 as *const i8,
            841 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTable2_moveRow(
    mut iface: *mut IHTMLTable2,
    mut indexFrom: LONG,
    mut indexTo: LONG,
    mut row: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTable2_moveRow\0" as *const u8 as *const ::core::ffi::c_char,
            848 as ::core::ffi::c_int,
            b"(%p)->(%d %d %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            indexFrom,
            indexTo,
            row,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTable3_QueryInterface(
    iface: *mut IHTMLTable3,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable3(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}
unsafe extern "system" fn HTMLTable3_AddRef(iface: *mut IHTMLTable3) -> ULONG {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable3(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTable3_Release(iface: *mut IHTMLTable3) -> ULONG {
    let This: *mut HTMLTable = impl_from_IHTMLTable3(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTable3_GetTypeInfoCount(iface: *mut IHTMLTable3, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable3(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLTable3_GetTypeInfo(iface: *mut IHTMLTable3, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLTable3_GetIDsOfNames(
    mut iface: *mut IHTMLTable3,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable3(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLTable3_Invoke(iface: *mut IHTMLTable3, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTable = impl_from_IHTMLTable3(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLTable3_put_summary(iface: *mut IHTMLTable3, v: BSTR) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable3(iface);
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(&mut str, v as *const PRUnichar);

    nsres = nsIDOMHTMLTableElement_SetSummary((*This).nstable, &mut str);

    nsAString_Finish(&mut str);
    if NS_FAILED(nsres) {
        ERR!("Set summary(%s) failed: %08x\n", debugstr_w(v as *const WCHAR), nsres);
        return E_FAIL;
    }
    return S_OK;
}
unsafe extern "system" fn HTMLTable3_get_summary(
    iface: *mut IHTMLTable3,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLTable = impl_from_IHTMLTable3(iface);
    let mut str: nsAString = __WIDL_nsiface_generated_name_0000000B {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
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
            b"dll/win32/mshtml/htmltable.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTable3_get_summary\0" as *const u8 as *const core::ffi::c_char,
            948 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTableElement_GetSummary((*This).nstable, core::ptr::addr_of_mut!(str));

    return return_nsstr(nsres, core::ptr::addr_of_mut!(str), p);
}

unsafe extern "C" fn impl_from_HTMLDOMNode(iface: *mut HTMLDOMNode) -> *mut HTMLTable {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTable, element.node)) as *mut HTMLTable
}

unsafe extern "C" fn HTMLTable_QI(iface: *mut HTMLDOMNode, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLTable = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTable_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTable_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLTable), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTable_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLTable2), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTable2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLTable3), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTable3_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
}

unsafe extern "C" fn HTMLTable_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let This: *mut HTMLTable = impl_from_HTMLDOMNode(iface);

    if !(*This).nstable.is_null() {
        note_cc_edge((*This).nstable as *mut nsISupports, b"This->nstable\0".as_ptr() as *const i8, cb);
    }
}

unsafe extern "C" fn HTMLTable_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLTable = impl_from_HTMLDOMNode(iface);

    if !(*This).nstable.is_null() {
        let nstable: *mut nsIDOMHTMLTableElement = (*This).nstable;

        (*This).nstable = core::ptr::null_mut();
        nsIDOMHTMLTableElement_Release(nstable);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLTable_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLTable = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLTable>()) as *mut HTMLTable;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).element.node.vtbl = &raw const HTMLTableImplVtbl;
    (*ret).IHTMLTable_iface.lpVtbl = &raw const HTMLTableVtbl;
    (*ret).IHTMLTable2_iface.lpVtbl = &raw const HTMLTable2Vtbl;
    (*ret).IHTMLTable3_iface.lpVtbl = &raw const HTMLTable3Vtbl;

    HTMLElement_Init(&raw mut (*ret).element, doc, nselem, &raw mut HTMLTable_dispex);

    nsres = nsIDOMHTMLElement_QueryInterface(nselem, &raw const IID_nsIDOMHTMLTableElement, &raw mut (*ret).nstable as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);

    *elem = &raw mut (*ret).element;
    return S_OK;
}

// COM vtable tables — generated from htmltable.c by vtbl_gen.py
/// htmltable.c:710 `static const IHTMLTableVtbl HTMLTableVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTableVtbl: IHTMLTableVtbl = IHTMLTableVtbl {
    QueryInterface: Some(HTMLTable_QueryInterface),
    AddRef: Some(HTMLTable_AddRef),
    Release: Some(HTMLTable_Release),
    GetTypeInfoCount: Some(HTMLTable_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTable_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTable_GetIDsOfNames),
    Invoke: Some(HTMLTable_Invoke),
    put_cols: Some(HTMLTable_put_cols),
    get_cols: Some(HTMLTable_get_cols),
    put_border: Some(HTMLTable_put_border),
    get_border: Some(HTMLTable_get_border),
    put_frame: Some(HTMLTable_put_frame),
    get_frame: Some(HTMLTable_get_frame),
    put_rules: Some(HTMLTable_put_rules),
    get_rules: Some(HTMLTable_get_rules),
    put_cellSpacing: Some(HTMLTable_put_cellSpacing),
    get_cellSpacing: Some(HTMLTable_get_cellSpacing),
    put_cellPadding: Some(HTMLTable_put_cellPadding),
    get_cellPadding: Some(HTMLTable_get_cellPadding),
    put_background: Some(HTMLTable_put_background),
    get_background: Some(HTMLTable_get_background),
    put_bgColor: Some(HTMLTable_put_bgColor),
    get_bgColor: Some(HTMLTable_get_bgColor),
    put_borderColor: Some(HTMLTable_put_borderColor),
    get_borderColor: Some(HTMLTable_get_borderColor),
    put_borderColorLight: Some(HTMLTable_put_borderColorLight),
    get_borderColorLight: Some(HTMLTable_get_borderColorLight),
    put_borderColorDark: Some(HTMLTable_put_borderColorDark),
    get_borderColorDark: Some(HTMLTable_get_borderColorDark),
    put_align: Some(HTMLTable_put_align),
    get_align: Some(HTMLTable_get_align),
    refresh: Some(HTMLTable_refresh),
    get_rows: Some(HTMLTable_get_rows),
    put_width: Some(HTMLTable_put_width),
    get_width: Some(HTMLTable_get_width),
    put_height: Some(HTMLTable_put_height),
    get_height: Some(HTMLTable_get_height),
    put_dataPageSize: Some(HTMLTable_put_dataPageSize),
    get_dataPageSize: Some(HTMLTable_get_dataPageSize),
    nextPage: Some(HTMLTable_nextPage),
    previousPage: Some(HTMLTable_previousPage),
    get_tHead: Some(HTMLTable_get_tHead),
    get_tFoot: Some(HTMLTable_get_tFoot),
    get_tBodies: Some(HTMLTable_get_tBodies),
    get_caption: Some(HTMLTable_get_caption),
    createTHead: Some(HTMLTable_createTHead),
    deleteTHead: Some(HTMLTable_deleteTHead),
    createTFoot: Some(HTMLTable_createTFoot),
    deleteTFoot: Some(HTMLTable_deleteTFoot),
    createCaption: Some(HTMLTable_createCaption),
    deleteCaption: Some(HTMLTable_deleteCaption),
    insertRow: Some(HTMLTable_insertRow),
    deleteRow: Some(HTMLTable_deleteRow),
    get_readyState: Some(HTMLTable_get_readyState),
    put_onreadystatechange: Some(HTMLTable_put_onreadystatechange),
    get_onreadystatechange: Some(HTMLTable_get_onreadystatechange),
};

/// htmltable.c:853 `static const IHTMLTable2Vtbl HTMLTable2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTable2Vtbl: IHTMLTable2Vtbl = IHTMLTable2Vtbl {
    QueryInterface: Some(HTMLTable2_QueryInterface),
    AddRef: Some(HTMLTable2_AddRef),
    Release: Some(HTMLTable2_Release),
    GetTypeInfoCount: Some(HTMLTable2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTable2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTable2_GetIDsOfNames),
    Invoke: Some(HTMLTable2_Invoke),
    firstPage: Some(HTMLTable2_firstPage),
    lastPage: Some(HTMLTable2_lastPage),
    get_cells: Some(HTMLTable2_cells),
    moveRow: Some(HTMLTable2_moveRow),
};

/// htmltable.c:956 `static const IHTMLTable3Vtbl HTMLTable3Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTable3Vtbl: IHTMLTable3Vtbl = IHTMLTable3Vtbl {
    QueryInterface: Some(HTMLTable3_QueryInterface),
    AddRef: Some(HTMLTable3_AddRef),
    Release: Some(HTMLTable3_Release),
    GetTypeInfoCount: Some(HTMLTable3_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTable3_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTable3_GetIDsOfNames),
    Invoke: Some(HTMLTable3_Invoke),
    put_summary: Some(HTMLTable3_put_summary),
    get_summary: Some(HTMLTable3_get_summary),
};

/// htmltable.c:1030 `static const NodeImplVtbl HTMLTableImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTableImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLTable_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLTable_cpc,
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
    traverse: Some(HTMLTable_traverse),
    unlink: Some(HTMLTable_unlink),
    is_text_edit: None,
};
