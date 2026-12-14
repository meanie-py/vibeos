unsafe fn impl_from_IHTMLIFrameElement(iface: *mut IHTMLIFrameElement) -> *mut HTMLIFrame {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLIFrame, IHTMLIFrameElement_iface)) as *mut HTMLIFrame
}
