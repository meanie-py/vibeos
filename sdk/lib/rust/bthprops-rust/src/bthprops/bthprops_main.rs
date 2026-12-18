use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn bthprops_no_radio(mut radio: HANDLE) -> BOOL {
    SetLastError(
        (if !radio.is_null() {
            ERROR_INVALID_HANDLE
        } else {
            ERROR_NO_MORE_ITEMS
        }) as DWORD,
    );
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothEnableDiscovery(radio: HANDLE, enabled: BOOL) -> BOOL {
    return bthprops_no_radio(radio);
}
#[no_mangle]
pub unsafe extern "system" fn BluetoothEnableIncomingConnections(radio: HANDLE, enabled: BOOL) -> BOOL {
    return bthprops_no_radio(radio);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothIsConnectable(radio: HANDLE) -> BOOL {
    TRACE!("(%p)\n", radio);
    bthprops_no_radio(radio)
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothIsDiscoverable(radio: HANDLE) -> BOOL {
    TRACE!("(%p)\n", radio);
    bthprops_no_radio(radio)
}
