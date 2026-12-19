//! `loader.c`: Wine's dlopen family over the Win32 loader. The error buffers are never
//! written, as in the C.

use crate::win::*;

#[no_mangle]
pub unsafe extern "C" fn wine_dlsym(handle: *mut c_void, symbol: *const c_char, _error: *mut c_char, _errorsize: usize) -> *mut c_void {
    GetProcAddress(handle, symbol)
}

#[no_mangle]
pub unsafe extern "C" fn wine_dlopen(filename: *const c_char, _flag: c_int, _error: *mut c_char, _errorsize: usize) -> *mut c_void {
    LoadLibraryA(filename)
}

#[no_mangle]
pub unsafe extern "C" fn wine_dlclose(handle: *mut c_void, _error: *mut c_char, _errorsize: usize) -> c_int {
    FreeLibrary(handle)
}
