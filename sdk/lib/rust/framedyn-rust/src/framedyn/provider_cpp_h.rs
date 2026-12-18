use crate::prelude::*;
use core::ffi::c_void;






impl Provider {
    pub unsafe fn Flush__body(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn ValidateDeletionFlags__body(&mut self, lFlags: i32) -> HRESULT {
        let this_: *mut Self = self;
        let _ = this_;
        if lFlags == 0 {
            return WBEM_S_NO_ERROR as HRESULT;
        }

        return WBEM_E_UNSUPPORTED_PARAMETER as HRESULT;
    }
    pub unsafe fn ValidateMethodFlags__body(&mut self, lFlags: i32) -> HRESULT {
        let this_: *mut Self = self;
        if lFlags == 0 {
            return WBEM_S_NO_ERROR as HRESULT;
        }

        return WBEM_E_UNSUPPORTED_PARAMETER as HRESULT;
    }
    pub unsafe fn ValidateQueryFlags__body(&mut self, lFlags: i32) -> HRESULT {
        let this_: *mut Self = self;
        if lFlags == 0 {
            return WBEM_S_NO_ERROR as HRESULT;
        }

        return WBEM_E_UNSUPPORTED_PARAMETER as HRESULT;
    }
}
