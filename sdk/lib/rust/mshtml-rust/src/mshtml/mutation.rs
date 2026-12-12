use crate::mshtml::conpoint::call_property_onchanged;
use crate::mshtml::htmlevent::check_event_attr;
use crate::mshtml::editor::init_editor;
use crate::mshtml::htmlelem::replace_node_by_html;
use crate::mshtml::htmlscript::script_elem_from_nsscript;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut NS_ICONTENTUTILS_CID: IID = _GUID {
    Data1: 0x762c4ae7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb923 as ::core::ffi::c_ushort,
    Data3: 0x422f as ::core::ffi::c_ushort,
    Data4: [
        0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut content_utils: *mut nsIContentUtils =
    ::core::ptr::null::<nsIContentUtils>() as *mut nsIContentUtils;

pub const IE_MAJOR_VERSION: u32 = 7;

pub const IE_MINOR_VERSION: u32 = 0;

// NS_ICONTENTUTILS_CID: defined exactly by c2rust's file-scope data -- do not emit it

pub type runnable_proc_t = Option<
    unsafe extern "C" fn(*mut HTMLDocumentNode, *mut nsISupports, *mut nsISupports) -> nsresult,
>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct nsRunnable {
    pub nsIRunnable_iface: nsIRunnable,
    pub ref_: LONG,
    pub proc_: runnable_proc_t,
    pub doc: *mut HTMLDocumentNode,
    pub arg1: *mut nsISupports,
    pub arg2: *mut nsISupports,
}

pub type PnsRunnable = *mut nsRunnable;
unsafe extern "C" fn handle_insert_comment(doc: *mut HTMLDocumentNode, comment: *const PRUnichar) -> *mut PRUnichar {
    let mut majorv: i32 = 0;
    let mut minorv: i32 = 0;
    let mut ptr: *const PRUnichar;
    let mut end: *const PRUnichar;
    let mut buf: *mut PRUnichar;
    let mut len: DWORD;

    // mutation.c: the anonymous `enum { CMP_EQ, CMP_LT, CMP_LTE, CMP_GT, CMP_GTE } cmpt`.
    const CMP_EQ: i32 = 0;
    const CMP_LT: i32 = 1;
    const CMP_LTE: i32 = 2;
    const CMP_GT: i32 = 3;
    const CMP_GTE: i32 = 4;
    let mut cmpt: i32 = CMP_EQ;

    static ENDIFW: [PRUnichar; 9] = [
        '<' as PRUnichar,
        '!' as PRUnichar,
        '[' as PRUnichar,
        'e' as PRUnichar,
        'n' as PRUnichar,
        'd' as PRUnichar,
        'i' as PRUnichar,
        'f' as PRUnichar,
        ']' as PRUnichar,
    ];

    if *comment.offset(0 as isize) != '[' as PRUnichar
        || *comment.offset(1 as isize) != 'i' as PRUnichar
        || *comment.offset(2 as isize) != 'f' as PRUnichar
    {
        return core::ptr::null_mut();
    }

    ptr = comment.offset(3 as isize);
    while isspaceW!(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    if *ptr.offset(0 as isize) == 'l' as PRUnichar
        && *ptr.offset(1 as isize) == 't' as PRUnichar
    {
        ptr = ptr.offset(2 as isize);
        if *ptr == 'e' as PRUnichar {
            cmpt = CMP_LTE;
            ptr = ptr.offset(1);
        } else {
            cmpt = CMP_LT;
        }
    } else if *ptr.offset(0 as isize) == 'g' as PRUnichar
        && *ptr.offset(1 as isize) == 't' as PRUnichar
    {
        ptr = ptr.offset(2 as isize);
        if *ptr == 'e' as PRUnichar {
            cmpt = CMP_GTE;
            ptr = ptr.offset(1);
        } else {
            cmpt = CMP_GT;
        }
    }

    let fresh_a = ptr;
    ptr = ptr.offset(1);
    if isspaceW!(*fresh_a) == 0 {
        return core::ptr::null_mut();
    }
    while isspaceW!(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    if *ptr.offset(0 as isize) != 'I' as PRUnichar
        || *ptr.offset(1 as isize) != 'E' as PRUnichar
    {
        return core::ptr::null_mut();
    }

    ptr = ptr.offset(2 as isize);
    let fresh_b = ptr;
    ptr = ptr.offset(1);
    if isspaceW!(*fresh_b) == 0 {
        return core::ptr::null_mut();
    }
    while isspaceW!(*ptr) != 0 {
        ptr = ptr.offset(1);
    }

    if isdigitW!(*ptr) == 0 {
        return core::ptr::null_mut();
    }
    while isdigitW!(*ptr) != 0 {
        let fresh_c = ptr;
        ptr = ptr.offset(1);
        majorv = majorv * 10 + (*fresh_c as i32 - '0' as i32);
    }

    if *ptr == '.' as PRUnichar {
        ptr = ptr.offset(1);
        if isdigitW!(*ptr) == 0 {
            return core::ptr::null_mut();
        }
        while isdigitW!(*ptr) != 0 {
            let fresh_d = ptr;
            ptr = ptr.offset(1);
            minorv = minorv * 10 + (*fresh_d as i32 - '0' as i32);
        }
    }

    while isspaceW!(*ptr) != 0 {
        ptr = ptr.offset(1);
    }
    if *ptr.offset(0 as isize) != ']' as PRUnichar
        || *ptr.offset(1 as isize) != '>' as PRUnichar
    {
        return core::ptr::null_mut();
    }
    ptr = ptr.offset(2 as isize);

    len = strlenW(ptr) as DWORD;
    let endif_len: usize = core::mem::size_of::<[PRUnichar; 9]>() / core::mem::size_of::<WCHAR>();
    if (len as usize) < endif_len {
        return core::ptr::null_mut();
    }

    end = ptr.offset(len as isize - endif_len as isize);
    if memcmp(
        end as *const core::ffi::c_void,
        core::ptr::addr_of!(ENDIFW) as *const core::ffi::c_void,
        core::mem::size_of::<[PRUnichar; 9]>(),
    ) != 0
    {
        return core::ptr::null_mut();
    }

    match cmpt {
        CMP_EQ => {
            if !(majorv == (IE_MAJOR_VERSION as i32) && minorv == (IE_MINOR_VERSION as i32)) {
                return core::ptr::null_mut();
            }
        }
        CMP_LT => {
            if !(majorv > (IE_MAJOR_VERSION as i32)) {
                if !(majorv == (IE_MAJOR_VERSION as i32) && minorv > (IE_MINOR_VERSION as i32)) {
                    return core::ptr::null_mut();
                }
            }
        }
        CMP_LTE => {
            if !(majorv > (IE_MAJOR_VERSION as i32)) {
                if !(majorv == (IE_MAJOR_VERSION as i32) && minorv >= (IE_MINOR_VERSION as i32)) {
                    return core::ptr::null_mut();
                }
            }
        }
        CMP_GT => {
            if !(majorv < (IE_MAJOR_VERSION as i32)) {
                if !(majorv == (IE_MAJOR_VERSION as i32) && minorv < (IE_MINOR_VERSION as i32)) {
                    return core::ptr::null_mut();
                }
            }
        }
        CMP_GTE => {
            if !(majorv < (IE_MAJOR_VERSION as i32)) {
                if !(majorv == (IE_MAJOR_VERSION as i32) && minorv <= (IE_MINOR_VERSION as i32)) {
                    return core::ptr::null_mut();
                }
            }
        }
        _ => {}
    }

    buf = heap_alloc(
        (end.offset_from(ptr) as usize + 1)
            * core::mem::size_of::<WCHAR>(),
    ) as *mut PRUnichar;
    if buf.is_null() {
        return core::ptr::null_mut();
    }

    memcpy(
        buf as *mut core::ffi::c_void,
        ptr as *const core::ffi::c_void,
        (end.offset_from(ptr) as usize) * core::mem::size_of::<WCHAR>(),
    );
    *buf.offset(end.offset_from(ptr) as isize) = 0 as PRUnichar;

    return buf;
}

unsafe extern "C" fn run_insert_comment(
    doc: *mut HTMLDocumentNode,
    comment_iface: *mut nsISupports,
    arg2: *mut nsISupports,
) -> nsresult {
    let mut comment: *const PRUnichar = core::ptr::null();
    let mut nscomment: *mut nsIDOMComment = core::ptr::null_mut();
    let mut replace_html: *mut PRUnichar = core::ptr::null_mut();
    let mut comment_str: nsAString = core::mem::zeroed::<nsAString>();
    let mut nsres: nsresult = 0;

    nsres = nsISupports_QueryInterface(
        comment_iface,
        core::ptr::addr_of!(IID_nsIDOMComment),
        core::ptr::addr_of_mut!(nscomment) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIDOMComment iface:%08x\n", nsres);
        return nsres;
    }

    nsAString_Init(core::ptr::addr_of_mut!(comment_str), core::ptr::null());
    nsres = nsIDOMComment_GetData(nscomment, core::ptr::addr_of_mut!(comment_str));
    if NS_FAILED!(nsres) {
        return nsres;
    }

    nsAString_GetData(
        core::ptr::addr_of_mut!(comment_str),
        core::ptr::addr_of_mut!(comment),
    );
    replace_html = handle_insert_comment(doc, comment);
    nsAString_Finish(core::ptr::addr_of_mut!(comment_str));

    if !replace_html.is_null() {
        let mut hres: HRESULT = 0;

        hres = replace_node_by_html(
            (*doc).nsdoc,
            nscomment as *mut nsIDOMNode,
            replace_html,
        );
        heap_free(replace_html as *mut core::ffi::c_void);
        if hres < 0 {
            nsres = NS_ERROR_FAILURE;
        }
    }

    nsIDOMComment_Release(nscomment);
    return nsres;
}

unsafe extern "C" fn run_bind_to_tree(doc: *mut HTMLDocumentNode, nsiface: *mut nsISupports, arg2: *mut nsISupports) -> nsresult {
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsres = nsISupports_QueryInterface(nsiface, core::ptr::addr_of!(IID_nsIDOMNode), &raw mut nsnode as *mut *mut core::ffi::c_void);
    if NS_FAILED!(nsres) {
        return nsres;
    }

    hres = get_node(doc, nsnode, (TRUE) as BOOL, &raw mut node);
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        ERR!("Could not get node\n");
        return nsres;
    }

    if let Some(f) = (*(*node).vtbl).bind_to_tree {
        f(node);
    }

    node_release(node);
    return nsres;
}

unsafe extern "C" fn call_explorer_69(doc: *mut HTMLDocumentObj) {
    let mut olecmd: *mut IOleCommandTarget = ::core::ptr::null_mut::<IOleCommandTarget>();
    let mut var: VARIANT = ::core::mem::zeroed::<VARIANT>();
    let mut hres: HRESULT = 0;
    if (*doc).client.is_null() {
        return;
    }
    hres = IOleClientSite_QueryInterface(
        (*doc).client,
        &raw const IID_IOleCommandTarget,
        &raw mut olecmd as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return;
    }
    VariantInit(&raw mut var);
    hres = IOleCommandTarget_Exec(
        olecmd,
        &raw const CGID_Explorer,
        69,
        0,
        ::core::ptr::null_mut::<VARIANT>(),
        &raw mut var,
    );
    IOleCommandTarget_Release(olecmd);
    if hres >= 0
        && V_VT!(&raw mut var) as ::core::ffi::c_int != VT_NULL as ::core::ffi::c_int
    {
        WINE_FIXME!("handle result\n");
    }
}

unsafe extern "C" fn parse_complete(mut doc: *mut HTMLDocumentObj) {
    WINE_TRACE!("(%p)\n", doc);
    if (*doc).usermode == EDITMODE {
        init_editor(core::ptr::addr_of_mut!((*doc).basedoc));
    }

    call_explorer_69(doc);
    if !(*doc).view_sink.is_null() {
        IAdviseSink_OnViewChange(
            (*doc).view_sink,
            DVASPECT_CONTENT as DWORD,
            -1,
        );
    }
    call_property_onchanged(
        core::ptr::addr_of_mut!((*doc).basedoc.cp_container),
        1005,
    );
    call_explorer_69(doc);

    if !(*doc).webbrowser.is_null()
        && (*doc).usermode != EDITMODE
        && (*(*doc).basedoc.window).load_flags & BINDING_REFRESH == 0
    {
        IDocObjectService_FireNavigateComplete2(
            (*doc).doc_object_service,
            core::ptr::addr_of_mut!((*(*doc).basedoc.window).base.IHTMLWindow2_iface),
            0,
        );
    }
}

unsafe extern "C" fn run_end_load(
    This: *mut HTMLDocumentNode,
    arg1: *mut nsISupports,
    arg2: *mut nsISupports,
) -> nsresult {
    if (*This).basedoc.doc_obj.is_null() {
        return NS_OK;
    }

    if This == (*(*This).basedoc.doc_obj).basedoc.doc_node {
        /*
         * This should be done in the worker thread that parses HTML,
         * but we don't have such thread (Gecko parses HTML for us).
         */
        parse_complete((*This).basedoc.doc_obj);
    }

    bind_event_scripts(This);
    set_ready_state((*This).basedoc.window, READYSTATE_INTERACTIVE);
    return NS_OK;
}

unsafe extern "C" fn run_insert_script(
    mut doc: *mut HTMLDocumentNode,
    mut script_iface: *mut nsISupports,
    mut parser_iface: *mut nsISupports,
) -> nsresult {
    let mut nsscript: *mut nsIDOMHTMLScriptElement =
        ::core::ptr::null_mut::<nsIDOMHTMLScriptElement>();
    let mut script_elem: *mut HTMLScriptElement = ::core::ptr::null_mut::<HTMLScriptElement>();
    let mut nsparser: *mut nsIParser = ::core::ptr::null_mut::<nsIParser>();
    let mut iter: *mut script_queue_entry_t = ::core::ptr::null_mut::<script_queue_entry_t>();
    let mut window: *mut HTMLInnerWindow = ::core::ptr::null_mut::<HTMLInnerWindow>();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    window = (*doc).window;
    if window.is_null() {
        return NS_OK;
    }

    nsres = nsISupports_QueryInterface(
        script_iface,
        &raw const IID_nsIDOMHTMLScriptElement,
        &raw mut nsscript as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIDOMHTMLScriptElement: %08x\n", nsres);
        return nsres;
    }

    if !parser_iface.is_null() {
        nsres = nsISupports_QueryInterface(
            parser_iface,
            &raw const IID_nsIParser,
            &raw mut nsparser as *mut *mut core::ffi::c_void,
        );
        if NS_FAILED!(nsres) {
            ERR!("Could not get nsIParser iface: %08x\n", nsres);
            nsparser = ::core::ptr::null_mut::<nsIParser>();
        }
    }

    hres = script_elem_from_nsscript(doc, nsscript, &raw mut script_elem);
    nsIDOMHTMLScriptElement_Release(nsscript);
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }

    if !nsparser.is_null() {
        nsIParser_BeginEvaluatingParserInsertedScript(nsparser);
        (*window).parser_callback_cnt = (*window).parser_callback_cnt.wrapping_add(1);
    }

    IHTMLWindow2_AddRef(&raw mut (*window).base.IHTMLWindow2_iface);

    doc_insert_script(window, script_elem);

    while list_empty(&raw mut (*window).script_queue) == 0 {
        iter = (list_head(&raw mut (*window).script_queue) as *mut ::core::ffi::c_char)
            .offset(
                -(core::mem::offset_of!(script_queue_entry_t, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut script_queue_entry_t;
        list_remove(&raw mut (*iter).entry);
        if (*(*iter).script).parsed == 0 {
            doc_insert_script(window, (*iter).script);
        }
        IHTMLScriptElement_Release(&raw mut (*(*iter).script).IHTMLScriptElement_iface);
        heap_free(iter as *mut core::ffi::c_void);
    }

    IHTMLWindow2_Release(&raw mut (*window).base.IHTMLWindow2_iface);

    if !nsparser.is_null() {
        (*window).parser_callback_cnt = (*window).parser_callback_cnt.wrapping_sub(1);
        nsIParser_EndEvaluatingParserInsertedScript(nsparser);
        nsIParser_Release(nsparser);
    }

    IHTMLScriptElement_Release(&raw mut (*script_elem).IHTMLScriptElement_iface);

    return NS_OK;
}

unsafe extern "C" fn impl_from_nsIRunnable(
    iface: *mut nsIRunnable,
) -> *mut nsRunnable {
    (iface as *mut u8).sub(core::mem::offset_of!(nsRunnable, nsIRunnable_iface)) as *mut nsRunnable
}

unsafe extern "system" fn nsRunnable_QueryInterface(iface: *mut nsIRunnable, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    let This: *mut nsRunnable = impl_from_nsIRunnable(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_nsISupports)) {
        *result = core::ptr::addr_of_mut!((*This).nsIRunnable_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_nsIRunnable)) {
        *result = core::ptr::addr_of_mut!((*This).nsIRunnable_iface) as *mut core::ffi::c_void;
    } else {
        *result = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), result);
        return NS_NOINTERFACE;
    }

    nsISupports_AddRef(*result as *mut nsISupports);
    return NS_OK;
}

unsafe extern "system" fn nsRunnable_AddRef(mut iface: *mut nsIRunnable) -> nsrefcnt {
    let mut This: *mut nsRunnable = impl_from_nsIRunnable(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsRunnable_Release(iface: *mut nsIRunnable) -> nsrefcnt {
    let This: *mut nsRunnable = impl_from_nsIRunnable(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%d\n", This, ref_0);

    if ref_0 == 0 {
        htmldoc_release(core::ptr::addr_of_mut!((*(*This).doc).basedoc));
        if !(*This).arg1.is_null() {
            nsISupports_Release((*This).arg1);
        }
        if !(*This).arg2.is_null() {
            nsISupports_Release((*This).arg2);
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsRunnable_Run(iface: *mut nsIRunnable) -> nsresult {
    let This: *mut nsRunnable = impl_from_nsIRunnable(iface);

    return ((*This).proc_.unwrap_unchecked())((*This).doc, (*This).arg1, (*This).arg2);
}

unsafe extern "C" fn add_script_runner(
    This: *mut HTMLDocumentNode,
    proc_: runnable_proc_t,
    arg1: *mut nsISupports,
    arg2: *mut nsISupports,
) {
    let mut runnable: *mut nsRunnable = core::ptr::null_mut();

    runnable = heap_alloc_zero(core::mem::size_of::<nsRunnable>()) as *mut nsRunnable;
    if runnable.is_null() {
        return;
    }

    (*runnable).nsIRunnable_iface.lpVtbl = core::ptr::addr_of!(nsRunnableVtbl);
    (*runnable).ref_ = 1;

    htmldoc_addref(core::ptr::addr_of_mut!((*This).basedoc));
    (*runnable).doc = This;
    (*runnable).proc_ = proc_;

    if !arg1.is_null() {
        nsISupports_AddRef(arg1);
    }
    (*runnable).arg1 = arg1;

    if !arg2.is_null() {
        nsISupports_AddRef(arg2);
    }
    (*runnable).arg2 = arg2;

    nsIContentUtils_AddScriptRunner(content_utils, core::ptr::addr_of_mut!((*runnable).nsIRunnable_iface));

    nsIRunnable_Release(core::ptr::addr_of_mut!((*runnable).nsIRunnable_iface));
}

unsafe extern "C" fn impl_from_nsIDocumentObserver(
    iface: *mut nsIDocumentObserver,
) -> *mut HTMLDocumentNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocumentNode, nsIDocumentObserver_iface)) as *mut HTMLDocumentNode
}

unsafe extern "system" fn nsDocumentObserver_QueryInterface(
    iface: *mut nsIDocumentObserver,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut HTMLDocumentNode = impl_from_nsIDocumentObserver(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) {
        *result = core::ptr::addr_of_mut!((*This).nsIDocumentObserver_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIMutationObserver), riid) {
        *result = core::ptr::addr_of_mut!((*This).nsIDocumentObserver_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIDocumentObserver), riid) {
        *result = core::ptr::addr_of_mut!((*This).nsIDocumentObserver_iface) as *mut core::ffi::c_void;
    } else {
        *result = core::ptr::null_mut();
        return NS_NOINTERFACE;
    }

    htmldoc_addref(core::ptr::addr_of_mut!((*This).basedoc));
    return NS_OK;
}

unsafe extern "system" fn nsDocumentObserver_AddRef(iface: *mut nsIDocumentObserver) -> nsrefcnt {
    let This: *mut HTMLDocumentNode = impl_from_nsIDocumentObserver(iface);
    return htmldoc_addref(core::ptr::addr_of_mut!((*This).basedoc));
}

unsafe extern "system" fn nsDocumentObserver_Release(iface: *mut nsIDocumentObserver) -> nsrefcnt {
    let mut This: *mut HTMLDocumentNode = impl_from_nsIDocumentObserver(iface);
    return htmldoc_release(core::ptr::addr_of_mut!((*This).basedoc)) as nsrefcnt;
}

unsafe extern "system" fn nsDocumentObserver_CharacterDataWillChange(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContent: *mut nsIContent,
    aInfo: *mut core::ffi::c_void,
) {
}
unsafe extern "system" fn nsDocumentObserver_CharacterDataChanged(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContent: *mut nsIContent,
    aInfo: *mut core::ffi::c_void,
) {
}

unsafe extern "system" fn nsDocumentObserver_AttributeWillChange(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContent: *mut nsIContent,
    aNameSpaceID: LONG,
    aAttribute: *mut nsIAtom,
    aModType: LONG,
) {}

unsafe extern "system" fn nsDocumentObserver_AttributeChanged(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContent: *mut nsIContent,
    aNameSpaceID: LONG,
    aAttribute: *mut nsIAtom,
    aModType: LONG,
) {}

unsafe extern "system" fn nsDocumentObserver_AttributeSetToCurrentValue(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aElement: *mut core::ffi::c_void,
    aNameSpaceID: LONG,
    aAttribute: *mut nsIAtom,
) {}

unsafe extern "system" fn nsDocumentObserver_ContentAppended(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContainer: *mut nsIContent,
    aFirstNewContent: *mut nsIContent,
    aNewIndexInContainer: LONG,
) {}

unsafe extern "system" fn nsDocumentObserver_ContentInserted(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContainer: *mut nsIContent,
    aChild: *mut nsIContent,
    aIndexInContainer: LONG,
) {}

unsafe extern "system" fn nsDocumentObserver_ContentRemoved(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContainer: *mut nsIContent,
    aChild: *mut nsIContent,
    aIndexInContainer: LONG,
    aProviousSibling: *mut nsIContent,
) {}

unsafe extern "system" fn nsDocumentObserver_NodeWillBeDestroyed(
    iface: *mut nsIDocumentObserver,
    aNode: *const nsINode,
) {}

unsafe extern "system" fn nsDocumentObserver_ParentChainChanged(
    iface: *mut nsIDocumentObserver,
    aContent: *mut nsIContent,
) {}

unsafe extern "system" fn nsDocumentObserver_BeginUpdate(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aUpdateType: nsUpdateType,
) {}

unsafe extern "system" fn nsDocumentObserver_EndUpdate(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aUpdateType: nsUpdateType,
) {}

unsafe extern "system" fn nsDocumentObserver_BeginLoad(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
) {}

unsafe extern "system" fn nsDocumentObserver_EndLoad(iface: *mut nsIDocumentObserver, aDocument: *mut nsIDocument) {
    let mut This: *mut HTMLDocumentNode = impl_from_nsIDocumentObserver(iface);
    // TRACE("(%p)\n", This);
    if (*This).skip_mutation_notif != 0 {
        return;
    }
    (*This).content_ready = (TRUE as i32);
    add_script_runner(
        This,
        Some(
            run_end_load
                as unsafe extern "C" fn(
                    *mut HTMLDocumentNode,
                    *mut nsISupports,
                    *mut nsISupports,
                ) -> nsresult,
        ),
        core::ptr::null_mut::<nsISupports>(),
        core::ptr::null_mut::<nsISupports>(),
    );
}

unsafe extern "system" fn nsDocumentObserver_ContentStatesChanged(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContent: *mut nsIContent,
    aStateMask: EventStates,
) {}

unsafe extern "system" fn nsDocumentObserver_DocumentStatesChanged(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aStateMask: EventStates,
) {}

unsafe extern "system" fn nsDocumentObserver_StyleSheetAdded(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aStyleSheet: *mut nsIStyleSheet,
    aDocumentSheet: cpp_bool,
) {}

unsafe extern "system" fn nsDocumentObserver_StyleSheetRemoved(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aStyleSheet: *mut nsIStyleSheet,
    aDocumentSheet: cpp_bool,
) {}

unsafe extern "system" fn nsDocumentObserver_StyleSheetApplicableStateChanged(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aStyleSheet: *mut nsIStyleSheet,
    aApplicable: cpp_bool,
) {}

unsafe extern "system" fn nsDocumentObserver_StyleRuleChanged(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aStyleSheet: *mut nsIStyleSheet,
    aOldStyleRule: *mut nsIStyleRule,
    aNewStyleRule: *mut nsIStyleSheet,
) {}

unsafe extern "system" fn nsDocumentObserver_StyleRuleAdded(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aStyleSheet: *mut nsIStyleSheet,
    aStyleRule: *mut nsIStyleRule,
) {}

unsafe extern "system" fn nsDocumentObserver_StyleRuleRemoved(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aStyleSheet: *mut nsIStyleSheet,
    aStyleRule: *mut nsIStyleRule,
) {}

unsafe extern "system" fn nsDocumentObserver_BindToDocument(
    iface: *mut nsIDocumentObserver,
    aDocument: *mut nsIDocument,
    aContent: *mut nsIContent,
) {
    let This: *mut HTMLDocumentNode = impl_from_nsIDocumentObserver(iface);
    let mut nsiframe: *mut nsIDOMHTMLIFrameElement = core::ptr::null_mut();
    let mut nsframe: *mut nsIDOMHTMLFrameElement = core::ptr::null_mut();
    let mut nsscript: *mut nsIDOMHTMLScriptElement = core::ptr::null_mut();
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut nscomment: *mut nsIDOMComment = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    WINE_TRACE!("(%p)->(%p %p)\n", This, aDocument, aContent);

    nsres = nsIContent_QueryInterface(
        aContent,
        &raw const IID_nsIDOMHTMLElement,
        &raw mut nselem as *mut *mut core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        check_event_attr(This, nselem);
        nsIDOMHTMLElement_Release(nselem);
    }

    nsres = nsIContent_QueryInterface(
        aContent,
        &raw const IID_nsIDOMComment,
        &raw mut nscomment as *mut *mut core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        WINE_TRACE!("comment node\n");

        add_script_runner(
            This,
            Some(
                run_insert_comment
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsISupports,
                        *mut nsISupports,
                    ) -> nsresult,
            ),
            nscomment as *mut nsISupports,
            core::ptr::null_mut::<nsISupports>(),
        );
        nsIDOMComment_Release(nscomment);
        return;
    }

    nsres = nsIContent_QueryInterface(
        aContent,
        &raw const IID_nsIDOMHTMLIFrameElement,
        &raw mut nsiframe as *mut *mut core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        WINE_TRACE!("iframe node\n");

        add_script_runner(
            This,
            Some(
                run_bind_to_tree
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsISupports,
                        *mut nsISupports,
                    ) -> nsresult,
            ),
            nsiframe as *mut nsISupports,
            core::ptr::null_mut::<nsISupports>(),
        );
        nsIDOMHTMLIFrameElement_Release(nsiframe);
        return;
    }

    nsres = nsIContent_QueryInterface(
        aContent,
        &raw const IID_nsIDOMHTMLFrameElement,
        &raw mut nsframe as *mut *mut core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        WINE_TRACE!("frame node\n");

        add_script_runner(
            This,
            Some(
                run_bind_to_tree
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsISupports,
                        *mut nsISupports,
                    ) -> nsresult,
            ),
            nsframe as *mut nsISupports,
            core::ptr::null_mut::<nsISupports>(),
        );
        nsIDOMHTMLFrameElement_Release(nsframe);
        return;
    }

    nsres = nsIContent_QueryInterface(
        aContent,
        &raw const IID_nsIDOMHTMLScriptElement,
        &raw mut nsscript as *mut *mut core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        let mut script_elem: *mut HTMLScriptElement = core::ptr::null_mut();
        let mut hres: HRESULT = 0;

        WINE_TRACE!("script element\n");

        hres = script_elem_from_nsscript(This, nsscript, &raw mut script_elem);
        nsIDOMHTMLScriptElement_Release(nsscript);
        if hres < 0 {
            return;
        }

        if (*script_elem).parse_on_bind != 0 {
            add_script_runner(
                This,
                Some(
                    run_insert_script
                        as unsafe extern "C" fn(
                            *mut HTMLDocumentNode,
                            *mut nsISupports,
                            *mut nsISupports,
                        ) -> nsresult,
                ),
                nsscript as *mut nsISupports,
                core::ptr::null_mut::<nsISupports>(),
            );
        }

        IHTMLScriptElement_Release(&raw mut (*script_elem).IHTMLScriptElement_iface);
    }
}

unsafe extern "system" fn nsDocumentObserver_AttemptToExecuteScript(
    mut iface: *mut nsIDocumentObserver,
    mut aContent: *mut nsIContent,
    mut aParser: *mut nsIParser,
    mut aBlock: *mut cpp_bool,
) {
    let mut This: *mut HTMLDocumentNode = impl_from_nsIDocumentObserver(iface);
    let mut nsscript: *mut nsIDOMHTMLScriptElement = core::ptr::null_mut::<nsIDOMHTMLScriptElement>();
    let mut nsres: nsresult = 0;
    WINE_TRACE!("(%p)->(%p %p %p)\n", This, aContent, aParser, aBlock);
    nsres = nsIContent_QueryInterface(
        aContent,
        core::ptr::addr_of!(IID_nsIDOMHTMLScriptElement),
        &raw mut nsscript as *mut *mut ::core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        WINE_TRACE!("script node\n");
        add_script_runner(
            This,
            Some(
                run_insert_script
                    as unsafe extern "C" fn(
                        *mut HTMLDocumentNode,
                        *mut nsISupports,
                        *mut nsISupports,
                    ) -> nsresult,
            ),
            nsscript as *mut nsISupports,
            aParser as *mut nsISupports,
        );
        nsIDOMHTMLScriptElement_Release(nsscript);
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_document_mutation(doc: *mut HTMLDocumentNode) {
    let mut nsdoc: *mut nsIDocument = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    (*doc).nsIDocumentObserver_iface.lpVtbl = core::ptr::addr_of!(nsDocumentObserverVtbl);
    nsres = nsIDOMHTMLDocument_QueryInterface(
        (*doc).nsdoc,
        core::ptr::addr_of!(IID_nsIDocument),
        core::ptr::addr_of_mut!(nsdoc) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) != 0 {
        ERR!("Could not get nsIDocument: %08x\n", nsres);
        return;
    }
    nsIContentUtils_AddDocumentObserver(
        content_utils,
        nsdoc,
        core::ptr::addr_of_mut!((*doc).nsIDocumentObserver_iface),
    );
    nsIDocument_Release(nsdoc);
}
#[no_mangle]
pub unsafe extern "C" fn release_document_mutation(doc: *mut HTMLDocumentNode) {
    let mut nsdoc: *mut nsIDocument = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLDocument_QueryInterface(
        (*doc).nsdoc,
        core::ptr::addr_of!(IID_nsIDocument),
        &mut nsdoc as *mut *mut nsIDocument as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIDocument: %08x\n", nsres);
        return;
    }

    nsIContentUtils_RemoveDocumentObserver(
        content_utils,
        nsdoc,
        core::ptr::addr_of_mut!((*doc).nsIDocumentObserver_iface),
    );
    nsIDocument_Release(nsdoc);
}
#[no_mangle]
pub unsafe extern "C" fn get_context_from_document(
    nsdoc: *mut nsIDOMHTMLDocument,
) -> *mut JSContext {
    let mut doc: *mut nsIDocument = core::ptr::null_mut::<nsIDocument>();
    let mut ctx: *mut JSContext = core::ptr::null_mut::<JSContext>();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLDocument_QueryInterface(
        nsdoc,
        core::ptr::addr_of!(IID_nsIDocument),
        core::ptr::addr_of_mut!(doc) as *mut *mut ::core::ffi::c_void,
    );
    assert!(nsres == NS_OK);

    ctx = nsIContentUtils_GetContextFromDocument(content_utils, doc);
    nsIDocument_Release(doc);

    WINE_TRACE!("ret %p\n", ctx);

    return ctx;
}
#[no_mangle]
pub unsafe extern "C" fn init_mutation(component_manager: *mut nsIComponentManager) {
    let mut factory: *mut nsIFactory = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if component_manager.is_null() {
        if !content_utils.is_null() {
            nsIContentUtils_Release(content_utils);
            content_utils = core::ptr::null_mut();
        }
        return;
    }

    nsres = nsIComponentManager_GetClassObject(
        component_manager,
        &raw const NS_ICONTENTUTILS_CID,
        &raw const IID_nsIFactory,
        &raw mut factory as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not create nsIContentUtils service: %08x\n", nsres);
        return;
    }

    nsres = nsIFactory_CreateInstance(
        factory,
        core::ptr::null_mut(),
        &raw const IID_nsIContentUtils,
        &raw mut content_utils as *mut *mut core::ffi::c_void,
    );
    nsIFactory_Release(factory);
    if NS_FAILED!(nsres) {
        ERR!("Could not create nsIContentUtils instance: %08x\n", nsres);
    }
}

// COM vtable tables — generated from mutation.c by vtbl_gen.py
/// mutation.c:421 `static const nsIRunnableVtbl nsRunnableVtbl`  (slot order: rust:types_amd64.rs)
pub static nsRunnableVtbl: nsIRunnableVtbl = nsIRunnableVtbl {
    QueryInterface: Some(nsRunnable_QueryInterface),
    AddRef: Some(nsRunnable_AddRef),
    Release: Some(nsRunnable_Release),
    Run: Some(nsRunnable_Run),
};

/// mutation.c:696 `static const nsIDocumentObserverVtbl nsDocumentObserverVtbl`  (slot order: rust:types_amd64.rs)
pub static nsDocumentObserverVtbl: nsIDocumentObserverVtbl = nsIDocumentObserverVtbl {
    QueryInterface: Some(nsDocumentObserver_QueryInterface),
    AddRef: Some(nsDocumentObserver_AddRef),
    Release: Some(nsDocumentObserver_Release),
    CharacterDataWillChange: Some(nsDocumentObserver_CharacterDataWillChange),
    CharacterDataChanged: Some(nsDocumentObserver_CharacterDataChanged),
    AttributeWillChange: Some(nsDocumentObserver_AttributeWillChange),
    AttributeChanged: Some(nsDocumentObserver_AttributeChanged),
    AttributeSetToCurrentValue: Some(nsDocumentObserver_AttributeSetToCurrentValue),
    ContentAppended: Some(nsDocumentObserver_ContentAppended),
    ContentInserted: Some(nsDocumentObserver_ContentInserted),
    ContentRemoved: Some(nsDocumentObserver_ContentRemoved),
    NodeWillBeDestroyed: Some(nsDocumentObserver_NodeWillBeDestroyed),
    ParentChainChanged: Some(nsDocumentObserver_ParentChainChanged),
    BeginUpdate: Some(nsDocumentObserver_BeginUpdate),
    EndUpdate: Some(nsDocumentObserver_EndUpdate),
    BeginLoad: Some(nsDocumentObserver_BeginLoad),
    EndLoad: Some(nsDocumentObserver_EndLoad),
    ContentStatesChanged: Some(nsDocumentObserver_ContentStatesChanged),
    DocumentStatesChanged: Some(nsDocumentObserver_DocumentStatesChanged),
    StyleSheetAdded: Some(nsDocumentObserver_StyleSheetAdded),
    StyleSheetRemoved: Some(nsDocumentObserver_StyleSheetRemoved),
    StyleSheetApplicableStateChanged: Some(nsDocumentObserver_StyleSheetApplicableStateChanged),
    StyleRuleChanged: Some(nsDocumentObserver_StyleRuleChanged),
    StyleRuleAdded: Some(nsDocumentObserver_StyleRuleAdded),
    StyleRuleRemoved: Some(nsDocumentObserver_StyleRuleRemoved),
    BindToDocument: Some(nsDocumentObserver_BindToDocument),
    AttemptToExecuteScript: Some(nsDocumentObserver_AttemptToExecuteScript),
};
