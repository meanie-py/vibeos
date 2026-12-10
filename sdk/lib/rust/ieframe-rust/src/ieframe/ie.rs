use crate::ieframe::dochost::DocHost_Release;
use crate::ieframe::navigate::HlinkFrame_QI;
use crate::ieframe::dochost::deactivate_document;
use crate::ieframe::navigate::get_location_url;
use crate::ieframe::navigate::go_back;
use crate::ieframe::navigate::go_forward;
use crate::ieframe::navigate::go_home;
use crate::ieframe::navigate::navigate_url;
use crate::ieframe::dochost::refresh_document;
use crate::ieframe::iexplore::released_obj;
use crate::ieframe::iexplore::update_ie_statustext;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

unsafe extern "C" fn impl_from_IWebBrowser2(iface: *mut IWebBrowser2) -> *mut InternetExplorer {
    CONTAINING_RECORD!(iface, InternetExplorer, IWebBrowser2_iface)
}

unsafe extern "system" fn InternetExplorer_QueryInterface(iface: *mut IWebBrowser2, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&raw const IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as LPVOID;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as LPVOID;
    } else if IsEqualGUID(&raw const IID_IWebBrowser, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as LPVOID;
    } else if IsEqualGUID(&raw const IID_IWebBrowserApp, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as LPVOID;
    } else if IsEqualGUID(&raw const IID_IWebBrowser2, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as LPVOID;
    } else if IsEqualGUID(&raw const IID_IConnectionPointContainer, riid) {
        *ppv = &raw mut (*This).doc_host.cps.IConnectionPointContainer_iface as LPVOID;
    } else if IsEqualGUID(&raw const IID_IExternalConnection, riid) {
        *ppv = &raw mut (*This).IExternalConnection_iface as LPVOID;
    } else if IsEqualGUID(&raw const IID_IServiceProvider, riid) {
        *ppv = &raw mut (*This).IServiceProvider_iface as LPVOID;
    } else if HlinkFrame_QI(&raw mut (*This).hlink_frame, riid, ppv) {
        return S_OK;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WARN!(
        "(%p)->(%s %p) interface not supported\n",
        This,
        debugstr_guid(riid),
        ppv
    );
    return E_NOINTERFACE;
}

unsafe extern "system" fn InternetExplorer_AddRef(iface: *mut IWebBrowser2) -> ULONG {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if (*__wine_dbch___default).flags as i32
        & ((1 as i32) << (__WINE_DBCL_TRACE as i32))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/ie.c\0".as_ptr() as *const i8,
            b"InternetExplorer_AddRef\0".as_ptr() as *const i8,
            77 as i32,
            b"(%p) ref=%ld\n\0".as_ptr() as *const i8,
            This,
            ref_,
        );
    }
    return ref_ as ULONG;
}

unsafe extern "system" fn InternetExplorer_Release(iface: *mut IWebBrowser2) -> ULONG {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    let ref_: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as LONG;

    if ref_ == 0 {
        deactivate_document(&raw mut (*This).doc_host);
        DocHost_Release(&raw mut (*This).doc_host);

        if !(*This).frame_hwnd.is_null() {
            DestroyWindow((*This).frame_hwnd);
        }
        list_remove(&raw mut (*This).entry);
        free(This as *mut core::ffi::c_void);

        released_obj();
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn InternetExplorer_GetTypeInfoCount(iface: *mut IWebBrowser2, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn InternetExplorer_GetTypeInfo(
    iface: *mut IWebBrowser2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut LPTYPEINFO,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hres: HRESULT;

    hres = get_typeinfo(IWebBrowser2_tid, core::ptr::addr_of_mut!(typeinfo));
    if ((hres) < 0) {
        return hres;
    }

    ITypeInfo_AddRef(typeinfo);
    *ppTInfo = typeinfo;
    return S_OK;
}

unsafe extern "system" fn InternetExplorer_GetIDsOfNames(iface: *mut IWebBrowser2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_typeinfo(IWebBrowser2_tid, &raw mut typeinfo);
    if (hres < 0) {
        return hres;
    }

    return ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
}

unsafe extern "system" fn InternetExplorer_Invoke(iface: *mut IWebBrowser2, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_typeinfo(IWebBrowser2_tid, &mut typeinfo);
    if ((hres) < 0) {
        return hres;
    }

    return ITypeInfo_Invoke(typeinfo, core::ptr::addr_of_mut!((*This).IWebBrowser2_iface) as *mut _, dispIdMember, wFlags, pDispParams,
            pVarResult, pExepInfo, puArgErr);
}

unsafe extern "system" fn InternetExplorer_GoBack(iface: *mut IWebBrowser2) -> HRESULT {
    let mut This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return go_back(core::ptr::addr_of_mut!((*This).doc_host));
}

unsafe extern "system" fn InternetExplorer_GoForward(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return go_forward(core::ptr::addr_of_mut!((*This).doc_host));
}

unsafe extern "system" fn InternetExplorer_GoHome(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return go_home(core::ptr::addr_of_mut!((*This).doc_host));
}

unsafe extern "system" fn InternetExplorer_GoSearch(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_Navigate(
    iface: *mut IWebBrowser2,
    szUrl: BSTR,
    Flags: *mut VARIANT,
    TargetFrameName: *mut VARIANT,
    PostData: *mut VARIANT,
    Headers: *mut VARIANT,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    return navigate_url(
        core::ptr::addr_of_mut!((*This).doc_host),
        szUrl,
        Flags,
        TargetFrameName,
        PostData,
        Headers,
    );
}
unsafe extern "system" fn InternetExplorer_Refresh(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    return refresh_document(core::ptr::addr_of_mut!((*This).doc_host), core::ptr::null_mut());
}

unsafe extern "system" fn InternetExplorer_Refresh2(iface: *mut IWebBrowser2, Level: *mut VARIANT) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    return refresh_document(&raw mut (*This).doc_host, Level);
}
unsafe extern "system" fn InternetExplorer_Stop(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn InternetExplorer_get_Application(iface: *mut IWebBrowser2, ppDisp: *mut *mut IDispatch) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, ppDisp);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_Parent(
    iface: *mut IWebBrowser2,
    ppDisp: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, ppDisp);
    return E_NOTIMPL;
}
unsafe extern "system" fn InternetExplorer_get_Container(iface: *mut IWebBrowser2, ppDisp: *mut *mut IDispatch) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    FIXME!("({:p})->({:p})\n", This, ppDisp);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_Document(
    iface: *mut IWebBrowser2,
    ppDisp: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_TopLevelContainer(iface: *mut IWebBrowser2, pBool: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    let _ = pBool;
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_get_Type(iface: *mut IWebBrowser2, Type: *mut BSTR) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, Type);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_get_Left(iface: *mut IWebBrowser2, pl: *mut LONG) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("({:p})->({:p})\n", This, pl);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_put_Left(iface: *mut IWebBrowser2, Left: LONG) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    ERR!("(%p)->(%ld)\n", This, Left);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_get_Top(iface: *mut IWebBrowser2, pl: *mut LONG) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_put_Top(iface: *mut IWebBrowser2, Top: LONG) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%ld)\n", This, Top);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_Width(iface: *mut IWebBrowser2, pl: *mut LONG) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_put_Width(iface: *mut IWebBrowser2, Width: LONG) -> HRESULT {
    let mut This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%ld)\n", This, Width);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_Height(iface: *mut IWebBrowser2, pl: *mut LONG) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_put_Height(iface: *mut IWebBrowser2, Height: LONG) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%ld)\n", This, Height);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_LocationName(iface: *mut IWebBrowser2, LocationName: *mut BSTR) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, LocationName);
    return E_NOTIMPL;
}
unsafe extern "system" fn InternetExplorer_get_LocationURL(
    iface: *mut IWebBrowser2,
    LocationURL: *mut BSTR,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    return get_location_url(core::ptr::addr_of_mut!((*This).doc_host), LocationURL);
}
unsafe extern "system" fn InternetExplorer_get_Busy(iface: *mut IWebBrowser2, pBool: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    *pBool = (*This).doc_host.busy;
    return S_OK;
}

unsafe extern "system" fn InternetExplorer_Quit(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_ClientToWindow(iface: *mut IWebBrowser2, pcx: *mut i32, pcy: *mut i32) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn InternetExplorer_PutProperty(iface: *mut IWebBrowser2, szProperty: BSTR, vtValue: VARIANT) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_GetProperty(iface: *mut IWebBrowser2, szProperty: BSTR, pvtValue: *mut VARIANT) -> HRESULT {
    let mut This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/ie.c\0" as *const u8 as *const i8,
            b"InternetExplorer_GetProperty\0" as *const u8 as *const i8,
            382i32,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const i8,
            This,
            impl_from_IWebBrowser2(szProperty as *const WCHAR),
            pvtValue,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_Name(iface: *mut IWebBrowser2, Name: *mut BSTR) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        DPRINT1!(
            "(%p)->(%p)\n",
            This,
            Name,
        );
    }
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_get_HWND(iface: *mut IWebBrowser2, pHWND: *mut SHANDLE_PTR) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    *pHWND = (*This).frame_hwnd as SHANDLE_PTR;
    return S_OK;
}

unsafe extern "system" fn InternetExplorer_get_FullName(
    iface: *mut IWebBrowser2,
    FullName: *mut BSTR,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, FullName);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_Path(iface: *mut IWebBrowser2, Path: *mut BSTR) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    FIXME!("({:p})->({:p})\n", This, Path);
    return E_NOTIMPL;
}
unsafe extern "system" fn InternetExplorer_get_Visible(iface: *mut IWebBrowser2, pBool: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    *pBool = if IsWindowVisible((*This).frame_hwnd) != 0 { VARIANT_TRUE } else { VARIANT_FALSE } as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "system" fn InternetExplorer_put_Visible(iface: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    ShowWindow((*This).frame_hwnd, if Value != 0 { SW_SHOW } else { SW_HIDE });

    return S_OK;
}
unsafe extern "system" fn InternetExplorer_get_StatusBar(iface: *mut IWebBrowser2, pBool: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, pBool);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_put_StatusBar(iface: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%x)\n", This, Value as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_StatusText(
    iface: *mut IWebBrowser2,
    StatusText: *mut BSTR,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        DPRINT1!(
            "(%p)->(%p)\n",
            This,
            StatusText
        );
    }
    E_NOTIMPL
}
unsafe extern "system" fn InternetExplorer_put_StatusText(iface: *mut IWebBrowser2, StatusText: BSTR) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    return update_ie_statustext(This, StatusText);
}
unsafe extern "system" fn InternetExplorer_get_ToolBar(iface: *mut IWebBrowser2, Value: *mut i32) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_put_ToolBar(iface: *mut IWebBrowser2, Value: i32) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%d)\n", This, Value);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_MenuBar(iface: *mut IWebBrowser2, Value: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, Value);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_put_MenuBar(iface: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    let mut menu: HMENU = core::ptr::null_mut();

    if Value != 0 {
        menu = (*This).menu;
    }

    if SetMenu((*This).frame_hwnd, menu) == 0 {
        return HRESULT_FROM_WIN32(GetLastError());
    }

    return S_OK;
}

unsafe extern "system" fn InternetExplorer_get_FullScreen(
    iface: *mut IWebBrowser2,
    pbFullScreen: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        DPRINT1!(
            "(%p)->(%p)\n",
            This,
            pbFullScreen
        );
    }
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_put_FullScreen(iface: *mut IWebBrowser2, bFullScreen: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%x)\n", This, bFullScreen as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_Navigate2(iface: *mut IWebBrowser2, URL: *mut VARIANT, Flags: *mut VARIANT, TargetFrameName: *mut VARIANT, PostData: *mut VARIANT, Headers: *mut VARIANT) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);

    if !URL {
        return S_OK;
    }

    if V_VT(URL) != VT_BSTR {
        return E_INVALIDARG;
    }

    return navigate_url(&raw mut (*This).doc_host, V_BSTR(URL), Flags, TargetFrameName, PostData, Headers);
}
unsafe extern "system" fn InternetExplorer_QueryStatusWB(iface: *mut IWebBrowser2, cmdID: OLECMDID, pcmdf: *mut OLECMDF) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_ExecWB(iface: *mut IWebBrowser2, cmdID: OLECMDID, cmdexecopt: OLECMDEXECOPT, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/ie.c\0".as_ptr() as *const i8,
            b"InternetExplorer_ExecWB\0".as_ptr() as *const i8,
            548i32,
            b"(%p)->(%d %d %s %p)\n\0".as_ptr() as *const i8,
            This,
            cmdID as u32,
            cmdexecopt as u32,
            impl_from_IWebBrowser2(pvaIn),
            pvaOut,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_ShowBrowserBar(iface: *mut IWebBrowser2, pvaClsid: *mut VARIANT, pvarShow: *mut VARIANT, pvarSize: *mut VARIANT) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_get_ReadyState(iface: *mut IWebBrowser2, lpReadyState: *mut READYSTATE) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, lpReadyState);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_get_Offline(iface: *mut IWebBrowser2, pbOffline: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, pbOffline);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_put_Offline(
    iface: *mut IWebBrowser2,
    bOffline: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/ie.c\0" as *const u8
                as *const i8,
            b"InternetExplorer_put_Offline\0" as *const u8 as *const i8,
            578i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const i8,
            This,
            bOffline as i32,
        );
    }
    E_NOTIMPL
}
unsafe extern "system" fn InternetExplorer_get_Silent(
    iface: *mut IWebBrowser2,
    pbSilent: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, pbSilent);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_put_Silent(
    iface: *mut IWebBrowser2,
    bSilent: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/ie.c\0" as *const u8
                as *const i8,
            b"InternetExplorer_put_Silent\0" as *const u8 as *const i8,
            592i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const i8,
            This,
            bSilent as i32,
        );
    }
    E_NOTIMPL
}
unsafe extern "system" fn InternetExplorer_get_RegisterAsBrowser(
    iface: *mut IWebBrowser2,
    pbRegister: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn InternetExplorer_put_RegisterAsBrowser(iface: *mut IWebBrowser2, bRegister: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/ie.c\0" as *const u8 as *const i8,
            b"InternetExplorer_put_RegisterAsBrowser\0" as *const u8 as *const i8,
            608 as i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const i8,
            This,
            bRegister as i32,
        );
    }
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_get_RegisterAsDropTarget(iface: *mut IWebBrowser2, pbRegister: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, pbRegister);
    return E_NOTIMPL;
}
unsafe extern "system" fn InternetExplorer_put_RegisterAsDropTarget(iface: *mut IWebBrowser2, bRegister: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_TheaterMode(iface: *mut IWebBrowser2, pbRegister: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, pbRegister);
    return E_NOTIMPL;
}
unsafe extern "system" fn InternetExplorer_put_TheaterMode(iface: *mut IWebBrowser2, bRegister: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_AddressBar(iface: *mut IWebBrowser2, Value: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, Value);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_put_AddressBar(iface: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%x)\n", This, Value as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetExplorer_get_Resizable(iface: *mut IWebBrowser2, Value: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    DPRINT1!("(%p)->(%p)\n", This, Value);
    E_NOTIMPL
}

unsafe extern "system" fn InternetExplorer_put_Resizable(iface: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IWebBrowser2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/ie.c\0".as_ptr() as *const i8,
            b"InternetExplorer_put_Resizable\0".as_ptr() as *const i8,
            666i32,
            b"(%p)->(%x)\n\0".as_ptr() as *const i8,
            This,
            Value as i32,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IExternalConnection(iface: *mut IExternalConnection) -> *mut InternetExplorer {
    return CONTAINING_RECORD!(iface, InternetExplorer, IExternalConnection_iface);
}
#[no_mangle]
pub unsafe extern "C" fn release_extern_ref(This: *mut InternetExplorer, last_closes: BOOL) -> DWORD {
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).extern_ref) as *mut LONG) as LONG;

    if ref_ != 0 {
        return ref_ as DWORD;
    }

    if last_closes == 0 {
        WARN!("Last external connection released with FALSE last_closes.\n");
        return ref_ as DWORD;
    }

    deactivate_document(core::ptr::addr_of_mut!((*This).doc_host));
    return ref_ as DWORD;
}

unsafe extern "system" fn ExternalConnection_QueryInterface(iface: *mut IExternalConnection, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut InternetExplorer = impl_from_IExternalConnection(iface);
    return IWebBrowser2_QueryInterface(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface), riid, ppv);
}

unsafe extern "system" fn ExternalConnection_AddRef(iface: *mut IExternalConnection) -> ULONG {
    let This: *mut InternetExplorer = impl_from_IExternalConnection(iface);
    return IWebBrowser2_AddRef(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface));
}

unsafe extern "system" fn ExternalConnection_Release(iface: *mut IExternalConnection) -> ULONG {
    let This: *mut InternetExplorer = impl_from_IExternalConnection(iface);
    return IWebBrowser2_Release(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface));
}

unsafe extern "system" fn ExternalConnection_AddConnection(iface: *mut IExternalConnection, extconn: DWORD, reserved: DWORD) -> DWORD {
    let This: *mut InternetExplorer = impl_from_IExternalConnection(iface);

    if extconn != EXTCONN_STRONG {
        return 0;
    }

    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).extern_ref));
}

unsafe extern "system" fn ExternalConnection_ReleaseConnection(iface: *mut IExternalConnection, extconn: DWORD, reserved: DWORD, fLastReleaseCloses: BOOL) -> DWORD {
    let This: *mut InternetExplorer = impl_from_IExternalConnection(iface);

    if extconn != EXTCONN_STRONG {
        return 0;
    }

    return release_extern_ref(This, fLastReleaseCloses);
}

unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut InternetExplorer {
    return CONTAINING_RECORD!(iface, InternetExplorer, IServiceProvider_iface);
}
unsafe extern "system" fn IEServiceProvider_QueryInterface(
    iface: *mut IServiceProvider,
    riid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IServiceProvider(iface);
    return IWebBrowser2_QueryInterface(
        core::ptr::addr_of_mut!((*This).IWebBrowser2_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn IEServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut InternetExplorer = impl_from_IServiceProvider(iface);
    return IWebBrowser2_AddRef(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface));
}
unsafe extern "system" fn IEServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut InternetExplorer = impl_from_IServiceProvider(iface);
    return IWebBrowser2_Release(core::ptr::addr_of_mut!((*This).IWebBrowser2_iface));
}
unsafe extern "system" fn IEServiceProvider_QueryService(
    iface: *mut IServiceProvider,
    guidService: REFGUID,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut InternetExplorer = impl_from_IServiceProvider(iface);

    if IsEqualGUID(&raw const SID_SHTMLWindow, riid) {
        return IHTMLWindow2_QueryInterface(
            core::ptr::addr_of_mut!((*This).doc_host.html_window.IHTMLWindow2_iface),
            riid,
            ppv,
        );
    }

    *ppv = core::ptr::null_mut();
    E_NOINTERFACE
}
#[no_mangle]
pub unsafe extern "C" fn InternetExplorer_WebBrowser_Init(This: *mut InternetExplorer) {
    (*This).IWebBrowser2_iface.lpVtbl = &raw const InternetExplorerVtbl;
    (*This).IExternalConnection_iface.lpVtbl = &raw const ExternalConnectionVtbl;
    (*This).IServiceProvider_iface.lpVtbl = &raw const ServiceProviderVtbl;
}

#[no_mangle]
pub unsafe extern "system" fn IERefreshElevationPolicy() -> HRESULT {
    // FIXME("(): stub\n");
    S_OK
}

// COM vtable tables — generated from ie.c by vtbl_gen.py
/// ie.c:670 `static const IWebBrowser2Vtbl InternetExplorerVtbl`  (slot order: rust:types_amd64.rs)
pub static InternetExplorerVtbl: IWebBrowser2Vtbl = IWebBrowser2Vtbl {
    QueryInterface: Some(InternetExplorer_QueryInterface),
    AddRef: Some(InternetExplorer_AddRef),
    Release: Some(InternetExplorer_Release),
    GetTypeInfoCount: Some(InternetExplorer_GetTypeInfoCount),
    GetTypeInfo: Some(InternetExplorer_GetTypeInfo),
    GetIDsOfNames: Some(InternetExplorer_GetIDsOfNames),
    Invoke: Some(InternetExplorer_Invoke),
    GoBack: Some(InternetExplorer_GoBack),
    GoForward: Some(InternetExplorer_GoForward),
    GoHome: Some(InternetExplorer_GoHome),
    GoSearch: Some(InternetExplorer_GoSearch),
    Navigate: Some(InternetExplorer_Navigate),
    Refresh: Some(InternetExplorer_Refresh),
    Refresh2: Some(InternetExplorer_Refresh2),
    Stop: Some(InternetExplorer_Stop),
    get_Application: Some(InternetExplorer_get_Application),
    get_Parent: Some(InternetExplorer_get_Parent),
    get_Container: Some(InternetExplorer_get_Container),
    get_Document: Some(InternetExplorer_get_Document),
    get_TopLevelContainer: Some(InternetExplorer_get_TopLevelContainer),
    get_Type: Some(InternetExplorer_get_Type),
    get_Left: Some(InternetExplorer_get_Left),
    put_Left: Some(InternetExplorer_put_Left),
    get_Top: Some(InternetExplorer_get_Top),
    put_Top: Some(InternetExplorer_put_Top),
    get_Width: Some(InternetExplorer_get_Width),
    put_Width: Some(InternetExplorer_put_Width),
    get_Height: Some(InternetExplorer_get_Height),
    put_Height: Some(InternetExplorer_put_Height),
    get_LocationName: Some(InternetExplorer_get_LocationName),
    get_LocationURL: Some(InternetExplorer_get_LocationURL),
    get_Busy: Some(InternetExplorer_get_Busy),
    Quit: Some(InternetExplorer_Quit),
    ClientToWindow: Some(InternetExplorer_ClientToWindow),
    PutProperty: Some(InternetExplorer_PutProperty),
    GetProperty: Some(InternetExplorer_GetProperty),
    get_Name: Some(InternetExplorer_get_Name),
    get_HWND: Some(InternetExplorer_get_HWND),
    get_FullName: Some(InternetExplorer_get_FullName),
    get_Path: Some(InternetExplorer_get_Path),
    get_Visible: Some(InternetExplorer_get_Visible),
    put_Visible: Some(InternetExplorer_put_Visible),
    get_StatusBar: Some(InternetExplorer_get_StatusBar),
    put_StatusBar: Some(InternetExplorer_put_StatusBar),
    get_StatusText: Some(InternetExplorer_get_StatusText),
    put_StatusText: Some(InternetExplorer_put_StatusText),
    get_ToolBar: Some(InternetExplorer_get_ToolBar),
    put_ToolBar: Some(InternetExplorer_put_ToolBar),
    get_MenuBar: Some(InternetExplorer_get_MenuBar),
    put_MenuBar: Some(InternetExplorer_put_MenuBar),
    get_FullScreen: Some(InternetExplorer_get_FullScreen),
    put_FullScreen: Some(InternetExplorer_put_FullScreen),
    Navigate2: Some(InternetExplorer_Navigate2),
    QueryStatusWB: Some(InternetExplorer_QueryStatusWB),
    ExecWB: Some(InternetExplorer_ExecWB),
    ShowBrowserBar: Some(InternetExplorer_ShowBrowserBar),
    get_ReadyState: Some(InternetExplorer_get_ReadyState),
    get_Offline: Some(InternetExplorer_get_Offline),
    put_Offline: Some(InternetExplorer_put_Offline),
    get_Silent: Some(InternetExplorer_get_Silent),
    put_Silent: Some(InternetExplorer_put_Silent),
    get_RegisterAsBrowser: Some(InternetExplorer_get_RegisterAsBrowser),
    put_RegisterAsBrowser: Some(InternetExplorer_put_RegisterAsBrowser),
    get_RegisterAsDropTarget: Some(InternetExplorer_get_RegisterAsDropTarget),
    put_RegisterAsDropTarget: Some(InternetExplorer_put_RegisterAsDropTarget),
    get_TheaterMode: Some(InternetExplorer_get_TheaterMode),
    put_TheaterMode: Some(InternetExplorer_put_TheaterMode),
    get_AddressBar: Some(InternetExplorer_get_AddressBar),
    put_AddressBar: Some(InternetExplorer_put_AddressBar),
    get_Resizable: Some(InternetExplorer_get_Resizable),
    put_Resizable: Some(InternetExplorer_put_Resizable),
};

/// ie.c:817 `static const IExternalConnectionVtbl ExternalConnectionVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ExternalConnectionVtbl: IExternalConnectionVtbl = IExternalConnectionVtbl {
    QueryInterface: Some(ExternalConnection_QueryInterface),
    AddRef: Some(ExternalConnection_AddRef),
    Release: Some(ExternalConnection_Release),
    AddConnection: Some(ExternalConnection_AddConnection),
    ReleaseConnection: Some(ExternalConnection_ReleaseConnection),
};

/// ie.c:864 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(IEServiceProvider_QueryInterface),
    AddRef: Some(IEServiceProvider_AddRef),
    Release: Some(IEServiceProvider_Release),
    QueryService: Some(IEServiceProvider_QueryService),
};
