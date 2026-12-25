use crate::prelude::*;
use core::ffi::c_void;







impl CShellTaskScheduler {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn AddTask(&mut self, pTask: *mut IRunnableTask, rtoid: &GUID, lParam: DWORD_PTR, dwPriority: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let _ = (this_, pTask, rtoid, lParam, dwPriority);
        return E_NOTIMPL;
    }
    pub unsafe fn RemoveTasks(&mut self, rtoid: &GUID, lParam: DWORD_PTR, fWaitIfRunning: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn CountTasks(&mut self, rtoid: &GUID) -> UINT {
        let this_: *mut Self = self;
        return (E_NOTIMPL) as UINT;
    }
    pub unsafe fn Status(&mut self, dwReleaseStatus: DWORD,
        dwThreadTimeout: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("(%d, %d)\n", this_, dwReleaseStatus, dwThreadTimeout);
        E_NOTIMPL
    }
}
