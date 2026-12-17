unsafe fn impl_from_IHTMLTextContainer(iface: *mut IHTMLTextContainer) -> *mut HTMLTextContainer {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTextContainer, IHTMLTextContainer_iface)) as *mut HTMLTextContainer
}
