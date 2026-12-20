//! `config.c`: ReactOS has neither a Wine data directory nor a build directory.

use crate::win::c_char;

#[no_mangle]
pub extern "C" fn wine_get_data_dir() -> *const c_char {
    core::ptr::null()
}

#[no_mangle]
pub extern "C" fn wine_get_build_dir() -> *const c_char {
    core::ptr::null()
}
