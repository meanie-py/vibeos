unsafe fn impl_from_IHTMLLinkElement(iface: *mut IHTMLLinkElement) -> *mut HTMLLinkElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLLinkElement, IHTMLLinkElement_iface)) as *mut HTMLLinkElement
}
