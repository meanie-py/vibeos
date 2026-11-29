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
