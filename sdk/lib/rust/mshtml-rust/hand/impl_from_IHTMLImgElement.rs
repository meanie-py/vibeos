unsafe fn impl_from_IHTMLImgElement(iface: *mut IHTMLImgElement) -> *mut HTMLImgElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLImgElement, IHTMLImgElement_iface)) as *mut HTMLImgElement
}
