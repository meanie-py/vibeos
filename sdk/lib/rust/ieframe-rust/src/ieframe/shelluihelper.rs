use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(ieframe); -- debug-channel registration macro, no Rust declaration emitted.

#[repr(C)]
pub struct ShellUIHelper {
    pub IShellUIHelper2_iface: IShellUIHelper2,
    pub ref_: LONG,
}
pub type PShellUIHelper = *mut ShellUIHelper;
unsafe extern "C" fn impl_from_IShellUIHelper2(iface: *mut IShellUIHelper2) -> *mut ShellUIHelper {
    return CONTAINING_RECORD!(iface, ShellUIHelper, IShellUIHelper2_iface);
}

unsafe extern "system" fn ShellUIHelper2_QueryInterface(iface: *mut IShellUIHelper2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);

    if IsEqualGUID(&IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IShellUIHelper2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IDispatch, riid) != 0 {
        *ppv = &raw mut (*This).IShellUIHelper2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IShellUIHelper, riid) != 0 {
        *ppv = &raw mut (*This).IShellUIHelper2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IShellUIHelper2, riid) != 0 {
        *ppv = &raw mut (*This).IShellUIHelper2_iface as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn ShellUIHelper2_AddRef(iface: *mut IShellUIHelper2) -> ULONG {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    let ref_0: LONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as LONG;

    return ref_0 as ULONG;
}
unsafe extern "system" fn ShellUIHelper2_Release(iface: *mut IShellUIHelper2) -> ULONG {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn ShellUIHelper2_GetTypeInfoCount(iface: *mut IShellUIHelper2, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn ShellUIHelper2_GetTypeInfo(
    iface: *mut IShellUIHelper2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut LPTYPEINFO,
) -> HRESULT {
    let mut This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn ShellUIHelper2_GetIDsOfNames(
    iface: *mut IShellUIHelper2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    let mut i: u32;

    i = 0;
    while i < cNames {
        FIXME!("%s\n", debugstr_w(*rgszNames.offset(i as isize)));
        i = i.wrapping_add(1);
    }

    return DISP_E_UNKNOWNNAME;
}
unsafe extern "system" fn ShellUIHelper2_Invoke(
    iface: *mut IShellUIHelper2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn ShellUIHelper2_ResetFirstBootMode(iface: *mut IShellUIHelper2) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn ShellUIHelper2_ResetSafeMode(iface: *mut IShellUIHelper2) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    DPRINT1!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_RefreshOfflineDesktop(iface: *mut IShellUIHelper2) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn ShellUIHelper2_AddFavourite(iface: *mut IShellUIHelper2, URL: BSTR, Title: *mut VARIANT) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/shelluihelper.c\0".as_ptr() as *const i8,
            b"ShellUIHelper2_AddFavourite\0".as_ptr() as *const i8,
            148i32,
            b"(%p)->(%s %s)\n\0".as_ptr() as *const i8,
            This,
            impl_from_IShellUIHelper2(URL as *const WCHAR),
            debugstr_variant(Title),
        );
    }
    E_NOTIMPL
}
unsafe extern "system" fn ShellUIHelper2_AddChannel(iface: *mut IShellUIHelper2, URL: BSTR) -> HRESULT {
    let mut This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn ShellUIHelper2_AddDesktopComponent(
    iface: *mut IShellUIHelper2,
    URL: BSTR,
    Type: BSTR,
    Left: *mut VARIANT,
    Top: *mut VARIANT,
    Width: *mut VARIANT,
    Height: *mut VARIANT,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    E_NOTIMPL
}

unsafe extern "system" fn ShellUIHelper2_IsSubscribed(iface: *mut IShellUIHelper2, URL: BSTR, pBool: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn ShellUIHelper2_NavigateAndFind(iface: *mut IShellUIHelper2, URL: BSTR, strQuery: BSTR, varTargetFrame: *mut VARIANT) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    DPRINT1!("(%p)->(%s %s %s)\n", This, debugstr_w(URL as *const WCHAR), debugstr_w(strQuery as *const WCHAR), debugstr_variant(varTargetFrame));
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_ImportExportFavourites(iface: *mut IShellUIHelper2, fImport: VARIANT_BOOL, strImpExpPath: BSTR) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_AutoCompleteSaveForm(iface: *mut IShellUIHelper2, Form: *mut VARIANT) -> HRESULT {
    let mut This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    DPRINT1!("(%p)->(%s)\n", This, impl_from_IShellUIHelper2(Form));
    return E_NOTIMPL;
}
unsafe extern "system" fn ShellUIHelper2_AutoScan(
    iface: *mut IShellUIHelper2,
    strSearch: BSTR,
    strFailureUrl: BSTR,
    pvarTargetFrame: *mut VARIANT,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_AutoCompleteAttach(iface: *mut IShellUIHelper2, Reserved: *mut VARIANT) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn ShellUIHelper2_ShowBrowserUI(iface: *mut IShellUIHelper2, bstrName: BSTR, pvarIn: *mut VARIANT, pvarOut: *mut VARIANT) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_AddSearchProvider(iface: *mut IShellUIHelper2, URL: BSTR) -> HRESULT {
    let mut This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn ShellUIHelper2_RunOnceShown(iface: *mut IShellUIHelper2) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_SkipRunOnce(iface: *mut IShellUIHelper2) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_CustomizeSettings(
    iface: *mut IShellUIHelper2,
    fSQM: VARIANT_BOOL,
    fPhishing: VARIANT_BOOL,
    bstrLocale: BSTR,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << (__WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/shelluihelper.c\0"
                as *const u8 as *const i8,
            b"ShellUIHelper2_CustomizeSettings\0" as *const u8 as *const i8,
            242i32,
            b"(%p)->(%x %x %s)\n\0" as *const u8 as *const i8,
            This,
            fSQM as i32,
            fPhishing as i32,
            impl_from_IShellUIHelper2(bstrLocale as *const WCHAR),
        );
    }
    E_NOTIMPL
}
unsafe extern "system" fn ShellUIHelper2_SqmEnabled(
    iface: *mut IShellUIHelper2,
    pfEnabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_PhishingEnabled(iface: *mut IShellUIHelper2, pfEnabled: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    let _ = pfEnabled;
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_BrandImageUri(iface: *mut IShellUIHelper2, pbstrUri: *mut BSTR) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_SkipTabsWelcome(iface: *mut IShellUIHelper2) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn ShellUIHelper2_DiagnoseConnection(mut iface: *mut IShellUIHelper2) -> HRESULT {
    let mut This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn ShellUIHelper2_CustomizeClearType(
    iface: *mut IShellUIHelper2,
    fSet: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_IsSearchProviderInstalled(iface: *mut IShellUIHelper2, URL: BSTR, pdwResult: *mut DWORD) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_IsSearchMigrated(
    iface: *mut IShellUIHelper2,
    pfMigrated: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn ShellUIHelper2_DefaultSearchProvider(
    iface: *mut IShellUIHelper2,
    pbstrName: *mut BSTR,
) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_RunOnceRequiredSettingsComplete(iface: *mut IShellUIHelper2, fComplete: VARIANT_BOOL) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_RunOnceHasShown(iface: *mut IShellUIHelper2, pfShown: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    DPRINT1!("(%p)->(%p)\n", This, pfShown);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellUIHelper2_SearchGuideUrl(iface: *mut IShellUIHelper2, pbstrUrl: *mut BSTR) -> HRESULT {
    let This: *mut ShellUIHelper = impl_from_IShellUIHelper2(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_shell_ui_helper(_ret: *mut *mut IShellUIHelper2) -> HRESULT {
    let mut ret: *mut ShellUIHelper = core::ptr::null_mut::<ShellUIHelper>();
    ret = malloc(core::mem::size_of::<ShellUIHelper>() as size_t) as *mut ShellUIHelper;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IShellUIHelper2_iface.lpVtbl = &raw const ShellUIHelper2Vtbl;
    (*ret).ref_ = 1;
    *_ret = &raw mut (*ret).IShellUIHelper2_iface;
    return S_OK;
}

// COM vtable tables — generated from shelluihelper.c by vtbl_gen.py
/// shelluihelper.c:330 `static const IShellUIHelper2Vtbl ShellUIHelper2Vtbl`  (slot order: rust:types_amd64.rs)
pub static ShellUIHelper2Vtbl: IShellUIHelper2Vtbl = IShellUIHelper2Vtbl {
    QueryInterface: Some(ShellUIHelper2_QueryInterface),
    AddRef: Some(ShellUIHelper2_AddRef),
    Release: Some(ShellUIHelper2_Release),
    GetTypeInfoCount: Some(ShellUIHelper2_GetTypeInfoCount),
    GetTypeInfo: Some(ShellUIHelper2_GetTypeInfo),
    GetIDsOfNames: Some(ShellUIHelper2_GetIDsOfNames),
    Invoke: Some(ShellUIHelper2_Invoke),
    ResetFirstBootMode: Some(ShellUIHelper2_ResetFirstBootMode),
    ResetSafeMode: Some(ShellUIHelper2_ResetSafeMode),
    RefreshOfflineDesktop: Some(ShellUIHelper2_RefreshOfflineDesktop),
    AddFavorite: Some(ShellUIHelper2_AddFavourite),
    AddChannel: Some(ShellUIHelper2_AddChannel),
    AddDesktopComponent: Some(ShellUIHelper2_AddDesktopComponent),
    IsSubscribed: Some(ShellUIHelper2_IsSubscribed),
    NavigateAndFind: Some(ShellUIHelper2_NavigateAndFind),
    ImportExportFavorites: Some(ShellUIHelper2_ImportExportFavourites),
    AutoCompleteSaveForm: Some(ShellUIHelper2_AutoCompleteSaveForm),
    AutoScan: Some(ShellUIHelper2_AutoScan),
    AutoCompleteAttach: Some(ShellUIHelper2_AutoCompleteAttach),
    ShowBrowserUI: Some(ShellUIHelper2_ShowBrowserUI),
    AddSearchProvider: Some(ShellUIHelper2_AddSearchProvider),
    RunOnceShown: Some(ShellUIHelper2_RunOnceShown),
    SkipRunOnce: Some(ShellUIHelper2_SkipRunOnce),
    CustomizeSettings: Some(ShellUIHelper2_CustomizeSettings),
    SqmEnabled: Some(ShellUIHelper2_SqmEnabled),
    PhishingEnabled: Some(ShellUIHelper2_PhishingEnabled),
    BrandImageUri: Some(ShellUIHelper2_BrandImageUri),
    SkipTabsWelcome: Some(ShellUIHelper2_SkipTabsWelcome),
    DiagnoseConnection: Some(ShellUIHelper2_DiagnoseConnection),
    CustomizeClearType: Some(ShellUIHelper2_CustomizeClearType),
    IsSearchProviderInstalled: Some(ShellUIHelper2_IsSearchProviderInstalled),
    IsSearchMigrated: Some(ShellUIHelper2_IsSearchMigrated),
    DefaultSearchProvider: Some(ShellUIHelper2_DefaultSearchProvider),
    RunOnceRequiredSettingsComplete: Some(ShellUIHelper2_RunOnceRequiredSettingsComplete),
    RunOnceHasShown: Some(ShellUIHelper2_RunOnceHasShown),
    SearchGuideUrl: Some(ShellUIHelper2_SearchGuideUrl),
};
