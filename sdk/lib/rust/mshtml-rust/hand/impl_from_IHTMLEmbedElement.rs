unsafe fn impl_from_IHTMLEmbedElement(iface: *mut IHTMLEmbedElement) -> *mut HTMLEmbedElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLEmbedElement, IHTMLEmbedElement_iface)) as *mut HTMLEmbedElement
}
