unsafe fn impl_from_nsIInputStream(iface: *mut nsIInputStream) -> *mut nsProtocolStream {
    (iface as *mut u8).sub(core::mem::offset_of!(nsProtocolStream, nsIInputStream_iface)) as *mut nsProtocolStream
}
