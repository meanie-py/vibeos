unsafe fn impl_from_IHTMLSelectionObject(iface: *mut IHTMLSelectionObject) -> *mut HTMLSelectionObject {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLSelectionObject, IHTMLSelectionObject_iface)) as *mut HTMLSelectionObject
}
