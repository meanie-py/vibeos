use crate::mshtml::conpoint::ConnectionPointContainer_Destroy;
use crate::mshtml::conpoint::ConnectionPointContainer_Init;
use crate::mshtml::dispex::dispex_get_dprop_ref;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::remove_attribute;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
    fn debugstr_variant(v: *const VARIANT) -> *const core::ffi::c_char;
    static mut __wine_dbch___default: *mut __wine_debug_channel;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut aW: [WCHAR; 2] = ['A' as i32 as WCHAR, 0 as ::core::ffi::c_int as WCHAR];

static mut areaW: [WCHAR; 5] = [
    'A' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut bodyW: [WCHAR; 5] = [
    'B' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'Y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut buttonW: [WCHAR; 7] = [
    'B' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut embedW: [WCHAR; 6] = [
    'E' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut formW: [WCHAR; 5] = [
    'F' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut frameW: [WCHAR; 6] = [
    'F' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut headW: [WCHAR; 5] = [
    'H' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iframeW: [WCHAR; 7] = [
    'I' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut imgW: [WCHAR; 4] = [
    'I' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'G' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut inputW: [WCHAR; 6] = [
    'I' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut labelW: [WCHAR; 6] = [
    'L' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut linkW: [WCHAR; 5] = [
    'L' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'K' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut metaW: [WCHAR; 5] = [
    'M' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut objectW: [WCHAR; 7] = [
    'O' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'J' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut optionW: [WCHAR; 7] = [
    'O' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut scriptW: [WCHAR; 7] = [
    'S' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut selectW: [WCHAR; 7] = [
    'S' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut styleW: [WCHAR; 6] = [
    'S' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'Y' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut tableW: [WCHAR; 6] = [
    'T' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut tdW: [WCHAR; 3] = [
    'T' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut textareaW: [WCHAR; 9] = [
    'T' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'X' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut title_tagW: [WCHAR; 6] = [
    'T' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut trW: [WCHAR; 3] = [
    'T' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut tag_descs: [tag_desc_t; 24] = unsafe {
    [
        tag_desc_t {
            name: &raw const aW as *const WCHAR,
            constructor: Some(
                HTMLAnchorElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const areaW as *const WCHAR,
            constructor: Some(
                HTMLAreaElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const bodyW as *const WCHAR,
            constructor: Some(
                HTMLBodyElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const buttonW as *const WCHAR,
            constructor: Some(
                HTMLButtonElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const embedW as *const WCHAR,
            constructor: Some(
                HTMLEmbedElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const formW as *const WCHAR,
            constructor: Some(
                HTMLFormElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const frameW as *const WCHAR,
            constructor: Some(
                HTMLFrameElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const headW as *const WCHAR,
            constructor: Some(
                HTMLHeadElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const iframeW as *const WCHAR,
            constructor: Some(
                HTMLIFrame_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const imgW as *const WCHAR,
            constructor: Some(
                HTMLImgElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const inputW as *const WCHAR,
            constructor: Some(
                HTMLInputElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const labelW as *const WCHAR,
            constructor: Some(
                HTMLLabelElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const linkW as *const WCHAR,
            constructor: Some(
                HTMLLinkElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const metaW as *const WCHAR,
            constructor: Some(
                HTMLMetaElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const objectW as *const WCHAR,
            constructor: Some(
                HTMLObjectElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const optionW as *const WCHAR,
            constructor: Some(
                HTMLOptionElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const scriptW as *const WCHAR,
            constructor: Some(
                HTMLScriptElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const selectW as *const WCHAR,
            constructor: Some(
                HTMLSelectElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const styleW as *const WCHAR,
            constructor: Some(
                HTMLStyleElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const tableW as *const WCHAR,
            constructor: Some(
                HTMLTable_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const tdW as *const WCHAR,
            constructor: Some(
                HTMLTableCell_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const textareaW as *const WCHAR,
            constructor: Some(
                HTMLTextAreaElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const title_tagW as *const WCHAR,
            constructor: Some(
                HTMLTitleElement_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
        tag_desc_t {
            name: &raw const trW as *const WCHAR,
            constructor: Some(
                HTMLTableRow_Create
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsIDOMHTMLElement,
                        *mut *mut HTMLElement,
                    ) -> HRESULT,
            ),
        },
    ]
};

static mut HTMLRect_iface_tids: [tid_t; 2] = [IHTMLRect_tid, NULL_tid];

static mut HTMLRect_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IHTMLRect_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLRect_iface_tids as *const tid_t,
    }
};

static mut titleW: [WCHAR; 6] = [
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut languageW: [WCHAR; 9] = [
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut disabledW: [WCHAR; 9] = [
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

#[no_mangle]
pub static mut HTMLElementEvents2_data: cp_static_data_t = _cp_static_data_t {
    tid: HTMLElementEvents2_tid,
    on_advise: None,
    pass_event_arg: TRUE,
    id_cnt: 0,
    ids: ::core::ptr::null::<DISPID>() as *mut DISPID,
};

#[no_mangle]
pub static mut HTMLElement_cpc: [cpc_entry_t; 2] = unsafe {
    [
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

static mut HTMLElement_iface_tids: [tid_t; 7] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    NULL_tid,
];

static mut HTMLElement_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: Some(
            HTMLElement_get_dispid
                as unsafe extern "C" fn(*mut DispatchEx, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: Some(
            HTMLElement_invoke
                as unsafe extern "C" fn(
                    *mut DispatchEx,
                    DISPID,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                    *mut IServiceProvider,
                ) -> HRESULT,
        ),
        populate_props: Some(
            HTMLElement_populate_props as unsafe extern "C" fn(*mut DispatchEx) -> HRESULT,
        ),
        get_event_target_ptr: Some(
            HTMLElement_get_event_target_ptr
                as unsafe extern "C" fn(*mut DispatchEx) -> *mut *mut event_target_t,
        ),
        bind_event: Some(
            HTMLElement_bind_event
                as unsafe extern "C" fn(*mut DispatchEx, ::core::ffi::c_int) -> (),
        ),
    }
};

static mut HTMLElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLElement_dispex_vtbl as *mut dispex_static_data_vtbl_t,
        disp_tid: DispHTMLUnknownElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLElement_iface_tids as *const tid_t,
    }
};

static mut HTMLFiltersCollection_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: Some(
            HTMLFiltersCollection_get_dispid
                as unsafe extern "C" fn(*mut DispatchEx, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: Some(
            HTMLFiltersCollection_invoke
                as unsafe extern "C" fn(
                    *mut DispatchEx,
                    DISPID,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                    *mut IServiceProvider,
                ) -> HRESULT,
        ),
        populate_props: None,
        get_event_target_ptr: None,
        bind_event: None,
    }
};

static mut HTMLFiltersCollection_iface_tids: [tid_t; 2] = [IHTMLFiltersCollection_tid, NULL_tid];

static mut HTMLFiltersCollection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLFiltersCollection_dispex_vtbl,
        disp_tid: IHTMLFiltersCollection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLFiltersCollection_iface_tids as *const tid_t,
    }
};

static mut HTMLAttributeCollection_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: Some(
            HTMLAttributeCollection_get_dispid
                as unsafe extern "C" fn(*mut DispatchEx, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: Some(
            HTMLAttributeCollection_invoke
                as unsafe extern "C" fn(
                    *mut DispatchEx,
                    DISPID,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                    *mut IServiceProvider,
                ) -> HRESULT,
        ),
        populate_props: None,
        get_event_target_ptr: None,
        bind_event: None,
    }
};

static mut HTMLAttributeCollection_iface_tids: [tid_t; 4] = [
    IHTMLAttributeCollection_tid,
    IHTMLAttributeCollection2_tid,
    IHTMLAttributeCollection3_tid,
    NULL_tid,
];

static mut HTMLAttributeCollection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLAttributeCollection_dispex_vtbl,
        disp_tid: DispHTMLAttributeCollection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLAttributeCollection_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct tag_desc_t {
    pub name: *const WCHAR,
    pub constructor: Option<
        unsafe extern "C" fn(
            *mut HTMLDocumentNode,
            *mut nsIDOMHTMLElement,
            *mut *mut HTMLElement,
        ) -> HRESULT,
    >,
}

#[repr(C)]
pub struct HTMLFiltersCollection {
    pub dispex: DispatchEx,
    pub IHTMLFiltersCollection_iface: IHTMLFiltersCollection,
    pub r#ref: LONG,
}

#[repr(C)]
pub struct HTMLRect {
    pub dispex: DispatchEx,
    pub IHTMLRect_iface: IHTMLRect,
    pub r#ref: LONG,
    pub nsrect: *mut nsIDOMClientRect,
}

static HTMLElement_get_onmouseover_dummy_guard: () = ();

static HTMLRect_QueryInterface_dummy_guard: () = ();

const __WINE_DBCL_FIXME: u32 = 0;

const __WINE_DBCL_FIXME: u32 = 1;

unsafe extern "C" fn get_tag_desc(tag_name: *const WCHAR) -> *const tag_desc_t {
    let mut min: DWORD = 0;
    let mut max: DWORD = (core::mem::size_of::<[tag_desc_t; 24]>() / core::mem::size_of::<tag_desc_t>()) as DWORD - 1;
    let mut i: DWORD;
    let mut r: i32;

    while min <= max {
        i = (min + max) / 2;
        r = strcmpW(tag_name, tag_descs[i as usize].name);
        if r == 0 {
            return (core::ptr::addr_of!(tag_descs) as *const tag_desc_t).add(i as usize);
        }

        if r < 0 {
            max = i.wrapping_sub(1);
        } else {
            min = i.wrapping_add(1);
        }
    }

    core::ptr::null()
}
#[no_mangle]
pub unsafe extern "C" fn replace_node_by_html(mut nsdoc: *mut nsIDOMHTMLDocument, mut nsnode: *mut nsIDOMNode, mut html: *const WCHAR) -> HRESULT {
    let mut nsfragment: *mut nsIDOMDocumentFragment = core::ptr::null_mut();
    let mut nsparent: *mut nsIDOMNode = core::ptr::null_mut();
    let mut range: *mut nsIDOMRange = core::ptr::null_mut();
    let mut html_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;

    nsres = nsIDOMHTMLDocument_CreateRange(nsdoc, core::ptr::addr_of_mut!(range));
    if NS_FAILED(nsres) {
        ERR!("CreateRange failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(html_str), html);
    nsIDOMRange_CreateContextualFragment(range, core::ptr::addr_of_mut!(html_str), core::ptr::addr_of_mut!(nsfragment));
    nsIDOMRange_Release(range);
    nsAString_Finish(core::ptr::addr_of_mut!(html_str));
    if NS_FAILED(nsres) {
        ERR!("CreateContextualFragment failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMNode_GetParentNode(nsnode, core::ptr::addr_of_mut!(nsparent));
    if NS_SUCCEEDED(nsres) && !nsparent.is_null() {
        let mut nstmp: *mut nsIDOMNode = core::ptr::null_mut();

        nsres = nsIDOMNode_ReplaceChild(nsparent, nsfragment as *mut nsIDOMNode, nsnode, core::ptr::addr_of_mut!(nstmp));
        nsIDOMNode_Release(nsparent);
        if NS_FAILED(nsres) {
            ERR!("ReplaceChild failed: %08x\n", nsres);
            hres = E_FAIL;
        } else if !nstmp.is_null() {
            nsIDOMNode_Release(nstmp);
        }
    } else {
        ERR!("GetParentNode failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsIDOMDocumentFragment_Release(nsfragment);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn get_elem_attr_value(nselem: *mut nsIDOMHTMLElement, name: *const WCHAR, val_str: *mut nsAString, val: *mut *const PRUnichar) -> nsresult {
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(name_str), name as *const PRUnichar);
    nsAString_Init(val_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLElement_GetAttribute(nselem, core::ptr::addr_of_mut!(name_str), val_str);
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    if NS_FAILED(nsres) {
        ERR!("GetAttribute(%s) failed: %08x\n", debugstr_w(name), nsres);
        nsAString_Finish(val_str);
        return nsres;
    }

    nsAString_GetData(val_str, val);
    return NS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn elem_string_attr_getter(elem: *mut HTMLElement, name: *const WCHAR, use_null: BOOL, p: *mut BSTR) -> HRESULT {
    let mut val: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut val_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;

    nsres = get_elem_attr_value((*elem).nselem, name, &raw mut val_str, &raw mut val);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }
    if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0" as *const u8 as *const core::ffi::c_char,
            b"elem_string_attr_getter\0" as *const u8 as *const core::ffi::c_char,
            173 as core::ffi::c_int,
            b"%s: returning %s\n\0" as *const u8 as *const core::ffi::c_char,
            debugstr_w(name),
            debugstr_w(val as *const WCHAR),
        );
    }
    if *val != 0 || use_null == 0 {
        *p = SysAllocString(val as *const OLECHAR);
        if (*p).is_null() {
            hres = E_OUTOFMEMORY;
        }
    } else {
        *p = core::ptr::null_mut::<OLECHAR>();
    }
    nsAString_Finish(&raw mut val_str);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn elem_string_attr_setter(
    elem: *mut HTMLElement,
    name: *const WCHAR,
    value: *const WCHAR,
) -> HRESULT {
    let mut name_str: nsAString = core::mem::zeroed();
    let mut val_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(name_str), name);
    nsAString_InitDepend(core::ptr::addr_of_mut!(val_str), value);
    nsres = nsIDOMHTMLElement_SetAttribute(
        (*elem).nselem,
        core::ptr::addr_of_mut!(name_str),
        core::ptr::addr_of_mut!(val_str),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    nsAString_Finish(core::ptr::addr_of_mut!(val_str));

    if NS_FAILED(nsres) {
        WARN!("SetAttribute failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_readystate_string(readystate: READYSTATE, p: *mut BSTR) -> HRESULT {
    static uninitializedW: [u16; 14] = [
    0x0075u16, 0x006E, 0x0069, 0x006E, 0x0069, 0x0074, 0x0069, 0x0061, 0x006C, 0x0069,
    0x007A, 0x0065, 0x0064, 0x0000,
];
    static loadingW: [u16; 8] = [0x006Cu16, 0x006F, 0x0061, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000];
    static loadedW: [u16; 7] = [0x006Cu16, 0x006F, 0x0061, 0x0064, 0x0065, 0x0064, 0x0000];
    static interactiveW: [u16; 12] = [
    0x0069u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x0061, 0x0063, 0x0074, 0x0069, 0x0076,
    0x0065, 0x0000,
];
    static completeW: [u16; 9] = [0x0063u16, 0x006F, 0x006D, 0x0070, 0x006C, 0x0065, 0x0074, 0x0065, 0x0000];

    static readystate_strs: [LPCWSTR; 5] = [
        &uninitializedW as *const [u16; 14] as *const u16,
        &loadingW as *const [u16; 8] as *const u16,
        &loadedW as *const [u16; 7] as *const u16,
        &interactiveW as *const [u16; 12] as *const u16,
        &completeW as *const [u16; 9] as *const u16,
    ];

    assert!(readystate as u32 <= READYSTATE_COMPLETE as u32);
    *p = SysAllocString(readystate_strs[readystate as usize]);
    return if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "C" fn impl_from_IHTMLFiltersCollection(
    iface: *mut IHTMLFiltersCollection,
) -> *mut HTMLFiltersCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLFiltersCollection, IHTMLFiltersCollection_iface)) as *mut HTMLFiltersCollection
}

unsafe extern "C" fn impl_from_IHTMLElement(
    iface: *mut IHTMLElement,
) -> *mut HTMLElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElement, IHTMLElement_iface)) as *mut HTMLElement
}
#[no_mangle]
pub unsafe extern "C" fn create_nselem(
    doc: *mut HTMLDocumentNode,
    tag: *const WCHAR,
    ret: *mut *mut nsIDOMHTMLElement,
) -> HRESULT {
    let mut nselem: *mut nsIDOMElement = core::ptr::null_mut();
    let mut tag_str: nsAString = core::mem::zeroed::<nsAString>();
    let mut nsres: nsresult;

    if (*doc).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(tag_str), tag);
    nsres = nsIDOMHTMLDocument_CreateElement((*doc).nsdoc, core::ptr::addr_of_mut!(tag_str), core::ptr::addr_of_mut!(nselem));
    nsAString_Finish(core::ptr::addr_of_mut!(tag_str));
    if NS_FAILED(nsres) {
        ERR!("CreateElement failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMElement_QueryInterface(
        nselem,
        core::ptr::addr_of!(IID_nsIDOMHTMLElement),
        ret as *mut *mut core::ffi::c_void,
    );
    nsIDOMElement_Release(nselem);
    if NS_FAILED(nsres) {
        ERR!("Could not get nsIDOMHTMLElement iface: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_element(mut doc: *mut HTMLDocumentNode, tag: *const WCHAR, ret: *mut *mut HTMLElement) -> HRESULT {
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut::<nsIDOMHTMLElement>();
    let mut hres: HRESULT;

    /* Use owner doc if called on document fragment */
    if (*doc).nsdoc.is_null() {
        doc = (*doc).node.doc;
    }

    hres = create_nselem(doc, tag, core::ptr::addr_of_mut!(nselem));
    if hres < 0 {
        return hres;
    }

    hres = HTMLElement_Create(doc, nselem as *mut nsIDOMNode, TRUE, ret);
    nsIDOMHTMLElement_Release(nselem);
    return hres;
}

unsafe extern "C" fn impl_from_IHTMLRect(iface: *mut IHTMLRect) -> *mut HTMLRect {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLRect, IHTMLRect_iface)) as *mut HTMLRect
}
unsafe extern "system" fn HTMLRect_QueryInterface(iface: *mut IHTMLRect, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLRect_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLRect), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLRect_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLRect_AddRef(iface: *mut IHTMLRect) -> ULONG {
    let This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLRect_Release(iface: *mut IHTMLRect) -> ULONG {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    let mut ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    if ref_ == 0 {
        if !(*This).nsrect.is_null() {
            nsIDOMClientRect_Release((*This).nsrect);
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLRect_GetTypeInfoCount(iface: *mut IHTMLRect, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    TRACE!("(%p)->(%p)\n", This, pctinfo);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLRect_GetTypeInfo(iface: *mut IHTMLRect, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLRect_GetIDsOfNames(iface: *mut IHTMLRect, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames,
            lcid, rgDispId);
}

unsafe extern "system" fn HTMLRect_Invoke(iface: *mut IHTMLRect, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);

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
unsafe extern "system" fn HTMLRect_put_left(mut iface: *mut IHTMLRect, mut v: LONG) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLRect_put_left\0" as *const u8 as *const ::core::ffi::c_char,
            392 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLRect_get_left(iface: *mut IHTMLRect, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    let mut left: f32;
    let mut nsres: nsresult;

    nsres = nsIDOMClientRect_GetLeft((*This).nsrect, core::ptr::addr_of_mut!(left));
    if NS_FAILED(nsres) {
        ERR!("GetLeft failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = floor(left as f64 + 0.5f64) as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLRect_put_top(iface: *mut IHTMLRect, v: LONG) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    let _ = v;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLRect_get_top(iface: *mut IHTMLRect, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    let mut top: f32;
    let mut nsres: nsresult;

    nsres = nsIDOMClientRect_GetTop((*This).nsrect, core::ptr::addr_of_mut!(top));
    if NS_FAILED(nsres) {
        ERR!("GetTop failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = floor(top as f64 + 0.5) as LONG;
    return S_OK;
}
unsafe extern "system" fn HTMLRect_put_right(iface: *mut IHTMLRect, v: LONG) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const i8,
            b"HTMLRect_put_right\0".as_ptr() as *const i8,
            442i32,
            b"(%p)->(%d)\n\0".as_ptr() as *const i8,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLRect_get_right(iface: *mut IHTMLRect, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    let mut right: f32 = 0.0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMClientRect_GetRight((*This).nsrect, &mut right as *mut f32);
    if NS_FAILED(nsres) {
        ERR!("GetRight failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = floor(right as f64 + 0.5) as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLRect_put_bottom(iface: *mut IHTMLRect, v: LONG) -> HRESULT {
    let mut This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLRect_get_bottom(iface: *mut IHTMLRect, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLRect = impl_from_IHTMLRect(iface);
    let mut bottom: f32 = 0.0;
    let mut nsres: nsresult;

    nsres = nsIDOMClientRect_GetBottom((*This).nsrect, core::ptr::addr_of_mut!(bottom));
    if NS_FAILED(nsres) {
        ERR!("GetBottom failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = floor(bottom as f64 + 0.5) as LONG;
    return S_OK;
}

unsafe extern "C" fn create_html_rect(nsrect: *mut nsIDOMClientRect, ret: *mut *mut IHTMLRect) -> HRESULT {
    let mut rect: *mut HTMLRect = core::ptr::null_mut();

    rect = heap_alloc_zero(core::mem::size_of::<HTMLRect>() as usize) as *mut HTMLRect;
    if rect.is_null() {
        return E_OUTOFMEMORY;
    }

    (*rect).IHTMLRect_iface.lpVtbl = core::ptr::addr_of!(HTMLRectVtbl);
    (*rect).ref_ = 1 as LONG;

    init_dispex(
        core::ptr::addr_of_mut!((*rect).dispex),
        core::ptr::addr_of_mut!((*rect).IHTMLRect_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLRect_dispex),
    );

    nsIDOMClientRect_AddRef(nsrect);
    (*rect).nsrect = nsrect;

    *ret = core::ptr::addr_of_mut!((*rect).IHTMLRect_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLElement_QueryInterface(
    iface: *mut IHTMLElement,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLElement_AddRef(iface: *mut IHTMLElement) -> ULONG {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLElement_Release(iface: *mut IHTMLElement) -> ULONG {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLElement_GetTypeInfoCount(iface: *mut IHTMLElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*This).node.event_target.dispex.IDispatchEx_iface, pctinfo);
}
unsafe extern "system" fn HTMLElement_GetTypeInfo(iface: *mut IHTMLElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLElement_GetIDsOfNames(
    iface: *mut IHTMLElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLElement_Invoke(
    iface: *mut IHTMLElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This).node.event_target.dispex.IDispatchEx_iface,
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
unsafe extern "system" fn HTMLElement_setAttribute(
    mut iface: *mut IHTMLElement,
    mut strAttributeName: BSTR,
    mut AttributeValue: VARIANT,
    mut lFlags: LONG,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut hres: HRESULT = 0;
    let mut dispid: DISPID = 0;
    let mut dispidNamed: DISPID = DISPID_PROPERTYPUT;
    let mut dispParams: DISPPARAMS = core::mem::zeroed();
    let mut excep: EXCEPINFO = core::mem::zeroed();

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_setAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            600 as ::core::ffi::c_int,
            b"(%p)->(%s %s %08x)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(strAttributeName as *const WCHAR),
            debugstr_variant(core::ptr::addr_of_mut!(AttributeValue)),
            lFlags,
        );
    }

    hres = IDispatchEx_GetDispID(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        strAttributeName,
        ((if lFlags & ATTRFLAG_CASESENSITIVE != 0 {
            fdexNameCaseSensitive
        } else {
            fdexNameCaseInsensitive
        }) | fdexNameEnsure) as DWORD,
        core::ptr::addr_of_mut!(dispid),
    );
    if hres < 0 {
        return hres;
    }

    if dispid == DISPID_IHTMLELEMENT_STYLE {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlelem.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLElement_setAttribute\0" as *const u8 as *const ::core::ffi::c_char,
                608 as ::core::ffi::c_int,
                b"Ignoring call on style attribute\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return S_OK;
    }

    dispParams.cArgs = 1;
    dispParams.cNamedArgs = 1;
    dispParams.rgdispidNamedArgs = core::ptr::addr_of_mut!(dispidNamed);
    dispParams.rgvarg = core::ptr::addr_of_mut!(AttributeValue) as *mut VARIANTARG;

    return IDispatchEx_InvokeEx(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        dispid,
        LOCALE_SYSTEM_DEFAULT,
        DISPATCH_PROPERTYPUT as WORD,
        core::ptr::addr_of_mut!(dispParams),
        core::ptr::null_mut::<VARIANT>(),
        core::ptr::addr_of_mut!(excep),
        core::ptr::null_mut::<IServiceProvider>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn get_elem_attr_value_by_dispid(
    elem: *mut HTMLElement,
    dispid: DISPID,
    flags: DWORD,
    ret: *mut VARIANT,
) -> HRESULT {
    let mut dispParams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0 as UINT,
        cNamedArgs: 0 as UINT,
    };
    let mut excep: EXCEPINFO = core::mem::zeroed::<EXCEPINFO>();
    let mut hres: HRESULT;

    hres = IDispatchEx_InvokeEx(
        core::ptr::addr_of_mut!((*elem).node.event_target.dispex.IDispatchEx_iface),
        dispid,
        LOCALE_SYSTEM_DEFAULT as LCID,
        DISPATCH_PROPERTYGET as WORD,
        core::ptr::addr_of_mut!(dispParams),
        ret,
        core::ptr::addr_of_mut!(excep),
        core::ptr::null_mut(),
    );
    if hres < 0 {
        return hres;
    }

    if (flags & (ATTRFLAG_ASSTRING as DWORD)) != 0 {
        match V_VT(ret) as ::core::ffi::c_int {
            x if x == VT_BSTR => {}
            x if x == VT_DISPATCH => {
                IDispatch_Release(V_DISPATCH(ret));
                (*ret).n1.n2.vt = VT_BSTR as VARTYPE;
                (*ret).n1.n2.n3.bstrVal = SysAllocString(core::ptr::null());
            }
            _ => {
                hres = VariantChangeType(
                    ret as *mut VARIANTARG,
                    ret,
                    0 as USHORT,
                    VT_BSTR as VARTYPE,
                );
                if hres < 0 {
                    return hres;
                }
            }
        }
    }

    return S_OK;
}
unsafe extern "system" fn HTMLElement_getAttribute(
    mut iface: *mut IHTMLElement,
    mut strAttributeName: BSTR,
    mut lFlags: LONG,
    mut AttributeValue: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut dispid: DISPID = 0;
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
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_getAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            658 as ::core::ffi::c_int,
            b"(%p)->(%s %08x %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(strAttributeName as *const WCHAR),
            lFlags,
            AttributeValue,
        );
    }
    if (lFlags as ::core::ffi::c_int & !(ATTRFLAG_CASESENSITIVE | ATTRFLAG_ASSTRING)) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlelem.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLElement_getAttribute\0" as *const u8 as *const ::core::ffi::c_char,
                661 as ::core::ffi::c_int,
                b"Unsupported flags %x\n\0" as *const u8 as *const ::core::ffi::c_char,
                lFlags,
            );
        }
    }
    hres = IDispatchEx_GetDispID(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        strAttributeName,
        (if (lFlags as ::core::ffi::c_int & ATTRFLAG_CASESENSITIVE) != 0 {
            fdexNameCaseSensitive
        } else {
            fdexNameCaseInsensitive
        }) as DWORD,
        core::ptr::addr_of_mut!(dispid),
    );
    if hres == DISP_E_UNKNOWNNAME {
        (*AttributeValue).n1.n2.vt = VT_NULL as VARTYPE;
        return S_OK;
    }
    if hres < 0 {
        (*AttributeValue).n1.n2.vt = VT_NULL as VARTYPE;
        return hres;
    }
    return get_elem_attr_value_by_dispid(This, dispid, lFlags as DWORD, AttributeValue);
}
unsafe extern "system" fn HTMLElement_removeAttribute(
    mut iface: *mut IHTMLElement,
    mut strAttributeName: BSTR,
    mut lFlags: LONG,
    mut pfSuccess: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut id: DISPID = 0;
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
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_removeAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            685 as ::core::ffi::c_int,
            b"(%p)->(%s %x %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(strAttributeName as *const WCHAR),
            lFlags,
            pfSuccess,
        );
    }
    hres = IDispatchEx_GetDispID(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        strAttributeName,
        (if (lFlags as ::core::ffi::c_int & ATTRFLAG_CASESENSITIVE as ::core::ffi::c_int) != 0 {
            fdexNameCaseSensitive
        } else {
            fdexNameCaseInsensitive
        }) as DWORD,
        core::ptr::addr_of_mut!(id),
    );
    if hres == DISP_E_UNKNOWNNAME {
        *pfSuccess = VARIANT_FALSE;
        return S_OK;
    }
    if hres < 0 {
        return hres;
    }

    if id as ::core::ffi::c_uint == DISPID_IHTMLELEMENT_STYLE {
        let mut style: *mut IHTMLStyle = core::ptr::null_mut::<IHTMLStyle>();
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlelem.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLElement_removeAttribute\0" as *const u8
                    as *const ::core::ffi::c_char,
                699 as ::core::ffi::c_int,
                b"Special case: style\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }

        hres = IHTMLElement_get_style(
            core::ptr::addr_of_mut!((*This).IHTMLElement_iface),
            core::ptr::addr_of_mut!(style),
        );
        if hres < 0 {
            return hres;
        }

        hres = IHTMLStyle_put_cssText(style, core::ptr::null_mut::<OLECHAR>());
        IHTMLStyle_Release(style);
        if hres < 0 {
            return hres;
        }

        *pfSuccess = VARIANT_TRUE;
        return S_OK;
    }

    return remove_attribute(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex),
        id,
        pfSuccess,
    );
}

unsafe extern "system" fn HTMLElement_put_className(iface: *mut IHTMLElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut classname_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nselem.is_null() {
        return E_NOTIMPL;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(classname_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLElement_SetClassName((*This).nselem, core::ptr::addr_of_mut!(classname_str));
    nsAString_Finish(core::ptr::addr_of_mut!(classname_str));
    if NS_FAILED(nsres) {
        ERR!("SetClassName failed: %08x\n", nsres);
    }

    return S_OK;
}
unsafe extern "system" fn HTMLElement_get_className(iface: *mut IHTMLElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut class_str: nsAString = core::mem::zeroed();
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
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_className\0" as *const u8 as *const ::core::ffi::c_char,
            745 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if (*This).nselem.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlelem.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLElement_get_className\0" as *const u8
                    as *const ::core::ffi::c_char,
                748 as ::core::ffi::c_int,
                b"NULL nselem\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_NOTIMPL;
    }
    nsAString_Init(
        core::ptr::addr_of_mut!(class_str),
        core::ptr::null::<PRUnichar>(),
    );
    nsres = nsIDOMHTMLElement_GetClassName((*This).nselem, core::ptr::addr_of_mut!(class_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(class_str), p);
}

unsafe extern "system" fn HTMLElement_put_id(mut iface: *mut IHTMLElement, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut id_str: nsAString = core::mem::zeroed::<nsAString>();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    if (*This).nselem.is_null() {
        FIXME!("nselem == NULL\n");
        return S_OK;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(id_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLElement_SetId((*This).nselem, core::ptr::addr_of_mut!(id_str));
    nsAString_Finish(core::ptr::addr_of_mut!(id_str));
    if NS_FAILED(nsres) {
        ERR!("SetId failed: %08x\n", nsres);
    }

    return S_OK;
}
unsafe extern "system" fn HTMLElement_get_id(mut iface: *mut IHTMLElement, mut p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut id_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement_get_id\0" as *const u8 as *const i8,
            785 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    if (*This).nselem.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }
    nsAString_Init(core::ptr::addr_of_mut!(id_str), core::ptr::null());
    nsres = nsIDOMHTMLElement_GetId((*This).nselem, core::ptr::addr_of_mut!(id_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(id_str), p);
}

unsafe extern "system" fn HTMLElement_get_tagName(iface: *mut IHTMLElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut tag_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nselem.is_null() {
        static comment_tagW: [u16; 2] = [0x0021u16, 0x0000];

        WARN!("NULL nselem, assuming comment\n");

        *p = SysAllocString(core::ptr::addr_of!(comment_tagW) as *const OLECHAR);
        return if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
    }

    nsAString_Init(core::ptr::addr_of_mut!(tag_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLElement_GetTagName((*This).nselem, core::ptr::addr_of_mut!(tag_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(tag_str), p);
}

unsafe extern "system" fn HTMLElement_get_parentElement(iface: *mut IHTMLElement, p: *mut *mut IHTMLElement) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut node: *mut IHTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const i8,
            b"HTMLElement_get_parentElement\0".as_ptr() as *const i8,
            825i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }

    hres = IHTMLDOMNode_get_parentNode(&raw mut (*This).node.IHTMLDOMNode_iface, &raw mut node);
    if hres < 0 {
        return hres;
    }

    hres = IHTMLDOMNode_QueryInterface(node, &raw const IID_IHTMLElement, p as *mut *mut core::ffi::c_void);
    IHTMLDOMNode_Release(node);
    if hres < 0 {
        *p = core::ptr::null_mut();
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElement_get_style(iface: *mut IHTMLElement, p: *mut *mut IHTMLStyle) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    if (*This).style.is_null() {
        let hres: HRESULT = HTMLStyle_Create(This, core::ptr::addr_of_mut!((*This).style));
        if hres < 0 {
            return hres;
        }
    }

    *p = core::ptr::addr_of_mut!((*(*This).style).IHTMLStyle_iface);
    IHTMLStyle_AddRef(*p);
    return S_OK;
}

unsafe extern "system" fn HTMLElement_put_onhelp(
    iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onhelp\0" as *const u8 as *const ::core::ffi::c_char,
            861 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_onhelp(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_onhelp\0" as *const u8 as *const ::core::ffi::c_char,
            868 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_put_onclick(iface: *mut IHTMLElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return set_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_CLICK, core::ptr::addr_of_mut!(v));
}
unsafe extern "system" fn HTMLElement_get_onclick(
    mut iface: *mut IHTMLElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement_get_onclick\0" as *const u8 as *const i8,
            885 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_node_event(
        core::ptr::addr_of_mut!((*This).node),
        EVENTID_CLICK,
        p,
    );
}

unsafe extern "system" fn HTMLElement_put_ondblclick(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_ondblclick\0" as *const u8 as *const ::core::ffi::c_char,
            894 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(&raw mut (*This).node, EVENTID_DBLCLICK, &raw mut v);
}

unsafe extern "system" fn HTMLElement_get_ondblclick(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_DBLCLICK, p);
}

unsafe extern "system" fn HTMLElement_put_onkeydown(iface: *mut IHTMLElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const i8,
            b"HTMLElement_put_onkeydown\0".as_ptr() as *const i8,
            912 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_node_event(
        core::ptr::addr_of_mut!((*This).node),
        EVENTID_KEYDOWN,
        core::ptr::addr_of_mut!(v),
    );
}

unsafe extern "system" fn HTMLElement_get_onkeydown(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_KEYDOWN, p);
}
unsafe extern "system" fn HTMLElement_put_onkeyup(iface: *mut IHTMLElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement_put_onkeyup\0" as *const u8 as *const i8,
            930 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(&raw mut (*This).node, EVENTID_KEYUP, &raw mut v);
}

unsafe extern "system" fn HTMLElement_get_onkeyup(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement_put_onkeypress(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onkeypress\0" as *const u8 as *const ::core::ffi::c_char,
            946 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_node_event(
        core::ptr::addr_of_mut!((*This).node),
        EVENTID_KEYPRESS,
        core::ptr::addr_of_mut!(v),
    );
}

unsafe extern "system" fn HTMLElement_get_onkeypress(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_KEYPRESS, p);
}

unsafe extern "system" fn HTMLElement_put_onmouseout(iface: *mut IHTMLElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return set_node_event(
        core::ptr::addr_of_mut!((*This).node),
        EVENTID_MOUSEOUT,
        core::ptr::addr_of_mut!(v),
    );
}
unsafe extern "system" fn HTMLElement_get_onmouseout(
    mut iface: *mut IHTMLElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_onmouseout\0" as *const u8 as *const ::core::ffi::c_char,
            973 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_node_event(&raw mut (*This).node, EVENTID_MOUSEOUT, p);
}
unsafe extern "system" fn HTMLElement_put_onmouseover(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onmouseover\0" as *const u8 as *const ::core::ffi::c_char,
            982 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(
        &raw mut (*This).node,
        EVENTID_MOUSEOVER,
        &raw mut v,
    );
}

unsafe extern "system" fn HTMLElement_get_onmouseover(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_MOUSEOVER, p);
}

unsafe extern "system" fn HTMLElement_put_onmousemove(
    iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onmousemove\0" as *const u8 as *const ::core::ffi::c_char,
            1000 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(
        &raw mut (*This).node,
        EVENTID_MOUSEMOVE,
        &raw mut v,
    );
}
unsafe extern "system" fn HTMLElement_get_onmousemove(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_MOUSEMOVE, p);
}

unsafe extern "system" fn HTMLElement_put_onmousedown(iface: *mut IHTMLElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onmousedown\0" as *const u8 as *const ::core::ffi::c_char,
            1018 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_node_event(
        core::ptr::addr_of_mut!((*This).node),
        EVENTID_MOUSEDOWN,
        core::ptr::addr_of_mut!(v),
    );
}

unsafe extern "system" fn HTMLElement_get_onmousedown(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_onmousedown\0" as *const u8 as *const ::core::ffi::c_char,
            1027 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_MOUSEDOWN, p);
}
unsafe extern "system" fn HTMLElement_put_onmouseup(iface: *mut IHTMLElement, v: VARIANT) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return set_node_event(&mut (*This).node, EVENTID_MOUSEUP, &mut v);
}

unsafe extern "system" fn HTMLElement_get_onmouseup(
    mut iface: *mut IHTMLElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_onmouseup\0" as *const u8 as *const ::core::ffi::c_char,
            1045 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_MOUSEUP, p);
}

unsafe extern "system" fn HTMLElement_get_document(iface: *mut IHTMLElement, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_document\0" as *const u8 as *const ::core::ffi::c_char,
            1054 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    if (*(*This).node.vtbl).get_document.is_some() {
        return (*(*This).node.vtbl)
            .get_document
            .expect("non-null function pointer")(&raw mut (*This).node, p);
    }
    *p = &raw mut (*(*This).node.doc).basedoc.IHTMLDocument2_iface as *mut IDispatch;
    IDispatch_AddRef(*p);
    return S_OK;
}

unsafe extern "system" fn HTMLElement_put_title(iface: *mut IHTMLElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut title_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nselem.is_null() {
        let mut var: *mut VARIANT = core::ptr::null_mut::<VARIANT>();
        let mut hres: HRESULT = 0;

        hres = dispex_get_dprop_ref(
            core::ptr::addr_of_mut!((*This).node.event_target.dispex),
            core::ptr::addr_of!(titleW) as *const WCHAR,
            TRUE,
            core::ptr::addr_of_mut!(var),
        );
        if hres < 0 {
            return hres;
        }

        VariantClear(var);
        (*var).n1.n2.vt = VT_BSTR as VARTYPE;
        (*var).n1.n2.n3.bstrVal = if !v.is_null() {
            SysAllocString(v as *const OLECHAR)
        } else {
            core::ptr::null_mut::<OLECHAR>()
        };
        return S_OK;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(title_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLElement_SetTitle((*This).nselem, core::ptr::addr_of_mut!(title_str));
    nsAString_Finish(core::ptr::addr_of_mut!(title_str));
    if NS_FAILED(nsres) {
        ERR!("SetTitle failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElement_get_title(iface: *mut IHTMLElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut title_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nselem.is_null() {
        let mut var: *mut VARIANT = core::ptr::null_mut();
        let mut hres: HRESULT = 0;

        hres = dispex_get_dprop_ref(
            core::ptr::addr_of_mut!((*This).node.event_target.dispex),
            titleW.as_ptr(),
            FALSE,
            core::ptr::addr_of_mut!(var),
        );
        if hres == DISP_E_UNKNOWNNAME {
            *p = core::ptr::null_mut();
        } else if V_VT(var) != VT_BSTR {
            return E_FAIL;
        } else {
            *p = if !V_BSTR(var).is_null() {
                SysAllocString(V_BSTR(var))
            } else {
                core::ptr::null_mut()
            };
        }

        return S_OK;
    }

    nsAString_Init(core::ptr::addr_of_mut!(title_str), core::ptr::null());
    nsres = nsIDOMHTMLElement_GetTitle((*This).nselem, core::ptr::addr_of_mut!(title_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(title_str), p);
}

unsafe extern "system" fn HTMLElement_put_language(iface: *mut IHTMLElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_language\0" as *const u8 as *const ::core::ffi::c_char,
            1136 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return elem_string_attr_setter(
        This,
        &raw const languageW as *const WCHAR,
        v as *const WCHAR,
    );
}

unsafe extern "system" fn HTMLElement_get_language(
    mut iface: *mut IHTMLElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_language\0" as *const u8 as *const ::core::ffi::c_char,
            1145 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return elem_string_attr_getter(This, &raw const languageW as *const WCHAR, TRUE, p);
}

unsafe extern "system" fn HTMLElement_put_onselectstart(iface: *mut IHTMLElement, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return set_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_SELECTSTART, core::ptr::addr_of_mut!(v));
}
unsafe extern "system" fn HTMLElement_get_onselectstart(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_SELECTSTART, p);
}

unsafe extern "system" fn HTMLElement_scrollIntoView(iface: *mut IHTMLElement, mut varargStart: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut start: cpp_bool = TRUE;
    let mut nsres: nsresult;

    match V_VT(core::ptr::addr_of_mut!(varargStart)) {
        VT_EMPTY | VT_ERROR => {
        }
        VT_BOOL => {
            start = (V_BOOL(core::ptr::addr_of_mut!(varargStart)) != VARIANT_FALSE) as cpp_bool;
        }
        _ => {
            FIXME!("Unsupported argument %s\n", debugstr_variant(core::ptr::addr_of_mut!(varargStart)));
        }
    }

    if (*This).nselem.is_null() {
        return E_NOTIMPL;
    }

    nsres = nsIDOMHTMLElement_ScrollIntoView((*This).nselem, start, 1);
    assert(nsres == NS_OK);

    return S_OK;
}

unsafe extern "system" fn HTMLElement_contains(
    iface: *mut IHTMLElement,
    pChild: *mut IHTMLElement,
    pfResult: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut result: cpp_bool = FALSE;

    TRACE!("(%p)->(%p %p)\n", This, pChild, pfResult);

    if !pChild.is_null() {
        let mut child: *mut HTMLElement = core::ptr::null_mut();
        let mut nsres: nsresult;

        child = unsafe_impl_from_IHTMLElement(pChild);
        if child.is_null() {
            ERR!("not our element\n");
            return E_FAIL;
        }

        nsres = nsIDOMNode_Contains(
            (*This).node.nsnode,
            (*child).node.nsnode,
            core::ptr::addr_of_mut!(result),
        );
        assert(nsres == NS_OK);
    }

    *pfResult = if result { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLElement_get_sourceIndex(iface: *mut IHTMLElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_sourceIndex\0" as *const u8 as *const ::core::ffi::c_char,
            1228 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_elem_source_index(This, p);
}
unsafe extern "system" fn HTMLElement_get_recordNumber(
    mut iface: *mut IHTMLElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_recordNumber\0" as *const u8 as *const ::core::ffi::c_char,
            1236 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement_put_lang(mut iface: *mut IHTMLElement, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement_put_lang\0" as *const u8 as *const i8,
            1243 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_lang(iface: *mut IHTMLElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_lang\0" as *const u8 as *const ::core::ffi::c_char,
            1250 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_offsetLeft(iface: *mut IHTMLElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLElement_GetOffsetLeft((*This).nselem, p);
    if NS_FAILED(nsres) {
        ERR!("GetOffsetLeft failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElement_get_offsetTop(
    mut iface: *mut IHTMLElement,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut nsres: nsresult = 0;
    nsres = nsIDOMHTMLElement_GetOffsetTop((*This).nselem, p);
    if NS_FAILED(nsres) {
        ERR!("GetOffsetTop failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLElement_get_offsetWidth(iface: *mut IHTMLElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLElement_GetOffsetWidth((*This).nselem, p);
    if NS_FAILED(nsres) {
        ERR!("GetOffsetWidth failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElement_get_offsetHeight(iface: *mut IHTMLElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLElement_GetOffsetHeight((*This).nselem, p);
    if NS_FAILED(nsres) {
        ERR!("GetOffsetHeight failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLElement_get_offsetParent(iface: *mut IHTMLElement, p: *mut *mut IHTMLElement) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut nsparent: *mut nsIDOMElement = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsres = nsIDOMHTMLElement_GetOffsetParent((*This).nselem, &mut nsparent);
    if NS_FAILED(nsres) {
        ERR!("GetOffsetParent failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !nsparent.is_null() {
        let mut node: *mut HTMLDOMNode;

        hres = get_node((*This).node.doc, nsparent as *mut nsIDOMNode, TRUE, &mut node);
        nsIDOMElement_Release(nsparent);
        if hres < 0 {
            return hres;
        }

        hres = IHTMLDOMNode_QueryInterface(&raw mut (*node).IHTMLDOMNode_iface, &raw const IID_IHTMLElement, p as *mut *mut core::ffi::c_void);
        node_release(node);
    } else {
        *p = core::ptr::null_mut();
        hres = S_OK;
    }

    return hres;
}

unsafe extern "system" fn HTMLElement_put_innerHTML(
    mut iface: *mut IHTMLElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut html_str: nsAString = core::mem::zeroed();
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
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_innerHTML\0" as *const u8 as *const ::core::ffi::c_char,
            1357 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    if (*This).nselem.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlelem.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLElement_put_innerHTML\0" as *const u8
                    as *const ::core::ffi::c_char,
                1360 as ::core::ffi::c_int,
                b"NULL nselem\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_NOTIMPL;
    }
    nsAString_InitDepend(core::ptr::addr_of_mut!(html_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLElement_SetInnerHTML((*This).nselem, core::ptr::addr_of_mut!(html_str));
    nsAString_Finish(core::ptr::addr_of_mut!(html_str));
    if NS_FAILED(nsres) {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/htmlelem.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLElement_put_innerHTML\0" as *const u8
                    as *const ::core::ffi::c_char,
                1368 as ::core::ffi::c_int,
                b"SetInnerHtml failed %08x\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                nsres,
            );
        }
        return E_FAIL;
    }
    return S_OK;
}
unsafe extern "system" fn HTMLElement_get_innerHTML(iface: *mut IHTMLElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut html_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if (*This).nselem.is_null() {
        return E_NOTIMPL;
    }

    nsAString_Init(&raw mut html_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLElement_GetInnerHTML((*This).nselem, &raw mut html_str);
    return return_nsstr(nsres, &raw mut html_str, p);
}

unsafe extern "system" fn HTMLElement_put_innerText(iface: *mut IHTMLElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut nschild: *mut nsIDOMNode = core::ptr::null_mut();
    let mut tmp: *mut nsIDOMNode = core::ptr::null_mut();
    let mut text_node: *mut nsIDOMText = core::ptr::null_mut();
    let mut text_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    while 1 != 0 {
        nsres = nsIDOMHTMLElement_GetLastChild((*This).nselem, core::ptr::addr_of_mut!(nschild));
        if NS_FAILED(nsres) != 0 {
            ERR!("GetLastChild failed: %08x\n", nsres);
            return E_FAIL;
        }
        if nschild.is_null() {
            break;
        }

        nsres = nsIDOMHTMLElement_RemoveChild((*This).nselem, nschild, core::ptr::addr_of_mut!(tmp));
        nsIDOMNode_Release(nschild);
        if NS_FAILED(nsres) != 0 {
            ERR!("RemoveChild failed: %08x\n", nsres);
            return E_FAIL;
        }
        nsIDOMNode_Release(tmp);
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(text_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLDocument_CreateTextNode(
        (*(*This).node.doc).nsdoc,
        core::ptr::addr_of_mut!(text_str),
        core::ptr::addr_of_mut!(text_node),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(text_str));
    if NS_FAILED(nsres) != 0 {
        ERR!("CreateTextNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMHTMLElement_AppendChild(
        (*This).nselem,
        text_node as *mut nsIDOMNode,
        core::ptr::addr_of_mut!(tmp),
    );
    if NS_FAILED(nsres) != 0 {
        ERR!("AppendChild failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsIDOMNode_Release(tmp);
    return S_OK;
}

unsafe extern "system" fn HTMLElement_get_innerText(iface: *mut IHTMLElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return get_node_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn HTMLElement_put_outerHTML(iface: *mut IHTMLElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return replace_node_by_html((*(*This).node.doc).nsdoc, (*This).node.nsnode, v as *const WCHAR);
}

unsafe extern "system" fn HTMLElement_get_outerHTML(iface: *mut IHTMLElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut html_str: nsAString = core::mem::zeroed();
    let mut hres: HRESULT;

    WARN!("(%p)->(%p) semi-stub\n", This, p);

    nsAString_Init(core::ptr::addr_of_mut!(html_str), core::ptr::null_mut());
    hres = nsnode_to_nsstring((*This).node.nsnode, core::ptr::addr_of_mut!(html_str));
    if hres >= 0 {
        let mut html: *const PRUnichar = core::ptr::null();

        nsAString_GetData(core::ptr::addr_of_mut!(html_str), core::ptr::addr_of_mut!(html));
        *p = SysAllocString(html);
        if (*p).is_null() {
            hres = E_OUTOFMEMORY;
        }
    }

    nsAString_Finish(core::ptr::addr_of_mut!(html_str));

    return hres;
}
unsafe extern "system" fn HTMLElement_put_outerText(
    mut iface: *mut IHTMLElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement_put_outerText\0" as *const u8 as *const i8,
            1485 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_outerText(
    iface: *mut IHTMLElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int)
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_outerText\0" as *const u8 as *const ::core::ffi::c_char,
            1492 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn insert_adjacent_node(This: *mut HTMLElement, where_0: *const WCHAR, nsnode: *mut nsIDOMNode, ret_node: *mut *mut HTMLDOMNode) -> HRESULT {
    let mut ret_nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;

    static beforebeginW: [u16; 12] = [
    0x0062u16, 0x0065, 0x0066, 0x006F, 0x0072, 0x0065, 0x0062, 0x0065, 0x0067, 0x0069,
    0x006E, 0x0000,
];
    static afterbeginW: [u16; 11] = [
    0x0061u16, 0x0066, 0x0074, 0x0065, 0x0072, 0x0062, 0x0065, 0x0067, 0x0069, 0x006E,
    0x0000,
];
    static beforeendW: [u16; 10] = [0x0062u16, 0x0065, 0x0066, 0x006F, 0x0072, 0x0065, 0x0065, 0x006E, 0x0064, 0x0000];
    static afterendW: [u16; 9] = [0x0061u16, 0x0066, 0x0074, 0x0065, 0x0072, 0x0065, 0x006E, 0x0064, 0x0000];

    if strcmpiW(where_0, beforebeginW.as_ptr()) == 0 {
        let mut parent: *mut nsIDOMNode = core::ptr::null_mut();

        nsres = nsIDOMNode_GetParentNode((*This).node.nsnode, &raw mut parent);
        if NS_FAILED(nsres) {
            return E_FAIL;
        }

        if parent.is_null() {
            return E_INVALIDARG;
        }

        nsres = nsIDOMNode_InsertBefore(parent, nsnode, (*This).node.nsnode, &raw mut ret_nsnode);
        nsIDOMNode_Release(parent);
    } else if strcmpiW(where_0, afterbeginW.as_ptr()) == 0 {
        let mut first_child: *mut nsIDOMNode = core::ptr::null_mut();

        nsres = nsIDOMNode_GetFirstChild((*This).node.nsnode, &raw mut first_child);
        if NS_FAILED(nsres) {
            return E_FAIL;
        }

        nsres = nsIDOMNode_InsertBefore((*This).node.nsnode, nsnode, first_child, &raw mut ret_nsnode);
        if NS_FAILED(nsres) {
            return E_FAIL;
        }

        if !first_child.is_null() {
            nsIDOMNode_Release(first_child);
        }
    } else if strcmpiW(where_0, beforeendW.as_ptr()) == 0 {
        nsres = nsIDOMNode_AppendChild((*This).node.nsnode, nsnode, &raw mut ret_nsnode);
    } else if strcmpiW(where_0, afterendW.as_ptr()) == 0 {
        let mut next_sibling: *mut nsIDOMNode = core::ptr::null_mut();
        let mut parent: *mut nsIDOMNode = core::ptr::null_mut();

        nsres = nsIDOMNode_GetParentNode((*This).node.nsnode, &raw mut parent);
        if NS_FAILED(nsres) {
            return E_FAIL;
        }
        if parent.is_null() {
            return E_INVALIDARG;
        }

        nsres = nsIDOMNode_GetNextSibling((*This).node.nsnode, &raw mut next_sibling);
        if NS_SUCCEEDED(nsres) {
            if !next_sibling.is_null() {
                nsres = nsIDOMNode_InsertBefore(parent, nsnode, next_sibling, &raw mut ret_nsnode);
                nsIDOMNode_Release(next_sibling);
            } else {
                nsres = nsIDOMNode_AppendChild(parent, nsnode, &raw mut ret_nsnode);
            }
        }

        nsIDOMNode_Release(parent);
    } else {
        ERR!("invalid where: %s\n", debugstr_w(where_0));
        return E_INVALIDARG;
    }

    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    if !ret_node.is_null() {
        hres = get_node((*This).node.doc, ret_nsnode, TRUE, ret_node);
    }
    nsIDOMNode_Release(ret_nsnode);
    return hres;
}

unsafe extern "system" fn HTMLElement_insertAdjacentHTML(
    iface: *mut IHTMLElement,
    where_: BSTR,
    html: BSTR,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut range: *mut nsIDOMRange = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut ns_html: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hr: HRESULT = 0;

    if (*(*This).node.doc).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_CreateRange(
        (*(*This).node.doc).nsdoc,
        core::ptr::addr_of_mut!(range),
    );
    if NS_FAILED(nsres) {
        ERR!("CreateRange failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsIDOMRange_SetStartBefore(range, (*This).node.nsnode);

    nsAString_InitDepend(
        core::ptr::addr_of_mut!(ns_html),
        html as *const PRUnichar,
    );
    nsres = nsIDOMRange_CreateContextualFragment(
        range,
        core::ptr::addr_of_mut!(ns_html),
        core::ptr::addr_of_mut!(nsnode) as *mut *mut nsIDOMDocumentFragment,
    );
    nsAString_Finish(core::ptr::addr_of_mut!(ns_html));
    nsIDOMRange_Release(range);

    if NS_FAILED(nsres) || nsnode.is_null() {
        ERR!("CreateTextNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    hr = insert_adjacent_node(
        This,
        where_ as *const WCHAR,
        nsnode,
        core::ptr::null_mut(),
    );
    nsIDOMNode_Release(nsnode);
    return hr;
}

unsafe extern "system" fn HTMLElement_insertAdjacentText(
    iface: *mut IHTMLElement,
    where_0: BSTR,
    text: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut ns_text: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hr: HRESULT = 0;

    if (*(*This).node.doc).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(ns_text), text);
    nsres = nsIDOMHTMLDocument_CreateTextNode(
        (*(*This).node.doc).nsdoc,
        core::ptr::addr_of_mut!(ns_text),
        core::ptr::addr_of_mut!(nsnode) as *mut *mut nsIDOMText,
    );
    nsAString_Finish(core::ptr::addr_of_mut!(ns_text));

    if NS_FAILED(nsres) != 0 || nsnode.is_null() {
        ERR!("CreateTextNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    hr = insert_adjacent_node(
        This,
        where_0,
        nsnode,
        core::ptr::null_mut::<*mut HTMLDOMNode>(),
    );
    nsIDOMNode_Release(nsnode);

    return hr;
}

unsafe extern "system" fn HTMLElement_get_parentTextEdit(iface: *mut IHTMLElement, p: *mut *mut IHTMLElement) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const i8,
            b"HTMLElement_get_parentTextEdit\0".as_ptr() as *const i8,
            1646 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement_get_isTextEdit(
    iface: *mut IHTMLElement,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    *p = (if (*(*This).node.vtbl).is_text_edit.is_some()
        && (*(*This).node.vtbl)
            .is_text_edit
            .expect("non-null function pointer")(core::ptr::addr_of_mut!((*This).node))
            != 0
    {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    }) as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "system" fn HTMLElement_click(iface: *mut IHTMLElement) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    return call_fire_event(core::ptr::addr_of_mut!((*This).node), EVENTID_CLICK);
}
unsafe extern "system" fn HTMLElement_get_filters(
    mut iface: *mut IHTMLElement,
    mut p: *mut *mut IHTMLFiltersCollection,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_filters\0" as *const u8 as *const ::core::ffi::c_char,
            1674 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    *p = HTMLFiltersCollection_Create();
    return S_OK;
}
unsafe extern "system" fn HTMLElement_put_ondragstart(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement_put_ondragstart\0" as *const u8 as *const i8,
            1687 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_ondragstart(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_toString(iface: *mut IHTMLElement, String: *mut BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_put_onbeforeupdate(iface: *mut IHTMLElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const core::ffi::c_char,
            b"HTMLElement_put_onbeforeupdate\0".as_ptr() as *const core::ffi::c_char,
            1708 as core::ffi::c_int,
            b"(%p)->(%s)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_onbeforeupdate(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0" as *const u8 as *const core::ffi::c_char,
            b"HTMLElement_get_onbeforeupdate\0" as *const u8 as *const core::ffi::c_char,
            1715 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement_put_onafterupdate(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onafterupdate\0" as *const u8 as *const ::core::ffi::c_char,
            1722 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement_get_onafterupdate(
    iface: *mut IHTMLElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                .as_ptr() as *const i8,
            b"HTMLElement_get_onafterupdate\0".as_ptr() as *const i8,
            1729i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_put_onerrorupdate(
    iface: *mut IHTMLElement,
    v: VARIANT,
) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_FIXME as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLElement_put_onerrorupdate\0" as *const u8 as *const core::ffi::c_char,
            1736 as core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_onerrorupdate(
    mut iface: *mut IHTMLElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_onerrorupdate\0" as *const u8 as *const ::core::ffi::c_char,
            1743 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_put_onrowexit(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onrowexit\0" as *const u8 as *const ::core::ffi::c_char,
            1750 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_onrowexit(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement_put_onrowenter(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onrowenter\0" as *const u8 as *const ::core::ffi::c_char,
            1764 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_onrowenter(
    iface: *mut IHTMLElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement_get_onrowenter\0" as *const u8 as *const i8,
            1771i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_put_ondatasetchanged(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_ondatasetchanged\0" as *const u8 as *const ::core::ffi::c_char,
            1778 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_ondatasetchanged(
    iface: *mut IHTMLElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_ondatasetchanged\0" as *const u8 as *const ::core::ffi::c_char,
            1785 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_put_ondataavailable(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_ondataavailable\0" as *const u8 as *const ::core::ffi::c_char,
            1793 as ::core::ffi::c_int,
            b"(%p)->(%s) semi-stub\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(
        &raw mut (*This).node,
        EVENTID_DATAAVAILABLE,
        &raw mut v,
    );
}

unsafe extern "system" fn HTMLElement_get_ondataavailable(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_get_ondataavailable\0" as *const u8 as *const ::core::ffi::c_char,
            1802 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_DATAAVAILABLE, p);
}
unsafe extern "system" fn HTMLElement_put_ondatasetcomplete(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_ondatasetcomplete\0" as *const u8 as *const ::core::ffi::c_char,
            1810 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_ondatasetcomplete(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_put_onfilterchange(
    mut iface: *mut IHTMLElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement_put_onfilterchange\0" as *const u8 as *const ::core::ffi::c_char,
            1824 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement_get_onfilterchange(iface: *mut IHTMLElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement_get_children(iface: *mut IHTMLElement, p: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement(iface);
    let mut nsnode_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMNode_GetChildNodes((*This).node.nsnode, core::ptr::addr_of_mut!(nsnode_list));
    if NS_FAILED(nsres) {
        ERR!("GetChildNodes failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = create_collection_from_nodelist((*This).node.doc, nsnode_list) as *mut IDispatch;

    nsIDOMNodeList_Release(nsnode_list);
    return S_OK;
}

unsafe extern "system" fn HTMLElement_get_all(iface: *mut IHTMLElement, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement(iface);

    *p = create_all_collection(core::ptr::addr_of_mut!((*This).node), FALSE) as *mut IDispatch;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IHTMLElement(iface: *mut IHTMLElement) -> *mut HTMLElement {
    return if (*iface).lpVtbl == core::ptr::addr_of!(HTMLElementVtbl) {
        impl_from_IHTMLElement(iface)
    } else {
        core::ptr::null_mut()
    };
}

unsafe extern "C" fn impl_from_IHTMLElement2(
    iface: *mut IHTMLElement2,
) -> *mut HTMLElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElement, IHTMLElement2_iface)) as *mut HTMLElement
}

unsafe extern "system" fn HTMLElement2_QueryInterface(iface: *mut IHTMLElement2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return IHTMLElement_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLElement_iface), riid, ppv);
}

unsafe extern "system" fn HTMLElement2_AddRef(iface: *mut IHTMLElement2) -> ULONG {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return IHTMLElement_AddRef(core::ptr::addr_of_mut!((*This).IHTMLElement_iface));
}
unsafe extern "system" fn HTMLElement2_Release(iface: *mut IHTMLElement2) -> ULONG {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return IHTMLElement_Release(core::ptr::addr_of_mut!((*This).IHTMLElement_iface));
}

unsafe extern "system" fn HTMLElement2_GetTypeInfoCount(
    iface: *mut IHTMLElement2,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return IDispatchEx_GetTypeInfoCount(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        pctinfo,
    );
}
unsafe extern "system" fn HTMLElement2_GetTypeInfo(iface: *mut IHTMLElement2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return IDispatchEx_GetTypeInfo(&raw mut (*This).node.event_target.dispex.IDispatchEx_iface, iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLElement2_GetIDsOfNames(
    iface: *mut IHTMLElement2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLElement2_Invoke(
    iface: *mut IHTMLElement2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This).node.event_target.dispex.IDispatchEx_iface,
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

unsafe extern "system" fn HTMLElement2_get_scopeName(iface: *mut IHTMLElement2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0" as *const u8 as *const i8,
            b"HTMLElement2_get_scopeName\0" as *const u8 as *const i8,
            2025 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_setCapture(
    mut iface: *mut IHTMLElement2,
    mut containerCapture: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_setCapture\0" as *const u8 as *const ::core::ffi::c_char,
            2032 as ::core::ffi::c_int,
            b"(%p)->(%x)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            containerCapture as ::core::ffi::c_int,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_releaseCapture(iface: *mut IHTMLElement2) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_onlosecapture(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onlosecapture\0" as *const u8 as *const ::core::ffi::c_char,
            2046 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_onlosecapture(
    mut iface: *mut IHTMLElement2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_onlosecapture\0" as *const u8 as *const ::core::ffi::c_char,
            2053 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_componentFromPoint(
    iface: *mut IHTMLElement2,
    x: LONG,
    y: LONG,
    component: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_doScroll(iface: *mut IHTMLElement2, component: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);

    if (*(*(*This).node.doc)).content_ready == 0
        || (*(*(*This).node.doc).basedoc.doc_obj).in_place_active == 0
    {
        return E_PENDING;
    }

    WARN!("stub\n");
    return S_OK;
}

unsafe extern "system" fn HTMLElement2_put_onscroll(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement2_put_onscroll\0" as *const u8 as *const i8,
            2082i32,
            b"(%p)->()\n\0" as *const u8 as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_onscroll(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let _ = p;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_ondrag(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);

    return set_node_event(&raw mut (*This).node, EVENTID_DRAG, &raw mut v);
}

unsafe extern "system" fn HTMLElement2_get_ondrag(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_DRAG, p);
}

unsafe extern "system" fn HTMLElement2_put_ondragend(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_ondragend\0" as *const u8 as *const ::core::ffi::c_char,
            2114 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_ondragend(
    iface: *mut IHTMLElement2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement2_get_ondragend\0" as *const u8 as *const i8,
            2121i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_ondragenter(
    iface: *mut IHTMLElement2,
    v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLElement2_put_ondragenter\0" as *const u8 as *const core::ffi::c_char,
            2128 as core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_ondragenter(mut iface: *mut IHTMLElement2, mut p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0" as *const u8 as *const i8,
            b"HTMLElement2_get_ondragenter\0" as *const u8 as *const i8,
            2135 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_ondragover(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let _ = v;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_ondragover(
    iface: *mut IHTMLElement2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_ondragover\0" as *const u8 as *const ::core::ffi::c_char,
            2149 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_ondragleave(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_ondragleave(
    iface: *mut IHTMLElement2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_ondragleave\0" as *const u8 as *const ::core::ffi::c_char,
            2163 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_ondrop(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_ondrop\0" as *const u8 as *const ::core::ffi::c_char,
            2170 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_ondrop(
    mut iface: *mut IHTMLElement2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_ondrop\0" as *const u8 as *const ::core::ffi::c_char,
            2177 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_onbeforecut(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onbeforecut\0" as *const u8 as *const ::core::ffi::c_char,
            2184 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_onbeforecut(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_oncut(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_oncut\0" as *const u8 as *const ::core::ffi::c_char,
            2198 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_oncut(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_onbeforecopy(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onbeforecopy\0" as *const u8 as *const ::core::ffi::c_char,
            2212 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_onbeforecopy(
    mut iface: *mut IHTMLElement2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_onbeforecopy\0" as *const u8 as *const ::core::ffi::c_char,
            2219 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_oncopy(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_oncopy\0" as *const u8 as *const ::core::ffi::c_char,
            2226 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_oncopy(
    mut iface: *mut IHTMLElement2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_oncopy\0" as *const u8 as *const ::core::ffi::c_char,
            2233 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_onbeforepaste(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onbeforepaste\0" as *const u8 as *const ::core::ffi::c_char,
            2240 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_onbeforepaste(
    mut iface: *mut IHTMLElement2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_onbeforepaste\0" as *const u8 as *const ::core::ffi::c_char,
            2247 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_onpaste(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onpaste\0" as *const u8 as *const ::core::ffi::c_char,
            2255 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(&raw mut (*This).node, EVENTID_PASTE, &raw mut v);
}

unsafe extern "system" fn HTMLElement2_get_onpaste(
    mut iface: *mut IHTMLElement2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_onpaste\0" as *const u8 as *const ::core::ffi::c_char,
            2264 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_node_event(&raw mut (*This).node, EVENTID_PASTE, p);
}

unsafe extern "system" fn HTMLElement2_get_currentStyle(
    mut iface: *mut IHTMLElement2,
    mut p: *mut *mut IHTMLCurrentStyle,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLElement2_get_currentStyle\0" as *const u8 as *const core::ffi::c_char,
            2273 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return HTMLCurrentStyle_Create(This, p);
}

unsafe extern "system" fn HTMLElement2_put_onpropertychange(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_onpropertychange(
    iface: *mut IHTMLElement2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_getClientRects(iface: *mut IHTMLElement2, pRectCol: *mut *mut IHTMLRectCollection) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    FIXME!("(%p)->(%p)\n", This, pRectCol);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_getBoundingClientRect(
    iface: *mut IHTMLElement2,
    pRect: *mut *mut IHTMLRect,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsrect: *mut nsIDOMClientRect = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIDOMHTMLElement_GetBoundingClientRect((*This).nselem, &mut nsrect);
    if NS_FAILED(nsres) || nsrect.is_null() {
        ERR!("GetBoindingClientRect failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = create_html_rect(nsrect, pRect);

    nsIDOMClientRect_Release(nsrect);
    return hres;
}

unsafe extern "system" fn HTMLElement2_setExpression(
    iface: *mut IHTMLElement2,
    propname: BSTR,
    expression: BSTR,
    language: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_setExpression\0" as *const u8 as *const ::core::ffi::c_char,
            2325 as ::core::ffi::c_int,
            b"(%p)->(%s %s %s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(propname as *const WCHAR),
            debugstr_w(expression as *const WCHAR),
            debugstr_w(language as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_getExpression(
    mut iface: *mut IHTMLElement2,
    mut propname: BSTR,
    mut expression: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement2_getExpression\0" as *const u8 as *const i8,
            2333 as i32,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(propname as *const WCHAR),
            expression,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_removeExpression(
    mut iface: *mut IHTMLElement2,
    mut propname: BSTR,
    mut pfSuccess: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_removeExpression\0" as *const u8 as *const ::core::ffi::c_char,
            2341 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(propname as *const WCHAR),
            pfSuccess,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_tabIndex(iface: *mut IHTMLElement2, v: ::core::ffi::c_short) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%d)\n", This, v as i32);
    nsres = nsIDOMHTMLElement_SetTabIndex((*This).nselem, v as LONG);
    if NS_FAILED(nsres) {
        ERR!("GetTabIndex failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElement2_get_tabIndex(iface: *mut IHTMLElement2, p: *mut core::ffi::c_short) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut index: LONG = 0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLElement_GetTabIndex((*This).nselem, core::ptr::addr_of_mut!(index));
    if NS_FAILED(nsres) {
        ERR!("GetTabIndex failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = index as core::ffi::c_short;
    return S_OK;
}

unsafe extern "system" fn HTMLElement2_focus(iface: *mut IHTMLElement2) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let nsres: nsresult;

    nsres = nsIDOMHTMLElement_Focus((*This).nselem);
    if NS_FAILED(nsres) {
        ERR!("Focus failed: %08x\n", nsres);
    }

    return S_OK;
}
unsafe extern "system" fn HTMLElement2_put_accessKey(mut iface: *mut IHTMLElement2, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut var: VARIANT = core::mem::zeroed();
    static mut accessKeyW: [WCHAR; 10] = [0x0061u16, 0x0063, 0x0063, 0x0065, 0x0073, 0x0073, 0x004B, 0x0065, 0x0079, 0x0000];
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_accessKey\0" as *const u8 as *const ::core::ffi::c_char,
            2398 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    var.n1.n2.vt = VT_BSTR as VARTYPE;
    var.n1.n2.n3.bstrVal = v;
    return IHTMLElement_setAttribute(
        &raw mut (*This).IHTMLElement_iface,
        core::ptr::addr_of_mut!(accessKeyW) as LPCWSTR,
        var,
        0 as LONG,
    );
}

unsafe extern "system" fn HTMLElement2_get_accessKey(iface: *mut IHTMLElement2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_onblur(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onblur\0" as *const u8 as *const ::core::ffi::c_char,
            2416 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(&raw mut (*This).node, EVENTID_BLUR, &raw mut v);
}

unsafe extern "system" fn HTMLElement2_get_onblur(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_BLUR, p);
}

unsafe extern "system" fn HTMLElement2_put_onfocus(iface: *mut IHTMLElement2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return set_node_event(&raw mut (*This).node, EVENTID_FOCUS, &raw mut v);
}
unsafe extern "system" fn HTMLElement2_get_onfocus(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_onfocus\0" as *const u8 as *const ::core::ffi::c_char,
            2443 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_node_event(
        core::ptr::addr_of_mut!((*This).node),
        EVENTID_FOCUS,
        p,
    );
}

unsafe extern "system" fn HTMLElement2_put_onresize(iface: *mut IHTMLElement2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onresize\0" as *const u8 as *const ::core::ffi::c_char,
            2451 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_onresize(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0" as *const u8 as *const i8,
            b"HTMLElement2_get_onresize\0" as *const u8 as *const i8,
            2458i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_blur(iface: *mut IHTMLElement2) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLElement_Blur((*This).nselem);
    if NS_FAILED(nsres) {
        ERR!("Blur failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElement2_addFilter(iface: *mut IHTMLElement2, pUnk: *mut IUnknown) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_removeFilter(iface: *mut IHTMLElement2, pUnk: *mut IUnknown) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_clientHeight(iface: *mut IHTMLElement2, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLElement_GetClientHeight((*This).nselem, p);
    assert(nsres == NS_OK);
    return S_OK;
}

unsafe extern "system" fn HTMLElement2_get_clientWidth(iface: *mut IHTMLElement2, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLElement_GetClientWidth((*This).nselem, p);
    assert(nsres == NS_OK);
    return S_OK;
}

unsafe extern "system" fn HTMLElement2_get_clientTop(
    iface: *mut IHTMLElement2,
    p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLElement_GetClientTop((*This).nselem, p);
    assert(nsres == NS_OK);

    return S_OK;
}

unsafe extern "system" fn HTMLElement2_get_clientLeft(iface: *mut IHTMLElement2, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLElement_GetClientLeft((*This).nselem, p);
    assert(nsres == NS_OK);

    return S_OK;
}
unsafe extern "system" fn HTMLElement2_attachEvent(
    mut iface: *mut IHTMLElement2,
    mut event: BSTR,
    mut pDisp: *mut IDispatch,
    mut pfResult: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_attachEvent\0" as *const u8 as *const ::core::ffi::c_char,
            2549 as ::core::ffi::c_int,
            b"(%p)->(%s %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(event as *const WCHAR),
            pDisp,
            pfResult,
        );
    }
    return attach_event(&raw mut (*This).node.event_target, event, pDisp, pfResult);
}

unsafe extern "system" fn HTMLElement2_detachEvent(
    iface: *mut IHTMLElement2,
    event: BSTR,
    pDisp: *mut IDispatch,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_detachEvent\0" as *const u8 as *const ::core::ffi::c_char,
            2558 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(event as *const WCHAR),
            pDisp,
        );
    }
    return detach_event(core::ptr::addr_of_mut!((*This).node.event_target), event, pDisp);
}
unsafe extern "system" fn HTMLElement2_get_readyState(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut str: BSTR;

    if !(*(*This).node.vtbl).get_readystate.is_none() {
        let mut hres: HRESULT;

        hres = (*(*This).node.vtbl).get_readystate.expect("non-null function pointer")(&mut (*This).node, &mut str);
        if ((hres) < 0) {
            return hres;
        }
    } else {
        static completeW: [u16; 9] = [0x0063u16, 0x006F, 0x006D, 0x0070, 0x006C, 0x0065, 0x0074, 0x0065, 0x0000];

        str = SysAllocString(completeW.as_ptr());
        if str.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    V_VT!(p) = VT_BSTR;
    V_BSTR!(p) = str;
    return S_OK;
}
unsafe extern "system" fn HTMLElement2_put_onreadystatechange(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onreadystatechange\0" as *const u8 as *const ::core::ffi::c_char,
            2593 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(
        &raw mut (*This).node,
        EVENTID_READYSTATECHANGE,
        &raw mut v,
    );
}

unsafe extern "system" fn HTMLElement2_get_onreadystatechange(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_READYSTATECHANGE, p);
}

unsafe extern "system" fn HTMLElement2_put_onrowsdelete(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onrowsdelete\0" as *const u8 as *const ::core::ffi::c_char,
            2610 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_onrowsdelete(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let _ = p;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_onrowsinserted(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const i8,
            b"HTMLElement2_put_onrowsinserted\0".as_ptr() as *const i8,
            2624i32,
            b"(%p)->()\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_onrowsinserted(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_put_oncellchange(
    mut iface: *mut IHTMLElement2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_oncellchange\0" as *const u8 as *const ::core::ffi::c_char,
            2638 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_oncellchange(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const i8,
            b"HTMLElement2_get_oncellchange\0".as_ptr() as *const i8,
            2645 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_dir(iface: *mut IHTMLElement2, v: BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if (*This).nselem.is_null() {
        return S_OK;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as LPCWSTR);
    nsres = nsIDOMHTMLElement_SetDir((*This).nselem, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    if NS_FAILED(nsres) {
        ERR!("SetDir failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElement2_get_dir(iface: *mut IHTMLElement2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut dir_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).nselem.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    nsAString_Init(core::ptr::addr_of_mut!(dir_str), core::ptr::null());
    nsres = nsIDOMHTMLElement_GetDir((*This).nselem, core::ptr::addr_of_mut!(dir_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(dir_str), p);
}

unsafe extern "system" fn HTMLElement2_createControlRange(iface: *mut IHTMLElement2, range: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_scrollHeight(iface: *mut IHTMLElement2, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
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
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_scrollHeight\0" as *const u8 as *const ::core::ffi::c_char,
            2703 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsres = nsIDOMHTMLElement_GetScrollHeight((*This).nselem, p);
    assert!(nsres == NS_OK);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_0,
            __dbch_0,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_scrollHeight\0" as *const u8 as *const ::core::ffi::c_char,
            2708 as ::core::ffi::c_int,
            b"*p = %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *p,
        );
    }
    return S_OK;
}

unsafe extern "system" fn HTMLElement2_get_scrollWidth(
    iface: *mut IHTMLElement2,
    p: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement2_get_scrollWidth\0" as *const u8 as *const i8,
            2717i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    nsres = nsIDOMHTMLElement_GetScrollWidth((*This).nselem, p);
    assert(nsres == NS_OK);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_0,
            __dbch_0,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement2_get_scrollWidth\0" as *const u8 as *const i8,
            2722i32,
            b"*p = %d\n\0" as *const u8 as *const i8,
            *p,
        );
    }
    return S_OK;
}

unsafe extern "system" fn HTMLElement2_put_scrollTop(iface: *mut IHTMLElement2, v: LONG) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);

    if (*This).nselem.is_null() {
        return E_NOTIMPL;
    }

    nsIDOMHTMLElement_SetScrollTop((*This).nselem, v);
    return S_OK;
}

unsafe extern "system" fn HTMLElement2_get_scrollTop(iface: *mut IHTMLElement2, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLElement_GetScrollTop((*This).nselem, p);
    assert!(nsres == NS_OK);

    return S_OK;
}

unsafe extern "system" fn HTMLElement2_put_scrollLeft(iface: *mut IHTMLElement2, v: LONG) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);

    if (*This).nselem.is_null() {
        return E_NOTIMPL;
    }

    nsIDOMHTMLElement_SetScrollLeft((*This).nselem, v);
    return S_OK;
}

unsafe extern "system" fn HTMLElement2_get_scrollLeft(iface: *mut IHTMLElement2, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_INVALIDARG;
    }

    if (*This).nselem.is_null() {
        return E_NOTIMPL;
    }

    nsres = nsIDOMHTMLElement_GetScrollLeft((*This).nselem, p);
    assert(nsres == NS_OK);

    return S_OK;
}

unsafe extern "system" fn HTMLElement2_clearAttributes(iface: *mut IHTMLElement2) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const i8,
            b"HTMLElement2_clearAttributes\0".as_ptr() as *const i8,
            2796i32,
            b"(%p)\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_mergeAttributes(
    iface: *mut IHTMLElement2,
    mergeThis: *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_oncontextmenu(iface: *mut IHTMLElement2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLElement2_put_oncontextmenu\0" as *const u8 as *const core::ffi::c_char,
            2810 as core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_oncontextmenu(iface: *mut IHTMLElement2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_insertAdjacentElement(
    mut iface: *mut IHTMLElement2,
    mut where_0: BSTR,
    mut insertedElement: *mut IHTMLElement,
    mut inserted: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut ret_node: *mut HTMLDOMNode = core::ptr::null_mut::<HTMLDOMNode>();
    let mut elem: *mut HTMLElement = core::ptr::null_mut::<HTMLElement>();
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement2_insertAdjacentElement\0" as *const u8 as *const i8,
            2829 as i32,
            b"(%p)->(%s %p %p)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(where_0 as *const WCHAR),
            insertedElement,
            inserted,
        );
    }
    elem = unsafe_impl_from_IHTMLElement(insertedElement);
    if elem.is_null() {
        return E_INVALIDARG;
    }
    hres = insert_adjacent_node(
        This,
        where_0 as *const WCHAR,
        (*elem).node.nsnode,
        &raw mut ret_node,
    );
    if hres < 0 {
        return hres;
    }
    hres = IHTMLDOMNode_QueryInterface(
        &raw mut (*ret_node).IHTMLDOMNode_iface,
        &raw const IID_IHTMLElement,
        inserted as *mut *mut core::ffi::c_void,
    );
    IHTMLDOMNode_Release(&raw mut (*ret_node).IHTMLDOMNode_iface);
    return hres;
}
unsafe extern "system" fn HTMLElement2_applyElement(
    mut iface: *mut IHTMLElement2,
    mut apply: *mut IHTMLElement,
    mut where_0: BSTR,
    mut applied: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_applyElement\0" as *const u8 as *const ::core::ffi::c_char,
            2848 as ::core::ffi::c_int,
            b"(%p)->(%p %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            apply,
            debugstr_w(where_0 as *const WCHAR),
            applied,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_getAdjacentText(
    mut iface: *mut IHTMLElement2,
    mut where_0: BSTR,
    mut text: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                .as_ptr() as *const i8,
            b"HTMLElement2_getAdjacentText\0".as_ptr() as *const i8,
            2855i32,
            b"(%p)->(%s %p)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(where_0 as *const WCHAR),
            text,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_replaceAdjacentText(
    iface: *mut IHTMLElement2,
    where_0: BSTR,
    newText: BSTR,
    oldText: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                .as_ptr() as *const i8,
            b"HTMLElement2_replaceAdjacentText\0".as_ptr() as *const i8,
            2863i32,
            b"(%p)->(%s %s %p)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(where_0 as *const WCHAR),
            debugstr_w(newText as *const WCHAR),
            oldText,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_canHandleChildren(iface: *mut IHTMLElement2, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_addBehavior(
    iface: *mut IHTMLElement2,
    bstrUrl: BSTR,
    pvarFactory: *mut VARIANT,
    pCookie: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_addBehavior\0" as *const u8 as *const ::core::ffi::c_char,
            2878 as ::core::ffi::c_int,
            b"(%p)->(%s %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrUrl as *const WCHAR),
            pvarFactory,
            pCookie,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_removeBehavior(
    iface: *mut IHTMLElement2,
    cookie: LONG,
    pfResult: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_runtimeStyle(
    iface: *mut IHTMLElement2,
    p: *mut *mut IHTMLStyle,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_get_runtimeStyle\0" as *const u8 as *const ::core::ffi::c_char,
            2894 as ::core::ffi::c_int,
            b"(%p)->(%p): hack\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if (*This).runtime_style.is_null() {
        let mut hres: HRESULT = 0;
        hres = HTMLStyle_Create(This, core::ptr::addr_of_mut!((*This).runtime_style));
        if hres < 0 {
            return hres;
        }
    }
    *p = core::ptr::addr_of_mut!((*(*This).runtime_style).IHTMLStyle_iface);
    IHTMLStyle_AddRef(*p);
    return S_OK;
}
unsafe extern "system" fn HTMLElement2_get_behaviorUrns(iface: *mut IHTMLElement2, p: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_tagUrn(iface: *mut IHTMLElement2, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement2_put_tagUrn\0" as *const u8 as *const i8,
            2922i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_tagUrn(iface: *mut IHTMLElement2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if ((*core::ptr::addr_of!(__wine_dbch___default)).flags as u32)
        & (1u32 << __WINE_DBCL_FIXME)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: u32 = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                .as_ptr() as *const core::ffi::c_char,
            b"HTMLElement2_get_tagUrn\0".as_ptr() as *const core::ffi::c_char,
            2929,
            b"(%p)->(%p)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_put_onbeforeeditfocus(iface: *mut IHTMLElement2, vv: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement2_put_onbeforeeditfocus\0" as *const u8 as *const ::core::ffi::c_char,
            2936 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement2_get_onbeforeeditfocus(
    mut iface: *mut IHTMLElement2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_get_readyStateValue(iface: *mut IHTMLElement2, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement2_getElementsByTagName(
    iface: *mut IHTMLElement2,
    v: BSTR,
    pelColl: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement2(iface);
    let mut nscol: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut tag_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(tag_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLElement_GetElementsByTagName((*This).nselem, core::ptr::addr_of_mut!(tag_str), core::ptr::addr_of_mut!(nscol));
    nsAString_Finish(core::ptr::addr_of_mut!(tag_str));
    if NS_FAILED(nsres) {
        ERR!("GetElementByTagName failed: %08x\n", nsres);
        return E_FAIL;
    }

    *pelColl = create_collection_from_htmlcol((*This).node.doc, nscol);
    nsIDOMHTMLCollection_Release(nscol);
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLElement3(
    iface: *mut IHTMLElement3,
) -> *mut HTMLElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElement, IHTMLElement3_iface)) as *mut HTMLElement
}

unsafe extern "system" fn HTMLElement3_QueryInterface(iface: *mut IHTMLElement3, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return IHTMLElement_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLElement_iface), riid, ppv);
}

unsafe extern "system" fn HTMLElement3_AddRef(iface: *mut IHTMLElement3) -> ULONG {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return IHTMLElement_AddRef(core::ptr::addr_of_mut!((*This).IHTMLElement_iface));
}

unsafe extern "system" fn HTMLElement3_Release(iface: *mut IHTMLElement3) -> ULONG {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return IHTMLElement_Release(core::ptr::addr_of_mut!((*This).IHTMLElement_iface));
}

unsafe extern "system" fn HTMLElement3_GetTypeInfoCount(iface: *mut IHTMLElement3, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLElement3_GetTypeInfo(iface: *mut IHTMLElement3, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLElement3_GetIDsOfNames(
    iface: *mut IHTMLElement3,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLElement3_Invoke(
    mut iface: *mut IHTMLElement3,
    mut dispIdMember: DISPID,
    riid: *const IID,
    mut lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This).node.event_target.dispex.IDispatchEx_iface,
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
unsafe extern "system" fn HTMLElement3_mergeAttributes(
    iface: *mut IHTMLElement3,
    mergeThis: *mut IHTMLElement,
    pvarFlags: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    TRACE!("(%p)->(%p %p)\n", This, mergeThis, pvarFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_isMultiLine(iface: *mut IHTMLElement3, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_get_canHaveHTML(iface: *mut IHTMLElement3, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_put_onlayoutcomplete(
    mut iface: *mut IHTMLElement3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_put_onlayoutcomplete\0" as *const u8 as *const ::core::ffi::c_char,
            3164 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onlayoutcomplete(
    mut iface: *mut IHTMLElement3,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_get_onlayoutcomplete\0" as *const u8 as *const ::core::ffi::c_char,
            3171 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_onpage(iface: *mut IHTMLElement3, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0" as *const u8 as *const i8,
            b"HTMLElement3_put_onpage\0" as *const u8 as *const i8,
            3178 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onpage(iface: *mut IHTMLElement3, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_inflateBlock(
    iface: *mut IHTMLElement3,
    v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement3_put_inflateBlock\0" as *const u8 as *const i8,
            3192i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const i8,
            This,
            v as i32,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_inflateBlock(iface: *mut IHTMLElement3, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_onbeforedeactivate(
    mut iface: *mut IHTMLElement3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_put_onbeforedeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            3206 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onbeforedeactivate(
    mut iface: *mut IHTMLElement3,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_get_onbeforedeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            3213 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_setActive(iface: *mut IHTMLElement3) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_put_contentEditable(iface: *mut IHTMLElement3, v: BSTR) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    let mut nsres: nsresult = 0;
    let mut str: nsAString = core::mem::zeroed();

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), v as *const PRUnichar);
    nsres = nsIDOMHTMLElement_SetContentEditable((*This).nselem, core::ptr::addr_of_mut!(str));
    nsAString_Finish(core::ptr::addr_of_mut!(str));

    if NS_FAILED(nsres) {
        ERR!("SetContentEditable(%s) failed!\n", debugstr_w(v as *const WCHAR));
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLElement3_get_contentEditable(
    mut iface: *mut IHTMLElement3,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    let mut nsres: nsresult = 0;
    let mut str: nsAString = core::mem::zeroed();

    nsAString_Init(core::ptr::addr_of_mut!(str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLElement_GetContentEditable((*This).nselem, core::ptr::addr_of_mut!(str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(str), p);
}

unsafe extern "system" fn HTMLElement3_get_isContentEditable(
    mut iface: *mut IHTMLElement3,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLElement3_get_isContentEditable\0" as *const u8 as *const core::ffi::c_char,
            3260 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_hideFocus(
    iface: *mut IHTMLElement3,
    v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    DPRINT1!("(%p)->(%x)\n", This, v as i32);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_get_hideFocus(iface: *mut IHTMLElement3, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_get_hideFocus\0" as *const u8 as *const ::core::ffi::c_char,
            3274 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_disabled(iface: *mut IHTMLElement3, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    let mut var: *mut VARIANT = core::ptr::null_mut::<VARIANT>();
    let mut hres: HRESULT = 0;

    if (*(*This).node.vtbl).put_disabled.is_some() {
        return (*(*This).node.vtbl)
            .put_disabled
            .expect("non-null function pointer")(&raw mut (*This).node, v);
    }

    hres = dispex_get_dprop_ref(
        &raw mut (*This).node.event_target.dispex,
        &raw const disabledW as *const WCHAR,
        TRUE,
        &raw mut var,
    );
    if hres < 0 {
        return hres;
    }

    VariantClear(var);
    (*var).n1.n2.vt = VT_BOOL as VARTYPE;
    (*var).n1.n2.n3.boolVal = v;
    return S_OK;
}

unsafe extern "system" fn HTMLElement3_get_disabled(
    iface: *mut IHTMLElement3,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    let mut var: *mut VARIANT = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*(*This).node.vtbl).get_disabled.is_some() {
        return (*(*This).node.vtbl)
            .get_disabled
            .expect("non-null function pointer")(&raw mut (*This).node, p);
    }

    hres = dispex_get_dprop_ref(
        &raw mut (*This).node.event_target.dispex,
        &raw const disabledW as *const WCHAR,
        FALSE,
        &raw mut var,
    );
    if hres == DISP_E_UNKNOWNNAME {
        *p = VARIANT_FALSE;
        return S_OK;
    }
    if hres < 0 {
        return hres;
    }

    if V_VT(var) != VT_BOOL {
        return E_NOTIMPL;
    }

    *p = V_BOOL(var);
    return S_OK;
}

unsafe extern "system" fn HTMLElement3_get_isDisabled(iface: *mut IHTMLElement3, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_onmove(mut iface: *mut IHTMLElement3, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0" as *const u8 as *const i8,
            b"HTMLElement3_put_onmove\0" as *const u8 as *const i8,
            3339 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onmove(iface: *mut IHTMLElement3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    let _ = (This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_put_oncontrolselect(iface: *mut IHTMLElement3, v: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_get_oncontrolselect(
    iface: *mut IHTMLElement3,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_fireEvent(
    mut iface: *mut IHTMLElement3,
    mut bstrEventName: BSTR,
    mut pvarEventObject: *mut VARIANT,
    mut pfCancelled: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_fireEvent\0" as *const u8 as *const ::core::ffi::c_char,
            3370 as ::core::ffi::c_int,
            b"(%p)->(%s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrEventName as *const WCHAR),
            debugstr_variant(pvarEventObject),
            pfCancelled,
        );
    }
    return dispatch_event(
        &raw mut (*This).node,
        bstrEventName as *const WCHAR,
        pvarEventObject,
        pfCancelled,
    );
}

unsafe extern "system" fn HTMLElement3_put_onresizestart(iface: *mut IHTMLElement3, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_put_onresizestart\0" as *const u8 as *const ::core::ffi::c_char,
            3378 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onresizestart(iface: *mut IHTMLElement3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    let _ = p;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_put_onresizeend(iface: *mut IHTMLElement3, v: VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    let _ = v;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_get_onresizeend(
    iface: *mut IHTMLElement3,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_onmovestart(
    mut iface: *mut IHTMLElement3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_put_onmovestart\0" as *const u8 as *const ::core::ffi::c_char,
            3406 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onmovestart(iface: *mut IHTMLElement3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_put_onmoveend(
    mut iface: *mut IHTMLElement3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_put_onmoveend\0" as *const u8 as *const ::core::ffi::c_char,
            3420 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onmoveend(iface: *mut IHTMLElement3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_put_onmousecenter(
    mut iface: *mut IHTMLElement3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_put_onmousecenter\0" as *const u8 as *const ::core::ffi::c_char,
            3434 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onmousecenter(iface: *mut IHTMLElement3, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_onmouseleave(
    iface: *mut IHTMLElement3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_put_onmouseleave\0" as *const u8 as *const ::core::ffi::c_char,
            3448 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_onmouseleave(iface: *mut IHTMLElement3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_put_onactivate(
    mut iface: *mut IHTMLElement3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_put_onactivate\0" as *const u8 as *const ::core::ffi::c_char,
            3462 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_get_onactivate(
    mut iface: *mut IHTMLElement3,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_get_onactivate\0" as *const u8 as *const ::core::ffi::c_char,
            3469 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_put_ondeactivate(iface: *mut IHTMLElement3, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement3_get_ondeactivate(
    mut iface: *mut IHTMLElement3,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement3_get_ondeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            3483 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_dragDrop(
    iface: *mut IHTMLElement3,
    pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement3_dragDrop\0" as *const u8 as *const i8,
            3490i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            pfRet,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement3_get_glyphMode(
    iface: *mut IHTMLElement3,
    p: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement3(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_FIXME as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLElement3_get_glyphMode\0" as *const u8 as *const core::ffi::c_char,
            3497 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLElement4(
    iface: *mut IHTMLElement4,
) -> *mut HTMLElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElement, IHTMLElement4_iface)) as *mut HTMLElement
}

unsafe extern "system" fn HTMLElement4_QueryInterface(
    iface: *mut IHTMLElement4,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return IHTMLElement_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLElement_iface), riid, ppv);
}

unsafe extern "system" fn HTMLElement4_AddRef(iface: *mut IHTMLElement4) -> ULONG {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return IHTMLElement_AddRef(core::ptr::addr_of_mut!((*This).IHTMLElement_iface));
}

unsafe extern "system" fn HTMLElement4_Release(iface: *mut IHTMLElement4) -> ULONG {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return IHTMLElement_Release(core::ptr::addr_of_mut!((*This).IHTMLElement_iface));
}
unsafe extern "system" fn HTMLElement4_GetTypeInfoCount(
    iface: *mut IHTMLElement4,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLElement4_GetTypeInfo(
    iface: *mut IHTMLElement4,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLElement4_GetIDsOfNames(
    iface: *mut IHTMLElement4,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLElement4_Invoke(
    iface: *mut IHTMLElement4,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).node.event_target.dispex.IDispatchEx_iface),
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

unsafe extern "system" fn HTMLElement4_put_onmousewheel(
    mut iface: *mut IHTMLElement4,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement4_put_onmousewheel\0" as *const u8 as *const ::core::ffi::c_char,
            3611 as ::core::ffi::c_int,
            b"(%p)->(%s) semi-stub\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(
        &raw mut (*This).node,
        EVENTID_MOUSEWHEEL,
        &raw mut v,
    );
}

unsafe extern "system" fn HTMLElement4_get_onmousewheel(
    iface: *mut IHTMLElement4,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_MOUSEWHEEL, p);
}
unsafe extern "system" fn HTMLElement4_normalize(iface: *mut IHTMLElement4) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement4_getAttributeNode(iface: *mut IHTMLElement4, bstrname: BSTR, ppAttribute: *mut *mut IHTMLDOMAttribute) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    let mut attrs: *mut HTMLAttributeCollection = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!("(%p)->(%s %p)\n", This, debugstr_w(bstrname as *const WCHAR), ppAttribute);

    hres = HTMLElement_get_attr_col(core::ptr::addr_of_mut!((*This).node), &mut attrs);
    if hres < 0 {
        return hres;
    }

    hres = IHTMLAttributeCollection2_getNamedItem(core::ptr::addr_of_mut!((*attrs).IHTMLAttributeCollection2_iface), bstrname, ppAttribute);
    IHTMLAttributeCollection_Release(core::ptr::addr_of_mut!((*attrs).IHTMLAttributeCollection_iface));
    return hres;
}

unsafe extern "system" fn HTMLElement4_setAttributeNode(
    iface: *mut IHTMLElement4,
    pattr: *mut IHTMLDOMAttribute,
    ppretAttribute: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const i8,
            b"HTMLElement4_setAttributeNode\0" as *const u8 as *const i8,
            3653 as i32,
            b"(%p)->(%p %p)\n\0" as *const u8 as *const i8,
            This,
            pattr,
            ppretAttribute,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement4_removeAttributeNode(
    mut iface: *mut IHTMLElement4,
    mut pattr: *mut IHTMLDOMAttribute,
    mut ppretAttribute: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement4_removeAttributeNode\0" as *const u8 as *const ::core::ffi::c_char,
            3661 as ::core::ffi::c_int,
            b"(%p)->(%p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pattr,
            ppretAttribute,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLElement4_put_onbeforeactivate(
    mut iface: *mut IHTMLElement4,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement4_put_onbeforeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            3668 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement4_get_onbeforeactivate(
    mut iface: *mut IHTMLElement4,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement4_get_onbeforeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            3675 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement4_put_onfocusin(
    mut iface: *mut IHTMLElement4,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement4_put_onfocusin\0" as *const u8 as *const ::core::ffi::c_char,
            3683 as ::core::ffi::c_int,
            b"(%p)->(%s) semi-stub\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(&raw mut (*This).node, EVENTID_FOCUSIN, &raw mut v);
}

unsafe extern "system" fn HTMLElement4_get_onfocusin(
    iface: *mut IHTMLElement4,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);

    return get_node_event(core::ptr::addr_of_mut!((*This).node), EVENTID_FOCUSIN, p);
}
unsafe extern "system" fn HTMLElement4_put_onfocusout(
    mut iface: *mut IHTMLElement4,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLElement4_put_onfocusout\0" as *const u8 as *const ::core::ffi::c_char,
            3700 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLElement4_get_onfocusout(iface: *mut IHTMLElement4, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLElement = impl_from_IHTMLElement4(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(iface: *mut HTMLDOMNode) -> *mut HTMLElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElement, node)) as *mut HTMLElement
}
#[no_mangle]
pub unsafe extern "C" fn HTMLElement_QI(iface: *mut HTMLDOMNode, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLElement = impl_from_HTMLDOMNode(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLElement2), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLElement2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLElement3), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLElement3_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLElement4), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLElement4_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IConnectionPointContainer), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).cp_container.IConnectionPointContainer_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLDOMNode_QI(core::ptr::addr_of_mut!((*This).node), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLElement_destructor(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLElement = impl_from_HTMLDOMNode(iface);

    ConnectionPointContainer_Destroy(&raw mut (*This).cp_container);

    if !(*This).style.is_null() {
        (*(*This).style).elem = ::core::ptr::null_mut::<HTMLElement>();
        IHTMLStyle_Release(&raw mut (*(*This).style).IHTMLStyle_iface);
    }
    if !(*This).runtime_style.is_null() {
        (*(*This).runtime_style).elem = ::core::ptr::null_mut::<HTMLElement>();
        IHTMLStyle_Release(&raw mut (*(*This).runtime_style).IHTMLStyle_iface);
    }
    if !(*This).attrs.is_null() {
        let mut attr: *mut HTMLDOMAttribute = ::core::ptr::null_mut::<HTMLDOMAttribute>();
        attr = ((*(*This).attrs).attrs.next as *mut ::core::ffi::c_char).offset(
            -(&raw mut (*::core::ptr::null_mut::<HTMLDOMAttribute>()).entry
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut HTMLDOMAttribute;
        while &raw mut (*attr).entry != &raw mut (*(*This).attrs).attrs {
            (*attr).elem = ::core::ptr::null_mut::<HTMLElement>();
            attr = ((*attr).entry.next as *mut ::core::ffi::c_char).offset(
                -(&raw mut (*::core::ptr::null_mut::<HTMLDOMAttribute>()).entry
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut HTMLDOMAttribute;
        }
        (*(*This).attrs).elem = ::core::ptr::null_mut::<HTMLElement>();
        IHTMLAttributeCollection_Release(&raw mut (*(*This).attrs).IHTMLAttributeCollection_iface);
    }

    heap_free((*This).filter as *mut ::core::ffi::c_void);

    HTMLDOMNode_destructor(&raw mut (*This).node);
}
#[no_mangle]
pub unsafe extern "C" fn HTMLElement_clone(
    iface: *mut HTMLDOMNode,
    nsnode: *mut nsIDOMNode,
    ret: *mut *mut HTMLDOMNode,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_HTMLDOMNode(iface);
    let mut new_elem: *mut HTMLElement = ::core::ptr::null_mut::<HTMLElement>();
    let mut hres: HRESULT = 0;
    hres = HTMLElement_Create((*This).node.doc, nsnode, FALSE, &raw mut new_elem);
    if hres < 0 {
        return hres;
    }
    if !(*This).filter.is_null() {
        (*new_elem).filter = heap_strdupW((*This).filter as LPCWSTR) as *mut WCHAR;
        if (*new_elem).filter.is_null() {
            IHTMLElement_Release(&raw mut (*This).IHTMLElement_iface);
            return E_OUTOFMEMORY;
        }
    }
    *ret = &raw mut (*new_elem).node;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLElement_handle_event(
    iface: *mut HTMLDOMNode,
    eid: DWORD,
    event: *mut nsIDOMEvent,
    prevent_default: *mut BOOL,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_HTMLDOMNode(iface);

    match eid {
        EVENTID_KEYDOWN => {
            let mut key_event: *mut nsIDOMKeyEvent = core::ptr::null_mut();
            let mut nsres: nsresult;

            nsres = nsIDOMEvent_QueryInterface(
                event,
                core::ptr::addr_of!(IID_nsIDOMKeyEvent),
                core::ptr::addr_of_mut!(key_event) as *mut *mut core::ffi::c_void,
            );
            if NS_SUCCEEDED(nsres) {
                let mut code: UINT32 = 0;

                nsIDOMKeyEvent_GetKeyCode(key_event, core::ptr::addr_of_mut!(code));

                match code {
                    VK_F1 => {
                        TRACE!("F1 pressed\n");
                        fire_event(
                            (*This).node.doc,
                            EVENTID_HELP,
                            TRUE,
                            (*This).node.nsnode,
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                        );
                        *prevent_default = TRUE;
                    }
                    _ => {}
                }

                nsIDOMKeyEvent_Release(key_event);
            }
        }
        _ => {}
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_DispatchEx(
    iface: *mut DispatchEx,
) -> *mut HTMLElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElement, node.event_target.dispex)) as *mut HTMLElement
}

unsafe extern "C" fn HTMLElement_get_dispid(
    dispex: *mut DispatchEx,
    name: BSTR,
    grfdex: DWORD,
    pid: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLElement = impl_from_DispatchEx(dispex);

    if (*(*This).node.vtbl).get_dispid.is_some() {
        return (*(*This).node.vtbl).get_dispid.unwrap()(
            core::ptr::addr_of_mut!((*This).node),
            name,
            grfdex,
            pid,
        );
    }

    return DISP_E_UNKNOWNNAME;
}

unsafe extern "C" fn HTMLElement_invoke(
    dispex: *mut DispatchEx,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_DispatchEx(dispex);

    if (*(*This).node.vtbl).invoke.is_some() {
        return (*(*This).node.vtbl).invoke.expect("non-null function pointer")(
            &raw mut (*This).node,
            id,
            lcid,
            flags,
            params,
            res,
            ei,
            caller,
        );
    }

    ERR!("(%p): element has no invoke method\n", This);
    return E_NOTIMPL;
}

unsafe extern "C" fn HTMLElement_populate_props(dispex: *mut DispatchEx) -> HRESULT {
    let This: *mut HTMLElement = impl_from_DispatchEx(dispex);
    let mut attrs: *mut nsIDOMMozNamedAttrMap = core::ptr::null_mut();
    let mut attr: *mut nsIDOMAttr = core::ptr::null_mut();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut str: *const PRUnichar = core::ptr::null();
    let mut name: BSTR = core::ptr::null_mut();
    let mut value: VARIANT = core::mem::zeroed();
    let mut i: u32 = 0;
    let mut len: UINT32 = 0;
    let mut id: DISPID = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*This).nselem.is_null() {
        return S_FALSE;
    }

    nsres = nsIDOMHTMLElement_GetAttributes((*This).nselem, core::ptr::addr_of_mut!(attrs));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    nsres = nsIDOMMozNamedAttrMap_GetLength(attrs, core::ptr::addr_of_mut!(len));
    if NS_FAILED(nsres) {
        nsIDOMMozNamedAttrMap_Release(attrs);
        return E_FAIL;
    }

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
    i = 0;
    while i < len {
        'body: {
            nsres = nsIDOMMozNamedAttrMap_Item(attrs, i as UINT32, core::ptr::addr_of_mut!(attr));
            if NS_FAILED(nsres) {
                break 'body;
            }

            nsres = nsIDOMAttr_GetNodeName(attr, core::ptr::addr_of_mut!(nsstr));
            if NS_FAILED(nsres) {
                nsIDOMAttr_Release(attr);
                break 'body;
            }

            nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(str));
            name = SysAllocString(str as *const OLECHAR);
            if name.is_null() {
                nsIDOMAttr_Release(attr);
                break 'body;
            }

            hres = IDispatchEx_GetDispID(
                core::ptr::addr_of_mut!((*dispex).IDispatchEx_iface),
                name,
                fdexNameCaseInsensitive as DWORD,
                core::ptr::addr_of_mut!(id),
            );
            if hres != DISP_E_UNKNOWNNAME {
                nsIDOMAttr_Release(attr);
                SysFreeString(name);
                break 'body;
            }

            nsres = nsIDOMAttr_GetNodeValue(attr, core::ptr::addr_of_mut!(nsstr));
            nsIDOMAttr_Release(attr);
            if NS_FAILED(nsres) {
                SysFreeString(name);
                break 'body;
            }

            nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(str));
            value.n1.n2.vt = VT_BSTR as VARTYPE;
            if *str != 0 {
                value.n1.n2.n3.bstrVal = SysAllocString(str as *const OLECHAR);
                if value.n1.n2.n3.bstrVal.is_null() {
                    SysFreeString(name);
                    break 'body;
                }
            } else {
                value.n1.n2.n3.bstrVal = core::ptr::null_mut();
            }

            IHTMLElement_setAttribute(
                core::ptr::addr_of_mut!((*This).IHTMLElement_iface),
                name,
                value,
                0 as LONG,
            );
            SysFreeString(name);
            VariantClear(core::ptr::addr_of_mut!(value));
        }
        i = i.wrapping_add(1);
    }
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));

    nsIDOMMozNamedAttrMap_Release(attrs);
    return S_OK;
}

unsafe extern "C" fn HTMLElement_get_event_target_ptr(
    dispex: *mut DispatchEx,
) -> *mut *mut event_target_t {
    let This: *mut HTMLElement = impl_from_DispatchEx(dispex);
    return if (*(*This).node.vtbl).get_event_target_ptr.is_some() {
        (*(*This).node.vtbl)
            .get_event_target_ptr
            .expect("non-null function pointer")(&raw mut (*This).node)
    } else {
        &raw mut (*This).node.event_target.ptr
    };
}

unsafe extern "C" fn HTMLElement_bind_event(dispex: *mut DispatchEx, eid: i32) {
    let This: *mut HTMLElement = impl_from_DispatchEx(dispex);
    ((*(*(*(*This).node.doc).node.event_target.dispex.data).vtbl).bind_event)
        .expect("non-null function pointer")(
        core::ptr::addr_of_mut!((*(*This).node.doc).node.event_target.dispex),
        eid,
    );
}
#[no_mangle]
pub unsafe extern "C" fn HTMLElement_Init(
    mut This: *mut HTMLElement,
    mut doc: *mut HTMLDocumentNode,
    mut nselem: *mut nsIDOMHTMLElement,
    mut dispex_data: *mut dispex_static_data_t,
) {
    (*This).IHTMLElement_iface.lpVtbl = &raw const HTMLElementVtbl;
    (*This).IHTMLElement2_iface.lpVtbl = &raw const HTMLElement2Vtbl;
    (*This).IHTMLElement3_iface.lpVtbl = &raw const HTMLElement3Vtbl;
    (*This).IHTMLElement4_iface.lpVtbl = &raw const HTMLElement4Vtbl;

    if !dispex_data.is_null() && (*dispex_data).vtbl.is_null() {
        (*dispex_data).vtbl = &raw mut HTMLElement_dispex_vtbl;
    }
    init_dispex(
        &raw mut (*This).node.event_target.dispex,
        &raw mut (*This).IHTMLElement_iface as *mut IUnknown,
        if !dispex_data.is_null() {
            dispex_data
        } else {
            &raw mut HTMLElement_dispex
        },
    );

    if !nselem.is_null() {
        HTMLDOMNode_Init(doc, &raw mut (*This).node, nselem as *mut nsIDOMNode);

        /* No AddRef, share reference with HTMLDOMNode */
        if !((nselem as *mut nsIDOMNode) == (*This).node.nsnode) {
            _assert(
                b"(nsIDOMNode*)nselem == This->node.nsnode\0".as_ptr() as *const ::core::ffi::c_char,
                b"dll/win32/mshtml/htmlelem.c\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                4024 as ::core::ffi::c_uint,
            );
        }
        (*This).nselem = nselem;
    }

    (*This).node.cp_container = &raw mut (*This).cp_container;
    ConnectionPointContainer_Init(
        &raw mut (*This).cp_container,
        &raw mut (*This).IHTMLElement_iface as *mut IUnknown,
        (*(*This).node.vtbl).cpc_entries,
    );
}
#[no_mangle]
pub unsafe extern "C" fn HTMLElement_Create(
    doc: *mut HTMLDocumentNode,
    nsnode: *mut nsIDOMNode,
    use_generic: BOOL,
    ret: *mut *mut HTMLElement,
) -> HRESULT {
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut::<nsIDOMHTMLElement>();
    let mut class_name_str: nsAString = core::mem::zeroed::<nsAString>();
    let mut class_name: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut tag: *const tag_desc_t = core::ptr::null::<tag_desc_t>();
    let mut elem: *mut HTMLElement = core::ptr::null_mut::<HTMLElement>();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIDOMNode_QueryInterface(
        nsnode,
        &raw const IID_nsIDOMHTMLElement,
        &raw mut nselem as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    nsAString_Init(&raw mut class_name_str, core::ptr::null::<PRUnichar>());
    nsIDOMHTMLElement_GetTagName(nselem, &raw mut class_name_str);

    nsAString_GetData(&raw mut class_name_str, &raw mut class_name);

    tag = get_tag_desc(class_name as *const WCHAR);
    if !tag.is_null() {
        hres = (*tag).constructor.expect("non-null function pointer")(doc, nselem, &raw mut elem);
    } else if use_generic != 0 {
        hres = HTMLGenericElement_Create(doc, nselem, &raw mut elem);
    } else {
        elem = heap_alloc_zero(core::mem::size_of::<HTMLElement>() as size_t) as *mut HTMLElement;
        if !elem.is_null() {
            (*elem).node.vtbl = &raw const HTMLElementImplVtbl;
            HTMLElement_Init(elem, doc, nselem, &raw mut HTMLElement_dispex);
            hres = S_OK;
        } else {
            hres = E_OUTOFMEMORY;
        }
    }

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLElement_Create\0" as *const u8 as *const core::ffi::c_char,
            4067 as core::ffi::c_int,
            b"%s ret %p\n\0" as *const u8 as *const core::ffi::c_char,
            debugstr_w(class_name as *const WCHAR),
            elem,
        );
    }

    nsIDOMHTMLElement_Release(nselem);
    nsAString_Finish(&raw mut class_name_str);
    if hres < 0 {
        return hres;
    }

    *ret = elem;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_elem(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMElement, ret: *mut *mut HTMLElement) -> HRESULT {
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_node(doc, nselem as *mut nsIDOMNode, TRUE, core::ptr::addr_of_mut!(node));
    if hres < 0 {
        return hres;
    }

    *ret = impl_from_HTMLDOMNode(node);
    return S_OK;
}

unsafe extern "system" fn HTMLFiltersCollection_QueryInterface(iface: *mut IHTMLFiltersCollection, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLFiltersCollection_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLFiltersCollection, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLFiltersCollection_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLFiltersCollection_AddRef(iface: *mut IHTMLFiltersCollection) -> ULONG {
    let mut This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}
unsafe extern "system" fn HTMLFiltersCollection_Release(iface: *mut IHTMLFiltersCollection) -> ULONG {
    let This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    if ref_ == 0 {
        heap_free(This);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLFiltersCollection_GetTypeInfoCount(iface: *mut IHTMLFiltersCollection, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLFiltersCollection_GetTypeInfo(
    iface: *mut IHTMLFiltersCollection,
    iTInfo: UINT32,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLFiltersCollection_GetIDsOfNames(
    iface: *mut IHTMLFiltersCollection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLFiltersCollection_Invoke(
    iface: *mut IHTMLFiltersCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);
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

unsafe extern "system" fn HTMLFiltersCollection_get_length(
    iface: *mut IHTMLFiltersCollection,
    p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);

    if p.is_null() {
        return E_POINTER;
    }

    DPRINT1!(
        "(%p)->(%p) Always returning 0\n",
        This,
        p
    );
    *p = 0;

    return S_OK;
}

unsafe extern "system" fn HTMLFiltersCollection_get__newEnum(
    iface: *mut IHTMLFiltersCollection,
    p: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFiltersCollection_get__newEnum\0" as *const u8 as *const ::core::ffi::c_char,
            4187 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFiltersCollection_item(
    mut iface: *mut IHTMLFiltersCollection,
    mut pvarIndex: *mut VARIANT,
    mut pvarResult: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFiltersCollection = impl_from_IHTMLFiltersCollection(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFiltersCollection_item\0" as *const u8 as *const ::core::ffi::c_char,
            4194 as ::core::ffi::c_int,
            b"(%p)->(%p, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pvarIndex,
            pvarResult,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn HTMLFiltersCollection_get_dispid(
    dispex: *mut DispatchEx,
    name: BSTR,
    flags: DWORD,
    dispid: *mut DISPID,
) -> HRESULT {
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut idx: i32 = 0;

    ptr = name as *mut WCHAR;
    while *ptr != 0 && isdigitW(*ptr) != 0 {
        idx = idx * 10 + (*ptr as i32 - '0' as i32);
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        return DISP_E_UNKNOWNNAME;
    }

    *dispid = (MSHTML_DISPID_CUSTOM_MIN + idx) as DISPID;

    return S_OK;
}

unsafe extern "C" fn HTMLFiltersCollection_invoke(
    mut dispex: *mut DispatchEx,
    mut id: DISPID,
    mut lcid: LCID,
    mut flags: WORD,
    mut params: *mut DISPPARAMS,
    mut res: *mut VARIANT,
    mut ei: *mut EXCEPINFO,
    mut caller: *mut IServiceProvider,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFiltersCollection_invoke\0" as *const u8 as *const ::core::ffi::c_char,
            4229 as ::core::ffi::c_int,
            b"(%p)->(%x %x %x %p %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            dispex,
            id,
            lcid,
            flags as ::core::ffi::c_int,
            params,
            res,
            ei,
        );
    }
    *V_VT(res) = VT_DISPATCH;
    *V_DISPATCH(res) = core::ptr::null_mut::<IDispatch>();
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl_0,
            __dbch_0,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFiltersCollection_invoke\0" as *const u8 as *const ::core::ffi::c_char,
            4234 as ::core::ffi::c_int,
            b"always returning NULL\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return S_OK;
}

unsafe extern "C" fn HTMLFiltersCollection_Create() -> *mut IHTMLFiltersCollection {
    let mut ret: *mut HTMLFiltersCollection =
        heap_alloc(core::mem::size_of::<HTMLFiltersCollection>() as size_t)
            as *mut HTMLFiltersCollection;
    (*ret).IHTMLFiltersCollection_iface.lpVtbl = &raw const HTMLFiltersCollectionVtbl;
    (*ret).ref_ = 1;
    init_dispex(
        &raw mut (*ret).dispex,
        &raw mut (*ret).IHTMLFiltersCollection_iface as *mut IUnknown,
        &raw mut HTMLFiltersCollection_dispex,
    );
    return &raw mut (*ret).IHTMLFiltersCollection_iface;
}

unsafe extern "C" fn impl_from_IHTMLAttributeCollection(
    iface: *mut IHTMLAttributeCollection,
) -> *mut HTMLAttributeCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLAttributeCollection, IHTMLAttributeCollection_iface)) as *mut HTMLAttributeCollection
}
unsafe extern "system" fn HTMLAttributeCollection_QueryInterface(iface: *mut IHTMLAttributeCollection, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLAttributeCollection), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLAttributeCollection2), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLAttributeCollection3), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection3_iface) as *mut core::ffi::c_void;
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
unsafe extern "system" fn HTMLAttributeCollection_AddRef(
    mut iface: *mut IHTMLAttributeCollection,
) -> ULONG {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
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
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAttributeCollection_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            4307 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLAttributeCollection_Release(iface: *mut IHTMLAttributeCollection) -> ULONG {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        while list_empty(core::ptr::addr_of_mut!((*This).attrs)) == 0 {
            let attr: *mut HTMLDOMAttribute = LIST_ENTRY(list_head(core::ptr::addr_of_mut!((*This).attrs)), HTMLDOMAttribute, entry);

            list_remove(core::ptr::addr_of_mut!((*attr).entry));
            (*attr).elem = core::ptr::null_mut();
            IHTMLDOMAttribute_Release(core::ptr::addr_of_mut!((*attr).IHTMLDOMAttribute_iface));
        }

        heap_free(This);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLAttributeCollection_GetTypeInfoCount(iface: *mut IHTMLAttributeCollection, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLAttributeCollection_GetTypeInfo(iface: *mut IHTMLAttributeCollection, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLAttributeCollection_GetIDsOfNames(iface: *mut IHTMLAttributeCollection, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLAttributeCollection_Invoke(
    iface: *mut IHTMLAttributeCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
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

unsafe extern "C" fn get_attr_dispid_by_idx(
    This: *mut HTMLAttributeCollection,
    idx: *mut LONG,
    dispid: *mut DISPID,
) -> HRESULT {
    let dispex: *mut IDispatchEx =
        core::ptr::addr_of_mut!((*(*This).elem).node.event_target.dispex.IDispatchEx_iface);
    let mut id: DISPID = DISPID_STARTENUM;
    let mut len: LONG = -1;
    let mut hres: HRESULT;

    while 1 != 0 {
        hres = IDispatchEx_GetNextDispID(dispex, fdexEnumAll as DWORD, id, core::ptr::addr_of_mut!(id));
        if hres < 0 {
            return hres;
        } else if hres == S_FALSE {
            break;
        }

        len += 1;
        if len == *idx {
            break;
        }
    }

    if !dispid.is_null() {
        *dispid = id;
        return if *idx == len {
            S_OK
        } else {
            DISP_E_UNKNOWNNAME
        };
    }

    *idx = (len + 1) as LONG;
    return S_OK;
}

unsafe extern "C" fn get_attr_dispid_by_name(This: *mut HTMLAttributeCollection, name: BSTR, id: *mut DISPID) -> HRESULT {
    let mut hres: HRESULT;

    if (*name.offset(0 as isize) as i32) >= ('0' as i32)
        && (*name.offset(0 as isize) as i32) <= ('9' as i32)
    {
        let mut end_ptr: *mut WCHAR;
        let mut idx: LONG;

        idx = strtoulW(name, core::ptr::addr_of_mut!(end_ptr), 10) as LONG;
        if *end_ptr == 0 {
            hres = get_attr_dispid_by_idx(This, core::ptr::addr_of_mut!(idx), id);
            if hres >= 0 {
                return hres;
            }
        }
    }

    if (*This).elem.is_null() {
        WARN!("NULL elem\n");
        return E_UNEXPECTED;
    }

    hres = IDispatchEx_GetDispID(
        core::ptr::addr_of_mut!((*(*This).elem).node.event_target.dispex.IDispatchEx_iface),
        name,
        fdexNameCaseInsensitive as DWORD,
        id,
    );
    return hres;
}

unsafe extern "C" fn get_domattr(
    mut This: *mut HTMLAttributeCollection,
    mut id: DISPID,
    mut list_pos: *mut LONG,
    mut attr: *mut *mut HTMLDOMAttribute,
) -> HRESULT {
    let mut iter: *mut HTMLDOMAttribute = core::ptr::null_mut::<HTMLDOMAttribute>();
    let mut pos: LONG = 0 as LONG;
    let mut hres: HRESULT = 0;

    *attr = core::ptr::null_mut::<HTMLDOMAttribute>();
    iter = ((*This).attrs.next as *mut u8).offset(
        -(core::mem::offset_of!(HTMLDOMAttribute, entry) as isize),
    ) as *mut HTMLDOMAttribute;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*This).attrs) {
        if (*iter).dispid == id {
            *attr = iter;
            break;
        } else {
            pos += 1;
            iter = ((*iter).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(HTMLDOMAttribute, entry) as isize),
            ) as *mut HTMLDOMAttribute;
        }
    }

    if (*attr).is_null() {
        if (*This).elem.is_null() {
            WARN!("NULL elem\n");
            return E_UNEXPECTED;
        }

        hres = HTMLDOMAttribute_Create(
            core::ptr::null::<WCHAR>(),
            (*This).elem,
            id,
            attr,
        );
        if hres < 0 {
            return hres;
        }
    }

    IHTMLDOMAttribute_AddRef(core::ptr::addr_of_mut!((**attr).IHTMLDOMAttribute_iface));
    if !list_pos.is_null() {
        *list_pos = pos;
    }
    return S_OK;
}
unsafe extern "system" fn HTMLAttributeCollection_get_length(
    iface: *mut IHTMLAttributeCollection,
    p: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, p);
    *p = -(1) as LONG;
    hres = get_attr_dispid_by_idx(This, p, core::ptr::null_mut::<DISPID>());
    return hres;
}

unsafe extern "system" fn HTMLAttributeCollection__newEnum(
    mut iface: *mut IHTMLAttributeCollection,
    mut p: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAttributeCollection__newEnum\0" as *const u8 as *const ::core::ffi::c_char,
            4467 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAttributeCollection_item(iface: *mut IHTMLAttributeCollection, name: *mut VARIANT, ppItem: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection(iface);
    let mut attr: *mut HTMLDOMAttribute = core::ptr::null_mut();
    let mut id: DISPID = 0;
    let mut hres: HRESULT;

    match V_VT(name) {
        VT_I4 => {
            hres = get_attr_dispid_by_idx(This, core::ptr::addr_of_mut!(V_I4(name)), core::ptr::addr_of_mut!(id));
        }
        VT_BSTR => {
            hres = get_attr_dispid_by_name(This, V_BSTR(name), core::ptr::addr_of_mut!(id));
        }
        _ => {
            FIXME!("unsupported name %s\n", debugstr_variant(name));
            hres = E_NOTIMPL;
        }
    }
    if hres == DISP_E_UNKNOWNNAME {
        return E_INVALIDARG;
    }
    if hres < 0 {
        return hres;
    }

    hres = get_domattr(This, id, core::ptr::null_mut(), core::ptr::addr_of_mut!(attr));
    if hres < 0 {
        return hres;
    }

    *ppItem = core::ptr::addr_of_mut!((*attr).IHTMLDOMAttribute_iface) as *mut IDispatch;
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLAttributeCollection2(
    iface: *mut IHTMLAttributeCollection2,
) -> *mut HTMLAttributeCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLAttributeCollection, IHTMLAttributeCollection2_iface)) as *mut HTMLAttributeCollection
}
unsafe extern "system" fn HTMLAttributeCollection2_QueryInterface(
    iface: *mut IHTMLAttributeCollection2,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    return IHTMLAttributeCollection_QueryInterface(
        core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLAttributeCollection2_AddRef(iface: *mut IHTMLAttributeCollection2) -> ULONG {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    return IHTMLAttributeCollection_AddRef(core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface));
}

unsafe extern "system" fn HTMLAttributeCollection2_Release(iface: *mut IHTMLAttributeCollection2) -> ULONG {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    return IHTMLAttributeCollection_Release(core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface));
}

unsafe extern "system" fn HTMLAttributeCollection2_GetTypeInfoCount(iface: *mut IHTMLAttributeCollection2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLAttributeCollection2_GetTypeInfo(
    iface: *mut IHTMLAttributeCollection2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLAttributeCollection2_GetIDsOfNames(
    mut iface: *mut IHTMLAttributeCollection2,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLAttributeCollection2_Invoke(
    iface: *mut IHTMLAttributeCollection2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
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

unsafe extern "system" fn HTMLAttributeCollection2_getNamedItem(
    iface: *mut IHTMLAttributeCollection2,
    bstrName: BSTR,
    newretNode: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    let mut attr: *mut HTMLDOMAttribute = core::ptr::null_mut::<HTMLDOMAttribute>();
    let mut id: DISPID = 0;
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
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAttributeCollection2_getNamedItem\0" as *const u8 as *const ::core::ffi::c_char,
            4578 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrName as *const WCHAR),
            newretNode,
        );
    }

    hres = get_attr_dispid_by_name(This, bstrName, &raw mut id);
    if hres == DISP_E_UNKNOWNNAME {
        *newretNode = core::ptr::null_mut::<IHTMLDOMAttribute>();
        return S_OK;
    } else if hres < 0 {
        return hres;
    }

    hres = get_domattr(This, id, core::ptr::null_mut::<LONG>(), &raw mut attr);
    if hres < 0 {
        return hres;
    }

    *newretNode = &raw mut (*attr).IHTMLDOMAttribute_iface;
    return S_OK;
}
unsafe extern "system" fn HTMLAttributeCollection2_setNamedItem(
    mut iface: *mut IHTMLAttributeCollection2,
    mut ppNode: *mut IHTMLDOMAttribute,
    mut newretNode: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    DPRINT1!("(%p)->(%p %p)\n", This, ppNode, newretNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAttributeCollection2_removeNamedItem(
    mut iface: *mut IHTMLAttributeCollection2,
    mut bstrName: BSTR,
    mut newretNode: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAttributeCollection2_removeNamedItem\0" as *const u8
                as *const ::core::ffi::c_char,
            4608 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrName as *const WCHAR),
            newretNode,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLAttributeCollection3(
    iface: *mut IHTMLAttributeCollection3,
) -> *mut HTMLAttributeCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLAttributeCollection, IHTMLAttributeCollection3_iface)) as *mut HTMLAttributeCollection
}
unsafe extern "system" fn HTMLAttributeCollection3_QueryInterface(iface: *mut IHTMLAttributeCollection3, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return IHTMLAttributeCollection_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface), riid, ppv);
}
unsafe extern "system" fn HTMLAttributeCollection3_AddRef(iface: *mut IHTMLAttributeCollection3) -> ULONG {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return IHTMLAttributeCollection_AddRef(core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface));
}

unsafe extern "system" fn HTMLAttributeCollection3_Release(iface: *mut IHTMLAttributeCollection3) -> ULONG {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return IHTMLAttributeCollection_Release(core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface));
}

unsafe extern "system" fn HTMLAttributeCollection3_GetTypeInfoCount(
    iface: *mut IHTMLAttributeCollection3,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLAttributeCollection3_GetTypeInfo(iface: *mut IHTMLAttributeCollection3, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLAttributeCollection3_GetIDsOfNames(
    iface: *mut IHTMLAttributeCollection3,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLAttributeCollection3_Invoke(
    iface: *mut IHTMLAttributeCollection3,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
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
unsafe extern "system" fn HTMLAttributeCollection3_getNamedItem(
    iface: *mut IHTMLAttributeCollection3,
    bstrName: BSTR,
    ppNodeOut: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return IHTMLAttributeCollection2_getNamedItem(core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection2_iface), bstrName, ppNodeOut);
}

unsafe extern "system" fn HTMLAttributeCollection3_setNamedItem(
    iface: *mut IHTMLAttributeCollection3,
    pNodeIn: *mut IHTMLDOMAttribute,
    ppNodeOut: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0".as_ptr() as *const i8,
            b"HTMLAttributeCollection3_setNamedItem\0".as_ptr() as *const i8,
            4689i32,
            b"(%p)->(%p %p)\n\0".as_ptr() as *const i8,
            This,
            pNodeIn,
            ppNodeOut,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAttributeCollection3_removeNamedItem(
    iface: *mut IHTMLAttributeCollection3,
    bstrName: BSTR,
    ppNodeOut: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAttributeCollection3_item(
    mut iface: *mut IHTMLAttributeCollection3,
    mut index: LONG,
    mut ppNodeOut: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    let mut attr: *mut HTMLDOMAttribute = ::core::ptr::null_mut::<HTMLDOMAttribute>();
    let mut id: DISPID = 0;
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
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAttributeCollection3_item\0" as *const u8 as *const ::core::ffi::c_char,
            4708 as ::core::ffi::c_int,
            b"(%p)->(%d %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            index,
            ppNodeOut,
        );
    }
    hres = get_attr_dispid_by_idx(This, &raw mut index, &raw mut id);
    if hres == DISP_E_UNKNOWNNAME {
        return E_INVALIDARG;
    }
    if hres < 0 {
        return hres;
    }
    hres = get_domattr(This, id, ::core::ptr::null_mut::<LONG>(), &raw mut attr);
    if hres < 0 {
        return hres;
    }
    *ppNodeOut = &raw mut (*attr).IHTMLDOMAttribute_iface;
    return S_OK;
}

unsafe extern "system" fn HTMLAttributeCollection3_get_length(
    iface: *mut IHTMLAttributeCollection3,
    p: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = impl_from_IHTMLAttributeCollection3(iface);
    return IHTMLAttributeCollection_get_length(core::ptr::addr_of_mut!((*This).IHTMLAttributeCollection_iface), p);
}

unsafe extern "C" fn HTMLAttributeCollection_from_DispatchEx(
    iface: *mut DispatchEx,
) -> *mut HTMLAttributeCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLAttributeCollection, dispex)) as *mut HTMLAttributeCollection
}

unsafe extern "C" fn HTMLAttributeCollection_get_dispid(
    mut dispex: *mut DispatchEx,
    mut name: BSTR,
    mut flags: DWORD,
    mut dispid: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLAttributeCollection = HTMLAttributeCollection_from_DispatchEx(dispex);
    let mut attr: *mut HTMLDOMAttribute = core::ptr::null_mut::<HTMLDOMAttribute>();
    let mut pos: LONG = 0;
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlelem.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLAttributeCollection_get_dispid\0" as *const u8 as *const core::ffi::c_char,
            4757 as core::ffi::c_int,
            b"(%p)->(%s %x %p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_w(name as *const WCHAR),
            flags,
            dispid,
        );
    }

    hres = get_attr_dispid_by_name(This, name, dispid);
    if hres < 0 {
        return hres;
    }

    hres = get_domattr(This, *dispid, &raw mut pos, &raw mut attr);
    if hres < 0 {
        return hres;
    }
    IHTMLDOMAttribute_Release(&raw mut (*attr).IHTMLDOMAttribute_iface);

    *dispid = (MSHTML_DISPID_CUSTOM_MIN + pos) as DISPID;
    return S_OK;
}

unsafe extern "C" fn HTMLAttributeCollection_invoke(
    dispex: *mut DispatchEx,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let This: *mut HTMLAttributeCollection = HTMLAttributeCollection_from_DispatchEx(dispex);

    match flags {
        DISPATCH_PROPERTYGET => {
            let mut iter: *mut HTMLDOMAttribute = core::ptr::null_mut::<HTMLDOMAttribute>();
            let mut pos: DWORD = 0;

            pos = (id as i32 - MSHTML_DISPID_CUSTOM_MIN) as DWORD;

            iter = ((*This).attrs.next as *mut u8).offset(
                -(core::mem::offset_of!(HTMLDOMAttribute, entry) as isize),
            ) as *mut HTMLDOMAttribute;
            while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*This).attrs) {
                if pos == 0 {
                    IHTMLDOMAttribute_AddRef(core::ptr::addr_of_mut!((*iter).IHTMLDOMAttribute_iface));
                    (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
                    (*res).n1.n2.n3.pdispVal =
                        core::ptr::addr_of_mut!((*iter).IHTMLDOMAttribute_iface) as *mut IDispatch;
                    return S_OK;
                }
                pos = pos.wrapping_sub(1);
                iter = ((*iter).entry.next as *mut u8).offset(
                    -(core::mem::offset_of!(HTMLDOMAttribute, entry) as isize),
                ) as *mut HTMLDOMAttribute;
            }

            WARN!("invalid arg\n");
            return E_INVALIDARG;
        }

        _ => {
            FIXME!("unimplemented flags %x\n", flags);
            return E_NOTIMPL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLElement_get_attr_col(iface: *mut HTMLDOMNode, ac: *mut *mut HTMLAttributeCollection) -> HRESULT {
    let mut This: *mut HTMLElement = impl_from_HTMLDOMNode(iface);

    if !(*This).attrs.is_null() {
        IHTMLAttributeCollection_AddRef(&raw mut (*(*This).attrs).IHTMLAttributeCollection_iface);
        *ac = (*This).attrs;
        return S_OK;
    }

    (*This).attrs = heap_alloc_zero(core::mem::size_of::<HTMLAttributeCollection>() as size_t) as *mut HTMLAttributeCollection;
    if (*This).attrs.is_null() {
        return E_OUTOFMEMORY;
    }

    (*(*This).attrs).IHTMLAttributeCollection_iface.lpVtbl = &raw const HTMLAttributeCollectionVtbl;
    (*(*This).attrs).IHTMLAttributeCollection2_iface.lpVtbl = &raw const HTMLAttributeCollection2Vtbl;
    (*(*This).attrs).IHTMLAttributeCollection3_iface.lpVtbl = &raw const HTMLAttributeCollection3Vtbl;
    (*(*This).attrs).ref_ = 2 as LONG;

    (*(*This).attrs).elem = This;
    list_init(&raw mut (*(*This).attrs).attrs);
    init_dispex(
        &raw mut (*(*This).attrs).dispex,
        &raw mut (*(*This).attrs).IHTMLAttributeCollection_iface as *mut IUnknown,
        &raw mut HTMLAttributeCollection_dispex,
    );

    *ac = (*This).attrs;
    return S_OK;
}

// COM vtable tables — generated from htmlelem.c by vtbl_gen.py
/// htmlelem.c:489 `static const IHTMLRectVtbl HTMLRectVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLRectVtbl: IHTMLRectVtbl = IHTMLRectVtbl {
    QueryInterface: Some(HTMLRect_QueryInterface),
    AddRef: Some(HTMLRect_AddRef),
    Release: Some(HTMLRect_Release),
    GetTypeInfoCount: Some(HTMLRect_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLRect_GetTypeInfo),
    GetIDsOfNames: Some(HTMLRect_GetIDsOfNames),
    Invoke: Some(HTMLRect_Invoke),
    put_left: Some(HTMLRect_put_left),
    get_left: Some(HTMLRect_get_left),
    put_top: Some(HTMLRect_put_top),
    get_top: Some(HTMLRect_get_top),
    put_right: Some(HTMLRect_put_right),
    get_right: Some(HTMLRect_get_right),
    put_bottom: Some(HTMLRect_put_bottom),
    get_bottom: Some(HTMLRect_get_bottom),
};

/// htmlelem.c:1865 `static const IHTMLElementVtbl HTMLElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLElementVtbl: IHTMLElementVtbl = IHTMLElementVtbl {
    QueryInterface: Some(HTMLElement_QueryInterface),
    AddRef: Some(HTMLElement_AddRef),
    Release: Some(HTMLElement_Release),
    GetTypeInfoCount: Some(HTMLElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLElement_GetIDsOfNames),
    Invoke: Some(HTMLElement_Invoke),
    setAttribute: Some(HTMLElement_setAttribute),
    getAttribute: Some(HTMLElement_getAttribute),
    removeAttribute: Some(HTMLElement_removeAttribute),
    put_className: Some(HTMLElement_put_className),
    get_className: Some(HTMLElement_get_className),
    put_id: Some(HTMLElement_put_id),
    get_id: Some(HTMLElement_get_id),
    get_tagName: Some(HTMLElement_get_tagName),
    get_parentElement: Some(HTMLElement_get_parentElement),
    get_style: Some(HTMLElement_get_style),
    put_onhelp: Some(HTMLElement_put_onhelp),
    get_onhelp: Some(HTMLElement_get_onhelp),
    put_onclick: Some(HTMLElement_put_onclick),
    get_onclick: Some(HTMLElement_get_onclick),
    put_ondblclick: Some(HTMLElement_put_ondblclick),
    get_ondblclick: Some(HTMLElement_get_ondblclick),
    put_onkeydown: Some(HTMLElement_put_onkeydown),
    get_onkeydown: Some(HTMLElement_get_onkeydown),
    put_onkeyup: Some(HTMLElement_put_onkeyup),
    get_onkeyup: Some(HTMLElement_get_onkeyup),
    put_onkeypress: Some(HTMLElement_put_onkeypress),
    get_onkeypress: Some(HTMLElement_get_onkeypress),
    put_onmouseout: Some(HTMLElement_put_onmouseout),
    get_onmouseout: Some(HTMLElement_get_onmouseout),
    put_onmouseover: Some(HTMLElement_put_onmouseover),
    get_onmouseover: Some(HTMLElement_get_onmouseover),
    put_onmousemove: Some(HTMLElement_put_onmousemove),
    get_onmousemove: Some(HTMLElement_get_onmousemove),
    put_onmousedown: Some(HTMLElement_put_onmousedown),
    get_onmousedown: Some(HTMLElement_get_onmousedown),
    put_onmouseup: Some(HTMLElement_put_onmouseup),
    get_onmouseup: Some(HTMLElement_get_onmouseup),
    get_document: Some(HTMLElement_get_document),
    put_title: Some(HTMLElement_put_title),
    get_title: Some(HTMLElement_get_title),
    put_language: Some(HTMLElement_put_language),
    get_language: Some(HTMLElement_get_language),
    put_onselectstart: Some(HTMLElement_put_onselectstart),
    get_onselectstart: Some(HTMLElement_get_onselectstart),
    scrollIntoView: Some(HTMLElement_scrollIntoView),
    contains: Some(HTMLElement_contains),
    get_sourceIndex: Some(HTMLElement_get_sourceIndex),
    get_recordNumber: Some(HTMLElement_get_recordNumber),
    put_lang: Some(HTMLElement_put_lang),
    get_lang: Some(HTMLElement_get_lang),
    get_offsetLeft: Some(HTMLElement_get_offsetLeft),
    get_offsetTop: Some(HTMLElement_get_offsetTop),
    get_offsetWidth: Some(HTMLElement_get_offsetWidth),
    get_offsetHeight: Some(HTMLElement_get_offsetHeight),
    get_offsetParent: Some(HTMLElement_get_offsetParent),
    put_innerHTML: Some(HTMLElement_put_innerHTML),
    get_innerHTML: Some(HTMLElement_get_innerHTML),
    put_innerText: Some(HTMLElement_put_innerText),
    get_innerText: Some(HTMLElement_get_innerText),
    put_outerHTML: Some(HTMLElement_put_outerHTML),
    get_outerHTML: Some(HTMLElement_get_outerHTML),
    put_outerText: Some(HTMLElement_put_outerText),
    get_outerText: Some(HTMLElement_get_outerText),
    insertAdjacentHTML: Some(HTMLElement_insertAdjacentHTML),
    insertAdjacentText: Some(HTMLElement_insertAdjacentText),
    get_parentTextEdit: Some(HTMLElement_get_parentTextEdit),
    get_isTextEdit: Some(HTMLElement_get_isTextEdit),
    click: Some(HTMLElement_click),
    get_filters: Some(HTMLElement_get_filters),
    put_ondragstart: Some(HTMLElement_put_ondragstart),
    get_ondragstart: Some(HTMLElement_get_ondragstart),
    toString: Some(HTMLElement_toString),
    put_onbeforeupdate: Some(HTMLElement_put_onbeforeupdate),
    get_onbeforeupdate: Some(HTMLElement_get_onbeforeupdate),
    put_onafterupdate: Some(HTMLElement_put_onafterupdate),
    get_onafterupdate: Some(HTMLElement_get_onafterupdate),
    put_onerrorupdate: Some(HTMLElement_put_onerrorupdate),
    get_onerrorupdate: Some(HTMLElement_get_onerrorupdate),
    put_onrowexit: Some(HTMLElement_put_onrowexit),
    get_onrowexit: Some(HTMLElement_get_onrowexit),
    put_onrowenter: Some(HTMLElement_put_onrowenter),
    get_onrowenter: Some(HTMLElement_get_onrowenter),
    put_ondatasetchanged: Some(HTMLElement_put_ondatasetchanged),
    get_ondatasetchanged: Some(HTMLElement_get_ondatasetchanged),
    put_ondataavailable: Some(HTMLElement_put_ondataavailable),
    get_ondataavailable: Some(HTMLElement_get_ondataavailable),
    put_ondatasetcomplete: Some(HTMLElement_put_ondatasetcomplete),
    get_ondatasetcomplete: Some(HTMLElement_get_ondatasetcomplete),
    put_onfilterchange: Some(HTMLElement_put_onfilterchange),
    get_onfilterchange: Some(HTMLElement_get_onfilterchange),
    get_children: Some(HTMLElement_get_children),
    get_all: Some(HTMLElement_get_all),
};

/// htmlelem.c:2977 `static const IHTMLElement2Vtbl HTMLElement2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLElement2Vtbl: IHTMLElement2Vtbl = IHTMLElement2Vtbl {
    QueryInterface: Some(HTMLElement2_QueryInterface),
    AddRef: Some(HTMLElement2_AddRef),
    Release: Some(HTMLElement2_Release),
    GetTypeInfoCount: Some(HTMLElement2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLElement2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLElement2_GetIDsOfNames),
    Invoke: Some(HTMLElement2_Invoke),
    get_scopeName: Some(HTMLElement2_get_scopeName),
    setCapture: Some(HTMLElement2_setCapture),
    releaseCapture: Some(HTMLElement2_releaseCapture),
    put_onlosecapture: Some(HTMLElement2_put_onlosecapture),
    get_onlosecapture: Some(HTMLElement2_get_onlosecapture),
    componentFromPoint: Some(HTMLElement2_componentFromPoint),
    doScroll: Some(HTMLElement2_doScroll),
    put_onscroll: Some(HTMLElement2_put_onscroll),
    get_onscroll: Some(HTMLElement2_get_onscroll),
    put_ondrag: Some(HTMLElement2_put_ondrag),
    get_ondrag: Some(HTMLElement2_get_ondrag),
    put_ondragend: Some(HTMLElement2_put_ondragend),
    get_ondragend: Some(HTMLElement2_get_ondragend),
    put_ondragenter: Some(HTMLElement2_put_ondragenter),
    get_ondragenter: Some(HTMLElement2_get_ondragenter),
    put_ondragover: Some(HTMLElement2_put_ondragover),
    get_ondragover: Some(HTMLElement2_get_ondragover),
    put_ondragleave: Some(HTMLElement2_put_ondragleave),
    get_ondragleave: Some(HTMLElement2_get_ondragleave),
    put_ondrop: Some(HTMLElement2_put_ondrop),
    get_ondrop: Some(HTMLElement2_get_ondrop),
    put_onbeforecut: Some(HTMLElement2_put_onbeforecut),
    get_onbeforecut: Some(HTMLElement2_get_onbeforecut),
    put_oncut: Some(HTMLElement2_put_oncut),
    get_oncut: Some(HTMLElement2_get_oncut),
    put_onbeforecopy: Some(HTMLElement2_put_onbeforecopy),
    get_onbeforecopy: Some(HTMLElement2_get_onbeforecopy),
    put_oncopy: Some(HTMLElement2_put_oncopy),
    get_oncopy: Some(HTMLElement2_get_oncopy),
    put_onbeforepaste: Some(HTMLElement2_put_onbeforepaste),
    get_onbeforepaste: Some(HTMLElement2_get_onbeforepaste),
    put_onpaste: Some(HTMLElement2_put_onpaste),
    get_onpaste: Some(HTMLElement2_get_onpaste),
    get_currentStyle: Some(HTMLElement2_get_currentStyle),
    put_onpropertychange: Some(HTMLElement2_put_onpropertychange),
    get_onpropertychange: Some(HTMLElement2_get_onpropertychange),
    getClientRects: Some(HTMLElement2_getClientRects),
    getBoundingClientRect: Some(HTMLElement2_getBoundingClientRect),
    setExpression: Some(HTMLElement2_setExpression),
    getExpression: Some(HTMLElement2_getExpression),
    removeExpression: Some(HTMLElement2_removeExpression),
    put_tabIndex: Some(HTMLElement2_put_tabIndex),
    get_tabIndex: Some(HTMLElement2_get_tabIndex),
    focus: Some(HTMLElement2_focus),
    put_accessKey: Some(HTMLElement2_put_accessKey),
    get_accessKey: Some(HTMLElement2_get_accessKey),
    put_onblur: Some(HTMLElement2_put_onblur),
    get_onblur: Some(HTMLElement2_get_onblur),
    put_onfocus: Some(HTMLElement2_put_onfocus),
    get_onfocus: Some(HTMLElement2_get_onfocus),
    put_onresize: Some(HTMLElement2_put_onresize),
    get_onresize: Some(HTMLElement2_get_onresize),
    blur: Some(HTMLElement2_blur),
    addFilter: Some(HTMLElement2_addFilter),
    removeFilter: Some(HTMLElement2_removeFilter),
    get_clientHeight: Some(HTMLElement2_get_clientHeight),
    get_clientWidth: Some(HTMLElement2_get_clientWidth),
    get_clientTop: Some(HTMLElement2_get_clientTop),
    get_clientLeft: Some(HTMLElement2_get_clientLeft),
    attachEvent: Some(HTMLElement2_attachEvent),
    detachEvent: Some(HTMLElement2_detachEvent),
    get_readyState: Some(HTMLElement2_get_readyState),
    put_onreadystatechange: Some(HTMLElement2_put_onreadystatechange),
    get_onreadystatechange: Some(HTMLElement2_get_onreadystatechange),
    put_onrowsdelete: Some(HTMLElement2_put_onrowsdelete),
    get_onrowsdelete: Some(HTMLElement2_get_onrowsdelete),
    put_onrowsinserted: Some(HTMLElement2_put_onrowsinserted),
    get_onrowsinserted: Some(HTMLElement2_get_onrowsinserted),
    put_oncellchange: Some(HTMLElement2_put_oncellchange),
    get_oncellchange: Some(HTMLElement2_get_oncellchange),
    put_dir: Some(HTMLElement2_put_dir),
    get_dir: Some(HTMLElement2_get_dir),
    createControlRange: Some(HTMLElement2_createControlRange),
    get_scrollHeight: Some(HTMLElement2_get_scrollHeight),
    get_scrollWidth: Some(HTMLElement2_get_scrollWidth),
    put_scrollTop: Some(HTMLElement2_put_scrollTop),
    get_scrollTop: Some(HTMLElement2_get_scrollTop),
    put_scrollLeft: Some(HTMLElement2_put_scrollLeft),
    get_scrollLeft: Some(HTMLElement2_get_scrollLeft),
    clearAttributes: Some(HTMLElement2_clearAttributes),
    mergeAttributes: Some(HTMLElement2_mergeAttributes),
    put_oncontextmenu: Some(HTMLElement2_put_oncontextmenu),
    get_oncontextmenu: Some(HTMLElement2_get_oncontextmenu),
    insertAdjacentElement: Some(HTMLElement2_insertAdjacentElement),
    applyElement: Some(HTMLElement2_applyElement),
    getAdjacentText: Some(HTMLElement2_getAdjacentText),
    replaceAdjacentText: Some(HTMLElement2_replaceAdjacentText),
    get_canHaveChildren: Some(HTMLElement2_get_canHandleChildren),
    addBehavior: Some(HTMLElement2_addBehavior),
    removeBehavior: Some(HTMLElement2_removeBehavior),
    get_runtimeStyle: Some(HTMLElement2_get_runtimeStyle),
    get_behaviorUrns: Some(HTMLElement2_get_behaviorUrns),
    put_tagUrn: Some(HTMLElement2_put_tagUrn),
    get_tagUrn: Some(HTMLElement2_get_tagUrn),
    put_onbeforeeditfocus: Some(HTMLElement2_put_onbeforeeditfocus),
    get_onbeforeeditfocus: Some(HTMLElement2_get_onbeforeeditfocus),
    get_readyStateValue: Some(HTMLElement2_get_readyStateValue),
    getElementsByTagName: Some(HTMLElement2_getElementsByTagName),
};

/// htmlelem.c:3501 `static const IHTMLElement3Vtbl HTMLElement3Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLElement3Vtbl: IHTMLElement3Vtbl = IHTMLElement3Vtbl {
    QueryInterface: Some(HTMLElement3_QueryInterface),
    AddRef: Some(HTMLElement3_AddRef),
    Release: Some(HTMLElement3_Release),
    GetTypeInfoCount: Some(HTMLElement3_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLElement3_GetTypeInfo),
    GetIDsOfNames: Some(HTMLElement3_GetIDsOfNames),
    Invoke: Some(HTMLElement3_Invoke),
    mergeAttributes: Some(HTMLElement3_mergeAttributes),
    get_isMultiLine: Some(HTMLElement3_get_isMultiLine),
    get_canHaveHTML: Some(HTMLElement3_get_canHaveHTML),
    put_onlayoutcomplete: Some(HTMLElement3_put_onlayoutcomplete),
    get_onlayoutcomplete: Some(HTMLElement3_get_onlayoutcomplete),
    put_onpage: Some(HTMLElement3_put_onpage),
    get_onpage: Some(HTMLElement3_get_onpage),
    put_inflateBlock: Some(HTMLElement3_put_inflateBlock),
    get_inflateBlock: Some(HTMLElement3_get_inflateBlock),
    put_onbeforedeactivate: Some(HTMLElement3_put_onbeforedeactivate),
    get_onbeforedeactivate: Some(HTMLElement3_get_onbeforedeactivate),
    setActive: Some(HTMLElement3_setActive),
    put_contentEditable: Some(HTMLElement3_put_contentEditable),
    get_contentEditable: Some(HTMLElement3_get_contentEditable),
    get_isContentEditable: Some(HTMLElement3_get_isContentEditable),
    put_hideFocus: Some(HTMLElement3_put_hideFocus),
    get_hideFocus: Some(HTMLElement3_get_hideFocus),
    put_disabled: Some(HTMLElement3_put_disabled),
    get_disabled: Some(HTMLElement3_get_disabled),
    get_isDisabled: Some(HTMLElement3_get_isDisabled),
    put_onmove: Some(HTMLElement3_put_onmove),
    get_onmove: Some(HTMLElement3_get_onmove),
    put_oncontrolselect: Some(HTMLElement3_put_oncontrolselect),
    get_oncontrolselect: Some(HTMLElement3_get_oncontrolselect),
    fireEvent: Some(HTMLElement3_fireEvent),
    put_onresizestart: Some(HTMLElement3_put_onresizestart),
    get_onresizestart: Some(HTMLElement3_get_onresizestart),
    put_onresizeend: Some(HTMLElement3_put_onresizeend),
    get_onresizeend: Some(HTMLElement3_get_onresizeend),
    put_onmovestart: Some(HTMLElement3_put_onmovestart),
    get_onmovestart: Some(HTMLElement3_get_onmovestart),
    put_onmoveend: Some(HTMLElement3_put_onmoveend),
    get_onmoveend: Some(HTMLElement3_get_onmoveend),
    put_onmouseenter: Some(HTMLElement3_put_onmousecenter),
    get_onmouseenter: Some(HTMLElement3_get_onmousecenter),
    put_onmouseleave: Some(HTMLElement3_put_onmouseleave),
    get_onmouseleave: Some(HTMLElement3_get_onmouseleave),
    put_onactivate: Some(HTMLElement3_put_onactivate),
    get_onactivate: Some(HTMLElement3_get_onactivate),
    put_ondeactivate: Some(HTMLElement3_put_ondeactivate),
    get_ondeactivate: Some(HTMLElement3_get_ondeactivate),
    dragDrop: Some(HTMLElement3_dragDrop),
    get_glyphMode: Some(HTMLElement3_get_glyphMode),
};

/// htmlelem.c:3711 `static const IHTMLElement4Vtbl HTMLElement4Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLElement4Vtbl: IHTMLElement4Vtbl = IHTMLElement4Vtbl {
    QueryInterface: Some(HTMLElement4_QueryInterface),
    AddRef: Some(HTMLElement4_AddRef),
    Release: Some(HTMLElement4_Release),
    GetTypeInfoCount: Some(HTMLElement4_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLElement4_GetTypeInfo),
    GetIDsOfNames: Some(HTMLElement4_GetIDsOfNames),
    Invoke: Some(HTMLElement4_Invoke),
    put_onmousewheel: Some(HTMLElement4_put_onmousewheel),
    get_onmousewheel: Some(HTMLElement4_get_onmousewheel),
    normalize: Some(HTMLElement4_normalize),
    getAttributeNode: Some(HTMLElement4_getAttributeNode),
    setAttributeNode: Some(HTMLElement4_setAttributeNode),
    removeAttributeNode: Some(HTMLElement4_removeAttributeNode),
    put_onbeforeactivate: Some(HTMLElement4_put_onbeforeactivate),
    get_onbeforeactivate: Some(HTMLElement4_get_onbeforeactivate),
    put_onfocusin: Some(HTMLElement4_put_onfocusin),
    get_onfocusin: Some(HTMLElement4_get_onfocusin),
    put_onfocusout: Some(HTMLElement4_put_onfocusout),
    get_onfocusout: Some(HTMLElement4_get_onfocusout),
};

/// htmlelem.c:3852 `static const NodeImplVtbl HTMLElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLElement_QI),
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
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: None,
    unlink: None,
    is_text_edit: None,
};

/// htmlelem.c:4198 `static const IHTMLFiltersCollectionVtbl HTMLFiltersCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLFiltersCollectionVtbl: IHTMLFiltersCollectionVtbl = IHTMLFiltersCollectionVtbl {
    QueryInterface: Some(HTMLFiltersCollection_QueryInterface),
    AddRef: Some(HTMLFiltersCollection_AddRef),
    Release: Some(HTMLFiltersCollection_Release),
    GetTypeInfoCount: Some(HTMLFiltersCollection_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLFiltersCollection_GetTypeInfo),
    GetIDsOfNames: Some(HTMLFiltersCollection_GetIDsOfNames),
    Invoke: Some(HTMLFiltersCollection_Invoke),
    get_length: Some(HTMLFiltersCollection_get_length),
    get__newEnum: Some(HTMLFiltersCollection_get__newEnum),
    item: Some(HTMLFiltersCollection_item),
};

/// htmlelem.c:4504 `static const IHTMLAttributeCollectionVtbl HTMLAttributeCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLAttributeCollectionVtbl: IHTMLAttributeCollectionVtbl = IHTMLAttributeCollectionVtbl {
    QueryInterface: Some(HTMLAttributeCollection_QueryInterface),
    AddRef: Some(HTMLAttributeCollection_AddRef),
    Release: Some(HTMLAttributeCollection_Release),
    GetTypeInfoCount: Some(HTMLAttributeCollection_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLAttributeCollection_GetTypeInfo),
    GetIDsOfNames: Some(HTMLAttributeCollection_GetIDsOfNames),
    Invoke: Some(HTMLAttributeCollection_Invoke),
    get_length: Some(HTMLAttributeCollection_get_length),
    get__newEnum: Some(HTMLAttributeCollection__newEnum),
    item: Some(HTMLAttributeCollection_item),
};

/// htmlelem.c:4612 `static const IHTMLAttributeCollection2Vtbl HTMLAttributeCollection2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLAttributeCollection2Vtbl: IHTMLAttributeCollection2Vtbl = IHTMLAttributeCollection2Vtbl {
    QueryInterface: Some(HTMLAttributeCollection2_QueryInterface),
    AddRef: Some(HTMLAttributeCollection2_AddRef),
    Release: Some(HTMLAttributeCollection2_Release),
    GetTypeInfoCount: Some(HTMLAttributeCollection2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLAttributeCollection2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLAttributeCollection2_GetIDsOfNames),
    Invoke: Some(HTMLAttributeCollection2_Invoke),
    getNamedItem: Some(HTMLAttributeCollection2_getNamedItem),
    setNamedItem: Some(HTMLAttributeCollection2_setNamedItem),
    removeNamedItem: Some(HTMLAttributeCollection2_removeNamedItem),
};

/// htmlelem.c:4730 `static const IHTMLAttributeCollection3Vtbl HTMLAttributeCollection3Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLAttributeCollection3Vtbl: IHTMLAttributeCollection3Vtbl = IHTMLAttributeCollection3Vtbl {
    QueryInterface: Some(HTMLAttributeCollection3_QueryInterface),
    AddRef: Some(HTMLAttributeCollection3_AddRef),
    Release: Some(HTMLAttributeCollection3_Release),
    GetTypeInfoCount: Some(HTMLAttributeCollection3_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLAttributeCollection3_GetTypeInfo),
    GetIDsOfNames: Some(HTMLAttributeCollection3_GetIDsOfNames),
    Invoke: Some(HTMLAttributeCollection3_Invoke),
    getNamedItem: Some(HTMLAttributeCollection3_getNamedItem),
    setNamedItem: Some(HTMLAttributeCollection3_setNamedItem),
    removeNamedItem: Some(HTMLAttributeCollection3_removeNamedItem),
    item: Some(HTMLAttributeCollection3_item),
    get_length: Some(HTMLAttributeCollection3_get_length),
};
// enforce_import_abi: moved 1 import decl(s) into the extern block their
// exporting DLL's .spec requires: _assert->C.
// The CRT is cdecl, Win32 is stdcall, and the C source does not say which is which —
// a wrong guess is a silent i386 stack walk on every call. The .spec is the truth.
extern "C" {
    fn _assert(cond: *const ::core::ffi::c_char, file: *const ::core::ffi::c_char, line: ::core::ffi::c_uint);
}
