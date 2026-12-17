use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _update_downloader {
    pub IUpdateDownloader_iface: IUpdateDownloader,
    pub refs: LONG,
}

pub type update_downloader = _update_downloader;


unsafe extern "C" fn impl_from_IUpdateDownloader(mut iface: *mut IUpdateDownloader) -> *mut update_downloader {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(update_downloader, IUpdateDownloader_iface)) as *mut update_downloader;
}

unsafe extern "system" fn update_downloader_AddRef(iface: *mut IUpdateDownloader) -> ULONG {
    let update_downloader: *mut update_downloader = impl_from_IUpdateDownloader(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*update_downloader).refs)) as ULONG;
}

unsafe extern "system" fn update_downloader_Release(iface: *mut IUpdateDownloader) -> ULONG {
    let update_downloader: *mut update_downloader = impl_from_IUpdateDownloader(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*update_downloader).refs));
    if refs == 0 {
        HeapFree(GetProcessHeap(), 0, update_downloader as LPVOID);
    }
    return refs as ULONG;
}

unsafe extern "system" fn update_downloader_QueryInterface(
    iface: *mut IUpdateDownloader,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut update_downloader = impl_from_IUpdateDownloader(iface);
    TRACE!(
        "%p %s %p\n",
        This,
        debugstr_guid(riid as *const GUID),
        ppvObject
    );

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUpdateDownloader))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        FIXME!(
            "interface %s not implemented\n",
            debugstr_guid(riid as *const GUID)
        );
        return E_NOINTERFACE;
    }
    IUpdateDownloader_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn update_downloader_GetTypeInfoCount(
    iface: *mut IUpdateDownloader,
    pctinfo: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_GetTypeInfo(
    iface: *mut IUpdateDownloader,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_GetIDsOfNames(
    iface: *mut IUpdateDownloader,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_Invoke(
    iface: *mut IUpdateDownloader,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_get_IsForced(
    This: *mut IUpdateDownloader,
    retval: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_put_IsForced(
    This: *mut IUpdateDownloader,
    value: VARIANT_BOOL,
) -> HRESULT {
    FIXME!("%p, %d\n", This, value);
    S_OK
}
unsafe extern "system" fn update_downloader_get_ClientApplicationID(
    This: *mut IUpdateDownloader,
    retval: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_put_ClientApplicationID(
    This: *mut IUpdateDownloader,
    value: BSTR,
) -> HRESULT {
    FIXME!("%p, %s\n", This, debugstr_w(value));
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_get_Priority(
    This: *mut IUpdateDownloader,
    retval: *mut DownloadPriority,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_put_Priority(
    This: *mut IUpdateDownloader,
    value: DownloadPriority,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_get_Updates(
    This: *mut IUpdateDownloader,
    retval: *mut *mut IUpdateCollection,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_put_Updates(
    This: *mut IUpdateDownloader,
    value: *mut IUpdateCollection,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_BeginDownload(
    This: *mut IUpdateDownloader,
    onProgressChanged: *mut IUnknown,
    onCompleted: *mut IUnknown,
    state: VARIANT,
    retval: *mut *mut IDownloadJob,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_Download(
    This: *mut IUpdateDownloader,
    retval: *mut *mut IDownloadResult,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_downloader_EndDownload(
    This: *mut IUpdateDownloader,
    value: *mut IDownloadJob,
    retval: *mut *mut IDownloadResult,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn UpdateDownloader_create(ppObj: *mut LPVOID) -> HRESULT {
    let mut downloader: *mut update_downloader = core::ptr::null_mut::<update_downloader>();
    TRACE!("(%p)\n", ppObj);
    downloader = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<update_downloader>() as SIZE_T,
    ) as *mut update_downloader;
    if downloader.is_null() {
        return E_OUTOFMEMORY;
    }
    (*downloader).IUpdateDownloader_iface.lpVtbl =
        &raw const update_downloader_vtbl as *const IUpdateDownloaderVtbl;
    (*downloader).refs = 1;
    *ppObj = &raw mut (*downloader).IUpdateDownloader_iface as LPVOID;
    TRACE!("returning iface %p\n", *ppObj);
    return S_OK;
}

// COM vtable tables — generated from downloader.c by vtbl_gen.py
/// downloader.c:229 `static const IUpdateDownloaderVtbl update_downloader_vtbl`  (slot order: rust:types_amd64.rs)
pub static update_downloader_vtbl: IUpdateDownloaderVtbl = IUpdateDownloaderVtbl {
    QueryInterface: Some(update_downloader_QueryInterface),
    AddRef: Some(update_downloader_AddRef),
    Release: Some(update_downloader_Release),
    GetTypeInfoCount: Some(update_downloader_GetTypeInfoCount),
    GetTypeInfo: Some(update_downloader_GetTypeInfo),
    GetIDsOfNames: Some(update_downloader_GetIDsOfNames),
    Invoke: Some(update_downloader_Invoke),
    get_ClientApplicationID: Some(update_downloader_get_ClientApplicationID),
    put_ClientApplicationID: Some(update_downloader_put_ClientApplicationID),
    get_IsForced: Some(update_downloader_get_IsForced),
    put_IsForced: Some(update_downloader_put_IsForced),
    get_Priority: Some(update_downloader_get_Priority),
    put_Priority: Some(update_downloader_put_Priority),
    get_Updates: Some(update_downloader_get_Updates),
    put_Updates: Some(update_downloader_put_Updates),
    BeginDownload: Some(update_downloader_BeginDownload),
    Download: Some(update_downloader_Download),
    EndDownload: Some(update_downloader_EndDownload),
};
