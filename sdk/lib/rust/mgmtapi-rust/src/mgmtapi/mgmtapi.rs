use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type LPSNMP_MGR_SESSION = PVOID;

// WINE_DEFAULT_DEBUG_CHANNEL(mgmtapi): Wine debug-channel registration macro. No runtime
// declaration is emitted here; debug output is routed through the DPRINT1!/ERR!/WARN! macros.

#[no_mangle]
pub unsafe extern "system" fn SnmpMgrOpen(
    hostname: *mut i8,
    community: *mut i8,
    timeout: i32,
    retries: i32,
) -> LPSNMP_MGR_SESSION {
    FIXME!("stub: %s, %s, %d, %d\n", hostname, community, timeout, retries);
    NULL
}
#[no_mangle]
pub unsafe extern "system" fn SnmpMgrTrapListen(available: *mut HANDLE) -> BOOL {
    FIXME!("stub: %p\n", available);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}
