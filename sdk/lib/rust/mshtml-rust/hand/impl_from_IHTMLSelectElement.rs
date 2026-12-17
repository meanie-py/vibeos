unsafe fn impl_from_IHTMLSelectElement(iface: *mut IHTMLSelectElement) -> *mut HTMLSelectElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLSelectElement, IHTMLSelectElement_iface)) as *mut HTMLSelectElement
}
