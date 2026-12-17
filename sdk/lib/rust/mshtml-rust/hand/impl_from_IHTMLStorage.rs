unsafe fn impl_from_IHTMLStorage(iface: *mut IHTMLStorage) -> *mut HTMLStorage {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStorage, IHTMLStorage_iface)) as *mut HTMLStorage
}
