unsafe fn impl_from_IHTMLDOMAttribute(iface: *mut IHTMLDOMAttribute) -> *mut HTMLDOMAttribute {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMAttribute, IHTMLDOMAttribute_iface)) as *mut HTMLDOMAttribute
}
