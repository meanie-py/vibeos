unsafe fn impl_from_IHTMLInputElement(iface: *mut IHTMLInputElement) -> *mut HTMLInputElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLInputElement, IHTMLInputElement_iface)) as *mut HTMLInputElement
}
