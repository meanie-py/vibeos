unsafe fn elem_from_HTMLDOMNode(iface: *mut HTMLDOMNode) -> *mut HTMLElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLElement, node)) as *mut HTMLElement
}
