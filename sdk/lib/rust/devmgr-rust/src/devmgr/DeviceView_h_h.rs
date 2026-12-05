use crate::prelude::*;
use core::ffi::c_void;






impl CDeviceView {
    pub unsafe fn SetHiddenDevices(&mut self, ShowHidden: bool,
    ) {
        let this_: *mut Self = self;
        (*this_).m_ShowHidden = ShowHidden;
    }
    pub unsafe fn GetCurrentView(&mut self) -> ViewType {
        let this_: *mut Self = self;
        (*this_).m_ViewType
    }
    pub unsafe fn IsRefreshing(&mut self) -> bool {
        let this_: *mut Self = self;
        return (*this_).m_hRefreshThread != core::ptr::null_mut();
    }
}
