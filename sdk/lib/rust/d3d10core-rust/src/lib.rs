//! d3d10core — Rust translation of dll/directx/wine/d3d10core/d3d10core_main.c, hand-ported.
//! D3D10CoreCreateDevice asks d3d11's DXGI device factory for a device and hands back its
//! ID3D10Device face. D3D10CoreRegisterLayers is unimplemented, as in Wine.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types)]

#[macro_use]
extern crate winedebug_rust;

use core::ffi::{c_char, c_void};

type HRESULT = i32;
type HMODULE = *mut c_void;
/// `D3D_FEATURE_LEVEL`, an enum: 32 bits.
type D3D_FEATURE_LEVEL = u32;

const S_OK: HRESULT = 0;
const E_NOTIMPL: HRESULT = 0x8000_4001u32 as i32;
const E_FAIL: HRESULT = 0x8000_4005u32 as i32;

#[repr(C)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

/// `IID_ID3D10Device` (sdk/include/psdk/d3d10.idl). The C defined it in this TU through
/// initguid.h, so it is defined here too.
static IID_ID3D10Device: GUID = GUID {
    data1: 0x9b7e4c0f,
    data2: 0x342c,
    data3: 0x4106,
    data4: [0xa1, 0x9f, 0x4f, 0x27, 0x04, 0xf6, 0x89, 0xf0],
};

/// IUnknown's vtable: the three slots every COM interface starts with.
#[repr(C)]
struct IUnknownVtbl {
    QueryInterface: unsafe extern "system" fn(*mut IUnknown, *const GUID, *mut *mut c_void) -> HRESULT,
    AddRef: unsafe extern "system" fn(*mut IUnknown) -> u32,
    Release: unsafe extern "system" fn(*mut IUnknown) -> u32,
}
#[repr(C)]
struct IUnknown {
    lpVtbl: *const IUnknownVtbl,
}

extern "system" {
    fn LoadLibraryA(name: *const c_char) -> HMODULE;
    fn FreeLibrary(module: HMODULE) -> i32;
    /// dxgi.dll's device factory (dxgi.spec), which d3d11 implements.
    fn DXGID3D10CreateDevice(
        d3d11: HMODULE,
        factory: *mut c_void,
        adapter: *mut c_void,
        flags: u32,
        feature_levels: *const D3D_FEATURE_LEVEL,
        level_count: u32,
        device: *mut *mut c_void,
    ) -> HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CoreRegisterLayers() -> HRESULT {
    TRACE!("\n");

    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CoreCreateDevice(
    factory: *mut c_void,
    adapter: *mut c_void,
    flags: u32,
    mut feature_level: D3D_FEATURE_LEVEL,
    device: *mut *mut c_void,
) -> HRESULT {
    let mut dxgi_device: *mut IUnknown = core::ptr::null_mut();

    TRACE!(
        "factory %p, adapter %p, flags %#x, feature_level %#x, device %p.\n",
        factory,
        adapter,
        flags,
        feature_level,
        device
    );

    let d3d11 = LoadLibraryA(b"d3d11.dll\0".as_ptr() as *const c_char);
    let mut hr = DXGID3D10CreateDevice(
        d3d11,
        factory,
        adapter,
        flags,
        &mut feature_level,
        1,
        &mut dxgi_device as *mut *mut IUnknown as *mut *mut c_void,
    );
    FreeLibrary(d3d11);
    if hr < 0 {
        WARN!("Failed to create device, hr %#lx.\n", hr);
        return hr;
    }

    hr = ((*(*dxgi_device).lpVtbl).QueryInterface)(dxgi_device, &IID_ID3D10Device, device);
    ((*(*dxgi_device).lpVtbl).Release)(dxgi_device);
    if hr < 0 {
        ERR!("Failed to query ID3D10Device interface, returning E_FAIL.\n");
        return E_FAIL;
    }

    S_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hresults_are_the_sdk_values() {
        assert_eq!(E_NOTIMPL as u32, 0x8000_4001);
        assert_eq!(E_FAIL as u32, 0x8000_4005);
        assert_eq!(core::mem::size_of::<GUID>(), 16);
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
