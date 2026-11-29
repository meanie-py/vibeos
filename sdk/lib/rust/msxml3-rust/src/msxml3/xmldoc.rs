use crate::msxml3::xmlelem::XMLElement_create;
use crate::msxml3::dispex::get_typeinfo;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut xmldoc_bsc: bsc = unsafe {
    bsc {
        IBindStatusCallback_iface: IBindStatusCallback {
            lpVtbl: &raw const bsc_vtbl,
        },
    }
};

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct xmldoc {
    pub IXMLDocument_iface: IXMLDocument,
    pub IPersistStreamInit_iface: IPersistStreamInit,
    pub ref_: LONG,
    pub error: HRESULT,
    pub xmldoc: xmlDocPtr,
    pub stream: *mut IStream,
}
#[allow(non_camel_case_types)]
pub type Pxmldoc = *mut xmldoc;

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct bsc {
    pub IBindStatusCallback_iface: IBindStatusCallback,
}
#[allow(non_camel_case_types)]
pub type Pbsc = *mut bsc;

// WINE_DEFAULT_DEBUG_CHANNEL(msxml)
pub const __WINE_DBCH_DEFAULT: &str = "msxml";

unsafe extern "C" fn impl_from_IXMLDocument(iface: *mut IXMLDocument) -> *mut xmldoc {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(xmldoc, IXMLDocument_iface)) as *mut xmldoc;
}

unsafe extern "C" fn impl_from_IPersistStreamInit(iface: *mut IPersistStreamInit) -> *mut xmldoc {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(xmldoc, IPersistStreamInit_iface)) as *mut xmldoc;
}

unsafe extern "system" fn xmldoc_QueryInterface(iface: *mut IXMLDocument, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut xmldoc = impl_from_IXMLDocument(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDocument))
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IPersistStreamInit), riid)
        || IsEqualGUID!(core::ptr::addr_of!(IID_IPersistStream), riid)
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).IPersistStreamInit_iface) as *mut core::ffi::c_void;
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDocument_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn xmldoc_AddRef(iface: *mut IXMLDocument) -> ULONG {
    let This: *mut xmldoc = impl_from_IXMLDocument(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    return ref_;
}
unsafe extern "system" fn xmldoc_Release(mut iface: *mut IXMLDocument) -> ULONG {
    let mut This: *mut xmldoc = impl_from_IXMLDocument(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0);

    if ref_0 == 0 {
        xmlFreeDoc((*This).xmldoc);
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn xmldoc_GetTypeInfoCount(iface: *mut IXMLDocument, pctinfo: *mut UINT) -> HRESULT {
    #[allow(unused_variables)]
    let This: *mut xmldoc = impl_from_IXMLDocument(iface);

    *pctinfo = 1;

    return S_OK;
}

unsafe extern "system" fn xmldoc_GetTypeInfo(iface: *mut IXMLDocument, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    return get_typeinfo(IXMLDocument_tid, ppTInfo);
}

unsafe extern "system" fn xmldoc_GetIDsOfNames(iface: *mut IXMLDocument, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }
    hr = get_typeinfo(IXMLDocument_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn xmldoc_Invoke(
    mut iface: *mut IXMLDocument,
    mut dispIdMember: DISPID,
    riid: *const IID,
    mut lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as ::core::ffi::c_int, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IXMLDocument_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn xmldoc_get_root(iface: *mut IXMLDocument, p: *mut *mut IXMLElement) -> HRESULT {
    let mut This: *mut xmldoc = impl_from_IXMLDocument(iface);
    let mut root: xmlNodePtr = core::ptr::null_mut();

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    root = xmlDocGetRootElement((*This).xmldoc as *const xmlDoc);
    if root.is_null() {
        return E_FAIL;
    }

    return XMLElement_create(root, p as *mut LPVOID, (FALSE) as BOOL);
}
unsafe extern "system" fn xmldoc_get_fileSize(
    iface: *mut IXMLDocument,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_put_fileModifiedDate(
    iface: *mut IXMLDocument,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_get_fileUpdatedDate(
    iface: *mut IXMLDocument,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_get_URL(iface: *mut IXMLDocument, p: *mut BSTR) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}

unsafe extern "system" fn bsc_QueryInterface(
    iface: *mut IBindStatusCallback,
    riid: *const IID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IBindStatusCallback)) != false
    {
        IBindStatusCallback_AddRef(iface);
        *ppobj = iface as LPVOID;
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn bsc_AddRef(iface: *mut IBindStatusCallback) -> ULONG {
    2
}
unsafe extern "system" fn bsc_Release(iface: *mut IBindStatusCallback) -> ULONG {
    1
}
unsafe extern "system" fn bsc_OnStartBinding(
    iface: *mut IBindStatusCallback,
    dwReserved: DWORD,
    pib: *mut IBinding,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn bsc_GetPriority(
    iface: *mut IBindStatusCallback,
    pnPriority: *mut LONG,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn bsc_OnLowResource(
    iface: *mut IBindStatusCallback,
    reserved: DWORD,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn bsc_OnProgress(
    iface: *mut IBindStatusCallback,
    ulProgress: ULONG,
    ulProgressMax: ULONG,
    ulStatusCode: ULONG,
    szStatusText: LPCWSTR,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn bsc_OnStopBinding(
    iface: *mut IBindStatusCallback,
    hresult: HRESULT,
    szError: LPCWSTR,
) -> HRESULT {
    S_OK
}

unsafe extern "system" fn bsc_GetBindInfo(
    iface: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    *grfBINDF = (BINDF_RESYNCHRONIZE as u32);

    return S_OK;
}
unsafe extern "system" fn bsc_OnDataAvailable(
    iface: *mut IBindStatusCallback,
    grfBSCF: DWORD,
    dwSize: DWORD,
    pformatetc: *mut FORMATETC,
    pstgmed: *mut STGMEDIUM,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn bsc_OnObjectAvailable(
    iface: *mut IBindStatusCallback,
    riid: REFIID,
    punk: *mut IUnknown,
) -> HRESULT {
    S_OK
}

unsafe extern "system" fn xmldoc_put_URL(iface: *mut IXMLDocument, mut p: BSTR) -> HRESULT {
    let mut url: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] = [0; (INTERNET_MAX_URL_LENGTH) as _];
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut bctx: *mut IBindCtx = core::ptr::null_mut();
    let mut moniker: *mut IMoniker = core::ptr::null_mut();
    let mut persist: *mut IPersistStreamInit = core::ptr::null_mut();
    let mut hr: HRESULT;

    if p.is_null() {
        return E_INVALIDARG;
    }

    if PathIsURLW(p as LPCWSTR) == 0 {
        let mut fullpath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut needed: DWORD = ARRAY_SIZE!(url) as DWORD;

        if PathSearchAndQualifyW(
            p as LPCWSTR,
            &raw mut fullpath as *mut WCHAR,
            ARRAY_SIZE!(fullpath) as UINT,
        ) == 0
        {
            ERR!("can't find path\n");
            return E_FAIL;
        }

        if UrlCreateFromPathW(
            &raw mut fullpath as *mut WCHAR as LPCWSTR,
            &raw mut url as *mut WCHAR,
            &raw mut needed,
            0,
        ) < 0
        {
            ERR!("can't create url from path\n");
            return E_FAIL;
        }

        p = &raw mut url as *mut WCHAR as BSTR;
    }

    hr = CreateURLMoniker(
        core::ptr::null_mut(),
        p as LPCWSTR,
        &raw mut moniker,
    );
    if hr < 0 {
        return hr;
    }

    CreateAsyncBindCtx(
        0,
        &raw mut xmldoc_bsc.IBindStatusCallback_iface,
        core::ptr::null_mut(),
        &raw mut bctx,
    );

    hr = IMoniker_BindToStorage(
        moniker,
        bctx,
        core::ptr::null_mut(),
        &raw const IID_IStream,
        &raw mut stream as *mut *mut core::ffi::c_void,
    );
    IBindCtx_Release(bctx);
    IMoniker_Release(moniker);
    if hr < 0 {
        return hr;
    }

    hr = IXMLDocument_QueryInterface(
        iface,
        &raw const IID_IPersistStreamInit,
        &raw mut persist as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        IStream_Release(stream);
        return hr;
    }

    hr = IPersistStreamInit_Load(persist, stream as LPSTREAM);
    IPersistStreamInit_Release(persist);
    IStream_Release(stream);

    return hr;
}
unsafe extern "system" fn xmldoc_get_mimeType(
    iface: *mut IXMLDocument,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_get_readyState(
    iface: *mut IXMLDocument,
    p: *mut LONG,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_get_charset(
    iface: *mut IXMLDocument,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_put_charset(iface: *mut IXMLDocument, p: BSTR) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}

unsafe extern "system" fn xmldoc_get_version(iface: *mut IXMLDocument, p: *mut BSTR) -> HRESULT {
    let This: *mut xmldoc = impl_from_IXMLDocument(iface);

    TRACE!("(%p, %p)\n", This, p);

    if p.is_null() {
        return E_INVALIDARG;
    }
    *p = bstr_from_xmlChar((*(*This).xmldoc).version);

    return S_OK;
}
unsafe extern "system" fn xmldoc_get_doctype(mut iface: *mut IXMLDocument, mut p: *mut BSTR) -> HRESULT {
    let mut This: *mut xmldoc = impl_from_IXMLDocument(iface);
    let mut dtd: *mut xmlDtd = core::ptr::null_mut::<xmlDtd>();
    WINE_TRACE!("(%p, %p)\n", This, p);
    if p.is_null() {
        return E_INVALIDARG;
    }
    dtd = xmlGetIntSubset((*This).xmldoc as *const xmlDoc) as *mut xmlDtd;
    if dtd.is_null() {
        return S_FALSE;
    }
    *p = bstr_from_xmlChar((*dtd).name);
    CharUpperBuffW(*p, SysStringLen(*p) as DWORD);
    return S_OK;
}
unsafe extern "system" fn xmldoc_get_dtdURl(
    iface: *mut IXMLDocument,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}

unsafe extern "C" fn type_msxml_to_libxml(type_: LONG) -> xmlElementType {
    match (type_) as u32 {
        XMLELEMTYPE_ELEMENT => return XML_ELEMENT_NODE,
        XMLELEMTYPE_TEXT => return XML_TEXT_NODE,
        XMLELEMTYPE_COMMENT => return XML_COMMENT_NODE,
        XMLELEMTYPE_DOCUMENT => return XML_DOCUMENT_NODE,
        XMLELEMTYPE_DTD => return XML_DTD_NODE,
        XMLELEMTYPE_PI => return XML_PI_NODE,
        _ => {}
    }

    return (-(1 as i64)) as xmlElementType; /* FIXME: what is OTHER in msxml? */
}

unsafe extern "system" fn xmldoc_createElement(iface: *mut IXMLDocument, mut vType: VARIANT, mut var1: VARIANT, ppElem: *mut *mut IXMLElement) -> HRESULT {
    let mut node: xmlNodePtr;
    static mut empty: [xmlChar; 2] = [0, 0];

    if ppElem.is_null() {
        return E_INVALIDARG;
    }

    *ppElem = core::ptr::null_mut();

    if V_VT!(&raw mut vType) != (VT_I4 as u16) {
        return E_INVALIDARG;
    }

    if type_msxml_to_libxml(V_I4!(&raw mut vType)) == (-1i32) as xmlElementType {
        return E_NOTIMPL;
    }

    node = xmlNewNode(core::ptr::null_mut(), &raw const empty as *const xmlChar);
    (*node).type_ = type_msxml_to_libxml(V_I4!(&raw mut vType));

    /* FIXME: create xmlNodePtr based on vType and var1 */
    return XMLElement_create(node, ppElem as *mut LPVOID, (TRUE) as BOOL);
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_QueryInterface(
    iface: *mut IPersistStreamInit,
    riid: *const IID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let this: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    return IXMLDocument_QueryInterface(
        core::ptr::addr_of_mut!((*this).IXMLDocument_iface),
        riid,
        ppvObj,
    );
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_AddRef(iface: *mut IPersistStreamInit) -> ULONG {
    let mut this: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    return IXMLDocument_AddRef(core::ptr::addr_of_mut!((*this).IXMLDocument_iface));
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_Release(iface: *mut IPersistStreamInit) -> ULONG {
    let this: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    return IXMLDocument_Release(core::ptr::addr_of_mut!((*this).IXMLDocument_iface));
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_GetClassID(
    iface: *mut IPersistStreamInit,
    classid: *mut CLSID,
) -> HRESULT {
    let this: *mut xmldoc = impl_from_IPersistStreamInit(iface);

    if classid.is_null() {
        return E_POINTER;
    }

    *classid = CLSID_XMLDocument;
    return S_OK;
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_IsDirty(
    iface: *mut IPersistStreamInit,
) -> HRESULT {
    // FIXME("(%p): stub!\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn parse_xml(mut ptr: *mut i8, mut len: i32) -> xmlDocPtr {
    return xmlReadMemory(
        ptr,
        len,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        (XML_PARSE_NOERROR | XML_PARSE_NOWARNING | XML_PARSE_NOBLANKS) as i32,
    );
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_Load(
    iface: *mut IPersistStreamInit,
    pStm: LPSTREAM,
) -> HRESULT {
    let This: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    let mut hr: HRESULT = 0;
    let mut hglobal: HGLOBAL = core::ptr::null_mut();
    let mut read: DWORD = 0;
    let mut written: DWORD = 0;
    let mut len: DWORD = 0;
    let mut buf: [BYTE; 4096] = [0; 4096];
    let mut ptr: *mut c_char = core::ptr::null_mut();

    if pStm.is_null() {
        return E_INVALIDARG;
    }

    /* release previously allocated stream */
    if !(*This).stream.is_null() {
        IStream_Release((*This).stream);
    }
    hr = CreateStreamOnHGlobal(
        core::ptr::null_mut(),
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!((*This).stream),
    );
    if hr < 0 {
        return hr;
    }

    loop {
        IStream_Read(
            pStm,
            core::ptr::addr_of_mut!(buf) as *mut c_void,
            core::mem::size_of::<[BYTE; 4096]>() as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        hr = IStream_Write(
            (*This).stream,
            core::ptr::addr_of_mut!(buf) as *const c_void,
            read as ULONG,
            core::ptr::addr_of_mut!(written),
        );
        if !((hr >= 0)
            && written != 0
            && read != 0)
        {
            break;
        }
    }

    if hr < 0 {
        ERR!("Failed to copy stream\n");
        return hr;
    }

    hr = GetHGlobalFromStream((*This).stream, core::ptr::addr_of_mut!(hglobal));
    if hr < 0 {
        return hr;
    }

    len = GlobalSize(hglobal) as DWORD;
    ptr = GlobalLock(hglobal) as *mut c_char;
    if len != 0 {
        xmlFreeDoc((*This).xmldoc);
        (*This).xmldoc = parse_xml(ptr, len as c_int);
    }
    GlobalUnlock(hglobal);

    if (*This).xmldoc.is_null() {
        ERR!("Failed to parse xml\n");
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_Save(
    iface: *mut IPersistStreamInit,
    pStm: LPSTREAM,
    fClearDirty: BOOL,
) -> HRESULT {
    // FIXME("(%p, %p, %d): stub!\n", iface, pStm, fClearDirty);
    E_NOTIMPL
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_GetSizeMax(
    mut iface: *mut IPersistStreamInit,
    mut pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    WINE_TRACE!("(%p, %p)\n", This, pcbSize);
    return E_NOTIMPL;
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_InitNew(iface: *mut IPersistStreamInit) -> HRESULT {
    let This: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    let _ = This;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn XMLDocument_create(ppObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut doc: *mut xmldoc = core::ptr::null_mut::<xmldoc>();

    doc = malloc(core::mem::size_of::<xmldoc>()) as *mut xmldoc;
    if doc.is_null() {
        return E_OUTOFMEMORY;
    }

    (*doc).IXMLDocument_iface.lpVtbl = &raw const xmldoc_vtbl as *const IXMLDocumentVtbl;
    (*doc).IPersistStreamInit_iface.lpVtbl = &raw const xmldoc_IPersistStreamInit_VTable;
    (*doc).ref_ = 1;
    (*doc).error = S_OK;
    (*doc).xmldoc = core::ptr::null_mut();
    (*doc).stream = core::ptr::null_mut();

    *ppObj = &raw mut (*doc).IXMLDocument_iface as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from xmldoc.c by vtbl_gen.py
/// xmldoc.c:332 `static const IBindStatusCallbackVtbl bsc_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static bsc_vtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(bsc_QueryInterface),
    AddRef: Some(bsc_AddRef),
    Release: Some(bsc_Release),
    OnStartBinding: Some(bsc_OnStartBinding),
    GetPriority: Some(bsc_GetPriority),
    OnLowResource: Some(bsc_OnLowResource),
    OnProgress: Some(bsc_OnProgress),
    OnStopBinding: Some(bsc_OnStopBinding),
    GetBindInfo: Some(bsc_GetBindInfo),
    OnDataAvailable: Some(bsc_OnDataAvailable),
    OnObjectAvailable: Some(bsc_OnObjectAvailable),
};

/// xmldoc.c:519 `static const IXMLDocumentVtbl xmldoc_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmldoc_vtbl: IXMLDocumentVtbl = IXMLDocumentVtbl {
    QueryInterface: Some(xmldoc_QueryInterface),
    AddRef: Some(xmldoc_AddRef),
    Release: Some(xmldoc_Release),
    GetTypeInfoCount: Some(xmldoc_GetTypeInfoCount),
    GetTypeInfo: Some(xmldoc_GetTypeInfo),
    GetIDsOfNames: Some(xmldoc_GetIDsOfNames),
    Invoke: Some(xmldoc_Invoke),
    get_root: Some(xmldoc_get_root),
    get_fileSize: Some(xmldoc_get_fileSize),
    get_fileModifiedDate: Some(xmldoc_put_fileModifiedDate),
    get_fileUpdatedDate: Some(xmldoc_get_fileUpdatedDate),
    get_URL: Some(xmldoc_get_URL),
    put_URL: Some(xmldoc_put_URL),
    get_mimeType: Some(xmldoc_get_mimeType),
    get_readyState: Some(xmldoc_get_readyState),
    get_charset: Some(xmldoc_get_charset),
    put_charset: Some(xmldoc_put_charset),
    get_version: Some(xmldoc_get_version),
    get_doctype: Some(xmldoc_get_doctype),
    get_dtdURl: Some(xmldoc_get_dtdURl),
    createElement: Some(xmldoc_createElement),
};

/// xmldoc.c:671 `static const IPersistStreamInitVtbl xmldoc_IPersistStreamInit_VTable`  (slot order: com-sys/bindgen_i386.rs)
pub static xmldoc_IPersistStreamInit_VTable: IPersistStreamInitVtbl = IPersistStreamInitVtbl {
    QueryInterface: Some(xmldoc_IPersistStreamInit_QueryInterface),
    AddRef: Some(xmldoc_IPersistStreamInit_AddRef),
    Release: Some(xmldoc_IPersistStreamInit_Release),
    GetClassID: Some(xmldoc_IPersistStreamInit_GetClassID),
    IsDirty: Some(xmldoc_IPersistStreamInit_IsDirty),
    Load: Some(xmldoc_IPersistStreamInit_Load),
    Save: Some(xmldoc_IPersistStreamInit_Save),
    GetSizeMax: Some(xmldoc_IPersistStreamInit_GetSizeMax),
    InitNew: Some(xmldoc_IPersistStreamInit_InitNew),
};
