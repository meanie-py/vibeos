use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IXMLNodeSource: GUID = _GUID {
    Data1: 0xd242361d as ::core::ffi::c_uint,
    Data2: 0x51a0 as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IXMLParser: GUID = _GUID {
    Data1: 0xd242361e as ::core::ffi::c_uint,
    Data2: 0x51a0 as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[repr(C)]
pub struct xmlparser {
    pub IXMLParser_iface: IXMLParser,
    pub nodefactory: *mut IXMLNodeFactory,
    pub input: *mut IUnknown,
    pub ref_: LONG,
    pub flags: i32,
    pub state: XML_PARSER_STATE,
}

pub type Pxmlparser = *mut xmlparser;

// WINE_DEFAULT_DEBUG_CHANNEL(msxml)
unsafe extern "C" fn impl_from_IXMLParser(iface: *mut IXMLParser) -> *mut xmlparser {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(xmlparser, IXMLParser_iface)) as *mut xmlparser;
}

unsafe extern "system" fn xmlparser_QueryInterface(iface: *mut IXMLParser, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLParser)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLNodeSource)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    }
    else
    {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLParser_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn xmlparser_AddRef(iface: *mut IXMLParser) -> ULONG {
    let This: *mut xmlparser = impl_from_IXMLParser(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    return ref_0;
}

unsafe extern "system" fn xmlparser_Release(iface: *mut IXMLParser) -> ULONG {
    let This: *mut xmlparser = impl_from_IXMLParser(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_ == 0 {
        if !(*This).input.is_null() {
            IUnknown_Release((*This).input);
        }

        if !(*This).nodefactory.is_null() {
            IXMLNodeFactory_Release((*This).nodefactory);
        }

        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn xmlparser_SetFactory(
    iface: *mut IXMLParser,
    pNodeFactory: *mut IXMLNodeFactory,
) -> HRESULT {
    let This: *mut xmlparser = impl_from_IXMLParser(iface);

    if !(*This).nodefactory.is_null() {
        IXMLNodeFactory_Release((*This).nodefactory);
    }

    (*This).nodefactory = pNodeFactory;
    if !(*This).nodefactory.is_null() {
        IXMLNodeFactory_AddRef((*This).nodefactory);
    }

    return S_OK;
}

unsafe extern "system" fn xmlparser_GetFactory(iface: *mut IXMLParser, ppNodeFactory: *mut *mut IXMLNodeFactory) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    if ppNodeFactory.is_null() {
        return E_INVALIDARG;
    }

    *ppNodeFactory = (*This).nodefactory;

    if !(*ppNodeFactory).is_null() {
        IXMLNodeFactory_AddRef(*ppNodeFactory);
    }

    return S_OK;
}

unsafe extern "system" fn xmlparser_Abort(iface: *mut IXMLParser, bstrErrorInfo: BSTR) -> HRESULT {
    let This: *mut xmlparser = impl_from_IXMLParser(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn xmlparser_GetLineNumber(iface: *mut IXMLParser) -> ULONG {
    #[allow(unused_variables)]
    let This: *mut xmlparser = impl_from_IXMLParser(iface);

    return 0;
}

unsafe extern "system" fn xmlparser_GetLinePosition(iface: *mut IXMLParser) -> ULONG {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    return 0;
}

unsafe extern "system" fn xmlparser_GetAbsolutePosition(iface: *mut IXMLParser) -> ULONG {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    return 0;
}

unsafe extern "system" fn xmlparser_GetLineBuffer(iface: *mut IXMLParser, ppBuf: *mut *const WCHAR, len: *mut ULONG, startPos: *mut ULONG) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);
    FIXME!("(%p %p %p %p)\n", This, ppBuf, len, startPos);

    return 0;
}

unsafe extern "system" fn xmlparser_GetLastError(iface: *mut IXMLParser) -> HRESULT {
    let This: *mut xmlparser = impl_from_IXMLParser(iface);

    DPRINT1!("(%p)\n", This);

    return E_NOTIMPL;
}

unsafe extern "system" fn xmlparser_GetErrorInfo(
    iface: *mut IXMLParser,
    pErrorInfo: *mut BSTR,
) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);
    DPRINT1!("(%p %p)\n", This, pErrorInfo);
    return E_NOTIMPL;
}

unsafe extern "system" fn xmlparser_GetFlags(iface: *mut IXMLParser) -> ULONG {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    return (*This).flags as ULONG;
}
unsafe extern "system" fn xmlparser_GetURL(
    mut iface: *mut IXMLParser,
    mut ppBuf: *mut *const WCHAR,
) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);
    WINE_FIXME!("(%p %p)\n", This, ppBuf);
    return E_NOTIMPL;
}

unsafe extern "system" fn xmlparser_SetURL(
    iface: *mut IXMLParser,
    pszBaseUrl: *const WCHAR,
    relativeUrl: *const WCHAR,
    async_0: BOOL,
) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn xmlparser_Load(
    iface: *mut IXMLParser,
    bFullyAvailable: BOOL,
    pMon: *mut IMoniker,
    pBC: LPBC,
    dwMode: DWORD,
) -> HRESULT {
    // FIXME("%p, %d, %p, %p, %ld.\n", iface, bFullyAvailable, pMon, pBC, dwMode);
    E_NOTIMPL
}

unsafe extern "system" fn xmlparser_SetInput(iface: *mut IXMLParser, pStm: *mut IUnknown) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    if pStm.is_null() {
        return E_INVALIDARG;
    }

    if !(*This).input.is_null() {
        IUnknown_Release((*This).input);
    }

    (*This).input = pStm;
    IUnknown_AddRef((*This).input);

    return S_OK;
}
unsafe extern "system" fn xmlparser_PushData(
    iface: *mut IXMLParser,
    pData: *const i8,
    nChars: ULONG,
    fLastBuffer: BOOL,
) -> HRESULT {
    // FIXME("%p, %s, %lu, %d.\n", iface, debugstr_a(pData), nChars, fLastBuffer);
    E_NOTIMPL
}
unsafe extern "system" fn xmlparser_LoadDTD(
    mut iface: *mut IXMLParser,
    mut baseUrl: *const WCHAR,
    mut relativeUrl: *const WCHAR,
) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);
    WINE_FIXME!("(%p %s %s)\n", This, debugstr_w(baseUrl), debugstr_w(relativeUrl));
    return E_NOTIMPL;
}

unsafe extern "system" fn xmlparser_LoadEntity(
    iface: *mut IXMLParser,
    baseUrl: *const WCHAR,
    relativeUrl: *const WCHAR,
    fpe: BOOL,
) -> HRESULT {
    let This: *mut xmlparser = impl_from_IXMLParser(iface);
    WINE_FIXME!("(%p %s %s %d)\n", This, debugstr_w(baseUrl), debugstr_w(relativeUrl), fpe);
    return E_NOTIMPL;
}
unsafe extern "system" fn xmlparser_ParseEntity(
    iface: *mut IXMLParser,
    text: *const WCHAR,
    len: ULONG,
    fpe: BOOL,
) -> HRESULT {
    // FIXME("%p, %s, %lu, %d.\n", iface, debugstr_w(text), len, fpe);
    E_NOTIMPL
}
unsafe extern "system" fn xmlparser_ExpandEntity(
    iface: *mut IXMLParser,
    text: *const WCHAR,
    len: ULONG,
) -> HRESULT {
    // FIXME("%p, %s, %ld.\n", iface, debugstr_w(text), len);
    E_NOTIMPL
}

unsafe extern "system" fn xmlparser_SetRoot(iface: *mut IXMLParser, pRoot: PVOID) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);
    let _ = pRoot;
    return E_NOTIMPL;
}

unsafe extern "system" fn xmlparser_GetRoot(iface: *mut IXMLParser, ppRoot: *mut PVOID) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn xmlparser_Run(iface: *mut IXMLParser, chars: LONG) -> HRESULT {
    // FIXME("%p, %ld.\n", iface, chars);
    E_NOTIMPL
}

unsafe extern "system" fn xmlparser_GetParserState(iface: *mut IXMLParser) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    if (*__wine_dbch___default).flags & (1 << __WINE_DBCL_TRACE) != 0 {
        TRACE!("(%p)\n", This);
    }

    return (*This).state as HRESULT;
}

unsafe extern "system" fn xmlparser_Suspend(iface: *mut IXMLParser) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);
    let _ = This;

    return E_NOTIMPL;
}

unsafe extern "system" fn xmlparser_Reset(iface: *mut IXMLParser) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn xmlparser_SetFlags(iface: *mut IXMLParser, flags: ULONG) -> HRESULT {
    let This: *mut xmlparser = impl_from_IXMLParser(iface);

    (*This).flags = flags as i32;

    return S_OK;
}
unsafe extern "system" fn xmlparser_SetSecureBaseURL(iface: *mut IXMLParser, baseUrl: *const WCHAR) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);
    WINE_FIXME!("(%p %s)\n", This, debugstr_w(baseUrl));
    return E_NOTIMPL;
}
unsafe extern "system" fn xmlparser_GetSecureBaseURL(
    mut iface: *mut IXMLParser,
    mut ppBuf: *mut *const WCHAR,
) -> HRESULT {
    let mut This: *mut xmlparser = impl_from_IXMLParser(iface);
    WINE_FIXME!("(%p %p)\n", This, ppBuf);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn XMLParser_create(ppObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut xmlparser = core::ptr::null_mut::<xmlparser>();
    This = malloc(core::mem::size_of::<xmlparser>()) as *mut xmlparser;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IXMLParser_iface.lpVtbl = core::ptr::addr_of!(xmlparser_vtbl) as *const IXMLParserVtbl;
    (*This).nodefactory = core::ptr::null_mut::<IXMLNodeFactory>();
    (*This).input = core::ptr::null_mut::<IUnknown>();
    (*This).flags = 0;
    (*This).state = (XMLPARSER_IDLE as u32);
    (*This).ref_ = 1;
    *ppObj = core::ptr::addr_of_mut!((*This).IXMLParser_iface) as *mut core::ffi::c_void;
    return S_OK;
}

// COM vtable tables — generated from xmlparser.c by vtbl_gen.py
/// xmlparser.c:379 `static const IXMLParserVtbl xmlparser_vtbl`  (slot order: rust:types_amd64.rs)
pub static xmlparser_vtbl: IXMLParserVtbl = IXMLParserVtbl {
    QueryInterface: Some(xmlparser_QueryInterface),
    AddRef: Some(xmlparser_AddRef),
    Release: Some(xmlparser_Release),
    SetFactory: Some(xmlparser_SetFactory),
    GetFactory: Some(xmlparser_GetFactory),
    Abort: Some(xmlparser_Abort),
    GetLineNumber: Some(xmlparser_GetLineNumber),
    GetLinePosition: Some(xmlparser_GetLinePosition),
    GetAbsolutePosition: Some(xmlparser_GetAbsolutePosition),
    GetLineBuffer: Some(xmlparser_GetLineBuffer),
    GetLastError: Some(xmlparser_GetLastError),
    GetErrorInfo: Some(xmlparser_GetErrorInfo),
    GetFlags: Some(xmlparser_GetFlags),
    GetURL: Some(xmlparser_GetURL),
    SetURL: Some(xmlparser_SetURL),
    Load: Some(xmlparser_Load),
    SetInput: Some(xmlparser_SetInput),
    PushData: Some(xmlparser_PushData),
    LoadDTD: Some(xmlparser_LoadDTD),
    LoadEntity: Some(xmlparser_LoadEntity),
    ParseEntity: Some(xmlparser_ParseEntity),
    ExpandEntity: Some(xmlparser_ExpandEntity),
    SetRoot: Some(xmlparser_SetRoot),
    GetRoot: Some(xmlparser_GetRoot),
    Run: Some(xmlparser_Run),
    GetParserState: Some(xmlparser_GetParserState),
    Suspend: Some(xmlparser_Suspend),
    Reset: Some(xmlparser_Reset),
    SetFlags: Some(xmlparser_SetFlags),
    SetSecureBaseURL: Some(xmlparser_SetSecureBaseURL),
    GetSecureBaseURL: Some(xmlparser_GetSecureBaseURL),
};
