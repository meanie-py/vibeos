use crate::prelude::*;
use crate::devmgr::MainWindow_cpp_h::g_hThisInstance;
use core::ffi::c_void;



impl CRootNode {
    pub unsafe fn __ctor_0(&mut self, ImageListData: PSP_CLASSIMAGELIST_DATA) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(RootNode, ImageListData);
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn SetupNode__body(&mut self) -> bool {
        let this_: *mut Self = self;

        // Load the bitmap we'll be using as the root image
        let mut hRootImage: HBITMAP;
        hRootImage = LoadBitmapW(g_hThisInstance,
                                 MAKEINTRESOURCEW!(IDB_ROOT_IMAGE));
        if hRootImage == core::ptr::null_mut() {
            return false;
        }

        // Add this bitmap to the device image list. This is a bit hacky, but it's safe
        (*this_).__base0.m_ClassImage = ImageList_Add((*(*this_).__base0.m_ImageListData).ImageList,
                                     hRootImage,
                                     core::ptr::null_mut());
        DeleteObject((hRootImage).cast());

        // Get the root instance
        let mut cr: CONFIGRET;
        cr = CM_Locate_DevNodeW(core::ptr::addr_of_mut!((*this_).m_DevInst),
                                core::ptr::null_mut(),
                                CM_LOCATE_DEVNODE_NORMAL);
        if cr != CR_SUCCESS {
            return false;
        }

        // The root name is the computer name
        let mut Size: DWORD = _countof!((*this_).__base0.m_DisplayName) as DWORD;
        GetComputerNameW(core::ptr::addr_of_mut!((*this_).__base0.m_DisplayName) as *mut WCHAR,
                               core::ptr::addr_of_mut!(Size));

        return true;
    }
}
