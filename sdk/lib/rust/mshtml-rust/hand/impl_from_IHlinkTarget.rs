unsafe fn impl_from_IHlinkTarget(iface: *mut IHlinkTarget) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IHlinkTarget_iface)) as *mut HTMLDocument
}
