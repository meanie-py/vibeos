unsafe fn impl_from_IHTMLStyleElement(iface: *mut IHTMLStyleElement) -> *mut HTMLStyleElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyleElement, IHTMLStyleElement_iface)) as *mut HTMLStyleElement
}
