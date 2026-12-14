use crate::hhctrl::chm::GetChmStream;
use crate::hhctrl::chm::SetChmPath;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const INSERT_NEXT: i32 = 0;
pub const INSERT_CHILD: i32 = 1;
pub type insert_type_t = i32;

unsafe extern "C" fn free_content_item(mut item: *mut ContentItem) {
    let mut next: *mut ContentItem = core::ptr::null_mut::<ContentItem>();
    while !item.is_null() {
        next = (*item).next as *mut ContentItem;

        free_content_item((*item).child as *mut ContentItem);

        free((*item).name as *mut core::ffi::c_void);
        free((*item).local as *mut core::ffi::c_void);
        free((*item).merge.chm_file as *mut core::ffi::c_void);
        free((*item).merge.chm_index as *mut core::ffi::c_void);

        item = next;
    }
}

unsafe extern "C" fn parse_obj_node_param(item: *mut ContentItem, hhc_root: *mut ContentItem, text: *const core::ffi::c_char, code_page: UINT) {
    let mut ptr: *const core::ffi::c_char = core::ptr::null();
    let mut param: *mut LPWSTR = core::ptr::null_mut();
    let mut merge: LPWSTR = core::ptr::null_mut();
    let mut len: core::ffi::c_int = 0;

    ptr = get_attr(text, b"name\0".as_ptr() as *const core::ffi::c_char, core::ptr::addr_of_mut!(len));
    if ptr.is_null() {
        WARN!("name attr not found\n");
        return;
    }

    if _strnicmp(b"name\0".as_ptr() as *const core::ffi::c_char, ptr, len as usize) == 0 {
        param = core::ptr::addr_of_mut!((*item).name);
    } else if _strnicmp(b"merge\0".as_ptr() as *const core::ffi::c_char, ptr, len as usize) == 0 {
        param = core::ptr::addr_of_mut!(merge);
    } else if _strnicmp(b"local\0".as_ptr() as *const core::ffi::c_char, ptr, len as usize) == 0 {
        param = core::ptr::addr_of_mut!((*item).local);
    } else {
        WARN!("unhandled param %s\n", debugstr_an(ptr, len));
        return;
    }

    ptr = get_attr(text, b"value\0".as_ptr() as *const core::ffi::c_char, core::ptr::addr_of_mut!(len));
    if ptr.is_null() {
        WARN!("value attr not found\n");
        return;
    }

    /*
     * "merge" parameter data (referencing another CHM file) can be incorporated into the "local" parameter
     * by specifying the filename in the format:
     *  MS-ITS:file.chm::/local_path.htm
     */
    if param == core::ptr::addr_of_mut!((*item).local) && !strstr(ptr, b"::\0".as_ptr() as *const core::ffi::c_char).is_null() {
        let local: *const core::ffi::c_char =
            strstr(ptr, b"::\0".as_ptr() as *const core::ffi::c_char).offset(2 as isize);
        let local_len: core::ffi::c_int = (len as i64 - local.offset_from(ptr) as i64) as core::ffi::c_int;

        (*item).local = decode_html(local, local_len, code_page) as LPWSTR;
        param = core::ptr::addr_of_mut!(merge);
    }

    *param = decode_html(ptr, len, code_page) as LPWSTR;

    if param == core::ptr::addr_of_mut!(merge) {
        SetChmPath(
            core::ptr::addr_of_mut!((*item).merge),
            (*hhc_root).merge.chm_file as LPCWSTR,
            merge as LPCWSTR,
        );
        free(merge as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn insert_item(
    mut item: *mut ContentItem,
    mut new_item: *mut ContentItem,
    mut insert_type: insert_type_t,
) -> *mut ContentItem {
    if item.is_null() {
        return new_item;
    }
    if new_item.is_null() {
        return item;
    }
    match (insert_type as ::core::ffi::c_uint) as i32 {
        INSERT_NEXT => {
            (*item).next = new_item as *mut ContentItem;
            return new_item;
        }
        INSERT_CHILD => {
            if !(*item).child.is_null() {
                let mut iter: *mut ContentItem = (*item).child as *mut ContentItem;
                while !(*iter).next.is_null() {
                    iter = (*iter).next as *mut ContentItem;
                }
                (*iter).next = new_item as *mut ContentItem;
            } else {
                (*item).child = new_item as *mut ContentItem;
            }
            return item;
        }
        _ => {}
    }
    return ::core::ptr::null_mut::<ContentItem>();
}

unsafe extern "C" fn parse_sitemap_object(info: *mut HHInfo, stream: *mut stream_t, hhc_root: *mut ContentItem, insert_type: *mut insert_type_t) -> *mut ContentItem {
    let mut node: strbuf_t = core::mem::zeroed();
    let mut node_name: strbuf_t = core::mem::zeroed();
    let mut item: *mut ContentItem = core::ptr::null_mut();

    *insert_type = INSERT_NEXT;

    strbuf_init(core::ptr::addr_of_mut!(node));
    strbuf_init(core::ptr::addr_of_mut!(node_name));

    item = calloc(1 as usize, core::mem::size_of::<ContentItem>() as usize) as *mut ContentItem;

    while next_node(stream, core::ptr::addr_of_mut!(node)) != 0 {
        get_node_name(core::ptr::addr_of_mut!(node), core::ptr::addr_of_mut!(node_name));

        TRACE!("%s\n", node.buf);

        if stricmp(node_name.buf, b"/object\0".as_ptr() as *const i8) == 0 {
            break;
        }
        if stricmp(node_name.buf, b"param\0".as_ptr() as *const i8) == 0 {
            parse_obj_node_param(item, hhc_root, node.buf, (*(*info).pCHMInfo).codePage);
        }

        strbuf_zero(core::ptr::addr_of_mut!(node));
    }

    strbuf_free(core::ptr::addr_of_mut!(node));
    strbuf_free(core::ptr::addr_of_mut!(node_name));

    if !(*item).merge.chm_index.is_null() {
        let mut merge_stream: *mut IStream = core::ptr::null_mut();

        merge_stream = GetChmStream(
            (*info).pCHMInfo,
            (*item).merge.chm_file as LPCWSTR,
            core::ptr::addr_of_mut!((*item).merge),
        );
        if !merge_stream.is_null() {
            (*item).child = parse_hhc(info, merge_stream, hhc_root, insert_type) as *mut ContentItem;
            IStream_Release(merge_stream);
        } else {
            WARN!(
                "Could not get %s::%s stream\n",
                debugstr_w((*item).merge.chm_file as *const u16),
                debugstr_w((*item).merge.chm_file as *const u16)
            );

            if (*item).name.is_null() {
                free_content_item(item);
                item = core::ptr::null_mut();
            }
        }
    }

    return item;
}

unsafe extern "C" fn parse_ul(
    info: *mut HHInfo,
    stream: *mut stream_t,
    hhc_root: *mut ContentItem,
) -> *mut ContentItem {
    let mut node: strbuf_t = strbuf_t {
        buf: core::ptr::null_mut::<core::ffi::c_char>(),
        size: 0,
        len: 0,
    };
    let mut node_name: strbuf_t = strbuf_t {
        buf: core::ptr::null_mut::<core::ffi::c_char>(),
        size: 0,
        len: 0,
    };
    let mut ret: *mut ContentItem = core::ptr::null_mut::<ContentItem>();
    let mut prev: *mut ContentItem = core::ptr::null_mut::<ContentItem>();
    let mut new_item: *mut ContentItem = core::ptr::null_mut::<ContentItem>();
    let mut it: insert_type_t = INSERT_NEXT;

    strbuf_init(core::ptr::addr_of_mut!(node));
    strbuf_init(core::ptr::addr_of_mut!(node_name));

    while next_node(stream, core::ptr::addr_of_mut!(node)) != 0 {
        get_node_name(core::ptr::addr_of_mut!(node), core::ptr::addr_of_mut!(node_name));

        if stricmp(
            node_name.buf,
            b"object\0".as_ptr() as *const core::ffi::c_char,
        ) == 0
        {
            let mut ptr: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
            let mut len: core::ffi::c_int = 0;

            static SZ_TEXT_SITEMAP: [core::ffi::c_char; 13] = unsafe {
                core::mem::transmute::<[u8; 13], [core::ffi::c_char; 13]>(*b"text/sitemap\0")
            };

            ptr = get_attr(
                node.buf,
                b"type\0".as_ptr() as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(len),
            );

            if !ptr.is_null()
                && (len as usize)
                    == core::mem::size_of::<[core::ffi::c_char; 13]>()
                        - (1 as usize)
                && memcmp(
                    ptr as *const core::ffi::c_void,
                    core::ptr::addr_of!(SZ_TEXT_SITEMAP) as *const core::ffi::c_void,
                    len as usize,
                ) == 0
            {
                new_item = parse_sitemap_object(info, stream, hhc_root, core::ptr::addr_of_mut!(it));
                prev = insert_item(prev, new_item, it);
                if ret.is_null() {
                    ret = prev;
                }
            }
        } else if stricmp(
            node_name.buf,
            b"ul\0".as_ptr() as *const core::ffi::c_char,
        ) == 0
        {
            new_item = parse_ul(info, stream, hhc_root);
            insert_item(prev, new_item, INSERT_CHILD);
        } else if stricmp(
            node_name.buf,
            b"/ul\0".as_ptr() as *const core::ffi::c_char,
        ) == 0
        {
            break;
        }

        strbuf_zero(core::ptr::addr_of_mut!(node));
    }

    strbuf_free(core::ptr::addr_of_mut!(node));
    strbuf_free(core::ptr::addr_of_mut!(node_name));

    return ret;
}

unsafe extern "C" fn parse_hhc(
    mut info: *mut HHInfo,
    mut str: *mut IStream,
    mut hhc_root: *mut ContentItem,
    mut insert_type: *mut insert_type_t,
) -> *mut ContentItem {
    let mut stream: stream_t = core::mem::zeroed();
    let mut node: strbuf_t = core::mem::zeroed();
    let mut node_name: strbuf_t = core::mem::zeroed();
    let mut ret: *mut ContentItem = core::ptr::null_mut();
    let mut prev: *mut ContentItem = core::ptr::null_mut();

    *insert_type = INSERT_NEXT;

    strbuf_init(&raw mut node);
    strbuf_init(&raw mut node_name);

    stream_init(&raw mut stream, str);

    while next_node(&raw mut stream, &raw mut node) != 0 {
        get_node_name(&raw mut node, &raw mut node_name);

        WINE_TRACE!("%s\n", node.buf);

        if stricmp(
            node_name.buf,
            b"ul\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            let item: *mut ContentItem = parse_ul(info, &raw mut stream, hhc_root);
            prev = insert_item(prev, item, INSERT_CHILD);
            if ret.is_null() {
                ret = prev;
            }
            *insert_type = INSERT_CHILD;
        }

        strbuf_zero(&raw mut node);
    }

    strbuf_free(&raw mut node);
    strbuf_free(&raw mut node_name);

    return ret;
}

unsafe extern "C" fn insert_content_item(hwnd: HWND, parent: *mut ContentItem, item: *mut ContentItem) {
    let mut tvis: TVINSERTSTRUCTW = core::mem::zeroed();

    memset(core::ptr::addr_of_mut!(tvis) as *mut core::ffi::c_void, 0, core::mem::size_of::<TVINSERTSTRUCTW>());
    tvis.__bindgen_anon_1.item.mask = TVIF_TEXT | TVIF_PARAM | TVIF_IMAGE | TVIF_SELECTEDIMAGE;
    tvis.__bindgen_anon_1.item.cchTextMax = lstrlenW((*item).name as LPCWSTR) + 1;
    tvis.__bindgen_anon_1.item.pszText = (*item).name;
    tvis.__bindgen_anon_1.item.lParam = item as LPARAM;
    tvis.__bindgen_anon_1.item.iImage = if !(*item).child.is_null() { (HHTV_FOLDER as i32) } else { (HHTV_DOCUMENT as i32) };
    tvis.__bindgen_anon_1.item.iSelectedImage = if !(*item).child.is_null() { (HHTV_FOLDER as i32) } else { (HHTV_DOCUMENT as i32) };
    tvis.hParent = if !parent.is_null() { (*parent).id } else { core::ptr::null_mut() };
    tvis.hInsertAfter = TVI_LAST;

    (*item).id = SendMessageW(hwnd, TVM_INSERTITEMW, 0, core::ptr::addr_of_mut!(tvis) as LPARAM) as HTREEITEM;
}

unsafe extern "C" fn fill_content_tree(mut hwnd: HWND, mut parent: *mut ContentItem, mut item: *mut ContentItem) {
    while !item.is_null() {
        if !(*item).name.is_null() {
            insert_content_item(hwnd, parent, item);
            fill_content_tree(hwnd, item, (*item).child);
        } else {
            fill_content_tree(hwnd, parent, (*item).child);
        }
        item = (*item).next;
    }
}

unsafe extern "C" fn set_item_parents(mut parent: *mut ContentItem, mut item: *mut ContentItem) {
    while !item.is_null() {
        (*item).parent = parent as *mut ContentItem;
        set_item_parents(item, (*item).child as *mut ContentItem);
        item = (*item).next as *mut ContentItem;
    }
}
#[no_mangle]
pub unsafe extern "C" fn InitContent(mut info: *mut HHInfo) {
    let mut stream: *mut IStream = core::ptr::null_mut::<IStream>();
    let mut insert_type: insert_type_t = INSERT_NEXT;
    (*info).content = calloc(
        1,
        core::mem::size_of::<ContentItem>() as usize,
    ) as *mut ContentItem;
    SetChmPath(
        core::ptr::addr_of_mut!((*(*info).content).merge),
        (*(*info).pCHMInfo).szFile as LPCWSTR,
        (*info).WinType.pszToc,
    );
    stream = GetChmStream(
        (*info).pCHMInfo,
        (*(*info).pCHMInfo).szFile as LPCWSTR,
        core::ptr::addr_of_mut!((*(*info).content).merge),
    );
    if stream.is_null() {
        WINE_TRACE!("Could not get content stream\n");
        return;
    }
    (*(*info).content).child = parse_hhc(
        info,
        stream,
        (*info).content,
        core::ptr::addr_of_mut!(insert_type),
    ) as *mut ContentItem;
    IStream_Release(stream);

    set_item_parents(core::ptr::null_mut::<ContentItem>(), (*info).content);
    fill_content_tree(
        (*info).tabs[TAB_CONTENTS as usize].hwnd,
        core::ptr::null_mut::<ContentItem>(),
        (*info).content,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ReleaseContent(info: *mut HHInfo) {
    free_content_item((*info).content);
}
#[no_mangle]
pub unsafe extern "C" fn ActivateContentTopic(hWnd: HWND, filename: LPCWSTR, item: *mut ContentItem) {
    if lstrcmpiW((*item).local, filename) == 0 {
        SendMessageW(hWnd, TVM_SELECTITEM, (TVGN_CARET) as WPARAM, (*item).id as LPARAM);
        return;
    }

    if !(*item).next.is_null() {
        ActivateContentTopic(hWnd, filename, (*item).next);
    }

    if !(*item).child.is_null() {
        ActivateContentTopic(hWnd, filename, (*item).child);
    }
}
