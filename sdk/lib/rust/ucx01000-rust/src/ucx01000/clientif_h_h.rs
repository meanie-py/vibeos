use crate::prelude::*;
use core::ffi::c_void;




impl UcxUsbdHandle {
    pub unsafe fn FromClientHandle(Handle: USBD_CLIENT_HANDLE) -> *mut UcxUsbdHandle {
        return Handle as *mut UcxUsbdHandle;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
