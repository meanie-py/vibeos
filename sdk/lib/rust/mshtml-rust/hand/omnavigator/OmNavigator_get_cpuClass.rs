unsafe extern "system" fn OmNavigator_get_cpuClass(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    // omnavigator.c: `#ifdef _WIN64` picks the string. _WIN64 is every 64-bit target, arm64
    // included, so the 64-bit build says "x64" there too.
    let _ = iface;
    #[cfg(target_pointer_width = "64")]
    const CPU_CLASS: [u16; 4] = [b'x' as u16, b'6' as u16, b'4' as u16, 0];
    #[cfg(not(target_pointer_width = "64"))]
    const CPU_CLASS: [u16; 4] = [b'x' as u16, b'8' as u16, b'6' as u16, 0];
    *p = SysAllocString(CPU_CLASS.as_ptr());
    if (*p).is_null() { E_OUTOFMEMORY } else { S_OK }
}
