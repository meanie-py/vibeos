use crate::prelude::*;
use core::ffi::c_void;




impl SBFOLDERSETTINGS {
    pub unsafe fn InitializeDefaults(&mut self) {
        let this_: *mut Self = self;
        (*this_).FolderSettings.ViewMode = DEF_FVM;
        (*this_).FolderSettings.fFlags = DEF_FWF;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
