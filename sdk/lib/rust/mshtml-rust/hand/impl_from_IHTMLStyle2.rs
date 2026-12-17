unsafe fn impl_from_IHTMLStyle2(iface: *mut IHTMLStyle2) -> *mut HTMLStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyle, IHTMLStyle2_iface)) as *mut HTMLStyle
}
