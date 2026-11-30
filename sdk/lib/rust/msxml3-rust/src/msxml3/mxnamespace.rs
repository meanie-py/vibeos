use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut xmlW: [WCHAR; 4] = [
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut xmluriW: [WCHAR; 37] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    '3' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'X' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut namespacemanager_iface_tids: [tid_t; 2] = [IVBMXNamespaceManager_tid, NULL_tid];

static mut namespacemanager_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IVBMXNamespaceManager_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const namespacemanager_iface_tids as *const tid_t,
    }
};

pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "msxml";

#[repr(C)]
pub struct ns {
    pub prefix: BSTR,
    pub uri: BSTR,
}

#[repr(C)]
pub struct nscontext {
    pub entry: list,
    pub ns: *mut ns,
    pub count: i32,
    pub max_alloc: i32,
}

pub const DEFAULT_PREFIX_ALLOC_COUNT: i32 = 16;

#[repr(C)]
pub struct namespacemanager {
    pub dispex: DispatchEx,
    pub IMXNamespaceManager_iface: IMXNamespaceManager,
    pub IVBMXNamespaceManager_iface: IVBMXNamespaceManager,
    pub ref_: LONG,
    pub ctxts: list,
    pub override_: VARIANT_BOOL,
}

unsafe extern "C" fn impl_from_IMXNamespaceManager(
    iface: *mut IMXNamespaceManager,
) -> *mut namespacemanager {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(namespacemanager, IMXNamespaceManager_iface) as ULONG_PTR,
    ) as *mut namespacemanager;
}

unsafe extern "C" fn impl_from_IVBMXNamespaceManager(
    iface: *mut IVBMXNamespaceManager,
) -> *mut namespacemanager {
    return CONTAINING_RECORD!(iface, namespacemanager, IVBMXNamespaceManager_iface);
}

unsafe extern "C" fn declare_prefix(
    This: *mut namespacemanager,
    mut prefix: *const WCHAR,
    uri: *const WCHAR,
) -> HRESULT {
    let mut ctxt: *mut nscontext = (list_head(&raw mut (*This).ctxts) as *mut u8)
        .sub(core::mem::offset_of!(nscontext, entry)) as *mut nscontext;
    static mut emptyW: [WCHAR; 1] = [0];
    let mut ns: *mut ns = core::ptr::null_mut::<ns>();
    let mut i: i32;

    if (*ctxt).count == (*ctxt).max_alloc {
        (*ctxt).max_alloc *= 2;
        (*ctxt).ns = realloc(
            (*ctxt).ns as *mut core::ffi::c_void,
            ((*ctxt).max_alloc as usize).wrapping_mul(core::mem::size_of::<ns>()),
        ) as *mut ns;
    }

    if prefix.is_null() {
        prefix = core::ptr::addr_of!(emptyW) as *const WCHAR;
    }

    ns = core::ptr::null_mut::<ns>();
    i = 0;
    while i < (*ctxt).count {
        if wcscmp((*(*ctxt).ns.offset(i as isize)).prefix, prefix) == 0 {
            ns = (*ctxt).ns.offset(i as isize);
            break;
        } else {
            i += 1;
        }
    }

    if !ns.is_null() {
        if (*This).override_ as i32 == (VARIANT_TRUE) as _ {
            SysFreeString((*ns).uri);
            (*ns).uri = SysAllocString(uri);
            return S_FALSE;
        } else {
            return E_FAIL;
        }
    } else {
        (*(*ctxt).ns.offset((*ctxt).count as isize)).prefix = SysAllocString(prefix);
        (*(*ctxt).ns.offset((*ctxt).count as isize)).uri = SysAllocString(uri);
        (*ctxt).count += 1;
    }

    return S_OK;
}

unsafe extern "C" fn get_declared_prefix_idx(ctxt: *const nscontext, mut index: LONG, prefix: *mut BSTR) -> HRESULT {
    *prefix = core::ptr::null_mut();

    if index >= (*ctxt).count || index < 0 {
        return E_FAIL;
    }

    if index > 0 {
        index = (*ctxt).count - index;
    }
    *prefix = (*(*ctxt).ns.offset(index as isize)).prefix;

    return S_OK;
}

unsafe extern "C" fn get_declared_prefix_uri(ctxts: *const list, uri: *const WCHAR, prefix: *mut BSTR) -> HRESULT {
    let mut ctxt: *mut nscontext = core::ptr::null_mut();
    ctxt = ((*ctxts).next as *mut u8).sub(core::mem::offset_of!(nscontext, entry)) as *mut nscontext;
    while core::ptr::addr_of_mut!((*ctxt).entry) != ctxts as *mut list {
        let mut i: core::ffi::c_int = 0;
        while i < (*ctxt).count {
            if wcscmp((*(*ctxt).ns.offset(i as isize)).uri as *const WCHAR, uri) == 0 {
                *prefix = (*(*ctxt).ns.offset(i as isize)).prefix;
                return S_OK;
            }
            i += 1;
        }
        ctxt = ((*ctxt).entry.next as *mut u8).sub(core::mem::offset_of!(nscontext, entry)) as *mut nscontext;
    }
    *prefix = core::ptr::null_mut();
    return E_FAIL;
}

unsafe extern "C" fn get_uri_from_prefix(
    ctxt: *const nscontext,
    prefix: *const WCHAR,
    uri: *mut BSTR,
) -> HRESULT {
    let mut i: core::ffi::c_int = 0;
    while i < (*ctxt).count {
        if wcscmp((*(*ctxt).ns.offset(i as isize)).prefix as *const WCHAR, prefix) == 0 {
            *uri = (*(*ctxt).ns.offset(i as isize)).uri;
            return S_OK;
        }
        i += 1;
    }
    *uri = core::ptr::null_mut();
    return S_FALSE;
}

unsafe extern "C" fn alloc_ns_context() -> *mut nscontext {
    let mut ctxt: *mut nscontext;
    ctxt = malloc(core::mem::size_of::<nscontext>()) as *mut nscontext;
    if ctxt.is_null() {
        return core::ptr::null_mut::<nscontext>();
    }
    (*ctxt).count = 0;
    (*ctxt).max_alloc = DEFAULT_PREFIX_ALLOC_COUNT;
    (*ctxt).ns = malloc(
        ((*ctxt).max_alloc as usize) * core::mem::size_of::<ns>(),
    ) as *mut ns;
    if (*ctxt).ns.is_null() {
        free(ctxt as *mut core::ffi::c_void);
        return core::ptr::null_mut::<nscontext>();
    }
    /* first allocated prefix is always 'xml' */
    (*(*ctxt).ns.offset(0 as isize)).prefix =
        SysAllocString(core::ptr::addr_of!(xmlW) as *const OLECHAR);
    (*(*ctxt).ns.offset(0 as isize)).uri =
        SysAllocString(core::ptr::addr_of!(xmluriW) as *const OLECHAR);
    (*ctxt).count += 1;
    if (*(*ctxt).ns.offset(0 as isize)).prefix.is_null()
        || (*(*ctxt).ns.offset(0 as isize)).uri.is_null()
    {
        free((*ctxt).ns as *mut core::ffi::c_void);
        free(ctxt as *mut core::ffi::c_void);
        return core::ptr::null_mut::<nscontext>();
    }

    return ctxt;
}

unsafe extern "C" fn free_ns_context(ctxt: *mut nscontext) {
    let mut i: core::ffi::c_int = 0;
    while i < (*ctxt).count {
        SysFreeString((*(*ctxt).ns.offset(i as isize)).prefix);
        SysFreeString((*(*ctxt).ns.offset(i as isize)).uri);
        i += 1;
    }

    free((*ctxt).ns as *mut core::ffi::c_void);
    free(ctxt as *mut core::ffi::c_void);
}
unsafe extern "system" fn namespacemanager_QueryInterface(iface: *mut IMXNamespaceManager, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_QueryInterface(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface), riid, ppvObject);
}

unsafe extern "system" fn namespacemanager_AddRef(iface: *mut IMXNamespaceManager) -> ULONG {
    let mut This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_AddRef(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface));
}

unsafe extern "system" fn namespacemanager_Release(iface: *mut IMXNamespaceManager) -> ULONG {
    let This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_Release(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface));
}

unsafe extern "system" fn namespacemanager_putAllowOverride(iface: *mut IMXNamespaceManager, override_: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_put_allowOverride(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface), override_);
}

unsafe extern "system" fn namespacemanager_getAllowOverride(
    iface: *mut IMXNamespaceManager,
    override_: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_get_allowOverride(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface), override_);
}

unsafe extern "system" fn namespacemanager_reset(iface: *mut IMXNamespaceManager) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_reset(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface));
}

unsafe extern "system" fn namespacemanager_pushContext(iface: *mut IMXNamespaceManager) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_pushContext(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface));
}

unsafe extern "system" fn namespacemanager_pushNodeContext(iface: *mut IMXNamespaceManager, node: *mut IXMLDOMNode, deep: VARIANT_BOOL) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_pushNodeContext(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface), node, deep);
}

unsafe extern "system" fn namespacemanager_popContext(iface: *mut IMXNamespaceManager) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    return IVBMXNamespaceManager_popContext(core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface));
}

unsafe extern "system" fn namespacemanager_declarePrefix(
    mut iface: *mut IMXNamespaceManager,
    mut prefix: *const WCHAR,
    mut namespaceURI: *const WCHAR,
) -> HRESULT {
    static mut xmlnsW: [WCHAR; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];
    let mut This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    WINE_TRACE!("(%p)->(%s %s)\n", This, debugstr_w(prefix), debugstr_w(namespaceURI));
    if !prefix.is_null()
        && (wcscmp(prefix as *const wchar_t, &raw const xmlW as *const wchar_t) == 0
            || wcscmp(
                prefix as *const wchar_t,
                &raw const xmlnsW as *const wchar_t,
            ) == 0
            || namespaceURI.is_null())
    {
        return E_INVALIDARG;
    }
    return declare_prefix(This, prefix, namespaceURI);
}
unsafe extern "system" fn namespacemanager_getDeclaredPrefix(
    mut iface: *mut IMXNamespaceManager,
    mut index: LONG,
    mut prefix: *mut WCHAR,
    mut prefix_len: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    let mut ctxt: *mut nscontext = ::core::ptr::null_mut::<nscontext>();
    let mut hr: HRESULT = 0;
    let mut prfx: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    WINE_TRACE!("%p, %ld, %p, %p.\n", This, index, prefix, prefix_len);
    if prefix_len.is_null() {
        return E_POINTER;
    }
    ctxt = (list_head(&raw mut (*This).ctxts) as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(nscontext, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut nscontext;
    hr = get_declared_prefix_idx(ctxt, index, &raw mut prfx);
    if hr != S_OK {
        return hr;
    }
    if !prefix.is_null() {
        if *prefix_len < SysStringLen(prfx) as INT {
            return E_XML_BUFFERTOOSMALL as HRESULT;
        }
        lstrcpyW(prefix as LPWSTR, prfx as LPCWSTR);
    }
    *prefix_len = SysStringLen(prfx) as ::core::ffi::c_int;
    return S_OK;
}

unsafe extern "system" fn namespacemanager_getPrefix(iface: *mut IMXNamespaceManager, uri: *const WCHAR, index: LONG, prefix: *mut WCHAR, prefix_len: *mut ::core::ffi::c_int) -> HRESULT {
    let manager: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    let mut hr: HRESULT = 0;
    let mut prfx: BSTR = core::ptr::null_mut();

    WINE_TRACE!("%p, %s, %ld, %p, %p.\n", iface, debugstr_w(uri), index, prefix, prefix_len);

    if uri.is_null() || *uri == 0 || prefix_len.is_null() {
        return E_INVALIDARG;
    }

    hr = get_declared_prefix_uri(core::ptr::addr_of_mut!((*manager).ctxts), uri, core::ptr::addr_of_mut!(prfx));
    if hr == S_OK {
        if index != 0 {
            return E_FAIL;
        }

        if !prefix.is_null() {
            if *prefix_len < (SysStringLen(prfx) as INT) {
                return E_XML_BUFFERTOOSMALL as HRESULT;
            }
            lstrcpyW(prefix as LPWSTR, prfx as LPCWSTR);
        }

        *prefix_len = SysStringLen(prfx) as ::core::ffi::c_int;
        WINE_TRACE!("prefix=%s\n", debugstr_w(prfx as *const WCHAR));
    }

    return hr;
}

unsafe extern "system" fn namespacemanager_getURI(
    iface: *mut IMXNamespaceManager,
    prefix: *const WCHAR,
    node: *mut IXMLDOMNode,
    uri: *mut WCHAR,
    uri_len: *mut core::ffi::c_int,
) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IMXNamespaceManager(iface);
    let mut ctxt: *mut nscontext = core::ptr::null_mut::<nscontext>();
    let mut hr: HRESULT;
    let mut urib: BSTR = core::ptr::null_mut::<OLECHAR>();

    TRACE!(
        "(%p)->(%s %p %p %p)\n",
        This,
        debugstr_w(prefix),
        node,
        uri,
        uri_len
    );

    if prefix.is_null() {
        return E_INVALIDARG;
    }
    if uri_len.is_null() {
        return E_POINTER;
    }

    if !node.is_null() {
        FIXME!("namespaces from DOM node not supported\n");
        return E_NOTIMPL;
    }

    ctxt = (list_head(core::ptr::addr_of_mut!((*This).ctxts)) as *mut core::ffi::c_char)
        .offset(
            -(core::mem::offset_of!(nscontext, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut nscontext;
    hr = get_uri_from_prefix(ctxt, prefix, core::ptr::addr_of_mut!(urib));
    if hr == S_OK {
        if !uri.is_null() {
            if *uri_len < SysStringLen(urib) as core::ffi::c_int {
                return (E_XML_BUFFERTOOSMALL) as HRESULT;
            }
            lstrcpyW(uri as LPWSTR, urib as LPCWSTR);
        }
    } else if !uri.is_null() {
        *uri = 0;
    }

    *uri_len = SysStringLen(urib) as core::ffi::c_int;

    return hr;
}

unsafe extern "system" fn vbnamespacemanager_QueryInterface(iface: *mut IVBMXNamespaceManager, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMXNamespaceManager))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        *obj = core::ptr::addr_of_mut!((*This).IMXNamespaceManager_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IVBMXNamespaceManager))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
    {
        *obj = core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface) as *mut core::ffi::c_void;
    }
    else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, obj) != 0 {
        return if !(*obj).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    }
    else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IVBMXNamespaceManager_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn vbnamespacemanager_AddRef(iface: *mut IVBMXNamespaceManager) -> ULONG {
    let manager: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*manager).ref_) as *mut LONG) as ULONG;
    return ref_;
}

unsafe extern "system" fn vbnamespacemanager_Release(iface: *mut IVBMXNamespaceManager) -> ULONG {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    TRACE!("%p, refcount %lu.\n", iface, ref_0);

    if ref_0 == 0 {
        let mut ctxt: *mut nscontext = ((*This).ctxts.next as *mut u8)
            .sub(core::mem::offset_of!(nscontext, entry)) as *mut nscontext;
        let mut ctxt2: *mut nscontext = ((*ctxt).entry.next as *mut u8)
            .sub(core::mem::offset_of!(nscontext, entry)) as *mut nscontext;

        while core::ptr::addr_of_mut!((*ctxt).entry) != core::ptr::addr_of_mut!((*This).ctxts) {
            list_remove(core::ptr::addr_of_mut!((*ctxt).entry));
            free_ns_context(ctxt);
            ctxt = ctxt2;
            ctxt2 = ((*ctxt).entry.next as *mut u8)
                .sub(core::mem::offset_of!(nscontext, entry)) as *mut nscontext;
        }

        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn vbnamespacemanager_GetTypeInfoCount(iface: *mut IVBMXNamespaceManager, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn vbnamespacemanager_GetTypeInfo(iface: *mut IVBMXNamespaceManager, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    return IDispatchEx_GetTypeInfo(&raw mut (*This).dispex.IDispatchEx_iface, iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn vbnamespacemanager_GetIDsOfNames(iface: *mut IVBMXNamespaceManager, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn vbnamespacemanager_Invoke(iface: *mut IVBMXNamespaceManager, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn vbnamespacemanager_put_allowOverride(
    iface: *mut IVBMXNamespaceManager,
    override_0: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);

    TRACE!("(%p)->(%d)\n", This, override_0 as i32);
    (*This).override_ = override_0;

    return S_OK;
}

unsafe extern "system" fn vbnamespacemanager_get_allowOverride(iface: *mut IVBMXNamespaceManager, override_0: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    if override_0.is_null() { return E_POINTER; }
    *override_0 = (*This).override_;
    return S_OK;
}

unsafe extern "system" fn vbnamespacemanager_reset(iface: *mut IVBMXNamespaceManager) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn vbnamespacemanager_pushContext(iface: *mut IVBMXNamespaceManager) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    let mut ctxt: *mut nscontext = core::ptr::null_mut();

    TRACE!("(%p)\n", This);

    ctxt = alloc_ns_context();
    if ctxt.is_null() {
        return E_OUTOFMEMORY;
    }

    list_add_head(core::ptr::addr_of_mut!((*This).ctxts), core::ptr::addr_of_mut!((*ctxt).entry));

    return S_OK;
}

unsafe extern "system" fn vbnamespacemanager_pushNodeContext(
    iface: *mut IVBMXNamespaceManager,
    node: *mut IXMLDOMNode,
    deep: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    FIXME!("(%p)->(%p %d): stub\n", This, node, deep as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn vbnamespacemanager_popContext(iface: *mut IVBMXNamespaceManager) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    let mut next: *const list = core::ptr::null::<list>();
    let mut ctxt: *mut nscontext = core::ptr::null_mut::<nscontext>();

    // TRACE("(%p)\n", This); (trace line elided in the C source; no-op)

    next = list_next(
        &raw mut (*This).ctxts,
        list_head(&raw mut (*This).ctxts),
    );
    if next.is_null() {
        return E_FAIL;
    }

    // ctxt = LIST_ENTRY!(list_head(&This->ctxts), struct nscontext, entry);
    ctxt = ((list_head(&raw mut (*This).ctxts) as *mut u8)
        .offset(-(core::mem::offset_of!(nscontext, entry) as isize)))
        as *mut nscontext;

    list_remove(list_head(&raw mut (*This).ctxts));

    free_ns_context(ctxt);

    return S_OK;
}

unsafe extern "system" fn vbnamespacemanager_declarePrefix(
    iface: *mut IVBMXNamespaceManager,
    prefix: BSTR,
    namespaceURI: BSTR,
) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    return IMXNamespaceManager_declarePrefix(
        core::ptr::addr_of_mut!((*This).IMXNamespaceManager_iface),
        prefix as *const WCHAR,
        namespaceURI as *const WCHAR,
    );
}

unsafe extern "system" fn vbnamespacemanager_getDeclaredPrefixes(
    iface: *mut IVBMXNamespaceManager,
    prefixes: *mut *mut IMXNamespacePrefixes,
) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    let _ = (This, prefixes);
    return E_NOTIMPL;
}

unsafe extern "system" fn vbnamespacemanager_getPrefixes(
    iface: *mut IVBMXNamespaceManager,
    namespaceURI: BSTR,
    prefixes: *mut *mut IMXNamespacePrefixes,
) -> HRESULT {
    let This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    FIXME!(
        "(%p)->(%s %p): stub\n",
        This,
        debugstr_w(namespaceURI as *const WCHAR),
        prefixes
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn vbnamespacemanager_getURI(
    iface: *mut IVBMXNamespaceManager,
    prefix: BSTR,
    uri: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    WINE_FIXME!("(%p)->(%s %p): stub\n", This, debugstr_w(prefix as *const WCHAR), uri);
    return E_NOTIMPL;
}

unsafe extern "system" fn vbnamespacemanager_getURIFromNode(
    iface: *mut IVBMXNamespaceManager,
    prefix: BSTR,
    node: *mut IXMLDOMNode,
    uri: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut namespacemanager = impl_from_IVBMXNamespaceManager(iface);
    FIXME!(
        "(%p)->(%s %p %p): stub\n",
        This,
        debugstr_w(prefix as *const WCHAR),
        node,
        uri
    );
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn MXNamespaceManager_create(obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut namespacemanager;
    let mut ctxt: *mut nscontext;

    This = malloc(core::mem::size_of::<namespacemanager>() as usize) as *mut namespacemanager;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IMXNamespaceManager_iface.lpVtbl = core::ptr::addr_of!(MXNamespaceManagerVtbl) as _;
    (*This).IVBMXNamespaceManager_iface.lpVtbl = core::ptr::addr_of!(VBMXNamespaceManagerVtbl) as _;
    (*This).ref_ = 1;
    init_dispex(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of_mut!((*This).IVBMXNamespaceManager_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(namespacemanager_dispex),
    );

    list_init(core::ptr::addr_of_mut!((*This).ctxts));
    ctxt = alloc_ns_context();
    if ctxt.is_null() {
        free(This as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    list_add_head(
        core::ptr::addr_of_mut!((*This).ctxts),
        core::ptr::addr_of_mut!((*ctxt).entry),
    );

    (*This).override_ = VARIANT_TRUE;

    *obj = core::ptr::addr_of_mut!((*This).IMXNamespaceManager_iface) as *mut core::ffi::c_void;

    return S_OK;
}

// COM vtable tables — generated from mxnamespace.c by vtbl_gen.py
/// mxnamespace.c:382 `static const IMXNamespaceManagerVtbl MXNamespaceManagerVtbl`  (slot order: rust:types_amd64.rs)
pub static MXNamespaceManagerVtbl: IMXNamespaceManagerVtbl = IMXNamespaceManagerVtbl {
    QueryInterface: Some(namespacemanager_QueryInterface),
    AddRef: Some(namespacemanager_AddRef),
    Release: Some(namespacemanager_Release),
    putAllowOverride: Some(namespacemanager_putAllowOverride),
    getAllowOverride: Some(namespacemanager_getAllowOverride),
    reset: Some(namespacemanager_reset),
    pushContext: Some(namespacemanager_pushContext),
    pushNodeContext: Some(namespacemanager_pushNodeContext),
    popContext: Some(namespacemanager_popContext),
    declarePrefix: Some(namespacemanager_declarePrefix),
    getDeclaredPrefix: Some(namespacemanager_getDeclaredPrefix),
    getPrefix: Some(namespacemanager_getPrefix),
    getURI: Some(namespacemanager_getURI),
};

/// mxnamespace.c:604 `static const IVBMXNamespaceManagerVtbl VBMXNamespaceManagerVtbl`  (slot order: rust:types_amd64.rs)
pub static VBMXNamespaceManagerVtbl: IVBMXNamespaceManagerVtbl = IVBMXNamespaceManagerVtbl {
    QueryInterface: Some(vbnamespacemanager_QueryInterface),
    AddRef: Some(vbnamespacemanager_AddRef),
    Release: Some(vbnamespacemanager_Release),
    GetTypeInfoCount: Some(vbnamespacemanager_GetTypeInfoCount),
    GetTypeInfo: Some(vbnamespacemanager_GetTypeInfo),
    GetIDsOfNames: Some(vbnamespacemanager_GetIDsOfNames),
    Invoke: Some(vbnamespacemanager_Invoke),
    put_allowOverride: Some(vbnamespacemanager_put_allowOverride),
    get_allowOverride: Some(vbnamespacemanager_get_allowOverride),
    reset: Some(vbnamespacemanager_reset),
    pushContext: Some(vbnamespacemanager_pushContext),
    pushNodeContext: Some(vbnamespacemanager_pushNodeContext),
    popContext: Some(vbnamespacemanager_popContext),
    declarePrefix: Some(vbnamespacemanager_declarePrefix),
    getDeclaredPrefixes: Some(vbnamespacemanager_getDeclaredPrefixes),
    getPrefixes: Some(vbnamespacemanager_getPrefixes),
    getURI: Some(vbnamespacemanager_getURI),
    getURIFromNode: Some(vbnamespacemanager_getURIFromNode),
};
