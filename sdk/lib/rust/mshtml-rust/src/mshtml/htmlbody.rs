use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlstyle::get_elem_style;
use crate::mshtml::htmlstyle::set_elem_style;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub keyword: LPCWSTR,
    pub rgb: DWORD,
}

static mut aquaW: [WCHAR; 5] = [
    'a' as i32 as WCHAR,
    'q' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut blackW: [WCHAR; 6] = [
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut blueW: [WCHAR; 5] = [
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut fuchsiaW: [WCHAR; 8] = [
    'f' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut grayW: [WCHAR; 5] = [
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut greenW: [WCHAR; 6] = [
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut limeW: [WCHAR; 5] = [
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut maroonW: [WCHAR; 7] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut navyW: [WCHAR; 5] = [
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut oliveW: [WCHAR; 6] = [
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut purpleW: [WCHAR; 7] = [
    'p' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut redW: [WCHAR; 4] = [
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut silverW: [WCHAR; 7] = [
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut tealW: [WCHAR; 5] = [
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut whiteW: [WCHAR; 6] = [
    'w' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut yellowW: [WCHAR; 7] = [
    'y' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keyword_table: [C2RustUnnamed_18; 16] = unsafe {
    [
        C2RustUnnamed_18 {
            keyword: &raw const aquaW as LPCWSTR,
            rgb: 0xffff as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const blackW as LPCWSTR,
            rgb: 0 as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const blueW as LPCWSTR,
            rgb: 0xff as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const fuchsiaW as LPCWSTR,
            rgb: 0xff00ff as ::core::ffi::c_int as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const grayW as LPCWSTR,
            rgb: 0x808080 as ::core::ffi::c_int as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const greenW as LPCWSTR,
            rgb: 0x8000 as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const limeW as LPCWSTR,
            rgb: 0xff00 as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const maroonW as LPCWSTR,
            rgb: 0x800000 as ::core::ffi::c_int as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const navyW as LPCWSTR,
            rgb: 0x80 as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const oliveW as LPCWSTR,
            rgb: 0x808000 as ::core::ffi::c_int as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const purpleW as LPCWSTR,
            rgb: 0x800080 as ::core::ffi::c_int as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const redW as LPCWSTR,
            rgb: 0xff0000 as ::core::ffi::c_int as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const silverW as LPCWSTR,
            rgb: 0xc0c0c0 as ::core::ffi::c_int as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const tealW as LPCWSTR,
            rgb: 0x8080 as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const whiteW as LPCWSTR,
            rgb: 0xffffff as ::core::ffi::c_int as DWORD,
        },
        C2RustUnnamed_18 {
            keyword: &raw const yellowW as LPCWSTR,
            rgb: 0xffff00 as ::core::ffi::c_int as DWORD,
        },
    ]
};

static mut autoW: [WCHAR; 5] = [
    'a' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut hiddenW: [WCHAR; 7] = [
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut scrollW: [WCHAR; 7] = [
    's' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut visibleW: [WCHAR; 8] = [
    'v' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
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

static mut HTMLBodyElement_cpc: [cpc_entry_t; 4] = unsafe {
    [
        cpc_entry_t {
            riid: &raw const DIID_HTMLTextContainerEvents,
            desc: ::core::ptr::null::<cp_static_data_t>() as *mut cp_static_data_t,
        },
        cpc_entry_t {
            riid: &raw const IID_IPropertyNotifySink,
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

static mut HTMLBodyElement_iface_tids: [tid_t; 11] = [
    IHTMLBodyElement_tid,
    IHTMLBodyElement2_tid,
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLTextContainer_tid,
    IHTMLUniqueName_tid,
    NULL_tid,
];

static mut HTMLBodyElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLBody_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLBodyElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLBodyElement {
    pub textcont: HTMLTextContainer,
    pub IHTMLBodyElement_iface: IHTMLBodyElement,
    pub nsbody: *mut nsIDOMHTMLBodyElement,
}
pub type PHTMLBodyElement = *mut HTMLBodyElement;

#[repr(C)]
pub struct KeywordTableEntry {
    pub keyword: LPCWSTR,
    pub rgb: DWORD,
}

unsafe impl Sync for KeywordTableEntry {}
unsafe extern "C" fn loose_hex_to_rgb(mut hex: *const WCHAR) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_int;
    let mut dpc: ::core::ffi::c_int;

    len = strlenW(hex) as ::core::ffi::c_int;
    if *hex == '#' as u16 {
        hex = hex.offset(1);
        len -= 1;
    }
    if len <= 3 {
        return 0;
    }

    dpc = min(
        len / 3
            + (if len % 3 != 0 {
                1
            } else {
                0
            }),
        4,
    );
    return (comp_value(hex, dpc) << 16)
        | (comp_value(hex.offset(dpc as isize), dpc) << 8)
        | comp_value(hex.offset((2 * dpc) as isize), dpc);
}
#[no_mangle]
pub unsafe extern "C" fn nscolor_to_str(color: LPCWSTR, ret: *mut BSTR) -> HRESULT {
    let mut i: u32;
    let mut rgb: i32 = -1;

    static formatW: [u16; 14] = [
    0x0023u16, 0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078, 0x0025,
    0x0030, 0x0032, 0x0078, 0x0000,
];

    if color.is_null() || *color == 0 {
        *ret = core::ptr::null_mut();
        return S_OK;
    }

    if *color != '#' as u16 {
        i = 0;
        while (i as usize)
            < (core::mem::size_of_val(&keyword_table)
                / core::mem::size_of_val(&keyword_table[0]))
        {
            if strcmpiW(color, keyword_table[i as usize].keyword) == 0 {
                rgb = keyword_table[i as usize].rgb as i32;
            }
            i = i.wrapping_add(1);
        }
    }
    if rgb == -1 {
        rgb = loose_hex_to_rgb(color as *const WCHAR);
    }

    *ret = SysAllocStringLen(core::ptr::null(), 7);
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }

    sprintfW(
        *ret,
        core::ptr::addr_of!(formatW) as *const WCHAR,
        rgb >> 16,
        (rgb >> 8) & 0xff,
        rgb & 0xff,
    );

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn variant_to_nscolor(
    v: *const VARIANT,
    nsstr: *mut nsAString,
) -> BOOL {
    match V_VT(v) {
        VT_BSTR => {
            nsAString_Init(nsstr, V_BSTR(v));
            return TRUE;
        }

        VT_I4 => {
            let mut buf: [PRUnichar; 10] = [0; 10];
            static mut formatW: [WCHAR; 4] = [0x0023u16, 0x0025, 0x0078, 0x0000];

            wsprintfW(
                core::ptr::addr_of_mut!(buf) as LPWSTR,
                core::ptr::addr_of!(formatW) as LPCWSTR,
                V_I4(v),
            );
            nsAString_Init(nsstr, core::ptr::addr_of_mut!(buf) as *mut PRUnichar);
            return TRUE;
        }

        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/htmlbody.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"variant_to_nscolor\0" as *const u8 as *const ::core::ffi::c_char,
                    159 as ::core::ffi::c_int,
                    b"invalid color %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    debugstr_variant(v),
                );
            }
        }
    }

    return FALSE;
}

unsafe extern "C" fn return_nscolor(nsres: nsresult, nsstr: *mut nsAString, p: *mut VARIANT) -> HRESULT {
    let mut color: *const PRUnichar = core::ptr::null();

    if NS_FAILED(nsres) {
        ERR!("failed: %08x\n", nsres);
        nsAString_Finish(nsstr);
        return E_FAIL;
    }

    nsAString_GetData(nsstr, &raw mut color);

    if *color as i32 == '#' as i32 {
        (*p).n1.n2.vt = VT_I4 as VARTYPE;
        (*p).n1.n2.n3.lVal = strtolW(color.offset(1 as isize), core::ptr::null_mut(), 16) as LONG;
    } else {
        (*p).n1.n2.vt = VT_BSTR as VARTYPE;
        (*p).n1.n2.n3.bstrVal = SysAllocString(color as *const OLECHAR);
        if (*p).n1.n2.n3.bstrVal.is_null() {
            nsAString_Finish(nsstr);
            return E_OUTOFMEMORY;
        }
    }

    nsAString_Finish(nsstr);

    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLBodyElement(
    iface: *mut IHTMLBodyElement,
) -> *mut HTMLBodyElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLBodyElement, IHTMLBodyElement_iface)) as *mut HTMLBodyElement
}

unsafe extern "system" fn HTMLBodyElement_QueryInterface(
    iface: *mut IHTMLBodyElement,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);

    return IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*This).textcont.element.node.IHTMLDOMNode_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLBodyElement_AddRef(iface: *mut IHTMLBodyElement) -> ULONG {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).textcont.element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLBodyElement_Release(iface: *mut IHTMLBodyElement) -> ULONG {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).textcont.element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLBodyElement_GetTypeInfoCount(iface: *mut IHTMLBodyElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    return IDispatchEx_GetTypeInfoCount(
        core::ptr::addr_of_mut!((*This).textcont.element.node.event_target.dispex.IDispatchEx_iface),
        pctinfo,
    );
}

unsafe extern "system" fn HTMLBodyElement_GetTypeInfo(
    iface: *mut IHTMLBodyElement,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).textcont.element.node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLBodyElement_GetIDsOfNames(iface: *mut IHTMLBodyElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).textcont.element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLBodyElement_Invoke(
    iface: *mut IHTMLBodyElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).textcont.element.node.event_target.dispex.IDispatchEx_iface),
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
unsafe extern "system" fn HTMLBodyElement_put_background(
    mut iface: *mut IHTMLBodyElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut nsstr: nsAString = nsAString {
        v: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        d1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        d2: 0,
        d3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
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
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_background\0" as *const u8 as *const ::core::ffi::c_char,
            261 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    nsAString_InitDepend(&raw mut nsstr, v as *const PRUnichar);
    nsres = nsIDOMHTMLBodyElement_SetBackground((*This).nsbody, &raw mut nsstr);
    nsAString_Finish(&raw mut nsstr);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLBodyElement_get_background(iface: *mut IHTMLBodyElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut background_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", This, p);
    nsAString_Init(core::ptr::addr_of_mut!(background_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLBodyElement_GetBackground((*This).nsbody, core::ptr::addr_of_mut!(background_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(background_str), p);
}
unsafe extern "system" fn HTMLBodyElement_put_bgProperties(
    mut iface: *mut IHTMLBodyElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_bgProperties\0" as *const u8 as *const ::core::ffi::c_char,
            288 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_get_bgProperties(
    iface: *mut IHTMLBodyElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLBodyElement_get_bgProperties\0" as *const u8 as *const core::ffi::c_char,
            295 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_put_leftMargin(iface: *mut IHTMLBodyElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_get_leftMargin(iface: *mut IHTMLBodyElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_put_topMargin(iface: *mut IHTMLBodyElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_topMargin\0" as *const u8 as *const ::core::ffi::c_char,
            316 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLBodyElement_get_topMargin(
    mut iface: *mut IHTMLBodyElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_get_topMargin\0" as *const u8 as *const ::core::ffi::c_char,
            323 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLBodyElement_put_rightMargin(mut iface: *mut IHTMLBodyElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_rightMargin\0" as *const u8 as *const ::core::ffi::c_char,
            330 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLBodyElement_get_rightMargin(mut iface: *mut IHTMLBodyElement, mut p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_get_rightMargin\0" as *const u8 as *const ::core::ffi::c_char,
            337 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLBodyElement_put_bottomMargin(
    mut iface: *mut IHTMLBodyElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_bottomMargin\0" as *const u8 as *const ::core::ffi::c_char,
            344 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLBodyElement_get_bottomMargin(
    mut iface: *mut IHTMLBodyElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_get_bottomMargin\0" as *const u8 as *const ::core::ffi::c_char,
            351 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLBodyElement_put_noWrap(
    mut iface: *mut IHTMLBodyElement,
    mut v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_noWrap\0" as *const u8 as *const ::core::ffi::c_char,
            358 as ::core::ffi::c_int,
            b"(%p)->(%x)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v as ::core::ffi::c_int,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_get_noWrap(
    iface: *mut IHTMLBodyElement,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                .as_ptr() as *const i8,
            b"HTMLBodyElement_get_noWrap\0".as_ptr() as *const i8,
            365 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_put_bgColor(iface: *mut IHTMLBodyElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut strColor: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));

    if variant_to_nscolor(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(strColor)) == 0 {
        return S_OK;
    }

    nsres = nsIDOMHTMLBodyElement_SetBgColor((*This).nsbody, core::ptr::addr_of_mut!(strColor));
    nsAString_Finish(core::ptr::addr_of_mut!(strColor));
    if NS_FAILED(nsres) != 0 {
        ERR!("SetBgColor failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLBodyElement_get_bgColor(iface: *mut IHTMLBodyElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut strColor: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsAString_Init(core::ptr::addr_of_mut!(strColor), core::ptr::null());
    nsres = nsIDOMHTMLBodyElement_GetBgColor((*This).nsbody, core::ptr::addr_of_mut!(strColor));
    if NS_SUCCEEDED(nsres) != 0 {
        let mut color: *const PRUnichar = core::ptr::null();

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

unsafe extern "system" fn HTMLBodyElement_put_text(iface: *mut IHTMLBodyElement, v: VARIANT) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut text: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if variant_to_nscolor(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(text)) == 0 {
        return S_OK;
    }

    nsres = nsIDOMHTMLBodyElement_SetText((*This).nsbody, core::ptr::addr_of_mut!(text));
    nsAString_Finish(core::ptr::addr_of_mut!(text));
    if NS_FAILED(nsres) {
        ERR!("SetText failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLBodyElement_get_text(iface: *mut IHTMLBodyElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut text: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsAString_Init(core::ptr::addr_of_mut!(text), core::ptr::null());
    nsres = nsIDOMHTMLBodyElement_GetText((*This).nsbody, core::ptr::addr_of_mut!(text));
    if NS_SUCCEEDED(nsres) {
        let mut color: *const PRUnichar = core::ptr::null();

        nsAString_GetData(core::ptr::addr_of_mut!(text), core::ptr::addr_of_mut!(color));
        *V_VT(p) = VT_BSTR;
        hres = nscolor_to_str(color as LPCWSTR, V_BSTR(p));
    } else {
        ERR!("GetText failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(text));

    return hres;
}

unsafe extern "system" fn HTMLBodyElement_put_link(iface: *mut IHTMLBodyElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut link_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if variant_to_nscolor(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(link_str)) == 0 {
        return S_OK;
    }

    nsres = nsIDOMHTMLBodyElement_SetLink((*This).nsbody, core::ptr::addr_of_mut!(link_str));
    nsAString_Finish(core::ptr::addr_of_mut!(link_str));
    if NS_FAILED(nsres) != 0 {
        ERR!("SetLink failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLBodyElement_get_link(iface: *mut IHTMLBodyElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut link_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_Init(&raw mut link_str, core::ptr::null::<u16>());
    nsres = nsIDOMHTMLBodyElement_GetLink((*This).nsbody, &raw mut link_str);
    return return_nscolor(nsres, &raw mut link_str, p);
}
unsafe extern "system" fn HTMLBodyElement_put_vLink(
    iface: *mut IHTMLBodyElement,
    v: VARIANT,
) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut vlink_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if variant_to_nscolor(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(vlink_str)) == 0 {
        return S_OK;
    }

    nsres = nsIDOMHTMLBodyElement_SetVLink((*This).nsbody, core::ptr::addr_of_mut!(vlink_str));
    nsAString_Finish(core::ptr::addr_of_mut!(vlink_str));
    if NS_FAILED(nsres) {
        ERR!("SetLink failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLBodyElement_get_vLink(
    mut iface: *mut IHTMLBodyElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut vlink_str: nsAString = nsAString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLBodyElement_get_vLink\0" as *const u8 as *const core::ffi::c_char,
            519 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(vlink_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLBodyElement_GetVLink((*This).nsbody, core::ptr::addr_of_mut!(vlink_str));
    return return_nscolor(nsres, core::ptr::addr_of_mut!(vlink_str), p);
}

unsafe extern "system" fn HTMLBodyElement_put_aLink(iface: *mut IHTMLBodyElement, v: VARIANT) -> HRESULT {
    let mut v = v;
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut alink_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));

    if variant_to_nscolor(core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(alink_str)) == 0 {
        return S_OK;
    }

    nsres = nsIDOMHTMLBodyElement_SetALink((*This).nsbody, core::ptr::addr_of_mut!(alink_str));
    nsAString_Finish(core::ptr::addr_of_mut!(alink_str));
    if NS_FAILED(nsres) {
        ERR!("SetALink failed: %08x\n", nsres);
    }

    return S_OK;
}
unsafe extern "system" fn HTMLBodyElement_get_aLink(
    iface: *mut IHTMLBodyElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut alink_str: nsAString = core::mem::zeroed::<nsAString>();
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
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_get_aLink\0" as *const u8 as *const ::core::ffi::c_char,
            551 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(alink_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLBodyElement_GetALink((*This).nsbody, core::ptr::addr_of_mut!(alink_str));
    return return_nscolor(nsres, core::ptr::addr_of_mut!(alink_str), p);
}

unsafe extern "system" fn HTMLBodyElement_put_onload(
    mut iface: *mut IHTMLBodyElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_onload\0" as *const u8 as *const ::core::ffi::c_char,
            562 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_node_event(
        core::ptr::addr_of_mut!((*This).textcont.element.node),
        EVENTID_LOAD,
        core::ptr::addr_of_mut!(v),
    );
}
unsafe extern "system" fn HTMLBodyElement_get_onload(iface: *mut IHTMLBodyElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_node_event(core::ptr::addr_of_mut!((*This).textcont.element.node), EVENTID_LOAD, p);
}
unsafe extern "system" fn HTMLBodyElement_put_onunload(
    mut iface: *mut IHTMLBodyElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_onunload\0" as *const u8 as *const ::core::ffi::c_char,
            579 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLBodyElement_get_onunload(
    iface: *mut IHTMLBodyElement,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const i8,
            b"HTMLBodyElement_get_onunload\0" as *const u8 as *const i8,
            586i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_put_scroll(iface: *mut IHTMLBodyElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    static mut val: *const WCHAR = core::ptr::null();

    /* Emulate with CSS visibility attribute */
    if strcmpW(v as *const WCHAR, core::ptr::addr_of!(yesW) as *const WCHAR) == 0 {
        val = core::ptr::addr_of!(scrollW) as *const WCHAR;
    } else if strcmpW(v as *const WCHAR, core::ptr::addr_of!(autoW) as *const WCHAR) == 0 {
        val = core::ptr::addr_of!(visibleW) as *const WCHAR;
    } else if strcmpW(v as *const WCHAR, core::ptr::addr_of!(noW) as *const WCHAR) == 0 {
        val = core::ptr::addr_of!(hiddenW) as *const WCHAR;
    } else {
        WARN!("Invalid argument %s\n", debugstr_w(v as *const WCHAR));
        return E_INVALIDARG;
    }

    return set_elem_style(
        core::ptr::addr_of_mut!((*This).textcont.element),
        STYLEID_OVERFLOW,
        val,
    );
}

unsafe extern "system" fn HTMLBodyElement_get_scroll(iface: *mut IHTMLBodyElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut ret: *const WCHAR = core::ptr::null();
    let mut overflow: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    /* Emulate with CSS visibility attribute */
    hres = get_elem_style(
        core::ptr::addr_of_mut!((*This).textcont.element),
        STYLEID_OVERFLOW,
        core::ptr::addr_of_mut!(overflow),
    );
    if hres < 0 {
        return hres;
    }

    if overflow.is_null() || *overflow == 0 {
        *p = core::ptr::null_mut();
        hres = S_OK;
    } else if strcmpW(overflow as *const WCHAR, core::ptr::addr_of!(visibleW) as *const WCHAR) == 0
        || strcmpW(overflow as *const WCHAR, core::ptr::addr_of!(autoW) as *const WCHAR) == 0
    {
        ret = core::ptr::addr_of!(autoW) as *const WCHAR;
    } else if strcmpW(overflow as *const WCHAR, core::ptr::addr_of!(scrollW) as *const WCHAR) == 0 {
        ret = core::ptr::addr_of!(yesW) as *const WCHAR;
    } else if strcmpW(overflow as *const WCHAR, core::ptr::addr_of!(hiddenW) as *const WCHAR) == 0 {
        ret = core::ptr::addr_of!(noW) as *const WCHAR;
    } else {
        *p = core::ptr::null_mut();
        hres = S_OK;
    }

    SysFreeString(overflow);
    if !ret.is_null() {
        *p = SysAllocString(ret);
        hres = if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
    }

    return hres;
}

unsafe extern "system" fn HTMLBodyElement_put_onselect(
    mut iface: *mut IHTMLBodyElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const i8,
            b"HTMLBodyElement_put_onselect\0" as *const u8 as *const i8,
            660 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLBodyElement_get_onselect(
    mut iface: *mut IHTMLBodyElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_get_onselect\0" as *const u8 as *const ::core::ffi::c_char,
            667 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_put_onbeforeunload(
    mut iface: *mut IHTMLBodyElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_put_onbeforeunload\0" as *const u8 as *const ::core::ffi::c_char,
            674 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_get_onbeforeunload(
    mut iface: *mut IHTMLBodyElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlbody.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLBodyElement_get_onbeforeunload\0" as *const u8 as *const ::core::ffi::c_char,
            681 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLBodyElement_createTextRange(
    iface: *mut IHTMLBodyElement,
    range: *mut *mut IHTMLTxtRange,
) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_IHTMLBodyElement(iface);
    let mut nsrange: *mut nsIDOMRange = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, range);

    if (*(*This).textcont.element.node.doc).nsdoc.is_null() {
        WARN!("No nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_CreateRange((*(*This).textcont.element.node.doc).nsdoc, &mut nsrange);
    if NS_SUCCEEDED(nsres) {
        nsres = nsIDOMRange_SelectNodeContents(nsrange, (*This).textcont.element.node.nsnode);
        if NS_FAILED(nsres) {
            ERR!("SelectNodeContents failed: %08x\n", nsres);
        }
    } else {
        ERR!("CreateRange failed: %08x\n", nsres);
    }

    hres = HTMLTxtRange_Create(
        (*(*This).textcont.element.node.doc).basedoc.doc_node,
        nsrange,
        range,
    );

    nsIDOMRange_Release(nsrange);
    return hres;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLBodyElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLBodyElement, textcont.element.node)) as *mut HTMLBodyElement
}

unsafe extern "C" fn HTMLBodyElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLBodyElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLBodyElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLBodyElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLBodyElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLBodyElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLTextContainer), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).textcont.IHTMLTextContainer_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(
        core::ptr::addr_of_mut!((*This).textcont.element.node),
        riid,
        ppv,
    );
}

unsafe extern "C" fn HTMLBodyElement_traverse(
    iface: *mut HTMLDOMNode,
    cb: *mut nsCycleCollectionTraversalCallback,
) {
    let This: *mut HTMLBodyElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsbody.is_null() {
        note_cc_edge(
            (*This).nsbody as *mut nsISupports,
            b"This->nsbody\0" as *const u8 as *const ::core::ffi::c_char,
            cb,
        );
    }
}

unsafe extern "C" fn HTMLBodyElement_unlink(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLBodyElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsbody.is_null() {
        let mut nsbody: *mut nsIDOMHTMLBodyElement = (*This).nsbody;
        (*This).nsbody = core::ptr::null_mut();
        nsIDOMHTMLBodyElement_Release(nsbody);
    }
}

unsafe extern "C" fn HTMLBodyElement_get_event_target_ptr(
    iface: *mut HTMLDOMNode,
) -> *mut *mut event_target_t {
    let mut This: *mut HTMLBodyElement = impl_from_HTMLDOMNode(iface);

    return if !(*This).textcont.element.node.doc.is_null() {
        core::ptr::addr_of_mut!((*(*This).textcont.element.node.doc).body_event_target)
    } else {
        core::ptr::addr_of_mut!((*This).textcont.element.node.event_target.ptr)
    };
}

unsafe extern "C" fn HTMLBodyElement_is_text_edit(iface: *mut HTMLDOMNode) -> BOOL {
    TRUE
}
#[no_mangle]
pub unsafe extern "C" fn HTMLBodyElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLBodyElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    ret = heap_alloc_zero(core::mem::size_of::<HTMLBodyElement>()) as *mut HTMLBodyElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLBodyElement_iface.lpVtbl = core::ptr::addr_of!(HTMLBodyElementVtbl);
    (*ret).textcont.element.node.vtbl = core::ptr::addr_of!(HTMLBodyElementImplVtbl);

    nsres = nsIDOMHTMLElement_QueryInterface(nselem, core::ptr::addr_of!(IID_nsIDOMHTMLBodyElement), core::ptr::addr_of_mut!((*ret).nsbody) as *mut *mut core::ffi::c_void);
    if NS_FAILED(nsres) != 0 {
        ERR!("Could not get nsDOMHTMLBodyElement: %08x\n", nsres);
        heap_free(ret as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    HTMLTextContainer_Init(core::ptr::addr_of_mut!((*ret).textcont), doc, nselem, core::ptr::addr_of_mut!(HTMLBodyElement_dispex));

    *elem = core::ptr::addr_of_mut!((*ret).textcont.element) as *mut HTMLElement;
    return S_OK;
}

// COM vtable tables — generated from htmlbody.c by vtbl_gen.py
/// htmlbody.c:714 `static const IHTMLBodyElementVtbl HTMLBodyElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLBodyElementVtbl: IHTMLBodyElementVtbl = IHTMLBodyElementVtbl {
    QueryInterface: Some(HTMLBodyElement_QueryInterface),
    AddRef: Some(HTMLBodyElement_AddRef),
    Release: Some(HTMLBodyElement_Release),
    GetTypeInfoCount: Some(HTMLBodyElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLBodyElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLBodyElement_GetIDsOfNames),
    Invoke: Some(HTMLBodyElement_Invoke),
    put_background: Some(HTMLBodyElement_put_background),
    get_background: Some(HTMLBodyElement_get_background),
    put_bgProperties: Some(HTMLBodyElement_put_bgProperties),
    get_bgProperties: Some(HTMLBodyElement_get_bgProperties),
    put_leftMargin: Some(HTMLBodyElement_put_leftMargin),
    get_leftMargin: Some(HTMLBodyElement_get_leftMargin),
    put_topMargin: Some(HTMLBodyElement_put_topMargin),
    get_topMargin: Some(HTMLBodyElement_get_topMargin),
    put_rightMargin: Some(HTMLBodyElement_put_rightMargin),
    get_rightMargin: Some(HTMLBodyElement_get_rightMargin),
    put_bottomMargin: Some(HTMLBodyElement_put_bottomMargin),
    get_bottomMargin: Some(HTMLBodyElement_get_bottomMargin),
    put_noWrap: Some(HTMLBodyElement_put_noWrap),
    get_noWrap: Some(HTMLBodyElement_get_noWrap),
    put_bgColor: Some(HTMLBodyElement_put_bgColor),
    get_bgColor: Some(HTMLBodyElement_get_bgColor),
    put_text: Some(HTMLBodyElement_put_text),
    get_text: Some(HTMLBodyElement_get_text),
    put_link: Some(HTMLBodyElement_put_link),
    get_link: Some(HTMLBodyElement_get_link),
    put_vLink: Some(HTMLBodyElement_put_vLink),
    get_vLink: Some(HTMLBodyElement_get_vLink),
    put_aLink: Some(HTMLBodyElement_put_aLink),
    get_aLink: Some(HTMLBodyElement_get_aLink),
    put_onload: Some(HTMLBodyElement_put_onload),
    get_onload: Some(HTMLBodyElement_get_onload),
    put_onunload: Some(HTMLBodyElement_put_onunload),
    get_onunload: Some(HTMLBodyElement_get_onunload),
    put_scroll: Some(HTMLBodyElement_put_scroll),
    get_scroll: Some(HTMLBodyElement_get_scroll),
    put_onselect: Some(HTMLBodyElement_put_onselect),
    get_onselect: Some(HTMLBodyElement_get_onselect),
    put_onbeforeunload: Some(HTMLBodyElement_put_onbeforeunload),
    get_onbeforeunload: Some(HTMLBodyElement_get_onbeforeunload),
    createTextRange: Some(HTMLBodyElement_createTextRange),
};

/// htmlbody.c:832 `static const NodeImplVtbl HTMLBodyElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLBodyElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLBodyElement_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLBodyElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: Some(HTMLBodyElement_get_event_target_ptr),
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: Some(HTMLBodyElement_traverse),
    unlink: Some(HTMLBodyElement_unlink),
    is_text_edit: Some(HTMLBodyElement_is_text_edit),
};
