unsafe fn impl_from_IHTMLScreen(iface: *mut IHTMLScreen) -> *mut HTMLScreen {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLScreen, IHTMLScreen_iface)) as *mut HTMLScreen
}
