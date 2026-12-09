use crate::prelude::*;

use core::ffi::c_void;





#[no_mangle]
pub unsafe extern "system" fn HubLinkState(Status: u16) -> u16 {
    return (Status & (PS_LINK_MASK as u16)) >> PS_LINK_SHIFT;
}

impl HubControlRequest {
    pub unsafe fn SetSetup(&mut self, RequestType: UCHAR, RequestCode: UCHAR, Value: USHORT, Index: USHORT, Length: USHORT) {
        let this_: *mut Self = self;
            (*this_).Urb.SetupPacket[0] = RequestType;
            (*this_).Urb.SetupPacket[1] = RequestCode;
            (*this_).Urb.SetupPacket[2] = (Value & 0xFF) as UCHAR;
            (*this_).Urb.SetupPacket[3] = (Value >> 8) as UCHAR;
            (*this_).Urb.SetupPacket[4] = (Index & 0xFF) as UCHAR;
            (*this_).Urb.SetupPacket[5] = (Index >> 8) as UCHAR;
            (*this_).Urb.SetupPacket[6] = (Length & 0xFF) as UCHAR;
            (*this_).Urb.SetupPacket[7] = (Length >> 8) as UCHAR;
        }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubInterruptRequest {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
