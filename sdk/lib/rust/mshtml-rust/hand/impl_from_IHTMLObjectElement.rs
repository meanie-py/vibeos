unsafe fn impl_from_IHTMLObjectElement(iface: *mut IHTMLObjectElement) -> *mut HTMLObjectElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLObjectElement, IHTMLObjectElement_iface)) as *mut HTMLObjectElement
}
