use crate::prelude::*;
use crate::devmgr::MainWindow_cpp_h::g_hThisInstance;
use core::ffi::c_void;



impl CResourceTypeNode {
    pub unsafe fn __ctor_0(&mut self, ResId: UINT, ImageListData: PSP_CLASSIMAGELIST_DATA) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(ResourceTypeNode, ImageListData);
        (*this_).__init_vtables();
        {
            let mut str = CStringW::new();
            if str.LoadStringFrom((g_hThisInstance).cast(), ResId) != 0 {
                StringCchCopyW(((*this_).__base0.m_DisplayName).as_mut_ptr(), (MAX_PATH) as _, str.GetString());
            }
        }
    }
    pub unsafe fn SetupNode__body(&mut self) -> bool {
        let this_: *mut Self = self;
        return true;
    }
}
