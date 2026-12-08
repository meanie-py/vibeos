unsafe fn impl_from_IHTMLOptionElement(iface: *mut IHTMLOptionElement) -> *mut HTMLOptionElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLOptionElement, IHTMLOptionElement_iface)) as *mut HTMLOptionElement
}
