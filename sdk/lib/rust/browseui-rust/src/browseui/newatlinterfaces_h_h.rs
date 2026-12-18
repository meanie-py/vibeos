use crate::prelude::*;
use core::ffi::c_void;





impl IProfferServiceImpl_CShellBrowser {
    pub unsafe fn ProfferService(&mut self, rguidService: &GUID, psp: *mut IServiceProvider, pdwCookie: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn RevokeService(&mut self, dwCookie: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
    }
}
