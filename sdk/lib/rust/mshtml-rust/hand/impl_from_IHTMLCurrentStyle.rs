unsafe fn impl_from_IHTMLCurrentStyle(iface: *mut IHTMLCurrentStyle) -> *mut HTMLCurrentStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLCurrentStyle, IHTMLCurrentStyle_iface)) as *mut HTMLCurrentStyle
}
