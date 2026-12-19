//! d3dx10_38 — Rust translation of dll/directx/wine/d3dx10_38/d3dx10_38_main.c, hand-ported.
//! The DLL's only code is D3DX10CheckVersion. Every other export in d3dx10_38.spec forwards
//! to d3dx10_43 or is a spec stub, and DllMain is msvcrtex's default, as it was for the C.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case)]

/// `D3D10_SDK_VERSION` (sdk/include/psdk/d3d10.idl).
const D3D10_SDK_VERSION: u32 = 29;
/// The DLL's own number. The C gets it from CMake: `add_d3dx10_forwarder(NN)` builds d3dx10_NN
/// with `-DD3DX10_SDK_VERSION=NN`. Here it comes from the same place, the target name
/// (`d3dx10_NN-rust`), so every forwarder crate has the same source.
const D3DX10_SDK_VERSION: u32 = version_from_name(env!("CARGO_PKG_NAME"));

/// `d3dx10_NN-rust` -> NN, at compile time; any other name fails the build.
const fn version_from_name(name: &str) -> u32 {
    let b = name.as_bytes();
    let prefix = b"d3dx10_";
    let mut i = 0;
    while i < prefix.len() {
        assert!(b[i] == prefix[i], "crate is not named d3dx10_NN-rust");
        i += 1;
    }
    let mut v = 0u32;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v * 10 + (b[i] - b'0') as u32;
        i += 1;
    }
    assert!(i > prefix.len() && b[i] == b'-', "crate is not named d3dx10_NN-rust");
    v
}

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
        assert_eq!(D3DX10_SDK_VERSION, 38);
        unsafe {
            assert_eq!(D3DX10CheckVersion(29, D3DX10_SDK_VERSION), 1);
            assert_eq!(D3DX10CheckVersion(29, D3DX10_SDK_VERSION + 1), 0);
            assert_eq!(D3DX10CheckVersion(28, D3DX10_SDK_VERSION), 0);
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
