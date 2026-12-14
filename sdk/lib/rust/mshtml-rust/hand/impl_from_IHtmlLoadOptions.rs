unsafe fn impl_from_IHtmlLoadOptions(iface: *mut IHtmlLoadOptions) -> *mut HTMLLoadOptions {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLLoadOptions, IHtmlLoadOptions_iface)) as *mut HTMLLoadOptions
}
