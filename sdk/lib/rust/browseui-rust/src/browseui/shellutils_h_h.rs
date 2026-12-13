use crate::prelude::*;
use core::ffi::c_void;




impl CObjectWithSiteBase {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_pUnkSite = core::ptr::null_mut();
        {}
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        (*this_).SetSite(core::ptr::null_mut());
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let punkOrg: *mut IUnknown = (*this_).m_pUnkSite;
        if !punkOrg.is_null() {
            (*punkOrg).Release();
        }
        (*this_).m_pUnkSite = pUnkSite;
        if !pUnkSite.is_null() {
            (*pUnkSite).AddRef();
        }
        return S_OK;
    }
}
