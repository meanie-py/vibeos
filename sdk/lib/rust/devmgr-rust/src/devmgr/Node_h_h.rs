use crate::prelude::*;
use core::ffi::c_void;











impl CNode {
    pub unsafe fn GetNodeType(&mut self) -> NodeType {
        let this_: *mut Self = self;
        (*this_).m_NodeType
    }
    pub unsafe fn GetClassGuid(&mut self) -> LPGUID {
        let this_: *mut Self = self;
        return core::ptr::addr_of_mut!((*this_).m_ClassGuid);
    }
    pub unsafe fn GetDisplayName(&mut self) -> LPWSTR {
        let this_: *mut Self = self;
        ((*this_).m_DisplayName).as_mut_ptr()
    }
    pub unsafe fn GetClassImage(&mut self) -> INT {
        let this_: *mut Self = self;
        (*this_).m_ClassImage
    }
    pub unsafe fn GetDeviceId(&mut self) -> LPWSTR {
        let this_: *mut Self = self;
        (*this_).m_DeviceId
    }
    pub unsafe fn HasProperties(&mut self) -> bool {
        let this_: *mut Self = self;
        return ((*this_).m_DeviceId != core::ptr::null_mut());
    }
}
