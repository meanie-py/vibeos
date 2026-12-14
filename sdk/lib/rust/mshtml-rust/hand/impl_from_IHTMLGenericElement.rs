unsafe fn impl_from_IHTMLGenericElement(iface: *mut IHTMLGenericElement) -> *mut HTMLGenericElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLGenericElement, IHTMLGenericElement_iface)) as *mut HTMLGenericElement
}
