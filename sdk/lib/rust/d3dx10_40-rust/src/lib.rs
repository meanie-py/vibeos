//! d3dx10_40 — Rust translation of dll/directx/wine/d3dx10_40/d3dx10_40_main.c, hand-ported.
//! The DLL's only code is D3DX10CheckVersion. Every other export in d3dx10_40.spec forwards
//! to d3dx10_43 or is a spec stub, and DllMain is msvcrtex's default, as it was for the C.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case)]

/// `D3D10_SDK_VERSION` (sdk/include/psdk/d3d10.idl).
const D3D10_SDK_VERSION: u32 = 29;
/// The D3DX10 SDK version this DLL implements: its name.
const D3DX10_SDK_VERSION: u32 = 40;

/// `BOOL WINAPI D3DX10CheckVersion(UINT d3dsdkvers, UINT d3dxsdkvers)`: whether the caller
/// was compiled against the matching d3d and d3dx libraries.
#[no_mangle]
pub unsafe extern "system" fn D3DX10CheckVersion(d3dsdkvers: u32, d3dxsdkvers: u32) -> i32 {
    (d3dsdkvers == D3D10_SDK_VERSION && d3dxsdkvers == D3DX10_SDK_VERSION) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_matching_pair_checks_out() {
        unsafe {
            assert_eq!(D3DX10CheckVersion(29, 40), 1);
            assert_eq!(D3DX10CheckVersion(29, 40 + 1), 0);
            assert_eq!(D3DX10CheckVersion(28, 40), 0);
            assert_eq!(D3DX10CheckVersion(0, 0), 0);
        }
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
