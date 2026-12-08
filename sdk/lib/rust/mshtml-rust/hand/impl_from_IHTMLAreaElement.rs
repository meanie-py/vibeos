unsafe fn impl_from_IHTMLAreaElement(iface: *mut IHTMLAreaElement) -> *mut HTMLAreaElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLAreaElement, IHTMLAreaElement_iface)) as *mut HTMLAreaElement
}
