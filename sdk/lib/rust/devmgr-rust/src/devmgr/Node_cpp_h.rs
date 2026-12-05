use crate::prelude::*;
use core::ffi::c_void;



impl CNode {
    pub unsafe fn __ctor_0(&mut self, Type: NodeType, ImageListData: PSP_CLASSIMAGELIST_DATA) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_NodeType = Type;
        (*this_).m_ImageListData = ImageListData;
        (*this_).m_DeviceId = core::ptr::null_mut();
        (*this_).m_ClassImage = 0;
        {
            (*this_).m_DisplayName[0 as usize] = UNICODE_NULL;
            (*this_).m_ClassGuid = GUID_NULL;
        }
    }
    pub unsafe fn __ctor_1(&mut self, Node: &CNode) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
            (*this_).m_NodeType = Node.m_NodeType;
            (*this_).m_ImageListData = Node.m_ImageListData;
            (*this_).m_DeviceId = Node.m_DeviceId;
            (*this_).m_ClassImage = Node.m_ClassImage;

            StringCbCopyW(
                (*this_).m_DisplayName.as_mut_ptr(),
                core::mem::size_of::<[WCHAR; 256]>(),
                Node.m_DisplayName.as_ptr(),
            );
            CopyMemory!(
                core::ptr::addr_of_mut!((*this_).m_ClassGuid) as *mut core::ffi::c_void,
                core::ptr::addr_of!(Node.m_ClassGuid) as *const core::ffi::c_void,
                core::mem::size_of::<GUID>(),
            );
        }
    }
}
