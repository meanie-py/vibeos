use crate::prelude::*;
use core::ffi::c_void;











impl CBandProxy {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn FindBrowserWindow(&mut self, browser: *mut *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut webBrowser: *mut IWebBrowser2 = core::ptr::null_mut();
        let mut hResult: HRESULT;

        if browser.is_null() {
            return E_POINTER;
        }
        hResult = IUnknown_QueryService((*this_).fSite.Get(), &IID_IWebBrowserApp, &mut webBrowser as *mut *mut IWebBrowser2 as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        *browser = webBrowser as *mut IUnknown;
        return S_OK;
    }
    pub unsafe fn SetSite(&mut self, paramC: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).fSite.assign(paramC);
        return S_OK;
    }
    pub unsafe fn CreateNewWindow(&mut self, paramC: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetBrowserWindow(&mut self, paramC: *mut *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        if paramC == core::ptr::null_mut() {
            return E_POINTER;
        }
        return (*this_).FindBrowserWindow(paramC);
    }
    pub unsafe fn IsConnected(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut webBrowser: CComPtr<IUnknown> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*this_).FindBrowserWindow(webBrowser.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) || webBrowser.is_null() {
            return S_FALSE;
        }
        return S_OK;
    }
    pub unsafe fn NavigateToPIDL(&mut self, pidl: LPCITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        let mut oleWindow: CComPtr<IOleWindow> = CComPtr::new();
        let mut serviceProvider: CComPtr<IServiceProvider> = CComPtr::new();
        let mut webBrowserUnknown: CComPtr<IUnknown> = CComPtr::new();
        let mut webBrowser: CComPtr<IWebBrowser2> = CComPtr::new();
        let mut browserWindow: HWND = core::ptr::null_mut();
        let mut args: CComVariant = CComVariant__zeroed();
        let mut emptyVariant: CComVariant = CComVariant__zeroed();
        let mut arraySize: u32;
        let mut hResult: HRESULT;

        hResult = (*this_).FindBrowserWindow(webBrowserUnknown.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*webBrowserUnknown.Get()).QueryInterface(
            &IID_IWebBrowser2,
            webBrowser.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*webBrowser.Get()).put_Visible((TRUE) as VARIANT_BOOL);
        hResult = (*webBrowser.Get()).QueryInterface(
            &IID_IServiceProvider,
            serviceProvider.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if hResult >= 0 {
            hResult = (*serviceProvider.Get()).QueryService(
                &SID_STopLevelBrowser,
                &IID_IOleWindow,
                oleWindow.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if hResult >= 0 {
                hResult = (*oleWindow.Get()).GetWindow(core::ptr::addr_of_mut!(browserWindow));
                if IsIconic(browserWindow) != 0 {
                    ShowWindow(browserWindow, (SW_RESTORE as i32));
                }
            }
        }
        arraySize = ILGetSize(pidl);
        *V_VT!(core::ptr::addr_of_mut!(args)) = VT_ARRAY | (VT_UI1 as u16);
        *V_ARRAY!(core::ptr::addr_of_mut!(args)) = SafeArrayCreateVector(
            (VT_UI1) as VARTYPE,
            0,
            arraySize,
        );
        if *V_ARRAY!(core::ptr::addr_of_mut!(args)) == core::ptr::null_mut() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*(*V_ARRAY!(core::ptr::addr_of_mut!(args)))).pvData,
            pidl as *const core::ffi::c_void,
            arraySize as usize,
        );
        hResult = (*webBrowser.Get()).Navigate2(
            core::ptr::addr_of_mut!(args),
            core::ptr::addr_of_mut!(emptyVariant),
            core::ptr::addr_of_mut!(emptyVariant),
            core::ptr::addr_of_mut!(emptyVariant),
            core::ptr::addr_of_mut!(emptyVariant),
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        return S_OK;
    }
    pub unsafe fn NavigateToURL(&mut self, paramC: i32,
        param10: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
}
