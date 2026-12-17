unsafe fn impl_from_IHTMLMetaElement(iface: *mut IHTMLMetaElement) -> *mut HTMLMetaElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLMetaElement, IHTMLMetaElement_iface)) as *mut HTMLMetaElement
}
