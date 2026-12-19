use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut OLE_current_handle: LONG = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(ole); (debug channel macro, handled by the crate's DPRINT macros)

pub const OLE_OK: OLESTATUS = 0;
pub const OLE_WAIT_FOR_RELEASE: OLESTATUS = 1;
pub const OLE_BUSY: OLESTATUS = 2;
pub const OLE_ERROR_PROTECT_ONLY: OLESTATUS = 3;
pub const OLE_ERROR_MEMORY: OLESTATUS = 4;
pub const OLE_ERROR_STREAM: OLESTATUS = 5;
pub const OLE_ERROR_STATIC: OLESTATUS = 6;
pub const OLE_ERROR_BLANK: OLESTATUS = 7;
pub const OLE_ERROR_DRAW: OLESTATUS = 8;
pub const OLE_ERROR_METAFILE: OLESTATUS = 9;
pub const OLE_ERROR_ABORT: OLESTATUS = 10;
pub const OLE_ERROR_CLIPBOARD: OLESTATUS = 11;
pub const OLE_ERROR_FORMAT: OLESTATUS = 12;
pub const OLE_ERROR_OBJECT: OLESTATUS = 13;
pub const OLE_ERROR_OPTION: OLESTATUS = 14;
pub const OLE_ERROR_PROTOCOL: OLESTATUS = 15;
pub const OLE_ERROR_ADDRESS: OLESTATUS = 16;
pub const OLE_ERROR_NOT_EQUAL: OLESTATUS = 17;
pub const OLE_ERROR_HANDLE: OLESTATUS = 18;
pub const OLE_ERROR_GENERIC: OLESTATUS = 19;
pub const OLE_ERROR_CLASS: OLESTATUS = 20;
pub const OLE_ERROR_SYNTAX: OLESTATUS = 21;
pub const OLE_ERROR_DATATYPE: OLESTATUS = 22;
pub const OLE_ERROR_PALETTE: OLESTATUS = 23;
pub const OLE_ERROR_NOT_LINK: OLESTATUS = 24;
pub const OLE_ERROR_NOT_EMPTY: OLESTATUS = 25;
pub const OLE_ERROR_SIZE: OLESTATUS = 26;
pub const OLE_ERROR_DRIVE: OLESTATUS = 27;
pub const OLE_ERROR_NETWORK: OLESTATUS = 28;
pub const OLE_ERROR_NAME: OLESTATUS = 29;
pub const OLE_ERROR_TEMPLATE: OLESTATUS = 30;
pub const OLE_ERROR_NEW: OLESTATUS = 31;
pub const OLE_ERROR_EDIT: OLESTATUS = 32;
pub const OLE_ERROR_OPEN: OLESTATUS = 33;
pub const OLE_ERROR_NOT_OPEN: OLESTATUS = 34;
pub const OLE_ERROR_LAUNCH: OLESTATUS = 35;
pub const OLE_ERROR_COMM: OLESTATUS = 36;
pub const OLE_ERROR_TERMINATE: OLESTATUS = 37;
pub const OLE_ERROR_COMMAND: OLESTATUS = 38;
pub const OLE_ERROR_SHOW: OLESTATUS = 39;
pub const OLE_ERROR_DOVERB: OLESTATUS = 40;
pub const OLE_ERROR_ADVISE_NATIVE: OLESTATUS = 41;
pub const OLE_ERROR_ADVISE_PICT: OLESTATUS = 42;
pub const OLE_ERROR_ADVISE_RENAME: OLESTATUS = 43;
pub const OLE_ERROR_POKE_NATIVE: OLESTATUS = 44;
pub const OLE_ERROR_REQUEST_NATIVE: OLESTATUS = 45;
pub const OLE_ERROR_REQUEST_PICT: OLESTATUS = 46;
pub const OLE_ERROR_SERVER_BLOCKED: OLESTATUS = 47;
pub const OLE_ERROR_REGISTRATION: OLESTATUS = 48;
pub const OLE_ERROR_ALREADY_REGISTERED: OLESTATUS = 49;
pub const OLE_ERROR_TASK: OLESTATUS = 50;
pub const OLE_ERROR_OUTOFDATE: OLESTATUS = 51;
pub const OLE_ERROR_CANT_UPDATE_CLIENT: OLESTATUS = 52;
pub const OLE_ERROR_UPDATE: OLESTATUS = 53;
pub const OLE_ERROR_SETDATA_FORMAT: OLESTATUS = 54;
pub const OLE_ERROR_STATIC_FROM_OTHER_OS: OLESTATUS = 55;
pub const OLE_WARN_DELETE_DATA: OLESTATUS = 1000;
pub type OLESTATUS = i32;

pub const OLE_SERVER_MULTI: OLE_SERVER_USE = 0;
pub const OLE_SERVER_SINGLE: OLE_SERVER_USE = 1;
pub type OLE_SERVER_USE = i32;

pub type LHSERVER = LONG;
pub type LHSERVERDOC = LONG;
pub type LPCOLESTR16 = LPCSTR;

#[repr(C)]
pub struct _OLESERVERDOCVTBL {
    _opaque: [u8; 0],
}

pub type LPOLESERVERDOC = *mut _OLESERVERDOC;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _OLESERVERDOC {
    pub lpvtbl: *const _OLESERVERDOCVTBL,
    // server provided state info
}
pub type OLESERVERDOC = _OLESERVERDOC;

pub type LPOLESERVER = *mut _OLESERVER;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _OLESERVERVTBL {
    pub Open: Option<unsafe extern "system" fn(LPOLESERVER, LHSERVERDOC, LPCOLESTR16, *mut LPOLESERVERDOC) -> OLESTATUS>,
    pub Create: Option<unsafe extern "system" fn(LPOLESERVER, LHSERVERDOC, LPCOLESTR16, LPCOLESTR16, *mut LPOLESERVERDOC) -> OLESTATUS>,
    pub CreateFromTemplate: Option<unsafe extern "system" fn(LPOLESERVER, LHSERVERDOC, LPCOLESTR16, LPCOLESTR16, LPCOLESTR16, *mut LPOLESERVERDOC) -> OLESTATUS>,
    pub Edit: Option<unsafe extern "system" fn(LPOLESERVER, LHSERVERDOC, LPCOLESTR16, LPCOLESTR16, *mut LPOLESERVERDOC) -> OLESTATUS>,
    pub Exit: Option<unsafe extern "system" fn(LPOLESERVER) -> OLESTATUS>,
    pub Release: Option<unsafe extern "system" fn(LPOLESERVER) -> OLESTATUS>,
    pub Execute: Option<unsafe extern "system" fn(LPOLESERVER) -> OLESTATUS>,
}
pub type OLESERVERVTBL = _OLESERVERVTBL;
pub type LPOLESERVERVTBL = *mut _OLESERVERVTBL;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _OLESERVER {
    pub lpvtbl: *const OLESERVERVTBL,
    // server specific data
}
pub type OLESERVER = _OLESERVER;

#[no_mangle]
pub unsafe extern "system" fn OleBlockServer(hServer: LHSERVER) -> OLESTATUS {
    FIXME!("(%ld): stub\n",hServer);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleUnblockServer(hServer: LHSERVER, block: *mut BOOL) -> OLESTATUS {
    WINE_FIXME!("(%ld): stub\n", hServer);
    *block = (FALSE as i32);
    return OLE_OK;
}

#[no_mangle]
pub unsafe extern "system" fn OleRevokeServerDoc(hServerDoc: LHSERVERDOC) -> OLESTATUS {
    FIXME!("(%ld): stub\n",hServerDoc);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleRegisterServer(svrname: LPCSTR, olesvr: LPOLESERVER, hRet: *mut LHSERVER, hinst: HINSTANCE, osu: OLE_SERVER_USE) -> OLESTATUS {
    FIXME!("(%s,%p,%p,%p,%d): stub!\n",svrname,olesvr,hRet,hinst,osu);
    OLE_current_handle += 1;
    *hRet = OLE_current_handle;
    return OLE_OK;
}

#[no_mangle]
pub unsafe extern "system" fn OleRegisterServerDoc(
    hServer: LHSERVER,
    docname: LPCSTR,
    document: LPOLESERVERDOC,
    hRet: *mut LHSERVERDOC,
) -> OLESTATUS {
    FIXME!("(%ld,%s): stub\n", hServer, docname);
    OLE_current_handle += 1;
    *hRet = OLE_current_handle;
    return OLE_OK;
}

#[no_mangle]
pub unsafe extern "system" fn OleRenameServerDoc(
    hDoc: LHSERVERDOC,
    newName: LPCSTR,
) -> OLESTATUS {
    FIXME!("(%ld,%s): stub.\n",hDoc, newName);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleRevertServerDoc(hDoc: LHSERVERDOC) -> OLESTATUS {
    FIXME!("(%ld): stub.\n", hDoc);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleSavedServerDoc(hDoc: LHSERVERDOC) -> OLESTATUS {
    FIXME!("(%ld): stub.\n", hDoc);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleRevokeServer(hServer: LHSERVER) -> OLESTATUS {
    FIXME!("(%ld): stub.\n", hServer);
    OLE_OK
}
