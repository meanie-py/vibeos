//! dpnhupnp — Rust translation of dll/directx/wine/dpnhupnp/main.c, hand-ported. DirectPlay's
//! UPnP NAT helper is two stubs in Wine. DllCanUnloadNow / DllRegisterServer /
//! DllUnregisterServer come from Wine's wine_dll_canunload / wine_dll_register, as for the C.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case)]

#[macro_use]
extern crate winedebug_rust;

use core::ffi::c_void;
use win32macros_rust::debugstr_guid;

type HRESULT = i32;
const E_NOTIMPL: HRESULT = 0x8000_4001u32 as i32;
const E_FAIL: HRESULT = 0x8000_4005u32 as i32;

#[no_mangle]
pub unsafe extern "system" fn DirectPlayNATHelpCreate(pIID: *const c_void, ppv: *mut *mut c_void) -> HRESULT {
    FIXME!("(%p, %p) stub\n", pIID, ppv);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const c_void,
    riid: *const c_void,
    ppv: *mut *mut c_void,
) -> HRESULT {
    FIXME!("(%s, %s, %p)\n", debugstr_guid(rclsid), debugstr_guid(riid), ppv);
    E_FAIL
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
