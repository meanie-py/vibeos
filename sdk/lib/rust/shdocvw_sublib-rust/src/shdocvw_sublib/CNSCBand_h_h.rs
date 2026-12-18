use crate::prelude::*;
use core::ffi::c_void;











impl CNSCBand {
    pub unsafe fn GetWndClassName() -> LPCWSTR {
        (NSCBANDCLASSNAME).as_ptr()
    }
    pub unsafe fn _CreateToolbar__body(&mut self, hwndParent: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        S_OK
    }
}

impl CItemData {
    pub unsafe fn Attach(&mut self, pidl: LPITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).absolutePidl.Attach(pidl);
        (*this_).leafPidl = ILFindLastID((*this_).absolutePidl.Get());
        return S_OK;
    }
    pub unsafe fn Set(&mut self, pidl: LPCITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        let mut pidlAlloc: LPITEMIDLIST = core::ptr::null_mut();
        let hr: HRESULT = SHILClone(pidl, core::ptr::addr_of_mut!(pidlAlloc));
        return if hr >= 0 { (*this_).Attach(pidlAlloc) } else { hr };
    }
    pub unsafe fn GetLeaf(&mut self) -> PUITEMID_CHILD {
        let this_: *mut Self = self;
        (*this_).leafPidl
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).expanded = (FALSE as i32);
    }
}
