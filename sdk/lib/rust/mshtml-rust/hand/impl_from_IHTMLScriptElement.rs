unsafe fn impl_from_IHTMLScriptElement(iface: *mut IHTMLScriptElement) -> *mut HTMLScriptElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLScriptElement, IHTMLScriptElement_iface)) as *mut HTMLScriptElement
}
