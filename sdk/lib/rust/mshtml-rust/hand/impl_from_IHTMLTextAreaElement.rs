unsafe fn impl_from_IHTMLTextAreaElement(iface: *mut IHTMLTextAreaElement) -> *mut HTMLTextAreaElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTextAreaElement, IHTMLTextAreaElement_iface)) as *mut HTMLTextAreaElement
}
