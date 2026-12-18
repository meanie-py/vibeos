use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn InitVariantFromBuffer(pvarg: LPVARIANTARG, pv: LPCVOID, cb: SIZE_T) -> HRESULT {
    VariantInit(pvarg);

    let pArray: LPSAFEARRAY = SafeArrayCreateVector((VT_UI1) as VARTYPE, 0, (cb) as ULONG);
    if pArray.is_null() {
        return E_OUTOFMEMORY;
    }

    V_ARRAY!(pvarg) = pArray;
    V_VT!(pvarg) = (VT_ARRAY | VT_UI1) as u16;
    CopyMemory!((*pArray).pvData, pv, cb);
    return S_OK;
}

unsafe extern "C" fn InitVariantFromIDList(pvarg: LPVARIANTARG, pidl: LPCITEMIDLIST) -> HRESULT {
    return InitVariantFromBuffer(pvarg, (pidl).cast(), (ILGetSize(pidl)) as SIZE_T);
}

unsafe extern "C" fn VariantClearLazy(pvarg: LPVARIANTARG) -> HRESULT {
    match (V_VT!(pvarg)) as u32 {
        VT_EMPTY | VT_BOOL | VT_I4 | VT_UI4 => {
        }
        VT_UNKNOWN => {
            if !V_UNKNOWN!(pvarg).is_null() {
                (*V_UNKNOWN!(pvarg)).Release();
            }
        }
        VT_DISPATCH => {
            if !V_DISPATCH!(pvarg).is_null() {
                (*V_DISPATCH!(pvarg)).Release();
            }
        }
        VT_SAFEARRAY => {
            SafeArrayDestroy(V_ARRAY!(pvarg));
        }
        _ => {
            return VariantClear(pvarg);
        }
    }
    V_VT!(pvarg) = (VT_EMPTY) as u16;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WinList_Init() -> BOOL {
    FIXME!("()\n");
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn WinList_Terminate() {
    FIXME!("()\n");
}
#[no_mangle]
pub unsafe extern "system" fn WinList_GetShellWindows(bCreate: BOOL) -> *mut IShellWindows {
    FIXME!("(%d)\n", bCreate);
    (NULL).cast()
}

#[no_mangle]
pub unsafe extern "system" fn WinList_NotifyNewLocation(
    pShellWindows: *mut IShellWindows,
    lCookie: LONG,
    pidl: LPCITEMIDLIST,
) -> HRESULT {
    if pidl.is_null() {
        return E_UNEXPECTED;
    }

    let mut varg: VARIANTARG = core::mem::zeroed();
    let mut hr: HRESULT = InitVariantFromIDList(core::ptr::addr_of_mut!(varg), pidl);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (((*(*pShellWindows).lpVtbl).OnNavigate).unwrap_unchecked())(pShellWindows, lCookie, core::ptr::addr_of_mut!(varg));
    VariantClearLazy(core::ptr::addr_of_mut!(varg));
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn WinList_FindFolderWindow(
    pidl: LPCITEMIDLIST,
    dwUnused: DWORD,
    phwnd: PLONG,
    ppWebBrowserApp: *mut *mut IWebBrowserApp,
) -> HRESULT {
    UNREFERENCED_PARAMETER!(dwUnused);

    if !ppWebBrowserApp.is_null() {
        *ppWebBrowserApp = core::ptr::null_mut();
    }

    if !phwnd.is_null() {
        *phwnd = 0;
    }

    if pidl.is_null() {
        return E_UNEXPECTED;
    }

    let mut pShellWindows: CComPtr<IShellWindows> =
        CComPtr::from_addref(WinList_GetShellWindows((!ppWebBrowserApp.is_null()) as i32));
    if pShellWindows.is_null() {
        return E_UNEXPECTED;
    }

    let mut varg: VARIANTARG = core::mem::zeroed();
    let mut hr: HRESULT = InitVariantFromIDList(core::ptr::addr_of_mut!(varg), pidl);
    if FAILED_UNEXPECTEDLY!(hr) != false {
        return hr;
    }

    let mut pDispatch: CComPtr<IDispatch> = CComPtr::new();
    let options: i32 = (SWFO_INCLUDEPENDING
        | (if !ppWebBrowserApp.is_null() {
            SWFO_NEEDDISPATCH
        } else {
            0
        })) as i32;
    hr = (*pShellWindows.Get()).FindWindowSW(
        core::ptr::addr_of_mut!(varg),
        core::ptr::addr_of_mut!(s_vaEmpty),
        (SWC_BROWSER) as i32,
        phwnd,
        options,
        pDispatch.GetAddressOf(),
    );
    if !pDispatch.is_null() && !ppWebBrowserApp.is_null() {
        hr = (*pDispatch.Get()).QueryInterface(
            core::ptr::addr_of!(IID_IWebBrowserApp),
            ppWebBrowserApp as *mut *mut core::ffi::c_void,
        );
    }

    VariantClearLazy(core::ptr::addr_of_mut!(varg));
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn WinList_RegisterPending(dwThreadId: DWORD, pidl: LPCITEMIDLIST, dwUnused: DWORD, plCookie: PLONG) -> HRESULT {
    if pidl.is_null() {
        return E_UNEXPECTED;
    }

    let mut pShellWindows: CComPtr<IShellWindows> = CComPtr::from_raw(WinList_GetShellWindows((FALSE) as BOOL));
    if pShellWindows.is_null() {
        return E_UNEXPECTED;
    }

    let mut varg: VARIANTARG = core::mem::zeroed();
    let mut hr: HRESULT = InitVariantFromIDList(core::ptr::addr_of_mut!(varg), pidl);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (*pShellWindows.Get()).RegisterPending((dwThreadId) as LONG, core::ptr::addr_of_mut!(varg), core::ptr::addr_of_mut!(s_vaEmpty), (SWC_BROWSER) as i32, plCookie);
    VariantClearLazy(core::ptr::addr_of_mut!(varg));
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn WinList_Revoke(lCookie: LONG) -> HRESULT {
    let mut pShellWindows: CComPtr<IShellWindows> = CComPtr::from_raw(WinList_GetShellWindows((TRUE) as BOOL));
    if pShellWindows.is_null()
    {
        return E_FAIL;
    }

    return (*pShellWindows.Get()).Revoke(lCookie);
}
