unsafe fn impl_from_IHTMLFrameElement3(iface: *mut IHTMLFrameElement3) -> *mut HTMLFrameElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLFrameElement, IHTMLFrameElement3_iface)) as *mut HTMLFrameElement
}
