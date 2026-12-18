use crate::prelude::*;
use core::ffi::c_void;










impl CUserAssist {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn FireEvent(&mut self, guid: *const GUID,
        param1: INT,
        param2: ULONG,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("(%u, %d, %d, %p, %p)\n", this_, guid, param1, param2, wparam, lparam);
        E_NOTIMPL
    }
    pub unsafe fn QueryEvent(&mut self, guid: *const GUID,
        param: INT,
        wparam: WPARAM,
        lparam: LPARAM,
        ptr: PVOID,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("(%u, %d, %p, %p, %p)\n", this_, guid, param, wparam, lparam, ptr);
        E_NOTIMPL
    }
    pub unsafe fn SetEvent(&mut self, guid: *const GUID,
        param: INT,
        wparam: WPARAM,
        lparam: LPARAM,
        ptr: PVOID,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("(%u, %d, %p, %p, %p)\n", this_, guid, param, wparam, lparam, ptr);
        E_NOTIMPL
    }
    pub unsafe fn Enable(&mut self, bEnable: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("(%d)\n", this_, bEnable);
        E_NOTIMPL
    }
}
