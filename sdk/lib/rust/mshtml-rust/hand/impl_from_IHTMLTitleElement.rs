unsafe fn impl_from_IHTMLTitleElement(iface: *mut IHTMLTitleElement) -> *mut HTMLTitleElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTitleElement, IHTMLTitleElement_iface)) as *mut HTMLTitleElement
}
