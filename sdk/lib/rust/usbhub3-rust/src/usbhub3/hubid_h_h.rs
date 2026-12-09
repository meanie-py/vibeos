use crate::prelude::*;
use core::ffi::c_void;


#[no_mangle]
pub unsafe extern "system" fn HubSetPortProperty(Port: *mut HubPort, Property: PortProperty) {
    InterlockedOr(core::ptr::addr_of_mut!((*Port).m_Info.Properties) as PLONG, Property as LONG);
}
#[no_mangle]
pub unsafe extern "system" fn HubClearPortProperty(Port: *mut HubPort, Property: PortProperty) {
    InterlockedAnd(
        core::ptr::addr_of_mut!((*Port).m_Info.Properties) as PLONG,
        !(Property as LONG),
    );
}

impl HubSha1 {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
