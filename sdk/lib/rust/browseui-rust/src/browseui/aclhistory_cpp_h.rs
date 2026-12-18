use crate::prelude::*;
use core::ffi::c_void;










impl CACLHistory {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        // TRACE("CACLHistory::~CACLHistory(%p)\n", this_);
    }
    pub unsafe fn Next(&mut self, celt: ULONG, rgelt: *mut LPOLESTR, pceltFetched: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        if !pceltFetched.is_null() {
            *pceltFetched = 0;
        }
        if !rgelt.is_null() {
            *rgelt = core::ptr::null_mut();
        }
        if celt != 1 {
            return E_NOTIMPL;
        }
        // FIXME: *rgelt, *pceltFetched, return value
        return S_FALSE;
    }
    pub unsafe fn Skip(&mut self, celt: ULONG) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("CACLHistory::Clone(%p, %lu)\n", this_, celt);
        E_NOTIMPL
    }
    pub unsafe fn Reset(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        // FIXME("CACLHistory::Reset(%p): stub\n", this_);
        S_OK
    }
    pub unsafe fn Clone(&mut self, ppenum: *mut *mut IEnumString) -> HRESULT {
        let this_: *mut Self = self;
        if !ppenum.is_null() {
            *ppenum = core::ptr::null_mut();
        }
        return E_NOTIMPL;
    }
}
