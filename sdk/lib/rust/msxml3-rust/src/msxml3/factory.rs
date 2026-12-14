use crate::msxml3::mxnamespace::MXNamespaceManager_create;
use crate::msxml3::saxreader::SAXXMLReader_create;
use crate::msxml3::httprequest::ServerXMLHTTP_create;
use crate::msxml3::httprequest::XMLHTTPRequest_create;
use crate::msxml3::xmlparser::XMLParser_create;
use crate::msxml3::xmlview::XMLView_create;
use crate::msxml3::stylesheet::XSLTemplate_create;
use crate::msxml3::domdoc::dom_document_create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_FreeThreadedDOMDocument60: GUID = _GUID {
    Data1: 0x88d96a06 as ::core::ffi::c_uint,
    Data2: 0xf192 as ::core::ffi::c_ushort,
    Data3: 0x11d4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_XMLHTTP60: GUID = _GUID {
    Data1: 0x88d96a0a as ::core::ffi::c_uint,
    Data2: 0xf192 as ::core::ffi::c_ushort,
    Data3: 0x11d4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_ServerXMLHTTP60: GUID = _GUID {
    Data1: 0x88d96a0b as ::core::ffi::c_uint,
    Data2: 0xf192 as ::core::ffi::c_ushort,
    Data3: 0x11d4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_SAXXMLReader60: GUID = _GUID {
    Data1: 0x88d96a0c as ::core::ffi::c_uint,
    Data2: 0xf192 as ::core::ffi::c_ushort,
    Data3: 0x11d4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_SAXAttributes60: GUID = _GUID {
    Data1: 0x88d96a0e as ::core::ffi::c_uint,
    Data2: 0xf192 as ::core::ffi::c_ushort,
    Data3: 0x11d4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_MXNamespaceManager60: GUID = _GUID {
    Data1: 0x88d96a11 as ::core::ffi::c_uint,
    Data2: 0xf192 as ::core::ffi::c_ushort,
    Data3: 0x11d4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_MXXMLWriter60: GUID = _GUID {
    Data1: 0x88d96a0f as ::core::ffi::c_uint,
    Data2: 0xf192 as ::core::ffi::c_ushort,
    Data3: 0x11d4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_XSLTemplate60: GUID = _GUID {
    Data1: 0x88d96a08 as ::core::ffi::c_uint,
    Data2: 0xf192 as ::core::ffi::c_ushort,
    Data3: 0x11d4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut clsid_versions_table: [clsid_version_t; 30] = unsafe {
    [
        clsid_version_t {
            clsid: &raw const CLSID_DOMDocument,
            version: MSXML_DEFAULT,
        },
        clsid_version_t {
            clsid: &raw const CLSID_DOMDocument2,
            version: MSXML2,
        },
        clsid_version_t {
            clsid: &raw const CLSID_DOMDocument26,
            version: MSXML26,
        },
        clsid_version_t {
            clsid: &raw const CLSID_DOMDocument30,
            version: MSXML3,
        },
        clsid_version_t {
            clsid: &raw const CLSID_DOMDocument40,
            version: MSXML4,
        },
        clsid_version_t {
            clsid: &raw const CLSID_DOMDocument60,
            version: MSXML6,
        },
        clsid_version_t {
            clsid: &raw const CLSID_DOMFreeThreadedDocument,
            version: MSXML_DEFAULT,
        },
        clsid_version_t {
            clsid: &raw const CLSID_FreeThreadedDOMDocument,
            version: MSXML_DEFAULT,
        },
        clsid_version_t {
            clsid: &raw const CLSID_FreeThreadedDOMDocument26,
            version: MSXML26,
        },
        clsid_version_t {
            clsid: &raw const CLSID_FreeThreadedDOMDocument30,
            version: MSXML3,
        },
        clsid_version_t {
            clsid: &raw const CLSID_FreeThreadedDOMDocument40,
            version: MSXML4,
        },
        clsid_version_t {
            clsid: &raw const CLSID_FreeThreadedDOMDocument60,
            version: MSXML6,
        },
        clsid_version_t {
            clsid: &raw const CLSID_XMLSchemaCache,
            version: MSXML_DEFAULT,
        },
        clsid_version_t {
            clsid: &raw const CLSID_XMLSchemaCache26,
            version: MSXML26,
        },
        clsid_version_t {
            clsid: &raw const CLSID_XMLSchemaCache30,
            version: MSXML3,
        },
        clsid_version_t {
            clsid: &raw const CLSID_XMLSchemaCache40,
            version: MSXML4,
        },
        clsid_version_t {
            clsid: &raw const CLSID_XMLSchemaCache60,
            version: MSXML6,
        },
        clsid_version_t {
            clsid: &raw const CLSID_MXXMLWriter,
            version: MSXML_DEFAULT,
        },
        clsid_version_t {
            clsid: &raw const CLSID_MXXMLWriter30,
            version: MSXML3,
        },
        clsid_version_t {
            clsid: &raw const CLSID_MXXMLWriter40,
            version: MSXML4,
        },
        clsid_version_t {
            clsid: &raw const CLSID_MXXMLWriter60,
            version: MSXML6,
        },
        clsid_version_t {
            clsid: &raw const CLSID_SAXXMLReader,
            version: MSXML_DEFAULT,
        },
        clsid_version_t {
            clsid: &raw const CLSID_SAXXMLReader30,
            version: MSXML3,
        },
        clsid_version_t {
            clsid: &raw const CLSID_SAXXMLReader40,
            version: MSXML4,
        },
        clsid_version_t {
            clsid: &raw const CLSID_SAXXMLReader60,
            version: MSXML6,
        },
        clsid_version_t {
            clsid: &raw const CLSID_SAXAttributes,
            version: MSXML_DEFAULT,
        },
        clsid_version_t {
            clsid: &raw const CLSID_SAXAttributes30,
            version: MSXML3,
        },
        clsid_version_t {
            clsid: &raw const CLSID_SAXAttributes40,
            version: MSXML4,
        },
        clsid_version_t {
            clsid: &raw const CLSID_SAXAttributes60,
            version: MSXML6,
        },
        clsid_version_t {
            clsid: &raw const CLSID_XMLView,
            version: MSXML_DEFAULT,
        },
    ]
};

static mut xmldoccf: ClassFactory = unsafe {
    ClassFactory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactoryVtbl,
        },
        pCreateInstance: Some(
            XMLDocument_create as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut httpreqcf: ClassFactory = unsafe {
    ClassFactory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactoryVtbl,
        },
        pCreateInstance: Some(
            XMLHTTPRequest_create as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut serverhttp: ClassFactory = unsafe {
    ClassFactory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactoryVtbl,
        },
        pCreateInstance: Some(
            ServerXMLHTTP_create as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut xsltemplatecf: ClassFactory = unsafe {
    ClassFactory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactoryVtbl,
        },
        pCreateInstance: Some(
            XSLTemplate_create as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut mxnsmanagercf: ClassFactory = unsafe {
    ClassFactory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactoryVtbl,
        },
        pCreateInstance: Some(
            MXNamespaceManager_create
                as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut xmlparsercf: ClassFactory = unsafe {
    ClassFactory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactoryVtbl,
        },
        pCreateInstance: Some(
            XMLParser_create as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut xmlviewcf: ClassFactory = unsafe {
    ClassFactory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactoryVtbl,
        },
        pCreateInstance: Some(
            XMLView_create as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

pub type ClassFactoryCreateInstanceFunc =
    Option<unsafe extern "C" fn(*mut *mut core::ffi::c_void) -> HRESULT>;
pub type DOMFactoryCreateInstanceFunc =
    Option<unsafe extern "C" fn(MSXML_VERSION, *mut *mut core::ffi::c_void) -> HRESULT>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct clsid_version_t {
    pub clsid: *const GUID,
    pub version: MSXML_VERSION,
}

#[repr(C)]
pub struct ClassFactory {
    pub IClassFactory_iface: IClassFactory,
    pub pCreateInstance: ClassFactoryCreateInstanceFunc,
}
pub type PClassFactory = *mut ClassFactory;

#[repr(C)]
pub struct DOMFactory {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: i32,
    pub pCreateInstance: DOMFactoryCreateInstanceFunc,
    pub version: MSXML_VERSION,
}
pub type PDOMFactory = *mut DOMFactory;

unsafe extern "C" fn get_msxml_version(clsid: *const GUID) -> MSXML_VERSION {
    let mut i: u32 = 0;

    while (i as usize) < ARRAY_SIZE!(clsid_versions_table) as usize {
        if IsEqualGUID!(clsid, clsid_versions_table[i as usize].clsid) != false {
            return clsid_versions_table[i as usize].version;
        }
        i += 1;
    }

    ERR!("unknown clsid=%s\n", debugstr_guid(clsid));
    return MSXML_DEFAULT;
}

unsafe extern "C" fn ClassFactory_from_IClassFactory(iface: *mut IClassFactory) -> *mut ClassFactory {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ClassFactory, IClassFactory_iface)) as *mut ClassFactory;
}

unsafe extern "system" fn ClassFactory_QueryInterface(
    iface: *mut IClassFactory,
    riid: REFIID,
    ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != false
    {
        IClassFactory_AddRef(iface);
        *ppobj = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ppobj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn ClassFactory_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: *mut IUnknown,
    riid: REFIID,
    ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ClassFactory = ClassFactory_from_IClassFactory(iface);
    let mut punk: *mut IUnknown = core::ptr::null_mut();
    let mut r: HRESULT = 0;

    *ppobj = core::ptr::null_mut();

    if !pOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    r = (*This).pCreateInstance.unwrap_unchecked()(
        &raw mut punk as *mut *mut core::ffi::c_void,
    );
    if r < 0 {
        return r;
    }

    r = IUnknown_QueryInterface(punk, riid, ppobj);
    IUnknown_Release(punk);
    return r;
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    FIXME!("(%p)->(%d),stub!\n",iface,dolock);
    S_OK
}

unsafe extern "C" fn DOMFactory_from_IClassFactory(mut iface: *mut IClassFactory) -> *mut DOMFactory {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(DOMFactory, IClassFactory_iface)) as *mut DOMFactory;
}
unsafe extern "system" fn DOMClassFactory_AddRef(mut iface: *mut IClassFactory) -> ULONG {
    let mut factory: *mut DOMFactory = DOMFactory_from_IClassFactory(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*factory).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn DOMClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    let factory: *mut DOMFactory = DOMFactory_from_IClassFactory(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*factory).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);

    if ref_0 == 0 {
        free(factory as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn DOMClassFactory_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: *mut IUnknown,
    riid: *const IID,
    ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut DOMFactory = DOMFactory_from_IClassFactory(iface);
    let mut punk: *mut IUnknown = core::ptr::null_mut();
    let mut r: HRESULT = 0;
    WINE_TRACE!("%p %s %p\n", pOuter, debugstr_guid(riid as *const _GUID), ppobj);
    *ppobj = core::ptr::null_mut();
    if !pOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    r = (*This).pCreateInstance.unwrap_unchecked()(
        (*This).version,
        core::ptr::addr_of_mut!(punk) as *mut *mut core::ffi::c_void,
    );
    if r < 0 {
        return r;
    }
    r = IUnknown_QueryInterface(punk, riid, ppobj);
    IUnknown_Release(punk);
    return r;
}

unsafe extern "C" fn DOMClassFactory_Create(clsid: *const GUID, riid: REFIID, ppv: *mut *mut core::ffi::c_void, fnCreateInstance: DOMFactoryCreateInstanceFunc) -> HRESULT {
    let ret: *mut DOMFactory = malloc(core::mem::size_of::<DOMFactory>()) as *mut DOMFactory;
    let mut hres: HRESULT;

    (*ret).IClassFactory_iface.lpVtbl = core::ptr::addr_of!(DOMClassFactoryVtbl);
    (*ret).ref_ = 0;
    (*ret).version = get_msxml_version(clsid);
    (*ret).pCreateInstance = fnCreateInstance;

    hres = IClassFactory_QueryInterface(core::ptr::addr_of_mut!((*ret).IClassFactory_iface), riid, ppv);
    if hres < 0 {
        free(ret as *mut core::ffi::c_void);
        *ppv = core::ptr::null_mut();
    }
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut cf: *mut IClassFactory = core::ptr::null_mut::<IClassFactory>();
    WINE_TRACE!("%s %s %p\n", debugstr_guid(rclsid as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);
    if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DOMDocument))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DOMDocument2))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DOMDocument26))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DOMDocument30))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DOMDocument40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DOMDocument60))) != 0)
    {
        return DOMClassFactory_Create(
            rclsid,
            riid,
            ppv,
            Some(dom_document_create as unsafe extern "C" fn(MSXML_VERSION, *mut *mut core::ffi::c_void) -> HRESULT),
        );
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLSchemaCache))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLSchemaCache26))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLSchemaCache30))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLSchemaCache40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLSchemaCache60))) != 0)
    {
        return DOMClassFactory_Create(
            rclsid,
            riid,
            ppv,
            Some(SchemaCache_create as unsafe extern "C" fn(MSXML_VERSION, *mut *mut core::ffi::c_void) -> HRESULT),
        );
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLDocument))) != 0) {
        cf = core::ptr::addr_of_mut!(xmldoccf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_DOMFreeThreadedDocument))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_FreeThreadedDOMDocument))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_FreeThreadedDOMDocument26))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_FreeThreadedDOMDocument30))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_FreeThreadedDOMDocument40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_FreeThreadedDOMDocument60))) != 0)
    {
        return DOMClassFactory_Create(
            rclsid,
            riid,
            ppv,
            Some(dom_document_create as unsafe extern "C" fn(MSXML_VERSION, *mut *mut core::ffi::c_void) -> HRESULT),
        );
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_SAXXMLReader))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_SAXXMLReader30))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_SAXXMLReader40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_SAXXMLReader60))) != 0)
    {
        return DOMClassFactory_Create(
            rclsid,
            riid,
            ppv,
            Some(SAXXMLReader_create as unsafe extern "C" fn(MSXML_VERSION, *mut *mut core::ffi::c_void) -> HRESULT),
        );
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLHTTPRequest))) != 0)
        || ((IsEqualCLSID!(rclsid, &CLSID_XMLHTTP)) != 0)
        || ((IsEqualCLSID!(rclsid, &CLSID_XMLHTTP26)) != 0)
        || ((IsEqualCLSID!(rclsid, &CLSID_XMLHTTP30)) != 0)
        || ((IsEqualCLSID!(rclsid, &CLSID_XMLHTTP40)) != 0)
        || ((IsEqualCLSID!(rclsid, &CLSID_XMLHTTP60)) != 0)
    {
        cf = core::ptr::addr_of_mut!(httpreqcf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_ServerXMLHTTP))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_ServerXMLHTTP30))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_ServerXMLHTTP40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_ServerXMLHTTP60))) != 0)
    {
        cf = core::ptr::addr_of_mut!(serverhttp.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XSLTemplate))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XSLTemplate26))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XSLTemplate30))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XSLTemplate40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XSLTemplate60))) != 0)
    {
        cf = core::ptr::addr_of_mut!(xsltemplatecf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_MXXMLWriter))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_MXXMLWriter30))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_MXXMLWriter40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_MXXMLWriter60))) != 0)
    {
        return DOMClassFactory_Create(
            rclsid,
            riid,
            ppv,
            Some(MXWriter_create as unsafe extern "C" fn(MSXML_VERSION, *mut *mut core::ffi::c_void) -> HRESULT),
        );
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_SAXAttributes))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_SAXAttributes30))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_SAXAttributes40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_SAXAttributes60))) != 0)
    {
        return DOMClassFactory_Create(
            rclsid,
            riid,
            ppv,
            Some(SAXAttributes_create as unsafe extern "C" fn(MSXML_VERSION, *mut *mut core::ffi::c_void) -> HRESULT),
        );
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_MXNamespaceManager))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_MXNamespaceManager40))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_MXNamespaceManager60))) != 0)
    {
        cf = core::ptr::addr_of_mut!(mxnsmanagercf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLParser))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLParser26))) != 0)
        || ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLParser30))) != 0)
    {
        cf = core::ptr::addr_of_mut!(xmlparsercf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_XMLView))) != 0) {
        cf = core::ptr::addr_of_mut!(xmlviewcf.IClassFactory_iface);
    }

    if cf.is_null() {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    return IClassFactory_QueryInterface(cf, riid, ppv);
}

// COM vtable tables — generated from factory.c by vtbl_gen.py
/// factory.c:257 `static const IClassFactoryVtbl ClassFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ClassFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};

/// factory.c:266 `static const IClassFactoryVtbl DOMClassFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static DOMClassFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(DOMClassFactory_AddRef),
    Release: Some(DOMClassFactory_Release),
    CreateInstance: Some(DOMClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
