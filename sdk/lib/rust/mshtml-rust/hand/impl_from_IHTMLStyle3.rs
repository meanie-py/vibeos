unsafe fn impl_from_IHTMLStyle3(iface: *mut IHTMLStyle3) -> *mut HTMLStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyle, IHTMLStyle3_iface)) as *mut HTMLStyle
}
