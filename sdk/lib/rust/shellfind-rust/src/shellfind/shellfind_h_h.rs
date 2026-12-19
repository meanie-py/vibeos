use crate::prelude::*;
use core::ffi::c_void;









pub unsafe extern "system" fn FindItemInComboEx__T0(hCombo: HWND, FindItem: &mut *mut ITEMIDLIST, CompareFunc: unsafe extern "system" fn(*const ITEMIDLIST, *const ITEMIDLIST) -> i32, RetMatch: i32) -> INT_PTR {
    let mut item: COMBOBOXEXITEMW = core::mem::zeroed();
    item.mask = CBEIF_LPARAM;
    item.cchTextMax = 0;
    item.iItem = 0;
    while SendMessageW(hCombo, CBEM_GETITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM) != 0 {
        if CompareFunc(*(core::ptr::addr_of_mut!(item.lParam) as *mut *mut ITEMIDLIST), *FindItem) == RetMatch {
            return item.iItem;
        }
        item.iItem += 1;
    }
    return -(1 as INT_PTR);
}

pub unsafe extern "C" fn PathIsOnDrive(Path: PCWSTR) -> bool {
    return PathGetDriveNumberW(Path) >= 0 && (*Path.offset(2 as isize) == '\\' as u16 || *Path.offset(2 as isize) == 0);
}

pub unsafe extern "C" fn PathIsOnUnc(Path: PCWSTR) -> BOOL {
    PathIsUNCW(Path)
}

pub unsafe extern "C" fn FindFiles_PathIsAbsolute(Path: PCWSTR) -> bool {
    unsafe {
        PathIsOnDrive(Path) || PathIsOnUnc(Path) != 0
    }
}

impl tagLOCATIONITEM {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl ScopedFreeLocationItems {
    pub unsafe fn __ctor_0(&mut self, ptr: *mut LOCATIONITEM) {
        let this_: *mut Self = self;
        (*this_).m_ptr = ptr;
        {}
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        FreeList((*this_).m_ptr);
    }
    pub unsafe fn Detach(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_ptr = (NULL).cast();
    }
}

impl SearchStart {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
