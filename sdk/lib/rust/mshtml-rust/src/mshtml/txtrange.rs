use crate::mshtml::htmlelem::create_nselem;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::htmlnode::get_node;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::nsembed::nsAString_Finish;
use crate::mshtml::nsembed::nsAString_GetData;
use crate::mshtml::nsembed::nsAString_Init;
use crate::mshtml::nsembed::nsAString_InitDepend;
use crate::mshtml::nsembed::nsnode_to_nsstring;
use crate::mshtml::dispex::release_dispex;
use crate::mshtml::htmlelem::unsafe_impl_from_IHTMLElement;
use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: i32, ch: *mut core::ffi::c_void, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: i32, fmt: *const core::ffi::c_char, ... ) -> i32;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut brW: [WCHAR; 3] = [
    'b' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut hrW: [WCHAR; 3] = [
    'h' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut HTMLTxtRange_iface_tids: [tid_t; 2] = [IHTMLTxtRange_tid, NULL_tid];

static mut HTMLTxtRange_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IHTMLTxtRange_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLTxtRange_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLTxtRange {
    pub dispex: DispatchEx,
    pub IHTMLTxtRange_iface: IHTMLTxtRange,
    pub IOleCommandTarget_iface: IOleCommandTarget,

    pub ref_: LONG,

    pub nsrange: *mut nsIDOMRange,
    pub doc: *mut HTMLDocumentNode,

    pub entry: list,
}
pub type PHTMLTxtRange = *mut HTMLTxtRange;

#[repr(C)]
pub struct wstrbuf_t {
    pub buf: *mut WCHAR,
    pub len: DWORD,
    pub size: DWORD,
}
pub type Pwstrbuf_t = *mut wstrbuf_t;

#[repr(C)]
pub struct rangepoint_t {
    pub type_: UINT16,
    pub node: *mut nsIDOMNode,
    pub off: UINT32,
}
pub type Prangepoint_t = *mut rangepoint_t;

pub const RU_UNKNOWN: i32 = 0;
pub const RU_CHAR: i32 = 1;
pub const RU_WORD: i32 = 2;
pub const RU_SENTENCE: i32 = 3;
pub const RU_TEXTEDIT: i32 = 4;
pub type range_unit_t = i32;

// __WINE_DBCL_TRACE (3 in Wine's __wine_debug_class enum)

unsafe extern "C" fn get_range_object(doc: *mut HTMLDocumentNode, iface: *mut IHTMLTxtRange) -> *mut HTMLTxtRange {
    let mut iter: *mut HTMLTxtRange;

    // LIST_FOR_EACH_ENTRY(iter, &doc->range_list, HTMLTxtRange, entry)
    iter = ((*doc).range_list.next as *mut u8)
        .sub(core::mem::offset_of!(HTMLTxtRange, entry)) as *mut HTMLTxtRange;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*doc).range_list) {
        if core::ptr::addr_of_mut!((*iter).IHTMLTxtRange_iface) == iface {
            return iter;
        }
        iter = ((*iter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(HTMLTxtRange, entry)) as *mut HTMLTxtRange;
    }

    ERR!("Could not find range in document\n");
    return core::ptr::null_mut();
}

unsafe extern "C" fn string_to_unit(str: LPCWSTR) -> range_unit_t {
    static characterW: [u16; 10] = [0x0063u16, 0x0068, 0x0061, 0x0072, 0x0061, 0x0063, 0x0074, 0x0065, 0x0072, 0x0000];
    static wordW: [u16; 5] = [0x0077u16, 0x006F, 0x0072, 0x0064, 0x0000];
    static sentenceW: [u16; 9] = [0x0073u16, 0x0065, 0x006E, 0x0074, 0x0065, 0x006E, 0x0063, 0x0065, 0x0000];
    static texteditW: [u16; 9] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x0065, 0x0064, 0x0069, 0x0074, 0x0000];

    if strcmpiW(str, characterW.as_ptr()) == 0 {
        return RU_CHAR;
    }
    if strcmpiW(str, wordW.as_ptr()) == 0 {
        return RU_WORD;
    }
    if strcmpiW(str, sentenceW.as_ptr()) == 0 {
        return RU_SENTENCE;
    }
    if strcmpiW(str, texteditW.as_ptr()) == 0 {
        return RU_TEXTEDIT;
    }

    return RU_UNKNOWN;
}

unsafe extern "C" fn string_to_nscmptype(str: LPCWSTR) -> ::core::ffi::c_int {
    static seW: [u16; 11] = [
    0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x0054, 0x006F, 0x0045, 0x006E, 0x0064,
    0x0000,
];
    static ssW: [u16; 13] = [
    0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x0054, 0x006F, 0x0053, 0x0074, 0x0061,
    0x0072, 0x0074, 0x0000,
];
    static esW: [u16; 11] = [
    0x0045u16, 0x006E, 0x0064, 0x0054, 0x006F, 0x0053, 0x0074, 0x0061, 0x0072, 0x0074,
    0x0000,
];
    static eeW: [u16; 9] = [0x0045u16, 0x006E, 0x0064, 0x0054, 0x006F, 0x0045, 0x006E, 0x0064, 0x0000];

    if strcmpiW(str, seW.as_ptr()) == 0 {
        return (NS_START_TO_END as i32);
    }
    if strcmpiW(str, ssW.as_ptr()) == 0 {
        return (NS_START_TO_START as i32);
    }
    if strcmpiW(str, esW.as_ptr()) == 0 {
        return (NS_END_TO_START as i32);
    }
    if strcmpiW(str, eeW.as_ptr()) == 0 {
        return (NS_END_TO_END as i32);
    }

    return -1;
}

unsafe extern "C" fn get_node_type(node: *mut nsIDOMNode) -> UINT16 {
    let mut type_0: UINT16 = 0;

    if !node.is_null() {
        nsIDOMNode_GetNodeType(node, core::ptr::addr_of_mut!(type_0));
    }

    return type_0;
}

unsafe extern "C" fn get_text_node_data(node: *mut nsIDOMNode, nsstr: *mut nsAString, str: *mut *const PRUnichar) {
    let mut nstext: *mut nsIDOMText = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMNode_QueryInterface(node, core::ptr::addr_of!(IID_nsIDOMText), &raw mut nstext as *mut *mut ::core::ffi::c_void);
    assert(nsres == NS_OK);

    nsAString_Init(nsstr, core::ptr::null());
    nsres = nsIDOMText_GetData(nstext, nsstr);
    nsIDOMText_Release(nstext);
    if NS_FAILED!(nsres) {
        ERR!("GetData failed: %08x\n", nsres);
    }

    nsAString_GetData(nsstr, str);
}

unsafe extern "C" fn get_child_node(node: *mut nsIDOMNode, off: UINT32) -> *mut nsIDOMNode {
    let mut node_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut ret: *mut nsIDOMNode = core::ptr::null_mut();
    nsIDOMNode_GetChildNodes(node, core::ptr::addr_of_mut!(node_list));
    nsIDOMNodeList_Item(node_list, off, core::ptr::addr_of_mut!(ret));
    nsIDOMNodeList_Release(node_list);

    return ret;
}

unsafe extern "C" fn get_child_index(mut parent: *mut nsIDOMNode, mut child: *mut nsIDOMNode) -> core::ffi::c_int {
    let mut node_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut ret: core::ffi::c_int = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMNode_GetChildNodes(parent, core::ptr::addr_of_mut!(node_list));
    assert(nsres == NS_OK);

    while 1 != 0 {
        nsres = nsIDOMNodeList_Item(node_list, ret as UINT32, core::ptr::addr_of_mut!(node));
        assert(nsres == NS_OK && !node.is_null());
        if node == child {
            nsIDOMNode_Release(node);
            break;
        }
        nsIDOMNode_Release(node);
        ret += 1;
    }

    nsIDOMNodeList_Release(node_list);
    return ret;
}

unsafe extern "C" fn init_rangepoint(rangepoint: *mut rangepoint_t, node: *mut nsIDOMNode, off: UINT32) {
    nsIDOMNode_AddRef(node);

    (*rangepoint).type_ = get_node_type(node);
    (*rangepoint).node = node;
    (*rangepoint).off = off;
}

unsafe extern "C" fn free_rangepoint(rangepoint: *mut rangepoint_t) {
    nsIDOMNode_Release((*rangepoint).node);
}

unsafe extern "C" fn rangepoint_cmp(point1: *const rangepoint_t, point2: *const rangepoint_t) -> BOOL {
    return ((*point1).node == (*point2).node && (*point1).off == (*point2).off) as BOOL;
}

unsafe extern "C" fn rangepoint_next_node(iter: *mut rangepoint_t) -> BOOL {
    let mut node: *mut nsIDOMNode;
    let mut off: UINT32;
    let mut nsres: nsresult;

    /* Try to move to the child node. */
    node = get_child_node((*iter).node, (*iter).off);
    if !node.is_null() {
        free_rangepoint(iter);
        init_rangepoint(iter, node, 0);
        nsIDOMNode_Release(node);
        return (TRUE) as BOOL;
    }

    /* There are no more children in the node. Move to parent. */
    nsres = nsIDOMNode_GetParentNode((*iter).node, core::ptr::addr_of_mut!(node));
    assert!(nsres == NS_OK);
    if node.is_null() {
        return (FALSE) as BOOL;
    }

    off = (get_child_index(node, (*iter).node) + 1) as UINT32;
    free_rangepoint(iter);
    init_rangepoint(iter, node, off);
    nsIDOMNode_Release(node);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_child_count(node: *mut nsIDOMNode) -> UINT32 {
    let mut node_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut ret: UINT32 = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMNode_GetChildNodes(node, core::ptr::addr_of_mut!(node_list));
    assert!(nsres == NS_OK);

    nsres = nsIDOMNodeList_GetLength(node_list, core::ptr::addr_of_mut!(ret));
    nsIDOMNodeList_Release(node_list);
    assert!(nsres == NS_OK);

    return ret;
}

unsafe extern "C" fn get_text_length(node: *mut nsIDOMNode) -> UINT32 {
    let mut nstext: *mut nsIDOMText = core::ptr::null_mut();
    let mut ret: UINT32;
    let mut nsres: nsresult;

    nsres = nsIDOMNode_QueryInterface(
        node,
        core::ptr::addr_of!(IID_nsIDOMText),
        core::ptr::addr_of_mut!(nstext) as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    nsres = nsIDOMText_GetLength(nstext, core::ptr::addr_of_mut!(ret));
    nsIDOMText_Release(nstext);
    assert(nsres == NS_OK);

    return ret;
}

unsafe extern "C" fn rangepoint_prev_node(iter: *mut rangepoint_t) -> BOOL {
    let mut node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut off: UINT32;
    let mut nsres: nsresult;

    /* Try to move to the child node. */
    if (*iter).off != 0 {
        node = get_child_node((*iter).node, (*iter).off - 1);
        assert!(!node.is_null());

        off = if (get_node_type(node)) as u32 == TEXT_NODE {
            get_text_length(node)
        } else {
            get_child_count(node)
        };
        free_rangepoint(iter);
        init_rangepoint(iter, node, off);
        nsIDOMNode_Release(node);
        return (TRUE) as BOOL;
    }

    /* There are no more children in the node. Move to parent. */
    nsres = nsIDOMNode_GetParentNode((*iter).node, core::ptr::addr_of_mut!(node));
    assert!(nsres == NS_OK);
    if node.is_null() {
        return (FALSE) as BOOL;
    }

    off = get_child_index(node, (*iter).node) as UINT32;
    free_rangepoint(iter);
    init_rangepoint(iter, node, off);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_start_point(This: *mut HTMLTxtRange, ret: *mut rangepoint_t) {
    let mut node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut off: LONG = 0;

    nsIDOMRange_GetStartContainer((*This).nsrange, core::ptr::addr_of_mut!(node));
    nsIDOMRange_GetStartOffset((*This).nsrange, core::ptr::addr_of_mut!(off));

    init_rangepoint(ret, node, off as UINT32);

    nsIDOMNode_Release(node);
}

unsafe extern "C" fn get_end_point(This: *mut HTMLTxtRange, ret: *mut rangepoint_t) {
    let mut node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut off: LONG = 0;

    nsIDOMRange_GetEndContainer((*This).nsrange, core::ptr::addr_of_mut!(node));
    nsIDOMRange_GetEndOffset((*This).nsrange, core::ptr::addr_of_mut!(off));

    init_rangepoint(ret, node, off as UINT32);

    nsIDOMNode_Release(node);
}

unsafe extern "C" fn set_start_point(This: *mut HTMLTxtRange, start: *const rangepoint_t) {
    let mut nsres: nsresult = nsIDOMRange_SetStart((*This).nsrange, (*start).node, (*start).off as LONG);
    if NS_FAILED!(nsres) {
        ERR!("failed: %08x\n", nsres);
    }
}

unsafe extern "C" fn set_end_point(This: *mut HTMLTxtRange, end: *const rangepoint_t) {
    let nsres: nsresult = nsIDOMRange_SetEnd((*This).nsrange, (*end).node, (*end).off as LONG);
    if NS_FAILED!(nsres) {
        ERR!("failed: %08x\n", nsres);
    }
}

unsafe extern "C" fn is_elem_tag(node: *mut nsIDOMNode, istag: LPCWSTR) -> BOOL {
    let mut elem: *mut nsIDOMElement = core::ptr::null_mut();
    let mut tag_str: nsAString = core::mem::zeroed();
    let mut tag: *const PRUnichar = core::ptr::null();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMNode_QueryInterface(
        node,
        core::ptr::addr_of!(IID_nsIDOMElement),
        core::ptr::addr_of_mut!(elem) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        return (FALSE) as BOOL;
    }

    nsAString_Init(core::ptr::addr_of_mut!(tag_str), core::ptr::null_mut());
    nsIDOMElement_GetTagName(elem, core::ptr::addr_of_mut!(tag_str));
    nsIDOMElement_Release(elem);
    nsAString_GetData(core::ptr::addr_of_mut!(tag_str), core::ptr::addr_of_mut!(tag));

    ret = (strcmpiW(tag, istag) == 0) as BOOL;

    nsAString_Finish(core::ptr::addr_of_mut!(tag_str));

    return ret;
}

unsafe extern "C" fn wstrbuf_init(buf: *mut wstrbuf_t) -> BOOL {
    (*buf).len = 0 as DWORD;
    (*buf).size = 16 as DWORD;
    (*buf).buf = heap_alloc(((*buf).size as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    if (*buf).buf.is_null() {
        return FALSE as BOOL;
    }
    *(*buf).buf = 0 as WCHAR;
    return TRUE as BOOL;
}

unsafe extern "C" fn wstrbuf_finish(buf: *mut wstrbuf_t) {
    heap_free((*buf).buf as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn wstrbuf_append_len(buf: *mut wstrbuf_t, str: LPCWSTR, len: ::core::ffi::c_int) {
    if (*buf).len.wrapping_add(len as DWORD) >= (*buf).size {
        (*buf).size = (2 as DWORD)
            .wrapping_mul((*buf).size)
            .wrapping_add(len as DWORD);
        (*buf).buf = heap_realloc(
            (*buf).buf as *mut ::core::ffi::c_void,
            ((*buf).size as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
        ) as *mut WCHAR;
    }

    memcpy(
        (*buf).buf.offset((*buf).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
    );
    (*buf).len = (*buf).len.wrapping_add(len as DWORD);
    *(*buf).buf.offset((*buf).len as isize) = 0 as WCHAR;
}

unsafe extern "C" fn wstrbuf_append_nodetxt(mut buf: *mut wstrbuf_t, mut str: LPCWSTR, mut len: i32) {
    let mut s: *const WCHAR = str as *const WCHAR;
    let mut d: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    if (*buf).len.wrapping_add(len as DWORD) >= (*buf).size {
        (*buf).size = (2 as DWORD)
            .wrapping_mul((*buf).size)
            .wrapping_add(len as DWORD);
        (*buf).buf = heap_realloc(
            (*buf).buf as *mut core::ffi::c_void,
            ((*buf).size as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
    }

    if (*buf).len != 0
        && isspaceW(
            *(*buf)
                .buf
                .offset((*buf).len.wrapping_sub(1 as DWORD) as isize),
        ) != 0
    {
        while s < str.offset(len as isize) && isspaceW(*s) != 0 {
            s = s.offset(1);
        }
    }

    d = (*buf).buf.offset((*buf).len as isize);
    while s < str.offset(len as isize) {
        if isspaceW(*s) != 0 {
            let fresh15 = d;
            d = d.offset(1);
            *fresh15 = ' ' as u16;
            s = s.offset(1);
            while s < str.offset(len as isize) && isspaceW(*s) != 0 {
                s = s.offset(1);
            }
        } else {
            let fresh16 = s;
            s = s.offset(1);
            let fresh17 = d;
            d = d.offset(1);
            *fresh17 = *fresh16;
        }
    }

    (*buf).len = d.offset_from((*buf).buf) as DWORD;
    *d = 0 as WCHAR;
}

unsafe extern "C" fn wstrbuf_append_node(buf: *mut wstrbuf_t, node: *mut nsIDOMNode, ignore_text: BOOL) {
    match (get_node_type(node)) as u32 {
        TEXT_NODE => {
            let mut nstext: *mut nsIDOMText = core::ptr::null_mut();
            let mut data_str: nsAString = core::mem::zeroed();
            let mut data: *const PRUnichar = core::ptr::null();

            if ignore_text == 0 {
                nsIDOMNode_QueryInterface(
                    node,
                    core::ptr::addr_of!(IID_nsIDOMText),
                    core::ptr::addr_of_mut!(nstext) as *mut *mut core::ffi::c_void,
                );

                nsAString_Init(core::ptr::addr_of_mut!(data_str), core::ptr::null());
                nsIDOMText_GetData(nstext, core::ptr::addr_of_mut!(data_str));
                nsAString_GetData(core::ptr::addr_of_mut!(data_str), core::ptr::addr_of_mut!(data));
                wstrbuf_append_nodetxt(buf, data as LPCWSTR, strlenW(data) as i32);
                nsAString_Finish(core::ptr::addr_of_mut!(data_str));

                nsIDOMText_Release(nstext);
            }
        }
        ELEMENT_NODE => {
            if is_elem_tag(node, core::ptr::addr_of!(brW) as LPCWSTR) != 0 {
                static endlW: [WCHAR; 2] = [0x000Du16, 0x000A];
                wstrbuf_append_len(buf, core::ptr::addr_of!(endlW) as LPCWSTR, 2);
            } else if is_elem_tag(node, core::ptr::addr_of!(hrW) as LPCWSTR) != 0 {
                static endl2W: [WCHAR; 4] = [0x000Du16, 0x000A, 0x000D, 0x000A];
                wstrbuf_append_len(buf, core::ptr::addr_of!(endl2W) as LPCWSTR, 4);
            }
        }
        _ => {}
    }
}

unsafe extern "C" fn wstrbuf_append_node_rec(buf: *mut wstrbuf_t, node: *mut nsIDOMNode) {
    let mut iter: *mut nsIDOMNode = core::ptr::null_mut();
    let mut tmp: *mut nsIDOMNode = core::ptr::null_mut();

    wstrbuf_append_node(buf, node, (FALSE) as BOOL);

    nsIDOMNode_GetFirstChild(node, core::ptr::addr_of_mut!(iter));
    while !iter.is_null() {
        wstrbuf_append_node_rec(buf, iter);
        nsIDOMNode_GetNextSibling(iter, core::ptr::addr_of_mut!(tmp));
        nsIDOMNode_Release(iter);
        iter = tmp;
    }
}

unsafe extern "C" fn range_to_string(This: *mut HTMLTxtRange, buf: *mut wstrbuf_t) {
    let mut end_pos: rangepoint_t = core::mem::zeroed();
    let mut iter: rangepoint_t = core::mem::zeroed();
    let mut collapsed: cpp_bool = 0;

    nsIDOMRange_GetCollapsed((*This).nsrange, core::ptr::addr_of_mut!(collapsed));
    if collapsed != 0 {
        wstrbuf_finish(buf);
        (*buf).buf = core::ptr::null_mut();
        (*buf).size = 0;
        return;
    }

    get_end_point(This, core::ptr::addr_of_mut!(end_pos));
    get_start_point(This, core::ptr::addr_of_mut!(iter));

    loop {
        if (iter.type_) as u32 == TEXT_NODE {
            let mut str: *const PRUnichar = core::ptr::null();
            let mut nsstr: nsAString = core::mem::zeroed();

            get_text_node_data(
                iter.node,
                core::ptr::addr_of_mut!(nsstr),
                core::ptr::addr_of_mut!(str),
            );

            if iter.node == end_pos.node {
                wstrbuf_append_nodetxt(
                    buf,
                    str.add(iter.off as usize),
                    end_pos.off.wrapping_sub(iter.off) as i32,
                );
                nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
                break;
            }

            wstrbuf_append_nodetxt(
                buf,
                str.add(iter.off as usize),
                strlenW(str.add(iter.off as usize)) as i32,
            );
            nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
        } else {
            let mut node: *mut nsIDOMNode = core::ptr::null_mut();

            node = get_child_node(iter.node, iter.off);
            if !node.is_null() {
                wstrbuf_append_node(buf, node, (TRUE) as BOOL);
                nsIDOMNode_Release(node);
            }
        }

        if rangepoint_next_node(core::ptr::addr_of_mut!(iter)) == 0 {
            ERR!("End of document?\n");
            break;
        }
        if rangepoint_cmp(
            core::ptr::addr_of_mut!(iter),
            core::ptr::addr_of_mut!(end_pos),
        ) != 0
        {
            break;
        }
    }

    free_rangepoint(core::ptr::addr_of_mut!(iter));
    free_rangepoint(core::ptr::addr_of_mut!(end_pos));

    if (*buf).len != 0 {
        let mut p: *mut WCHAR = core::ptr::null_mut();

        p = (*buf)
            .buf
            .add((*buf).len as usize)
            .wrapping_sub(1 as usize);
        while p >= (*buf).buf && isspaceW(*p) != 0 {
            p = p.wrapping_sub(1);
        }

        p = strchrW(p, '\r' as WCHAR);
        if !p.is_null() {
            *p = 0;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_node_text(node: *mut HTMLDOMNode, ret: *mut BSTR) -> HRESULT {
    let mut buf: wstrbuf_t = wstrbuf_t {
        buf: core::ptr::null_mut(),
        len: 0,
        size: 0,
    };
    let mut hres: HRESULT = S_OK;

    if wstrbuf_init(core::ptr::addr_of_mut!(buf)) == 0 {
        return E_OUTOFMEMORY;
    }
    wstrbuf_append_node_rec(core::ptr::addr_of_mut!(buf), (*node).nsnode);
    if !buf.buf.is_null() {
        *ret = SysAllocString(buf.buf);
        if (*ret).is_null() {
            hres = E_OUTOFMEMORY;
        }
    } else {
        *ret = core::ptr::null_mut();
    }
    wstrbuf_finish(core::ptr::addr_of_mut!(buf));

    if hres >= 0 {
        TRACE!("ret %s\n", debugstr_w(*ret as *const WCHAR));
    }
    return hres;
}

unsafe extern "C" fn move_next_char(mut iter: *mut rangepoint_t) -> WCHAR {
    let mut last_space: rangepoint_t = rangepoint_t {
        type_: 0,
        node: ::core::ptr::null_mut::<nsIDOMNode>(),
        off: 0,
    };
    let mut node: *mut nsIDOMNode = ::core::ptr::null_mut::<nsIDOMNode>();
    let mut cspace: WCHAR = 0 as WCHAR;
    let mut p: *const WCHAR = ::core::ptr::null::<WCHAR>();
    loop {
        match ((*iter).type_ as ::core::ffi::c_int) as u32 {
            TEXT_NODE => {
                let mut str: *const PRUnichar = ::core::ptr::null::<PRUnichar>();
                let mut nsstr: nsAString = __WIDL_nsiface_generated_name_0000000B {
                    v: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    d1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    d2: 0,
                    d3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                };
                let mut c: WCHAR = 0;
                get_text_node_data((*iter).node, &raw mut nsstr, &raw mut str);
                p = str.offset((*iter).off as isize) as *const WCHAR;
                if *p == 0 {
                    nsAString_Finish(&raw mut nsstr);
                } else {
                    c = *p;
                    if isspaceW(c) != 0 {
                        while isspaceW(*p) != 0 {
                            p = p.offset(1);
                        }
                        if cspace != 0 {
                            free_rangepoint(&raw mut last_space);
                        } else {
                            cspace = ' ' as i32 as WCHAR;
                        }
                        (*iter).off = p.offset_from(str) as ::core::ffi::c_longlong as UINT32;
                        c = *p;
                        nsAString_Finish(&raw mut nsstr);
                        if c == 0 {
                            init_rangepoint(&raw mut last_space, (*iter).node, (*iter).off);
                        } else {
                            return cspace;
                        }
                    } else {
                        nsAString_Finish(&raw mut nsstr);
                        if cspace != 0 {
                            free_rangepoint(iter);
                            *iter = last_space;
                            return cspace;
                        }
                        (*iter).off = (*iter).off.wrapping_add(1);
                        return c;
                    }
                }
            }
            ELEMENT_NODE => {
                node = get_child_node((*iter).node, (*iter).off);
                if !node.is_null() {
                    if is_elem_tag(node, &raw const brW as LPCWSTR) != 0 {
                        if cspace != 0 {
                            nsIDOMNode_Release(node);
                            free_rangepoint(iter);
                            *iter = last_space;
                            return cspace;
                        }
                        cspace = '\n' as i32 as WCHAR;
                        init_rangepoint(
                            &raw mut last_space,
                            (*iter).node,
                            (*iter).off.wrapping_add(1 as UINT32),
                        );
                    } else if is_elem_tag(node, &raw const hrW as LPCWSTR) != 0 {
                        nsIDOMNode_Release(node);
                        if cspace != 0 {
                            free_rangepoint(iter);
                            *iter = last_space;
                            return cspace;
                        }
                        (*iter).off = (*iter).off.wrapping_add(1);
                        return '\n' as i32 as WCHAR;
                    }
                    nsIDOMNode_Release(node);
                }
            }
            _ => {}
        }
        if !(rangepoint_next_node(iter) != 0) {
            break;
        }
    }
    return cspace;
}

unsafe extern "C" fn move_prev_char(iter: *mut rangepoint_t) -> WCHAR {
    let mut last_space: rangepoint_t = rangepoint_t {
        type_: 0,
        node: core::ptr::null_mut(),
        off: 0,
    };
    let mut node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut cspace: WCHAR = 0 as WCHAR;
    let mut p: *const WCHAR = core::ptr::null();
    loop {
        'sw: {
            match ((*iter).type_ as i32) as u32 {
                TEXT_NODE => {
                    let mut str: *const PRUnichar = core::ptr::null();
                    let mut nsstr: nsAString = core::mem::zeroed();
                    let mut c: WCHAR = 0;

                    if (*iter).off == 0 {
                        break 'sw;
                    }

                    get_text_node_data((*iter).node, &raw mut nsstr, &raw mut str);

                    p = str.offset((*iter).off as isize - 1 as isize) as *const WCHAR;
                    c = *p;

                    if isspaceW(c) != 0 {
                        while p > str && isspaceW(*p.offset(-(1 as isize))) != 0 {
                            p = p.offset(-1);
                        }

                        if cspace != 0 {
                            free_rangepoint(&raw mut last_space);
                        } else {
                            cspace = ' ' as WCHAR;
                        }

                        (*iter).off = p.offset_from(str) as UINT32;
                        nsAString_Finish(&raw mut nsstr);
                        if p == str {
                            init_rangepoint(&raw mut last_space, (*iter).node, (*iter).off);
                            break 'sw;
                        }

                        return cspace;
                    } else {
                        nsAString_Finish(&raw mut nsstr);
                    }

                    /* If we have a non-space char and we're skipping spaces, stop and return the last found space. */
                    if cspace != 0 {
                        free_rangepoint(iter);
                        *iter = last_space;
                        return cspace;
                    }

                    (*iter).off = (*iter).off.wrapping_sub(1);
                    return c;
                }
                ELEMENT_NODE => {
                    if (*iter).off == 0 {
                        break 'sw;
                    }

                    node = get_child_node((*iter).node, (*iter).off.wrapping_sub(1 as UINT32));
                    if node.is_null() {
                        break 'sw;
                    }

                    if is_elem_tag(node, &raw const brW as LPCWSTR) != 0 {
                        if cspace != 0 {
                            free_rangepoint(&raw mut last_space);
                        }
                        cspace = '\n' as WCHAR;
                        init_rangepoint(
                            &raw mut last_space,
                            (*iter).node,
                            (*iter).off.wrapping_sub(1 as UINT32),
                        );
                    } else if is_elem_tag(node, &raw const hrW as LPCWSTR) != 0 {
                        nsIDOMNode_Release(node);
                        if cspace != 0 {
                            free_rangepoint(iter);
                            *iter = last_space;
                            return cspace;
                        }

                        (*iter).off = (*iter).off.wrapping_sub(1);
                        return '\n' as WCHAR;
                    }

                    nsIDOMNode_Release(node);
                }
                _ => {}
            }
        }
        if !(rangepoint_prev_node(iter) != 0) {
            break;
        }
    }

    if cspace != 0 {
        free_rangepoint(iter);
        *iter = last_space;
        return cspace;
    }

    return 0 as WCHAR;
}

unsafe extern "C" fn move_by_chars(iter: *mut rangepoint_t, cnt: LONG) -> LONG {
    let mut ret: LONG = 0;

    if cnt >= 0 {
        while ret < cnt && move_next_char(iter) != 0 {
            ret += 1;
        }
    } else {
        while ret > cnt && move_prev_char(iter) != 0 {
            ret -= 1;
        }
    }

    return ret;
}

unsafe extern "C" fn find_prev_space(iter: *mut rangepoint_t, first_space: BOOL) -> LONG {
    let mut prev: rangepoint_t = rangepoint_t {
        type_: 0,
        node: core::ptr::null_mut::<nsIDOMNode>(),
        off: 0,
    };
    let mut c: WCHAR = 0;
    init_rangepoint(core::ptr::addr_of_mut!(prev), (*iter).node, (*iter).off);
    c = move_prev_char(core::ptr::addr_of_mut!(prev));
    if c == 0 || (first_space != 0 && isspaceW(c) != 0) {
        return (FALSE) as LONG;
    }

    loop {
        free_rangepoint(iter);
        init_rangepoint(iter, prev.node, prev.off);
        c = move_prev_char(core::ptr::addr_of_mut!(prev));
        if !(c != 0 && isspaceW(c) == 0) {
            break;
        }
    }

    free_rangepoint(core::ptr::addr_of_mut!(prev));
    return (TRUE) as LONG;
}

unsafe extern "C" fn find_word_end(iter: *mut rangepoint_t, is_collapsed: BOOL) -> BOOL {
    let mut prev_iter: rangepoint_t = rangepoint_t {
        type_: 0,
        node: core::ptr::null_mut(),
        off: 0,
    };
    let mut c: WCHAR;
    let mut ret: BOOL = (FALSE) as BOOL;

    if is_collapsed == 0 {
        init_rangepoint(core::ptr::addr_of_mut!(prev_iter), (*iter).node, (*iter).off);
        c = move_prev_char(core::ptr::addr_of_mut!(prev_iter));
        free_rangepoint(core::ptr::addr_of_mut!(prev_iter));
        if isspaceW(c) != 0 {
            return (FALSE) as BOOL;
        }
    }

    loop {
        init_rangepoint(core::ptr::addr_of_mut!(prev_iter), (*iter).node, (*iter).off);
        c = move_next_char(iter);
        if c as ::core::ffi::c_int == '\n' as i32 {
            free_rangepoint(iter);
            *iter = prev_iter;
            return ret;
        }
        if c == 0 {
            if ret == 0 {
                ret = (rangepoint_cmp(iter, core::ptr::addr_of_mut!(prev_iter)) == 0) as ::core::ffi::c_int as BOOL;
            }
        } else {
            ret = (TRUE) as BOOL;
        }
        free_rangepoint(core::ptr::addr_of_mut!(prev_iter));
        if !(c != 0 && isspaceW(c) == 0) {
            break;
        }
    }

    return ret;
}

unsafe extern "C" fn move_by_words(iter: *mut rangepoint_t, cnt: LONG) -> LONG {
    let mut ret: LONG = 0;

    if cnt >= 0 {
        let mut c: WCHAR = 0;
        while ret < cnt && {
            c = move_next_char(iter);
            c != 0
        } {
            if isspaceW(c) != 0 {
                ret += 1;
            }
        }
    } else {
        while ret > cnt && find_prev_space(iter, (FALSE) as BOOL) != 0 {
            ret -= 1;
        }
    }

    return ret;
}

unsafe extern "C" fn impl_from_IHTMLTxtRange(
    iface: *mut IHTMLTxtRange,
) -> *mut HTMLTxtRange {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTxtRange, IHTMLTxtRange_iface)) as *mut HTMLTxtRange
}

unsafe extern "system" fn HTMLTxtRange_QueryInterface(iface: *mut IHTMLTxtRange, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IHTMLTxtRange), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IOleCommandTarget), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IOleCommandTarget_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLTxtRange_AddRef(mut iface: *mut IHTMLTxtRange) -> ULONG {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: i32 = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch as *mut core::ffi::c_void,
            b"dll/win32/mshtml/txtrange.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTxtRange_AddRef\0" as *const u8 as *const core::ffi::c_char,
            838 as i32,
            b"(%p) ref=%d\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLTxtRange_Release(iface: *mut IHTMLTxtRange) -> ULONG {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ref_0 == 0 {
        if !(*This).nsrange.is_null() {
            nsIDOMRange_Release((*This).nsrange);
        }
        if !(*This).doc.is_null() {
            list_remove(core::ptr::addr_of_mut!((*This).entry));
        }
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLTxtRange_GetTypeInfoCount(iface: *mut IHTMLTxtRange, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLTxtRange_GetTypeInfo(iface: *mut IHTMLTxtRange, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLTxtRange_GetIDsOfNames(iface: *mut IHTMLTxtRange, riid: *const GUID, rgszNames: *mut LPCWSTR, cNames: UINT32, lcid: LCID, rgDispId: *mut i32) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLTxtRange_Invoke(
    iface: *mut IHTMLTxtRange,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);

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
unsafe extern "system" fn HTMLTxtRange_get_htmlText(iface: *mut IHTMLTxtRange, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);

    *p = core::ptr::null_mut();

    if !(*This).nsrange.is_null() {
        let mut fragment: *mut nsIDOMDocumentFragment = core::ptr::null_mut();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMRange_CloneContents((*This).nsrange, core::ptr::addr_of_mut!(fragment));
        if NS_SUCCEEDED!(nsres) {
            let mut nstext: *const PRUnichar = core::ptr::null();
            let mut nsstr: nsAString = core::mem::zeroed::<nsAString>();

            nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
            nsnode_to_nsstring(fragment as *mut nsIDOMNode, core::ptr::addr_of_mut!(nsstr));
            nsIDOMDocumentFragment_Release(fragment);

            nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(nstext));
            *p = SysAllocString(nstext as *const OLECHAR);

            nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
        }
    }

    if (*p).is_null() {
        let emptyW: [WCHAR; 1] = [0];
        *p = SysAllocString(core::ptr::addr_of!(emptyW) as *const OLECHAR);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_put_text(iface: *mut IHTMLTxtRange, v: BSTR) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut text_node: *mut nsIDOMText = core::ptr::null_mut();
    let mut text_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).doc.is_null() {
        return (MSHTML_E_NODOC) as HRESULT;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(text_str), v as LPCWSTR);
    nsres = nsIDOMHTMLDocument_CreateTextNode(
        (*(*This).doc).nsdoc,
        core::ptr::addr_of_mut!(text_str),
        core::ptr::addr_of_mut!(text_node),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(text_str));
    if NS_FAILED!(nsres) {
        ERR!("CreateTextNode failed: %08x\n", nsres);
        return S_OK;
    }
    nsres = nsIDOMRange_DeleteContents((*This).nsrange);
    if NS_FAILED!(nsres) {
        ERR!("DeleteContents failed: %08x\n", nsres);
    }

    nsres = nsIDOMRange_InsertNode((*This).nsrange, text_node as *mut nsIDOMNode);
    if NS_FAILED!(nsres) {
        ERR!("InsertNode failed: %08x\n", nsres);
    }

    nsres = nsIDOMRange_SetEndAfter((*This).nsrange, text_node as *mut nsIDOMNode);
    if NS_FAILED!(nsres) {
        ERR!("SetEndAfter failed: %08x\n", nsres);
    }

    return IHTMLTxtRange_collapse(
        core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface),
        VARIANT_FALSE,
    );
}
unsafe extern "system" fn HTMLTxtRange_get_text(
    mut iface: *mut IHTMLTxtRange,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut buf: wstrbuf_t = wstrbuf_t {
        buf: ::core::ptr::null_mut::<WCHAR>(),
        len: 0,
        size: 0,
    };
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    *p = ::core::ptr::null_mut::<OLECHAR>();
    if (*This).nsrange.is_null() {
        return S_OK;
    }
    if wstrbuf_init(&raw mut buf) == 0 {
        return E_OUTOFMEMORY;
    }
    range_to_string(This, &raw mut buf);
    if !buf.buf.is_null() {
        *p = SysAllocString(buf.buf);
    }
    wstrbuf_finish(&raw mut buf);
    WINE_TRACE!("ret %s\n", debugstr_w(*p as *const WCHAR));
    return S_OK;
}
unsafe extern "system" fn HTMLTxtRange_parentElement(
    mut iface: *mut IHTMLTxtRange,
    mut parent: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut::<nsIDOMNode>();
    let mut tmp: *mut nsIDOMNode = core::ptr::null_mut::<nsIDOMNode>();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut::<HTMLDOMNode>();
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as INT32
        & (1 as INT32) << __WINE_DBCL_TRACE as INT32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            (__dbch).cast(),
            b"dll/win32/mshtml/txtrange.c\0"
                as *const u8 as *const i8,
            b"HTMLTxtRange_parentElement\0" as *const u8 as *const i8,
            997 as INT32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            parent,
        );
    }
    nsIDOMRange_GetCommonAncestorContainer((*This).nsrange, &raw mut nsnode);
    while !nsnode.is_null()
        && (get_node_type(nsnode) as INT32) as u32 != ELEMENT_NODE
    {
        nsIDOMNode_GetParentNode(nsnode, &raw mut tmp);
        nsIDOMNode_Release(nsnode);
        nsnode = tmp;
    }

    if nsnode.is_null() {
        *parent = core::ptr::null_mut::<IHTMLElement>();
        return S_OK;
    }

    hres = get_node((*This).doc, nsnode, (TRUE) as BOOL, &raw mut node);
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        return hres;
    }

    hres = IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface),
        core::ptr::addr_of!(IID_IHTMLElement),
        parent as *mut *mut core::ffi::c_void,
    );
    node_release(node);
    return hres;
}

unsafe extern "system" fn HTMLTxtRange_duplicate(iface: *mut IHTMLTxtRange, Duplicate: *mut *mut IHTMLTxtRange) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut nsrange: *mut nsIDOMRange = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!("(%p)->(%p)\n", This, Duplicate);

    nsIDOMRange_CloneRange((*This).nsrange, core::ptr::addr_of_mut!(nsrange));
    hres = HTMLTxtRange_Create((*This).doc, nsrange, Duplicate);
    nsIDOMRange_Release(nsrange);

    return hres;
}
unsafe extern "system" fn HTMLTxtRange_inRange(iface: *mut IHTMLTxtRange, Range: *mut IHTMLTxtRange, InRange: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut src_range: *mut HTMLTxtRange;
    let mut nsret: i16 = 0;
    let mut nsres: nsresult = 0;

    *InRange = VARIANT_FALSE;

    src_range = get_range_object((*This).doc, Range);
    if src_range.is_null() {
        return E_FAIL;
    }

    nsres = nsIDOMRange_CompareBoundaryPoints((*This).nsrange, NS_START_TO_START, (*src_range).nsrange, core::ptr::addr_of_mut!(nsret));
    if NS_SUCCEEDED!(nsres) && nsret <= 0 {
        nsres = nsIDOMRange_CompareBoundaryPoints((*This).nsrange, NS_END_TO_END, (*src_range).nsrange, core::ptr::addr_of_mut!(nsret));
        if NS_SUCCEEDED!(nsres) && nsret >= 0 {
            *InRange = VARIANT_TRUE;
        }
    }

    if NS_FAILED!(nsres) {
        ERR!("CompareBoundaryPoints failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_isEqual(iface: *mut IHTMLTxtRange, Range: *mut IHTMLTxtRange, IsEqual: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut src_range: *mut HTMLTxtRange;
    let mut nsret: i16 = 0;
    let mut nsres: nsresult;

    *IsEqual = VARIANT_FALSE;

    src_range = get_range_object((*This).doc, Range);
    if src_range.is_null() {
        return E_FAIL;
    }

    nsres = nsIDOMRange_CompareBoundaryPoints((*This).nsrange, NS_START_TO_START, (*src_range).nsrange, core::ptr::addr_of_mut!(nsret));
    if NS_SUCCEEDED!(nsres) && nsret == 0 {
        nsres = nsIDOMRange_CompareBoundaryPoints((*This).nsrange, NS_END_TO_END, (*src_range).nsrange, core::ptr::addr_of_mut!(nsret));
        if NS_SUCCEEDED!(nsres) && nsret == 0 {
            *IsEqual = VARIANT_TRUE;
        }
    }

    if NS_FAILED!(nsres) {
        ERR!("CompareBoundaryPoints failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_scrollIntoView(iface: *mut IHTMLTxtRange, fStart: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, fStart as ::core::ffi::c_int);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTxtRange_collapse(iface: *mut IHTMLTxtRange, Start: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);

    nsIDOMRange_Collapse((*This).nsrange, Start != VARIANT_FALSE);
    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_expand(
    iface: *mut IHTMLTxtRange,
    Unit: BSTR,
    Success: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut unit: range_unit_t;

    TRACE!("(%p)->(%s %p)\n", This, debugstr_w(Unit), Success);

    unit = string_to_unit(Unit);
    if unit == RU_UNKNOWN {
        return E_INVALIDARG;
    }

    *Success = VARIANT_FALSE;

    match unit {
        RU_WORD => {
            let mut end: rangepoint_t = rangepoint_t {
                type_: 0,
                node: core::ptr::null_mut(),
                off: 0,
            };
            let mut start: rangepoint_t = rangepoint_t {
                type_: 0,
                node: core::ptr::null_mut(),
                off: 0,
            };
            let mut is_collapsed: cpp_bool = 0;

            get_start_point(This, core::ptr::addr_of_mut!(start));
            get_end_point(This, core::ptr::addr_of_mut!(end));

            nsIDOMRange_GetCollapsed((*This).nsrange, core::ptr::addr_of_mut!(is_collapsed));

            if find_word_end(core::ptr::addr_of_mut!(end), is_collapsed as BOOL) != 0 {
                set_end_point(This, core::ptr::addr_of_mut!(end));
                *Success = VARIANT_TRUE;
            }

            if find_prev_space(core::ptr::addr_of_mut!(start), (TRUE) as BOOL) != 0 {
                set_start_point(This, core::ptr::addr_of_mut!(start));
                *Success = VARIANT_TRUE;
            }

            free_rangepoint(core::ptr::addr_of_mut!(end));
            free_rangepoint(core::ptr::addr_of_mut!(start));
            // break
        }

        RU_TEXTEDIT => {
            let mut nsbody: *mut nsIDOMHTMLElement = core::ptr::null_mut();
            let mut nsres: nsresult;

            nsres = nsIDOMHTMLDocument_GetBody((*(*This).doc).nsdoc, core::ptr::addr_of_mut!(nsbody));
            if NS_FAILED!(nsres) || nsbody.is_null() {
                ERR!("Could not get body: %08x\n", nsres);
                // break
            } else {
                nsres = nsIDOMRange_SelectNodeContents((*This).nsrange, nsbody as *mut nsIDOMNode);
                nsIDOMHTMLElement_Release(nsbody);
                if NS_FAILED!(nsres) {
                    ERR!("Collapse failed: %08x\n", nsres);
                    // break
                } else {
                    *Success = VARIANT_TRUE;
                }
            }
        }

        _ => {
            FIXME!("Unimplemented unit %s\n", debugstr_w(Unit));
        }
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_move(
    iface: *mut IHTMLTxtRange,
    Unit: BSTR,
    Count: LONG,
    ActualCount: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut unit: range_unit_t = RU_UNKNOWN;

    TRACE!(
        "(%p)->(%s %d %p)\n",
        This,
        debugstr_w(Unit as *const WCHAR),
        Count,
        ActualCount
    );

    unit = string_to_unit(Unit as LPCWSTR);
    if unit == RU_UNKNOWN {
        return E_INVALIDARG;
    }

    if Count == 0 {
        *ActualCount = 0;
        return IHTMLTxtRange_collapse(core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface), VARIANT_TRUE);
    }

    match unit {
        RU_CHAR => {
            let mut start: rangepoint_t = rangepoint_t {
                type_: 0,
                node: core::ptr::null_mut::<nsIDOMNode>(),
                off: 0,
            };

            get_start_point(This, core::ptr::addr_of_mut!(start));

            *ActualCount = move_by_chars(core::ptr::addr_of_mut!(start), Count);

            set_start_point(This, core::ptr::addr_of!(start));
            IHTMLTxtRange_collapse(core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface), VARIANT_TRUE);
            free_rangepoint(core::ptr::addr_of_mut!(start));
        }

        RU_WORD => {
            let mut start: rangepoint_t = rangepoint_t {
                type_: 0,
                node: core::ptr::null_mut::<nsIDOMNode>(),
                off: 0,
            };

            get_start_point(This, core::ptr::addr_of_mut!(start));

            *ActualCount = move_by_words(core::ptr::addr_of_mut!(start), Count);

            set_start_point(This, core::ptr::addr_of!(start));
            IHTMLTxtRange_collapse(core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface), VARIANT_TRUE);
            free_rangepoint(core::ptr::addr_of_mut!(start));
        }

        _ => {
            FIXME!(
                "unimplemented unit %s\n",
                debugstr_w(Unit)
            );
        }
    }

    TRACE!("ret %d\n", *ActualCount);

    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_moveStart(
    iface: *mut IHTMLTxtRange,
    Unit: BSTR,
    Count: LONG,
    ActualCount: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut unit: range_unit_t;

    unit = string_to_unit(Unit as LPCWSTR);
    if unit == RU_UNKNOWN {
        return E_INVALIDARG;
    }

    if Count == 0 {
        *ActualCount = 0;
        return S_OK;
    }

    match unit {
        RU_CHAR => {
            let mut start: rangepoint_t = rangepoint_t {
                type_: 0,
                node: core::ptr::null_mut::<nsIDOMNode>(),
                off: 0,
            };

            get_start_point(This, core::ptr::addr_of_mut!(start));

            *ActualCount = move_by_chars(core::ptr::addr_of_mut!(start), Count);

            set_start_point(This, core::ptr::addr_of_mut!(start));
            free_rangepoint(core::ptr::addr_of_mut!(start));
        }

        _ => {
            FIXME!("unimplemented unit %s\n", debugstr_w(Unit as LPCWSTR));
            return E_NOTIMPL;
        }
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_moveEnd(
    iface: *mut IHTMLTxtRange,
    Unit: BSTR,
    Count: LONG,
    ActualCount: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut unit: range_unit_t;

    unit = string_to_unit(Unit as LPCWSTR);
    if unit == RU_UNKNOWN {
        return E_INVALIDARG;
    }

    if Count == 0 {
        *ActualCount = 0;
        return S_OK;
    }

    match unit {
        RU_CHAR => {
            let mut end: rangepoint_t = rangepoint_t {
                type_: 0,
                node: core::ptr::null_mut::<nsIDOMNode>(),
                off: 0,
            };

            get_end_point(This, &raw mut end);

            *ActualCount = move_by_chars(&raw mut end, Count);

            set_end_point(This, &raw mut end);
            free_rangepoint(&raw mut end);
        }
        _ => {
            FIXME!("unimplemented unit %s\n", debugstr_w(Unit as *const WCHAR));
        }
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_select(iface: *mut IHTMLTxtRange) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut nsselection: *mut nsISelection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMWindow_GetSelection(
        (*(*(*This).doc).basedoc.window).nswindow,
        core::ptr::addr_of_mut!(nsselection),
    );
    if NS_FAILED!(nsres) {
        ERR!("GetSelection failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsISelection_RemoveAllRanges(nsselection);
    nsISelection_AddRange(nsselection, (*This).nsrange);
    nsISelection_Release(nsselection);
    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_pasteHTML(iface: *mut IHTMLTxtRange, html: BSTR) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut doc_frag: *mut nsIDOMDocumentFragment = core::ptr::null_mut();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMRange_Collapse((*This).nsrange, TRUE);
    assert(nsres == NS_OK);

    nsAString_InitDepend(&mut nsstr, html);
    nsres = nsIDOMRange_CreateContextualFragment((*This).nsrange, &mut nsstr, &mut doc_frag);
    nsAString_Finish(&mut nsstr);
    if NS_FAILED!(nsres) {
        ERR!("CreateContextualFragment failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMRange_InsertNode((*This).nsrange, doc_frag as *mut nsIDOMNode);
    nsIDOMDocumentFragment_Release(doc_frag);
    if NS_FAILED!(nsres) {
        ERR!("InsertNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMRange_Collapse((*This).nsrange, FALSE);
    assert(nsres == NS_OK);
    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_moveToElementText(iface: *mut IHTMLTxtRange, element: *mut IHTMLElement) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", This, element);

    elem = unsafe_impl_from_IHTMLElement(element);
    if elem.is_null() {
        return E_INVALIDARG;
    }

    nsres = nsIDOMRange_SelectNodeContents((*This).nsrange, (*elem).node.nsnode);
    if NS_FAILED!(nsres) {
        ERR!("SelectNodeContents failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTxtRange_setEndPoint(
    iface: *mut IHTMLTxtRange,
    how: BSTR,
    SourceRange: *mut IHTMLTxtRange,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut src_range: *mut HTMLTxtRange = core::ptr::null_mut();
    let mut ref_node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut ref_offset: INT32 = 0;
    let mut set_start: BOOL = 0;
    let mut how_type: i32 = 0;
    let mut cmp: INT16 = 0;
    let mut nsres: nsresult = 0;

    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(how as *const WCHAR), SourceRange);

    how_type = string_to_nscmptype(how);
    if how_type == -1 {
        return E_INVALIDARG;
    }

    src_range = get_range_object((*This).doc, SourceRange);
    if src_range.is_null() {
        return E_FAIL;
    }

    match (how_type) as u32 {
        NS_START_TO_START | NS_END_TO_START => {
            nsres = nsIDOMRange_GetStartContainer((*src_range).nsrange, core::ptr::addr_of_mut!(ref_node));
            assert(nsres == NS_OK);

            nsres = nsIDOMRange_GetStartOffset((*src_range).nsrange, core::ptr::addr_of_mut!(ref_offset));
            assert(nsres == NS_OK);

            set_start = (how_type == (NS_START_TO_START as i32)) as i32;
        }
        NS_END_TO_END | NS_START_TO_END => {
            nsres = nsIDOMRange_GetEndContainer((*src_range).nsrange, core::ptr::addr_of_mut!(ref_node));
            assert(nsres == NS_OK);

            nsres = nsIDOMRange_GetEndOffset((*src_range).nsrange, core::ptr::addr_of_mut!(ref_offset));
            assert(nsres == NS_OK);

            set_start = (how_type == (NS_START_TO_END as i32)) as i32;
        }
        _ => {
            DEFAULT_UNREACHABLE;
        }
    }

    nsres = nsIDOMRange_ComparePoint(
        (*This).nsrange,
        ref_node,
        ref_offset as i32,
        core::ptr::addr_of_mut!(cmp),
    );
    assert(nsres == NS_OK);

    if set_start != 0 {
        if (cmp as i32) <= 0 {
            nsres = nsIDOMRange_SetStart((*This).nsrange, ref_node, ref_offset as i32);
        } else {
            nsres = nsIDOMRange_Collapse((*This).nsrange, FALSE);
            assert(nsres == NS_OK);

            nsres = nsIDOMRange_SetEnd((*This).nsrange, ref_node, ref_offset as i32);
        }
    } else {
        if (cmp as i32) >= 0 {
            nsres = nsIDOMRange_SetEnd((*This).nsrange, ref_node, ref_offset as i32);
        } else {
            nsres = nsIDOMRange_Collapse((*This).nsrange, TRUE);
            assert(nsres == NS_OK);

            nsres = nsIDOMRange_SetStart((*This).nsrange, ref_node, ref_offset as i32);
        }
    }
    assert(nsres == NS_OK);

    nsIDOMNode_Release(ref_node);
    return S_OK;
}
unsafe extern "system" fn HTMLTxtRange_compareEndPoints(
    iface: *mut IHTMLTxtRange,
    how: BSTR,
    SourceRange: *mut IHTMLTxtRange,
    ret: *mut LONG,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    let mut src_range: *mut HTMLTxtRange = core::ptr::null_mut();
    let mut nsret: core::ffi::c_short = 0 as core::ffi::c_short;
    let mut nscmpt: core::ffi::c_int;
    let mut nsres: nsresult;

    nscmpt = string_to_nscmptype(how as LPCWSTR);
    if nscmpt == -(1 as core::ffi::c_int) {
        return E_INVALIDARG;
    }

    src_range = get_range_object((*This).doc, SourceRange);
    if src_range.is_null() {
        return E_FAIL;
    }

    nsres = nsIDOMRange_CompareBoundaryPoints(
        (*This).nsrange,
        nscmpt as UINT16,
        (*src_range).nsrange,
        &raw mut nsret,
    );
    if NS_FAILED!(nsres) {
        ERR!("CompareBoundaryPoints failed: %08x\n", nsres);
    }

    *ret = nsret as LONG;
    return S_OK;
}
unsafe extern "system" fn HTMLTxtRange_findText(
    mut iface: *mut IHTMLTxtRange,
    mut String: BSTR,
    mut count: LONG,
    mut Flags: LONG,
    mut Success: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %d %08x %p)\n", This, debugstr_w(String as *const WCHAR), count, Flags, Success);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTxtRange_moveToPoint(iface: *mut IHTMLTxtRange, x: LONG, y: LONG) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTxtRange_getBookmark(
    mut iface: *mut IHTMLTxtRange,
    mut Bookmark: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, Bookmark);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTxtRange_moveToBookmark(
    iface: *mut IHTMLTxtRange,
    Bookmark: BSTR,
    Success: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(Bookmark as *const WCHAR), Success);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTxtRange_queryCommandSupported(
    mut iface: *mut IHTMLTxtRange,
    mut cmdID: BSTR,
    mut pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(cmdID as *const WCHAR), pfRet);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTxtRange_queryCommandEnabled(
    iface: *mut IHTMLTxtRange,
    cmdID: BSTR,
    pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTxtRange_queryCommandState(
    iface: *mut IHTMLTxtRange,
    cmdID: BSTR,
    pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(cmdID as *const WCHAR), pfRet);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTxtRange_queryCommandIndeterm(
    mut iface: *mut IHTMLTxtRange,
    mut cmdID: BSTR,
    mut pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(cmdID as *const WCHAR), pfRet);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTxtRange_queryCommandText(
    iface: *mut IHTMLTxtRange,
    cmdID: BSTR,
    pcmdText: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(cmdID as *const WCHAR), pcmdText);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTxtRange_queryCommandValue(
    mut iface: *mut IHTMLTxtRange,
    mut cmdID: BSTR,
    mut pcmdValue: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(cmdID as *const WCHAR), pcmdValue);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTxtRange_execCommand(iface: *mut IHTMLTxtRange, cmdID: BSTR, showUI: VARIANT_BOOL, value: VARIANT, pfRet: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %x v %p)\n", This, debugstr_w(cmdID as *const WCHAR), showUI as i32, pfRet);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTxtRange_execCommandShowHelp(
    mut iface: *mut IHTMLTxtRange,
    mut cmdID: BSTR,
    mut pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IHTMLTxtRange(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(cmdID as *const WCHAR), pfRet);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleCommandTarget(
    iface: *mut IOleCommandTarget,
) -> *mut HTMLTxtRange {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTxtRange, IOleCommandTarget_iface)) as *mut HTMLTxtRange
}
unsafe extern "system" fn RangeCommandTarget_QueryInterface(iface: *mut IOleCommandTarget, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IOleCommandTarget(iface);
    return IHTMLTxtRange_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface), riid, ppv);
}

unsafe extern "system" fn RangeCommandTarget_AddRef(iface: *mut IOleCommandTarget) -> ULONG {
    let mut This: *mut HTMLTxtRange = impl_from_IOleCommandTarget(iface);
    return IHTMLTxtRange_AddRef(core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface));
}
unsafe extern "system" fn RangeCommandTarget_Release(iface: *mut IOleCommandTarget) -> ULONG {
    let mut This: *mut HTMLTxtRange = impl_from_IOleCommandTarget(iface);
    return IHTMLTxtRange_Release(core::ptr::addr_of_mut!((*This).IHTMLTxtRange_iface));
}

unsafe extern "system" fn RangeCommandTarget_QueryStatus(
    mut iface: *mut IOleCommandTarget,
    mut pguidCmdGroup: *const GUID,
    mut cCmds: ULONG,
    mut prgCmds: *mut OLECMD,
    mut pCmdText: *mut OLECMDTEXT,
) -> HRESULT {
    let mut This: *mut HTMLTxtRange = impl_from_IOleCommandTarget(iface);
    WINE_FIXME!("(%p)->(%s %d %p %p)\n", This, debugstr_guid(pguidCmdGroup as *const _GUID), cCmds, prgCmds, pCmdText);
    return E_NOTIMPL;
}

unsafe extern "C" fn exec_indent(This: *mut HTMLTxtRange, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    let mut blockquote_elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut p_elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut fragment: *mut nsIDOMDocumentFragment = core::ptr::null_mut();
    let mut tmp: *mut nsIDOMNode = core::ptr::null_mut();

    static blockquoteW: [PRUnichar; 11] = [
        'B' as PRUnichar,
        'L' as PRUnichar,
        'O' as PRUnichar,
        'C' as PRUnichar,
        'K' as PRUnichar,
        'Q' as PRUnichar,
        'U' as PRUnichar,
        'O' as PRUnichar,
        'T' as PRUnichar,
        'E' as PRUnichar,
        0 as PRUnichar,
    ];
    static pW: [PRUnichar; 2] = [
        'P' as PRUnichar,
        0 as PRUnichar,
    ];

    if (*(*This).doc).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_NOTIMPL;
    }

    create_nselem((*This).doc, &raw const blockquoteW as *const WCHAR, &raw mut blockquote_elem);
    create_nselem((*This).doc, &raw const pW as *const WCHAR, &raw mut p_elem);

    nsIDOMRange_ExtractContents((*This).nsrange, &raw mut fragment);
    nsIDOMHTMLElement_AppendChild(p_elem, fragment as *mut nsIDOMNode, &raw mut tmp);
    nsIDOMDocumentFragment_Release(fragment);
    nsIDOMNode_Release(tmp);

    nsIDOMHTMLElement_AppendChild(blockquote_elem, p_elem as *mut nsIDOMNode, &raw mut tmp);
    nsIDOMHTMLElement_Release(p_elem);
    nsIDOMNode_Release(tmp);

    nsIDOMRange_InsertNode((*This).nsrange, blockquote_elem as *mut nsIDOMNode);
    nsIDOMHTMLElement_Release(blockquote_elem);

    return S_OK;
}

unsafe extern "system" fn RangeCommandTarget_Exec(
    iface: *mut IOleCommandTarget,
    pguidCmdGroup: *const GUID,
    nCmdID: DWORD,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLTxtRange = impl_from_IOleCommandTarget(iface);
    WINE_TRACE!("(%p)->(%s %d %x %p %p)\n", This, debugstr_guid(pguidCmdGroup as *const _GUID), nCmdID, nCmdexecopt, pvaIn, pvaOut);
    if !pguidCmdGroup.is_null()
        && IsEqualGUID!(
            core::ptr::addr_of!(CGID_MSHTML),
            pguidCmdGroup,
        ) != false
    {
        match nCmdID {
            IDM_INDENT => return exec_indent(This, pvaIn, pvaOut),
            _ => {
                WINE_FIXME!("Unsupported cmdid %d of CGID_MSHTML\n", nCmdID);
            }
        }
    } else { WINE_FIXME!("Unsupported cmd %d of group %s\n", nCmdID, debugstr_guid(pguidCmdGroup as *const _GUID)); }
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLTxtRange_Create(doc: *mut HTMLDocumentNode, nsrange: *mut nsIDOMRange, p: *mut *mut IHTMLTxtRange) -> HRESULT {
    let mut ret: *mut HTMLTxtRange = core::ptr::null_mut();
    ret = heap_alloc(core::mem::size_of::<HTMLTxtRange>() as size_t) as *mut HTMLTxtRange;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLTxtRange_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLTxtRange_dispex),
    );

    (*ret).IHTMLTxtRange_iface.lpVtbl = core::ptr::addr_of!(HTMLTxtRangeVtbl);
    (*ret).IOleCommandTarget_iface.lpVtbl = core::ptr::addr_of!(OleCommandTargetVtbl);
    (*ret).ref_ = 1;

    if !nsrange.is_null() {
        nsIDOMRange_AddRef(nsrange);
    }
    (*ret).nsrange = nsrange;

    (*ret).doc = doc;
    list_add_head(
        core::ptr::addr_of_mut!((*doc).range_list),
        core::ptr::addr_of_mut!((*ret).entry),
    );

    *p = core::ptr::addr_of_mut!((*ret).IHTMLTxtRange_iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn detach_ranges(This: *mut HTMLDocumentNode) {
    let mut iter: *mut HTMLTxtRange = core::ptr::null_mut();
    iter = ((*This).range_list.next as *mut u8)
        .sub(core::mem::offset_of!(HTMLTxtRange, entry)) as *mut HTMLTxtRange;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*This).range_list) {
        (*iter).doc = core::ptr::null_mut();
        iter = ((*iter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(HTMLTxtRange, entry)) as *mut HTMLTxtRange;
    }
}

// COM vtable tables — generated from txtrange.c by vtbl_gen.py
/// txtrange.c:1576 `static const IHTMLTxtRangeVtbl HTMLTxtRangeVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTxtRangeVtbl: IHTMLTxtRangeVtbl = IHTMLTxtRangeVtbl {
    QueryInterface: Some(HTMLTxtRange_QueryInterface),
    AddRef: Some(HTMLTxtRange_AddRef),
    Release: Some(HTMLTxtRange_Release),
    GetTypeInfoCount: Some(HTMLTxtRange_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTxtRange_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTxtRange_GetIDsOfNames),
    Invoke: Some(HTMLTxtRange_Invoke),
    get_htmlText: Some(HTMLTxtRange_get_htmlText),
    put_text: Some(HTMLTxtRange_put_text),
    get_text: Some(HTMLTxtRange_get_text),
    parentElement: Some(HTMLTxtRange_parentElement),
    duplicate: Some(HTMLTxtRange_duplicate),
    inRange: Some(HTMLTxtRange_inRange),
    isEqual: Some(HTMLTxtRange_isEqual),
    scrollIntoView: Some(HTMLTxtRange_scrollIntoView),
    collapse: Some(HTMLTxtRange_collapse),
    expand: Some(HTMLTxtRange_expand),
    move_: Some(HTMLTxtRange_move),
    moveStart: Some(HTMLTxtRange_moveStart),
    moveEnd: Some(HTMLTxtRange_moveEnd),
    select: Some(HTMLTxtRange_select),
    pasteHTML: Some(HTMLTxtRange_pasteHTML),
    moveToElementText: Some(HTMLTxtRange_moveToElementText),
    setEndPoint: Some(HTMLTxtRange_setEndPoint),
    compareEndPoints: Some(HTMLTxtRange_compareEndPoints),
    findText: Some(HTMLTxtRange_findText),
    moveToPoint: Some(HTMLTxtRange_moveToPoint),
    getBookmark: Some(HTMLTxtRange_getBookmark),
    moveToBookmark: Some(HTMLTxtRange_moveToBookmark),
    queryCommandSupported: Some(HTMLTxtRange_queryCommandSupported),
    queryCommandEnabled: Some(HTMLTxtRange_queryCommandEnabled),
    queryCommandState: Some(HTMLTxtRange_queryCommandState),
    queryCommandIndeterm: Some(HTMLTxtRange_queryCommandIndeterm),
    queryCommandText: Some(HTMLTxtRange_queryCommandText),
    queryCommandValue: Some(HTMLTxtRange_queryCommandValue),
    execCommand: Some(HTMLTxtRange_execCommand),
    execCommandShowHelp: Some(HTMLTxtRange_execCommandShowHelp),
};

/// txtrange.c:1703 `static const IOleCommandTargetVtbl OleCommandTargetVtbl`  (slot order: rust:types_amd64.rs)
pub static OleCommandTargetVtbl: IOleCommandTargetVtbl = IOleCommandTargetVtbl {
    QueryInterface: Some(RangeCommandTarget_QueryInterface),
    AddRef: Some(RangeCommandTarget_AddRef),
    Release: Some(RangeCommandTarget_Release),
    QueryStatus: Some(RangeCommandTarget_QueryStatus),
    Exec: Some(RangeCommandTarget_Exec),
};
