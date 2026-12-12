use crate::hhctrl::chm::GetChmStream;
use crate::hhctrl::chm::SetChmPath;
use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn fill_index_tree(hwnd: HWND, mut item: *mut IndexItem) {
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lvi: LVITEMW = core::mem::zeroed();
    while !item.is_null() {
        if (*item).keyword.is_null() {
            item = (*item).next as *mut IndexItem;
            continue;
        }
        memset(
            core::ptr::addr_of_mut!(lvi) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            core::mem::size_of::<LVITEMW>() as usize,
        );
        let fresh15 = index;
        index = index + 1;
        lvi.iItem = fresh15;
        lvi.mask = (LVIF_TEXT | LVIF_PARAM | LVIF_INDENT) as UINT;
        lvi.iIndent = (*item).indentLevel;
        lvi.cchTextMax = lstrlenW((*item).keyword as LPCWSTR)
            + 1 as ::core::ffi::c_int;
        lvi.pszText = (*item).keyword;
        lvi.lParam = item as LPARAM;
        (*item).id = SendMessageW(
            hwnd,
            LVM_INSERTITEMW as UINT,
            0 as WPARAM,
            core::ptr::addr_of_mut!(lvi) as LPARAM,
        ) as HTREEITEM;
        item = (*item).next as *mut IndexItem;
    }
}

unsafe extern "C" fn item_realloc(item: *mut IndexItem, num_items: ::core::ffi::c_int) {
    (*item).nItems = num_items;
    (*item).items = realloc(
        (*item).items as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<IndexSubItem>() as usize).wrapping_mul((*item).nItems as usize),
    ) as *mut IndexSubItem;
    let fresh16 = &mut (*(*item).items.offset(((*item).nItems - 1) as isize)).name;
    *fresh16 = core::ptr::null_mut();
    let fresh17 = &mut (*(*item).items.offset(((*item).nItems - 1) as isize)).local;
    *fresh17 = core::ptr::null_mut();
    (*item).itemFlags = 0x00;
}

unsafe extern "C" fn parse_index_obj_node_param(item: *mut IndexItem, text: *const i8, code_page: UINT) {
    let mut ptr: *const i8 = core::ptr::null();
    let mut param: *mut LPWSTR = core::ptr::null_mut();
    let mut len: i32 = 0;

    ptr = get_attr(text, b"name\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(len));
    if ptr.is_null() {
        WARN!("name attr not found\n");
        return;
    }

    /* Allocate a new sub-item, either on the first run or whenever a
     * sub-topic has filled out both the "name" and "local" params.
     */
    if (*item).itemFlags == 0x11
        && (_strnicmp(b"name\0".as_ptr() as *const i8, ptr, len as usize) == 0
            || _strnicmp(b"local\0".as_ptr() as *const i8, ptr, len as usize) == 0)
    {
        item_realloc(item, (*item).nItems + 1);
    }
    if _strnicmp(b"keyword\0".as_ptr() as *const i8, ptr, len as usize) == 0 {
        param = core::ptr::addr_of_mut!((*item).keyword);
    } else if (*item).keyword.is_null()
        && _strnicmp(b"name\0".as_ptr() as *const i8, ptr, len as usize) == 0
    {
        /* Some HTML Help index files use an additional "name" parameter
         * rather than the "keyword" parameter.  In this case, the first
         * occurrence of the "name" parameter is the keyword.
         */
        param = core::ptr::addr_of_mut!((*item).keyword);
    } else if _strnicmp(b"name\0".as_ptr() as *const i8, ptr, len as usize) == 0 {
        (*item).itemFlags |= 0x01;
        param = core::ptr::addr_of_mut!(
            (*(*item).items.offset(((*item).nItems - 1) as isize)).name
        );
    } else if _strnicmp(b"local\0".as_ptr() as *const i8, ptr, len as usize) == 0 {
        (*item).itemFlags |= 0x10;
        param = core::ptr::addr_of_mut!(
            (*(*item).items.offset(((*item).nItems - 1) as isize)).local
        );
    } else {
        WARN!("unhandled param %s\n", debugstr_an(ptr, len));
        return;
    }

    ptr = get_attr(text, b"value\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(len));
    if ptr.is_null() {
        WARN!("value attr not found\n");
        return;
    }

    *param = decode_html(ptr, len, code_page);
}

unsafe extern "C" fn parse_index_sitemap_object(mut info: *mut HHInfo, mut stream: *mut stream_t) -> *mut IndexItem {
    let mut node: strbuf_t = strbuf_t {
        buf: core::ptr::null_mut(),
        size: 0,
        len: 0,
    };
    let mut node_name: strbuf_t = strbuf_t {
        buf: core::ptr::null_mut(),
        size: 0,
        len: 0,
    };
    let mut item: *mut IndexItem = core::ptr::null_mut();

    strbuf_init(core::ptr::addr_of_mut!(node));
    strbuf_init(core::ptr::addr_of_mut!(node_name));

    item = calloc(1, core::mem::size_of::<IndexItem>()) as *mut IndexItem;
    (*item).nItems = 0;
    (*item).items = core::ptr::null_mut();
    (*item).itemFlags = 0x11;

    while next_node(stream, core::ptr::addr_of_mut!(node)) != 0 {
        get_node_name(core::ptr::addr_of_mut!(node), core::ptr::addr_of_mut!(node_name));

        if stricmp(node_name.buf, b"param\0".as_ptr() as *const i8) == 0 {
            parse_index_obj_node_param(item, node.buf, (*(*info).pCHMInfo).codePage);
        } else if stricmp(node_name.buf, b"/object\0".as_ptr() as *const i8) == 0 {
            break;
        } else {
            WARN!("Unhandled tag! %s\n", node_name.buf);
        }

        strbuf_zero(core::ptr::addr_of_mut!(node));
    }

    strbuf_free(core::ptr::addr_of_mut!(node));
    strbuf_free(core::ptr::addr_of_mut!(node_name));

    return item;
}

unsafe extern "C" fn parse_li(info: *mut HHInfo, stream: *mut stream_t) -> *mut IndexItem {
    let mut node: strbuf_t = strbuf_t {
        buf: core::ptr::null_mut(),
        size: 0,
        len: 0,
    };
    let mut node_name: strbuf_t = strbuf_t {
        buf: core::ptr::null_mut(),
        size: 0,
        len: 0,
    };
    let mut ret: *mut IndexItem = core::ptr::null_mut();

    strbuf_init(core::ptr::addr_of_mut!(node));
    strbuf_init(core::ptr::addr_of_mut!(node_name));

    while next_node(stream, core::ptr::addr_of_mut!(node)) != 0 {
        get_node_name(core::ptr::addr_of_mut!(node), core::ptr::addr_of_mut!(node_name));

        if stricmp(
            node_name.buf,
            b"object\0".as_ptr() as *const core::ffi::c_char,
        ) == 0
        {
            let mut ptr: *const core::ffi::c_char = core::ptr::null();
            let mut len: core::ffi::c_int = 0;

            static mut sz_text_sitemap: [core::ffi::c_char; 13] = unsafe {
                core::mem::transmute::<[u8; 13], [core::ffi::c_char; 13]>(*b"text/sitemap\0")
            };

            ptr = get_attr(
                node.buf,
                b"type\0".as_ptr() as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(len),
            );

            if !ptr.is_null()
                && (len as usize)
                    == (core::mem::size_of::<[core::ffi::c_char; 13]>()
                        - (1 as usize))
                && memcmp(
                    ptr as *const core::ffi::c_void,
                    core::ptr::addr_of!(sz_text_sitemap) as *const core::ffi::c_void,
                    len as usize,
                ) == 0
            {
                ret = parse_index_sitemap_object(info, stream);
                break;
            }
        } else {
            WARN!("Unhandled tag! %s\n", node_name.buf);
        }

        strbuf_zero(core::ptr::addr_of_mut!(node));
    }
    if ret.is_null() {
        FIXME!("Failed to parse <li> tag!\n");
    }

    strbuf_free(core::ptr::addr_of_mut!(node));
    strbuf_free(core::ptr::addr_of_mut!(node_name));

    return ret;
}

unsafe extern "C" fn parse_hhindex(info: *mut HHInfo, str: *mut IStream, item: *mut IndexItem) {
    let mut stream: stream_t = core::mem::zeroed();
    let mut node: strbuf_t = core::mem::zeroed();
    let mut node_name: strbuf_t = core::mem::zeroed();
    let mut item: *mut IndexItem = item;
    let mut indent_level: ::core::ffi::c_int = -1;

    strbuf_init(core::ptr::addr_of_mut!(node));
    strbuf_init(core::ptr::addr_of_mut!(node_name));

    stream_init(core::ptr::addr_of_mut!(stream), str);

    while next_node(core::ptr::addr_of_mut!(stream), core::ptr::addr_of_mut!(node)) != 0 {
        get_node_name(core::ptr::addr_of_mut!(node), core::ptr::addr_of_mut!(node_name));

        if stricmp(
            node_name.buf,
            b"li\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0
        {
            let mut new_item: *mut IndexItem = core::ptr::null_mut();

            new_item = parse_li(info, core::ptr::addr_of_mut!(stream));
            if !new_item.is_null()
                && !(*item).keyword.is_null()
                && lstrcmpW(
                    (*new_item).keyword as LPCWSTR,
                    (*item).keyword as LPCWSTR,
                ) == 0
            {
                let num_items: ::core::ffi::c_int = (*item).nItems;

                item_realloc(item, num_items + 1);
                memcpy(
                    (*item).items.offset(num_items as isize) as *mut ::core::ffi::c_void,
                    (*new_item).items.offset(0 as isize) as *const ::core::ffi::c_void,
                    core::mem::size_of::<IndexSubItem>() as size_t,
                );
                free((*new_item).keyword as *mut ::core::ffi::c_void);
                free((*new_item).items as *mut ::core::ffi::c_void);
                free(new_item as *mut ::core::ffi::c_void);
            } else if !new_item.is_null() {
                (*item).next = new_item;
                (*(*item).next).merge = (*item).merge;
                item = (*item).next;
                (*item).indentLevel = indent_level;
            }
        } else if stricmp(
            node_name.buf,
            b"ul\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0
        {
            indent_level += 1;
        } else if stricmp(
            node_name.buf,
            b"/ul\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0
        {
            indent_level -= 1;
        } else {
            WARN!("Unhandled tag! %s\n", node_name.buf);
        }

        strbuf_zero(core::ptr::addr_of_mut!(node));
    }

    strbuf_free(core::ptr::addr_of_mut!(node));
    strbuf_free(core::ptr::addr_of_mut!(node_name));
}
#[no_mangle]
pub unsafe extern "C" fn InitIndex(mut info: *mut HHInfo) {
    let mut stream: *mut IStream = core::ptr::null_mut::<IStream>();
    (*info).index = calloc(
        1 as usize,
        core::mem::size_of::<IndexItem>() as usize,
    ) as *mut IndexItem;
    (*(*info).index).nItems = 0;
    SetChmPath(
        core::ptr::addr_of_mut!((*(*info).index).merge),
        (*(*info).pCHMInfo).szFile as LPCWSTR,
        (*info).WinType.pszIndex,
    );
    stream = GetChmStream(
        (*info).pCHMInfo,
        (*(*info).pCHMInfo).szFile as LPCWSTR,
        core::ptr::addr_of_mut!((*(*info).index).merge),
    );
    if stream.is_null() {
        WINE_TRACE!("Could not get index stream\n");
        return;
    }
    parse_hhindex(info, stream, (*info).index);
    IStream_Release(stream);
    fill_index_tree(
        (*info).tabs[TAB_INDEX as usize].hwnd,
        (*(*info).index).next as *mut IndexItem,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ReleaseIndex(info: *mut HHInfo) {
    let mut item: *mut IndexItem = (*info).index;
    let mut next: *mut IndexItem = core::ptr::null_mut::<IndexItem>();
    let mut i: core::ffi::c_int = 0;
    if item.is_null() {
        return;
    }
    free((*item).merge.chm_file as *mut core::ffi::c_void);
    free((*item).merge.chm_index as *mut core::ffi::c_void);
    while !item.is_null() {
        next = (*item).next as *mut IndexItem;

        free((*item).keyword as *mut core::ffi::c_void);
        i = 0;
        while i < (*item).nItems {
            free((*(*item).items.offset(i as isize)).name as *mut core::ffi::c_void);
            free((*(*item).items.offset(i as isize)).local as *mut core::ffi::c_void);
            i += 1;
        }
        free((*item).items as *mut core::ffi::c_void);

        item = next;
    }
}
