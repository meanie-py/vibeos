// HAND-PORTED (miniport.c PciIdeXDebugPrint): a C-variadic definition is `c_variadic`, which
// stable Rust does not have. The exported variadic symbol is a varargs-rust va_entry! thunk
// (src/va_entries.rs; drivers/storage/ide/pciidex/rust_varargs_shim.c until 2026-12-21); it
// hands this fixed-arity twin a POINTER to its va_list, and the level filter -- the only
// policy -- stays here. vDbgPrintEx (NTAPI) takes the va_list by value: a `char *` on every
// Windows target, so the call reads it through the pointer, as the shim's forwarder did.
extern "system" {
    fn vDbgPrintEx(ComponentId: ULONG, Level: ULONG, Format: PCCH, ap: *mut core::ffi::c_char) -> ULONG;
}

#[no_mangle]
pub unsafe extern "C" fn PciIdeXDebugPrint_v(
    mut DebugPrintLevel: ULONG,
    DebugMessage: PCCHAR,
    ap: *mut c_void,
) {
    /* Check if we can print anything */
    if DebugPrintLevel <= PciIdeDebug {
        DebugPrintLevel = 0;
    }
    vDbgPrintEx(DPFLTR_PCIIDE_ID as ULONG, DebugPrintLevel, DebugMessage as PCCH, *(ap as *mut *mut core::ffi::c_char));
}
