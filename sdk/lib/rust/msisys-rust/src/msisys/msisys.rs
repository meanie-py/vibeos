use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    pclsid: REFCLSID,
    piid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    FIXME!("\n");
    CLASS_E_CLASSNOTAVAILABLE
}
