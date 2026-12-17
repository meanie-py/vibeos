unsafe fn impl_from_IHTMLDOMTextNode(iface: *mut IHTMLDOMTextNode) -> *mut HTMLDOMTextNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMTextNode, IHTMLDOMTextNode_iface)) as *mut HTMLDOMTextNode
}
