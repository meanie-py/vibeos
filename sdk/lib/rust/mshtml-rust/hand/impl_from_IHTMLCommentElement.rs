unsafe fn impl_from_IHTMLCommentElement(iface: *mut IHTMLCommentElement) -> *mut HTMLCommentElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLCommentElement, IHTMLCommentElement_iface)) as *mut HTMLCommentElement
}
