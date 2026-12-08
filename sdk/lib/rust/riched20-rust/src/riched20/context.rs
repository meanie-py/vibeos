use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn ME_InitContext(c: *mut ME_Context, editor: *mut ME_TextEditor, hDC: HDC) {
    (*c).hDC = hDC;
    (*c).editor = editor;
    (*c).pt.x = 0;
    (*c).pt.y = 0;
    (*c).rcView = (*editor).rcFormat;
    (*c).current_style = core::ptr::null_mut();
    (*c).orig_font = core::ptr::null_mut();
    if !hDC.is_null() {
        (*c).dpi.cx = GetDeviceCaps(hDC, (LOGPIXELSX as i32));
        (*c).dpi.cy = GetDeviceCaps(hDC, (LOGPIXELSY as i32));
    } else {
        (*c).dpi.cy = 96;
        (*c).dpi.cx = (*c).dpi.cy;
    }
    if (*editor).nAvailWidth != 0 {
        (*c).nAvailWidth = ME_twips2pointsX(c, (*editor).nAvailWidth);
    } else {
        (*c).nAvailWidth = (*c).rcView.right - (*c).rcView.left;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_DestroyContext(c: *mut ME_Context) {
    select_style(c, core::ptr::null_mut());
    if !(*c).hDC.is_null() {
        ITextHost_TxReleaseDC!((*(*c).editor).texthost, (*c).hDC);
    }
}
