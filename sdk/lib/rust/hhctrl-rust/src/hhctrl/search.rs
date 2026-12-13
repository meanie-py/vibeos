use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(htmlhelp): debug-channel registration macro, no Rust declaration needed.
// static SearchItem *SearchCHM_Folder(...) is a forward prototype only; Rust needs no forward declaration.

unsafe extern "C" fn alloc_search_item(title: *mut WCHAR, filename: *const WCHAR) -> *mut SearchItem {
    let mut filename_len: ::core::ffi::c_int = if !filename.is_null() {
        ((lstrlenW(filename) + 1) as usize
            * ::core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int
    } else {
        0
    };
    let mut item: *mut SearchItem = ::core::ptr::null_mut::<SearchItem>();

    item = calloc(
        1 as usize,
        ::core::mem::size_of::<SearchItem>() as usize,
    ) as *mut SearchItem;
    if !filename.is_null() {
        (*item).filename = malloc(filename_len as usize) as LPWSTR;
        memcpy(
            (*item).filename as *mut ::core::ffi::c_void,
            filename as *const ::core::ffi::c_void,
            filename_len as usize,
        );
    }
    (*item).title = title as LPWSTR; /* Already allocated */

    return item;
}

unsafe extern "C" fn fill_search_tree(mut hwndList: HWND, mut item: *mut SearchItem) {
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lvi: LVITEMW = tagLVITEMW {
        mask: 0,
        iItem: 0,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: ::core::ptr::null_mut::<WCHAR>(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    };
    SendMessageW(
        hwndList,
        LVM_DELETEALLITEMS as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );
    while !item.is_null() {
        WINE_TRACE!("list debug: %s\n", debugstr_w((*item).filename as *const WCHAR));
        memset(
            &raw mut lvi as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<LVITEMW>() as size_t,
        );
        let fresh15 = index;
        index = index + 1;
        lvi.iItem = fresh15;
        lvi.mask = (LVIF_TEXT | LVIF_PARAM) as UINT;
        lvi.cchTextMax = lstrlenW((*item).title as LPCWSTR) + 1 as ::core::ffi::c_int;
        lvi.pszText = (*item).title;
        lvi.lParam = item as LPARAM;
        (*item).id = SendMessageW(
            hwndList,
            LVM_INSERTITEMW as UINT,
            0 as WPARAM,
            &raw mut lvi as LPARAM,
        ) as HTREEITEM;
        item = (*item).next as *mut SearchItem;
    }
}

unsafe extern "C" fn SearchCHM_File(
    pStorage: *mut IStorage,
    file: *const WCHAR,
    needle: *const ::core::ffi::c_char,
) -> *mut WCHAR {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut new_buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut content: strbuf_t = strbuf_t {
        buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        size: 0,
        len: 0,
    };
    let mut node: strbuf_t = strbuf_t {
        buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        size: 0,
        len: 0,
    };
    let mut node_name: strbuf_t = strbuf_t {
        buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        size: 0,
        len: 0,
    };
    let mut temp_stream: *mut IStream = ::core::ptr::null_mut::<IStream>();
    let mut i: DWORD = 0;
    let mut buffer_size: DWORD = 0;
    let mut title: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut found: BOOL = FALSE as BOOL;
    let mut stream: stream_t = stream_t {
        str_: ::core::ptr::null_mut::<IStream>(),
        buf: [0; 4096],
        size: 0,
        p: 0,
    };
    let mut hres: HRESULT;

    hres = IStorage_OpenStream(
        pStorage,
        file as LPCOLESTR,
        ::core::ptr::null_mut(),
        STGM_READ as DWORD,
        0 as DWORD,
        ::core::ptr::addr_of_mut!(temp_stream),
    );
    if hres < 0 as HRESULT {
        return ::core::ptr::null_mut::<WCHAR>();
    }

    strbuf_init(::core::ptr::addr_of_mut!(node));
    strbuf_init(::core::ptr::addr_of_mut!(content));
    strbuf_init(::core::ptr::addr_of_mut!(node_name));

    stream_init(::core::ptr::addr_of_mut!(stream), temp_stream);

    /* Remove all HTML formatting and record the title */
    'quit: {
        while next_node(
            ::core::ptr::addr_of_mut!(stream),
            ::core::ptr::addr_of_mut!(node),
        ) != 0
        {
            get_node_name(
                ::core::ptr::addr_of_mut!(node),
                ::core::ptr::addr_of_mut!(node_name),
            );

            if next_content(
                ::core::ptr::addr_of_mut!(stream),
                ::core::ptr::addr_of_mut!(content),
            ) != 0
                && content.len > 1 as ::core::ffi::c_int
            {
                let text: *mut ::core::ffi::c_char = content
                    .buf
                    .offset(1 as isize)
                    as *mut ::core::ffi::c_char;
                let textlen: ::core::ffi::c_int =
                    content.len - 1 as ::core::ffi::c_int;

                if stricmp(
                    node_name.buf,
                    b"title\0".as_ptr() as *const ::core::ffi::c_char,
                ) == 0
                {
                    let wlen: ::core::ffi::c_int = MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        text as LPCSTR,
                        textlen,
                        ::core::ptr::null_mut::<WCHAR>(),
                        0 as ::core::ffi::c_int,
                    );
                    title = malloc(
                        ((wlen + 1 as ::core::ffi::c_int) as usize)
                            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
                    ) as *mut WCHAR;
                    MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        text as LPCSTR,
                        textlen,
                        title as LPWSTR,
                        wlen,
                    );
                    *title.offset(wlen as isize) = 0 as WCHAR;
                }

                new_buffer = realloc(
                    buffer as *mut ::core::ffi::c_void,
                    buffer_size
                        .wrapping_add(textlen as DWORD)
                        .wrapping_add(1 as DWORD) as usize,
                ) as *mut ::core::ffi::c_char;
                if new_buffer.is_null() {
                    break 'quit;
                }
                buffer = new_buffer;
                memcpy(
                    buffer.offset(buffer_size as isize) as *mut ::core::ffi::c_void,
                    text as *const ::core::ffi::c_void,
                    textlen as usize,
                );
                *buffer.offset(buffer_size.wrapping_add(textlen as DWORD) as isize) =
                    0 as ::core::ffi::c_char;
                buffer_size = buffer_size.wrapping_add(textlen as DWORD);
            }

            strbuf_zero(::core::ptr::addr_of_mut!(node));
            strbuf_zero(::core::ptr::addr_of_mut!(content));
        }

        /* Convert the buffer to lower case for comparison against the
         * requested text (already in lower case).
         */
        i = 0 as DWORD;
        while i < buffer_size {
            *buffer.offset(i as isize) = tolower(
                *buffer.offset(i as isize) as ::core::ffi::c_int,
            ) as ::core::ffi::c_char;
            i = i.wrapping_add(1);
        }

        /* Search the decoded buffer for the requested text */
        if !strstr(buffer, needle).is_null() {
            found = TRUE as BOOL;
        }
    }

    strbuf_free(::core::ptr::addr_of_mut!(node));
    strbuf_free(::core::ptr::addr_of_mut!(content));
    strbuf_free(::core::ptr::addr_of_mut!(node_name));

    free(buffer as *mut ::core::ffi::c_void);
    IStream_Release(temp_stream);

    if found == 0 {
        free(title as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<WCHAR>();
    }
    return title;
}

unsafe extern "C" fn SearchCHM_Storage(
    mut item: *mut SearchItem,
    mut pStorage: *mut IStorage,
    mut needle: *const core::ffi::c_char,
) -> *mut SearchItem {
    static mut szHTMext: [u16; 5] = [0x002Eu16, 0x0068, 0x0074, 0x006D, 0x0000];
    let mut elem: *mut IEnumSTATSTG = core::ptr::null_mut();
    let mut filename: *mut WCHAR = core::ptr::null_mut();
    let mut entries: STATSTG = core::mem::zeroed();
    let mut hres: HRESULT;
    let mut retr: ULONG = core::mem::zeroed();

    hres = IStorage_EnumElements(pStorage, 0, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(elem));
    if hres != S_OK
    {
        return core::ptr::null_mut();
    }
    while IEnumSTATSTG_Next(elem, 1, core::ptr::addr_of_mut!(entries), core::ptr::addr_of_mut!(retr)) == NOERROR
    {
        filename = entries.pwcsName as *mut WCHAR;
        while !wcschr(filename, '/' as u16).is_null()
        {
            filename = wcschr(filename, '/' as u16).offset(1 as isize) as *mut WCHAR;
        }
        match (entries.type_) as i32 {
            STGTY_STORAGE => {
                item = SearchCHM_Folder(item, pStorage, filename, needle);
            }
            STGTY_STREAM => {
                if !wcsstr(filename, core::ptr::addr_of!(szHTMext) as *const WCHAR).is_null()
                {
                    let mut title: *mut WCHAR = SearchCHM_File(pStorage, filename, needle);

                    if !title.is_null()
                    {
                        (*item).next = alloc_search_item(title, entries.pwcsName as *const WCHAR);
                        item = (*item).next;
                    }
                }
            }
            _ => {
                FIXME!("Unhandled IStorage stream element.\n");
            }
        }
    }
    IEnumSTATSTG_Release(elem);
    return item;
}

unsafe extern "C" fn SearchCHM_Folder(
    mut item: *mut SearchItem,
    mut pStorage: *mut IStorage,
    mut folder: *const WCHAR,
    mut needle: *const core::ffi::c_char,
) -> *mut SearchItem {
    let mut temp_storage: *mut IStorage = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = IStorage_OpenStorage(
        pStorage,
        folder,
        core::ptr::null_mut(),
        STGM_READ,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(temp_storage),
    );
    if hres < 0 {
        return core::ptr::null_mut();
    }
    item = SearchCHM_Storage(item, temp_storage, needle);

    IStorage_Release(temp_storage);
    return item;
}
#[no_mangle]
pub unsafe extern "C" fn InitSearch(info: *mut HHInfo, needle: *const core::ffi::c_char) {
    let chm: *mut CHMInfo = (*info).pCHMInfo;
    let root_item: *mut SearchItem = alloc_search_item(
        core::ptr::null_mut::<WCHAR>(),
        core::ptr::null::<WCHAR>(),
    );

    SearchCHM_Storage(root_item, (*chm).pStorage, needle);
    fill_search_tree(
        (*info).search.hwndList,
        (*root_item).next as *mut SearchItem,
    );
    if !(*info).search.root.is_null() {
        ReleaseSearch(info);
    }
    (*info).search.root = root_item;
}
#[no_mangle]
pub unsafe extern "C" fn ReleaseSearch(info: *mut HHInfo) {
    let mut item: *mut SearchItem = (*info).search.root;
    (*info).search.root = core::ptr::null_mut::<SearchItem>();
    while !item.is_null() {
        free((*item).filename as *mut core::ffi::c_void);
        item = (*item).next as *mut SearchItem;
    }
}
