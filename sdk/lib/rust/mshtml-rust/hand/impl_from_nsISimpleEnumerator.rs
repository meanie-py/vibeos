unsafe fn impl_from_nsISimpleEnumerator(iface: *mut nsISimpleEnumerator) -> *mut nsSingletonEnumerator {
    (iface as *mut u8).sub(core::mem::offset_of!(nsSingletonEnumerator, nsISimpleEnumerator_iface)) as *mut nsSingletonEnumerator
}
