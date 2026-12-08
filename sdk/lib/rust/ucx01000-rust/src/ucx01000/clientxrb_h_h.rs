use crate::prelude::*;
use ntkrnl_sys::ddk::{PFILE_OBJECT, PIRP};
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn UcxXrbFromUrb(Urb: PURB) -> *mut UcxXrbPreamble {
    return (Urb as *mut UcxXrbPreamble).sub(1 as usize);
}

#[no_mangle]
pub unsafe extern "system" fn UcxUrbFromXrb(Xrb: *mut UcxXrbPreamble) -> PURB {
    return Xrb.add(1 as usize) as PURB;
}
#[no_mangle]
pub unsafe extern "system" fn UcxIsXrbIrp(Irp: PIRP, Urb: PURB) -> BOOLEAN {
    return ((*IoGetCurrentIrpStackLocation(Irp)).FileObject == (Urb as PFILE_OBJECT)) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn UcxXrbMarkInactive(Urb: PURB) {
    (*UcxXrbFromUrb(Urb)).State = UCX_XRB_IDLE;
}

impl UcxXrbPreamble {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
