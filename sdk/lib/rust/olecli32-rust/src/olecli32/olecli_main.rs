use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut OLE_current_handle: LONG = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(ole);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct OLEOBJECTVTBL {
    pub QueryProtocol: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPCOLESTR16) -> *mut core::ffi::c_void>,
    pub Release: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub Show: Option<unsafe extern "system" fn(_LPOLEOBJECT, BOOL16) -> OLESTATUS>,
    pub DoVerb: Option<unsafe extern "system" fn(_LPOLEOBJECT, UINT16, BOOL16, BOOL16) -> OLESTATUS>,
    pub GetData: Option<unsafe extern "system" fn(_LPOLEOBJECT, OLECLIPFORMAT, *mut HANDLE16) -> OLESTATUS>,
    pub SetData: Option<unsafe extern "system" fn(_LPOLEOBJECT, OLECLIPFORMAT, HANDLE16) -> OLESTATUS>,
    pub SetTargetDevice: Option<unsafe extern "system" fn(_LPOLEOBJECT, HGLOBAL16) -> OLESTATUS>,
    pub SetBounds: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPRECT16) -> OLESTATUS>,
    pub EnumFormats: Option<unsafe extern "system" fn(_LPOLEOBJECT, OLECLIPFORMAT) -> OLESTATUS>,
    pub SetColorScheme: Option<unsafe extern "system" fn(_LPOLEOBJECT, *mut tagLOGPALETTE) -> OLESTATUS>,
    pub Delete: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub SetHostNames: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPCOLESTR16, LPCOLESTR16) -> OLESTATUS>,
    pub SaveToStream: Option<unsafe extern "system" fn(_LPOLEOBJECT, *mut _OLESTREAM) -> OLESTATUS>,
    pub Clone: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPOLECLIENT, LHCLIENTDOC, LPCOLESTR16, *mut _LPOLEOBJECT) -> OLESTATUS>,
    pub CopyFromLink: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPOLECLIENT, LHCLIENTDOC, LPCOLESTR16, *mut _LPOLEOBJECT) -> OLESTATUS>,
    pub Equal: Option<unsafe extern "system" fn(_LPOLEOBJECT, _LPOLEOBJECT) -> OLESTATUS>,
    pub CopyToClipBoard: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub Draw: Option<unsafe extern "system" fn(_LPOLEOBJECT, HDC16, LPRECT16, LPRECT16, HDC16) -> OLESTATUS>,
    pub Activate: Option<unsafe extern "system" fn(_LPOLEOBJECT, UINT16, BOOL16, BOOL16, HWND16, LPRECT16) -> OLESTATUS>,
    pub Execute: Option<unsafe extern "system" fn(_LPOLEOBJECT, HGLOBAL16, UINT16) -> OLESTATUS>,
    pub Close: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub Update: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub Reconnect: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub ObjectConvert: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPCOLESTR16, LPOLECLIENT, LHCLIENTDOC, LPCOLESTR16, *mut _LPOLEOBJECT) -> OLESTATUS>,
    pub GetLinkUpdateOptions: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPOLEOPT_UPDATE) -> OLESTATUS>,
    pub SetLinkUpdateOptions: Option<unsafe extern "system" fn(_LPOLEOBJECT, OLEOPT_UPDATE) -> OLESTATUS>,
    pub Rename: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPCOLESTR16) -> OLESTATUS>,
    pub QueryName: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPSTR, LPUINT16) -> OLESTATUS>,
    pub QueryType: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPLONG) -> OLESTATUS>,
    pub QueryBounds: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPRECT16) -> OLESTATUS>,
    pub QuerySize: Option<unsafe extern "system" fn(_LPOLEOBJECT, LPDWORD) -> OLESTATUS>,
    pub QueryOpen: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub QueryOutOfDate: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub QueryReleaseStatus: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub QueryReleaseError: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLESTATUS>,
    pub QueryReleaseMethod: Option<unsafe extern "system" fn(_LPOLEOBJECT) -> OLE_RELEASE_METHOD>,
    pub RequestData: Option<unsafe extern "system" fn(_LPOLEOBJECT, OLECLIPFORMAT) -> OLESTATUS>,
    pub ObjectLong: Option<unsafe extern "system" fn(_LPOLEOBJECT, UINT16, LPLONG) -> OLESTATUS>,
}

pub type LPOLEOBJECTVTBL = *mut OLEOBJECTVTBL;

// C: `typedef struct _OLEOBJECT { const OLEOBJECTVTBL *lpvtbl; } OLEOBJECT;` -- this TU
// completes olecli.h's forward declaration, so the island's `_OLEOBJECT` is opaque and its
// `_LPOLEOBJECT` points at that; both are shadowed here with the C's complete type.
pub type OLEOBJECT = _OLEOBJECT;

#[no_mangle]
pub unsafe extern "system" fn OleSavedClientDoc(hDoc: LHCLIENTDOC) -> OLESTATUS {
    FIXME!("(%ld: stub\n", hDoc);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleRegisterClientDoc(classname: LPCSTR, docname: LPCSTR, reserved: LONG, hRet: *mut LHCLIENTDOC) -> OLESTATUS {
    FIXME!("(%s,%s,...): stub\n",classname,docname);
    OLE_current_handle += 1;
    *hRet = OLE_current_handle as LHCLIENTDOC;
    return OLE_OK;
}

#[no_mangle]
pub unsafe extern "system" fn OleRenameClientDoc(
    hDoc: LHCLIENTDOC,
    newName: LPCSTR,
) -> OLESTATUS {
    FIXME!("(%ld,%s,...): stub\n",hDoc, newName);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleRevokeClientDoc(hServerDoc: LHCLIENTDOC) -> OLESTATUS {
    FIXME!("(%ld): stub\n",hServerDoc);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleCreateLinkFromClip(
    name: LPCSTR,
    olecli: LPOLECLIENT,
    hclientdoc: LHCLIENTDOC,
    xname: LPCSTR,
    lpoleob: *mut _LPOLEOBJECT,
    render: OLEOPT_RENDER,
    clipformat: OLECLIPFORMAT,
) -> OLESTATUS {
    FIXME!("(%s,%p,%08lx,%s,%p,%d,%ld): stub!\n", name,olecli,hclientdoc,xname,lpoleob,render,clipformat);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleQueryLinkFromClip(
    name: LPCSTR,
    render: OLEOPT_RENDER,
    clipformat: OLECLIPFORMAT,
) -> OLESTATUS {
    FIXME!("(%s,%d,%ld): stub!\n",name,render,clipformat);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleQueryCreateFromClip(
    name: LPCSTR,
    render: OLEOPT_RENDER,
    clipformat: OLECLIPFORMAT,
) -> OLESTATUS {
    FIXME!("(%s,%d,%ld): stub!\n",name,render,clipformat);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleIsDcMeta(hdc: HDC) -> BOOL {
    TRACE!("(%p)\n",hdc);
    return (GetObjectType(hdc as HGDIOBJ) == OBJ_METADC as DWORD) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn OleSetHostNames(
    oleob: _LPOLEOBJECT,
    name1: LPCSTR,
    name2: LPCSTR,
) -> OLESTATUS {
    FIXME!("(%p,%s,%s): stub\n",oleob,name1,name2);
    OLE_OK
}

#[no_mangle]
pub unsafe extern "system" fn OleQueryType(mut oleob: _LPOLEOBJECT, mut xlong: *mut LONG) -> OLESTATUS {
    WINE_FIXME!("(%p,%p): stub!\n", oleob, xlong);
    if oleob.is_null() {
        return 0x10;
    }
    WINE_TRACE!("Calling OLEOBJECT.QueryType (%p) (%p,%p)\n", (*(*oleob).lpvtbl).QueryType, oleob, xlong);
    return (*(*oleob).lpvtbl)
        .QueryType
        .unwrap_unchecked()(oleob, xlong as LPLONG);
}

#[no_mangle]
pub unsafe extern "system" fn OleCreateFromClip(
    name: LPCSTR,
    olecli: LPOLECLIENT,
    hclientdoc: LHCLIENTDOC,
    xname: LPCSTR,
    lpoleob: *mut _LPOLEOBJECT,
    render: OLEOPT_RENDER,
    clipformat: OLECLIPFORMAT,
) -> OLESTATUS {
    FIXME!("(%s,%p,%08lx,%s,%p,%d,%ld): stub!\n", name,olecli,hclientdoc,xname,lpoleob,render,clipformat);
    OLE_OK
}
