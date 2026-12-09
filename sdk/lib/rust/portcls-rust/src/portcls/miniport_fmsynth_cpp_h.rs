use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "C" fn NewMiniportFmSynth(
    OutMiniport: *mut PMINIPORT,
    ClassId: REFCLSID,
) -> NTSTATUS {
    STATUS_UNSUCCESSFUL
}
