use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut UrlHistoryStg2: IUrlHistoryStg2 = unsafe {
    IUrlHistoryStg2 {
        lpVtbl: &raw const UrlHistoryStg2Vtbl,
    }
};

unsafe extern "system" fn UrlHistoryStg_QueryInterface(iface: *mut IUrlHistoryStg2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&IID_IUnknown, riid) {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IUrlHistoryStg, riid) {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IUrlHistoryStg2, riid) {
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WARN!("(%s %p)\n", debugstr_guid(riid), ppv);
    return E_NOINTERFACE;
}
unsafe extern "system" fn UrlHistoryStg_AddRef(iface: *mut IUrlHistoryStg2) -> ULONG {
    lock_module();
    return 2;
}

unsafe extern "system" fn UrlHistoryStg_Release(iface: *mut IUrlHistoryStg2) -> ULONG {
    unlock_module();
    return 1;
}
unsafe extern "system" fn UrlHistoryStg_AddUrl(
    iface: *mut IUrlHistoryStg2,
    lpcsUrl: LPCOLESTR,
    pocsTitle: LPCOLESTR,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%s %s %08lx)\n", debugstr_w(lpcsUrl), debugstr_w(pocsTitle), dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn UrlHistoryStg_DeleteUrl(
    iface: *mut IUrlHistoryStg2,
    lpcsUrl: LPCOLESTR,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%s %08lx)\n", debugstr_w(lpcsUrl), dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn UrlHistoryStg_QueryUrl(
    iface: *mut IUrlHistoryStg2,
    lpcsUrl: LPCOLESTR,
    dwFlags: DWORD,
    lpSTATURL: LPSTATURL,
) -> HRESULT {
    // FIXME("(%s %08lx %p)\n", debugstr_w(lpcsUrl), dwFlags, lpSTATURL);
    E_NOTIMPL
}
unsafe extern "system" fn UrlHistoryStg_BindToObject(
    iface: *mut IUrlHistoryStg2,
    lpcsUrl: LPCOLESTR,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%s %s %p)\n", debugstr_w(lpcsUrl), debugstr_guid(riid), ppv);
    E_NOTIMPL
}
unsafe extern "system" fn UrlHistoryStg_EnumUrls(
    iface: *mut IUrlHistoryStg2,
    ppEnum: *mut *mut IEnumSTATURL,
) -> HRESULT {
    // FIXME("(%p)\n", ppEnum);
    E_NOTIMPL
}
unsafe extern "system" fn UrlHistoryStg_AddUrlAndNotify(
    iface: *mut IUrlHistoryStg2,
    pocsUrl: LPCOLESTR,
    pocsTitle: LPCOLESTR,
    dwFlags: DWORD,
    fWriteHistory: BOOL,
    poctNotify: *mut IOleCommandTarget,
    punkISFolder: *mut IUnknown,
) -> HRESULT {
    // FIXME("(%s %s %08lx %x %p %p)\n", debugstr_w(pocsUrl), debugstr_w(pocsTitle), dwFlags, fWriteHistory, poctNotify, punkISFolder);
    E_NOTIMPL
}
unsafe extern "system" fn UrlHistoryStg_ClearHistory(iface: *mut IUrlHistoryStg2) -> HRESULT {
    // FIXME("()\n");
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "system" fn CUrlHistory_Create(
    iface: *mut IClassFactory,
    pOuter: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if !pOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    return IUrlHistoryStg2_QueryInterface(core::ptr::addr_of_mut!(UrlHistoryStg2), riid, ppv);
}

// COM vtable tables — generated from urlhist.c by vtbl_gen.py
/// urlhist.c:111 `static const IUrlHistoryStg2Vtbl UrlHistoryStg2Vtbl`  (slot order: rust:types_amd64.rs)
pub static UrlHistoryStg2Vtbl: IUrlHistoryStg2Vtbl = IUrlHistoryStg2Vtbl {
    QueryInterface: Some(UrlHistoryStg_QueryInterface),
    AddRef: Some(UrlHistoryStg_AddRef),
    Release: Some(UrlHistoryStg_Release),
    AddUrl: Some(UrlHistoryStg_AddUrl),
    DeleteUrl: Some(UrlHistoryStg_DeleteUrl),
    QueryUrl: Some(UrlHistoryStg_QueryUrl),
    BindToObject: Some(UrlHistoryStg_BindToObject),
    EnumUrls: Some(UrlHistoryStg_EnumUrls),
    AddUrlAndNotify: Some(UrlHistoryStg_AddUrlAndNotify),
    ClearHistory: Some(UrlHistoryStg_ClearHistory),
};
