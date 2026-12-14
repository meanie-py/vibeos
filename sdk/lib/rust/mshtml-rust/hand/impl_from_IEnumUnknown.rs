unsafe fn impl_from_IEnumUnknown(iface: *mut IEnumUnknown) -> *mut EnumUnknown {
    (iface as *mut u8).sub(core::mem::offset_of!(EnumUnknown, IEnumUnknown_iface)) as *mut EnumUnknown
}
