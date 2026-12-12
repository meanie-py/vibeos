use crate::prelude::*;
use core::ffi::c_void;


#[no_mangle]
pub unsafe extern "system" fn IServiceProvider_QueryService_Proxy(
    This: *mut IServiceProvider,
    guidService: *const GUID,
    riid: *const IID,
    ppvObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_TRACE!("(%p, %s, %s, %p)\n", This, debugstr_guid(guidService as *const _GUID), debugstr_guid(riid as *const _GUID), ppvObject);
    return IServiceProvider_RemoteQueryService_Proxy(
        This,
        guidService,
        riid,
        ppvObject as *mut *mut IUnknown,
    );
}

#[no_mangle]
pub unsafe extern "system" fn IServiceProvider_QueryService_Stub(
    This: *mut IServiceProvider,
    guidService: *const GUID,
    riid: *const IID,
    ppvObject: *mut *mut IUnknown,
) -> HRESULT {
    WINE_TRACE!("(%p, %s, %s, %p)\n", This, debugstr_guid(guidService as *const _GUID), debugstr_guid(riid as *const _GUID), ppvObject);
    return IServiceProvider_QueryService(
        This,
        guidService,
        riid,
        ppvObject as *mut *mut core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "system" fn ICatInformation_EnumClassesOfCategories_Proxy(
    This: *mut ICatInformation,
    cImplemented: ULONG,
    rgcatidImpl: *mut CATID,
    cRequired: ULONG,
    rgcatidReq: *mut CATID,
    ppenumClsid: *mut *mut IEnumCLSID,
) -> HRESULT {
    WINE_TRACE!("(%p)\n", This);
    return ICatInformation_RemoteEnumClassesOfCategories_Proxy(
        This,
        cImplemented,
        rgcatidImpl,
        cRequired,
        rgcatidReq,
        ppenumClsid,
    );
}

#[no_mangle]
pub unsafe extern "system" fn ICatInformation_EnumClassesOfCategories_Stub(
    This: *mut ICatInformation,
    cImplemented: ULONG,
    rgcatidImpl: *mut CATID,
    cRequired: ULONG,
    rgcatidReq: *mut CATID,
    ppenumClsid: *mut *mut IEnumCLSID,
) -> HRESULT {
    WINE_TRACE!("(%p)\n", This);
    return ICatInformation_EnumClassesOfCategories(
        This,
        cImplemented,
        rgcatidImpl,
        cRequired,
        rgcatidReq,
        ppenumClsid,
    );
}
#[no_mangle]
pub unsafe extern "system" fn ICatInformation_IsClassOfCategories_Proxy(
    This: *mut ICatInformation,
    rclsid: REFCLSID,
    cImplemented: ULONG,
    rgcatidImpl: *mut CATID,
    cRequired: ULONG,
    rgcatidReq: *mut CATID,
) -> HRESULT {
    WINE_TRACE!("(%p)\n", This);
    return ICatInformation_RemoteIsClassOfCategories_Proxy(
        This,
        rclsid,
        cImplemented,
        rgcatidImpl,
        cRequired,
        rgcatidReq,
    );
}

#[no_mangle]
pub unsafe extern "system" fn ICatInformation_IsClassOfCategories_Stub(
    This: *mut ICatInformation,
    rclsid: REFCLSID,
    cImplemented: ULONG,
    rgcatidImpl: *mut CATID,
    cRequired: ULONG,
    rgcatidReq: *mut CATID,
) -> HRESULT {
    WINE_TRACE!("(%p)\n", This);
    return ICatInformation_IsClassOfCategories(
        This,
        rclsid,
        cImplemented,
        rgcatidImpl,
        cRequired,
        rgcatidReq,
    );
}

#[no_mangle]
pub unsafe extern "system" fn IPrint_Print_Proxy(
    This: *mut IPrint,
    grfFlags: DWORD,
    pptd: *mut *mut DVTARGETDEVICE,
    ppPageSet: *mut *mut PAGESET,
    pstgmOptions: *mut STGMEDIUM,
    pcallback: *mut IContinueCallback,
    nFirstPage: LONG,
    pcPagesPrinted: *mut LONG,
    pnLastPage: *mut LONG,
) -> HRESULT {
    TRACE!("(%p)\n", This);
    return IPrint_RemotePrint_Proxy(
        This,
        grfFlags,
        pptd,
        ppPageSet,
        pstgmOptions as *mut RemSTGMEDIUM,
        pcallback,
        nFirstPage,
        pcPagesPrinted,
        pnLastPage,
    );
}

#[no_mangle]
pub unsafe extern "system" fn IPrint_Print_Stub(
    This: *mut IPrint,
    grfFlags: DWORD,
    pptd: *mut *mut DVTARGETDEVICE,
    ppPageSet: *mut *mut PAGESET,
    pstgmOptions: *mut RemSTGMEDIUM,
    pcallback: *mut IContinueCallback,
    nFirstPage: LONG,
    pcPagesPrinted: *mut LONG,
    pnLastPage: *mut LONG,
) -> HRESULT {
    TRACE!("(%p)\n", This);
    return IPrint_Print(
        This,
        grfFlags,
        pptd,
        ppPageSet,
        pstgmOptions as *mut STGMEDIUM,
        pcallback,
        nFirstPage,
        pcPagesPrinted,
        pnLastPage,
    );
}

#[no_mangle]
pub unsafe extern "system" fn IEnumOleDocumentViews_Next_Proxy(
    This: *mut IEnumOleDocumentViews,
    cViews: ULONG,
    rgpView: *mut *mut IOleDocumentView,
    pcFetched: *mut ULONG,
) -> HRESULT {
    TRACE!("(%p)\n", This);
    IEnumOleDocumentViews_RemoteNext_Proxy(This, cViews, rgpView, pcFetched)
}

#[no_mangle]
pub unsafe extern "system" fn IEnumOleDocumentViews_Next_Stub(
    This: *mut IEnumOleDocumentViews,
    cViews: ULONG,
    rgpView: *mut *mut IOleDocumentView,
    pcFetched: *mut ULONG,
) -> HRESULT {
    TRACE!("(%p)\n", This);
    IEnumOleDocumentViews_Next(This, cViews, rgpView, pcFetched)
}
#[no_mangle]
pub unsafe extern "system" fn IEnumShellItems_Next_Proxy(
    mut This: *mut IEnumShellItems,
    mut celt: ULONG,
    mut rgelt: *mut *mut IShellItem,
    mut pceltFetched: *mut ULONG,
) -> HRESULT {
    let mut fetched: ULONG = 0;
    WINE_TRACE!("(%p)->(%ld, %p, %p)\n", This, celt, rgelt, pceltFetched);
    if pceltFetched.is_null() {
        pceltFetched = &raw mut fetched;
    }
    return IEnumShellItems_RemoteNext_Proxy(This, celt, rgelt, pceltFetched);
}
#[no_mangle]
pub unsafe extern "system" fn IEnumShellItems_Next_Stub(
    This: *mut IEnumShellItems,
    celt: ULONG,
    rgelt: *mut *mut IShellItem,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let mut hr: HRESULT;
    WINE_TRACE!("(%p)->(%ld, %p, %p)\n", This, celt, rgelt, pceltFetched);
    *pceltFetched = 0;
    hr = IEnumShellItems_Next(This, celt, rgelt, pceltFetched);
    if hr == S_OK {
        *pceltFetched = celt;
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn IEnumExplorerCommand_Next_Proxy(
    mut This: *mut IEnumExplorerCommand,
    mut celt: ULONG,
    mut pUICommand: *mut *mut IExplorerCommand,
    mut pceltFetched: *mut ULONG,
) -> HRESULT {
    let mut fetched: ULONG = 0;
    TRACE!("(%p)->(%d, %p, %p)\n", This, celt, pUICommand, pceltFetched);
    if pceltFetched.is_null() {
        pceltFetched = &raw mut fetched;
    }
    return IEnumExplorerCommand_RemoteNext_Proxy(This, celt, pUICommand, pceltFetched);
}
#[no_mangle]
pub unsafe extern "system" fn IEnumExplorerCommand_Next_Stub(
    This: *mut IEnumExplorerCommand,
    celt: ULONG,
    pUICommand: *mut *mut IExplorerCommand,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let mut hr: HRESULT;
    TRACE!("(%p)->(%d, %p, %p)\n", This, celt, pUICommand, pceltFetched);
    *pceltFetched = 0;
    hr = IEnumExplorerCommand_Next(This, celt, pUICommand, pceltFetched);
    if hr == S_OK {
        *pceltFetched = celt;
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn IModalWindow_Show_Proxy(
    This: *mut IModalWindow,
    hwndOwner: HWND,
) -> HRESULT {
    TRACE!("(%p)->(%p)\n", This, hwndOwner);
    IModalWindow_RemoteShow_Proxy(This, hwndOwner)
}

#[no_mangle]
pub unsafe extern "system" fn IModalWindow_Show_Stub(
    This: *mut IModalWindow,
    hwndOwner: HWND,
) -> HRESULT {
    TRACE!("(%p)->(%p)\n", This, hwndOwner);
    IModalWindow_Show(This, hwndOwner)
}

#[no_mangle]
pub unsafe extern "system" fn IFolderView2_GetGroupBy_Stub(
    This: *mut IFolderView2,
    pkey: *mut PROPERTYKEY,
    ascending: *mut BOOL,
) -> HRESULT {
    TRACE!("(%p)->(%p %p)\n", This, pkey, ascending);
    IFolderView2_GetGroupBy(This, pkey, ascending)
}

#[no_mangle]
pub unsafe extern "system" fn IFolderView2_GetGroupBy_Proxy(
    This: *mut IFolderView2,
    pkey: *mut PROPERTYKEY,
    ascending: *mut BOOL,
) -> HRESULT {
    TRACE!("(%p)->(%p %p)\n", This, pkey, ascending);
    IFolderView2_RemoteGetGroupBy_Proxy(This, pkey, ascending)
}

#[no_mangle]
pub unsafe extern "system" fn IParentAndItem_GetParentAndItem_Stub(
    This: *mut IParentAndItem,
    parent: *mut PIDLIST_ABSOLUTE,
    folder: *mut *mut IShellFolder,
    child: *mut PITEMID_CHILD,
) -> HRESULT {
    TRACE!("(%p)->(%p %p %p)\n", This, parent, folder, child);
    IParentAndItem_GetParentAndItem(This, parent, folder, child)
}

#[no_mangle]
pub unsafe extern "system" fn IParentAndItem_GetParentAndItem_Proxy(
    This: *mut IParentAndItem,
    parent: *mut PIDLIST_ABSOLUTE,
    folder: *mut *mut IShellFolder,
    child: *mut PITEMID_CHILD,
) -> HRESULT {
    TRACE!("(%p)->(%p %p %p)\n", This, parent, folder, child);
    IParentAndItem_RemoteGetParentAndItem_Proxy(This, parent, folder, child)
}
