//! portcls — Rust translation of drivers/wdm/audio/backpln/portcls (resource.cpp was the
//! hand pilot; the other 40 TUs go through `port cppapp`).
//! staticlib → libportcls_rust.a, cohab-linked into the cmake-built portcls_shims
//! (kernel-mode module type `None`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 40 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

// The resource.cpp pilot (hand-ported before `port`), on its own narrow island
// (gen_driver_types.sh portcls_resource): resource_rust_bridge.h, not private.hpp.
macro_rules! kernel_assert {
    ($condition:expr) => {
        if !$condition {
            ntkrnl_sys::ddk::RtlAssert(
                concat!(stringify!($condition), "\0").as_ptr() as _,
                concat!(file!(), "\0").as_ptr() as _,
                line!(),
                core::ptr::null_mut(),
            );
        }
    };
}
macro_rules! PC_ASSERT_IRQL_EQUAL {
    ($level:expr) => {
        kernel_assert!((ntkrnl_sys::ke::KeGetCurrentIrql() as i32) == ($level as i32));
    };
}
pub mod resource;
pub mod resource_factory;
pub mod resource_owner;
pub mod resource_support;
pub mod resource_types; // bindgen island, per arch (gen_driver_types.sh portcls_resource)

pub mod types; // bindgen island, per arch (gen_driver_types.sh portcls)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod portcls {
    pub mod cpp_classes; // generated: rustconv port cppapp
    pub mod irp_cpp_h;
    pub mod private_hpp_h;
    pub mod connection_cpp_h;
    pub mod dma_slave_cpp_h;
    pub mod drm_port_cpp_h;
    pub mod filter_topology_cpp_h;
    pub mod filter_dmus_cpp_h;
    pub mod filter_wavecyclic_cpp_h;
    pub mod filter_wavepci_cpp_h;
    pub mod filter_wavert_cpp_h;
    pub mod interrupt_cpp_h;
    pub mod irpstream_cpp_h;
    pub mod miniport_dmus_cpp_h;
    pub mod pin_dmus_cpp_h;
    pub mod pin_wavecyclic_cpp_h;
    pub mod pin_wavepci_cpp_h;
    pub mod pin_wavert_cpp_h;
    pub mod port_dmus_cpp_h;
    pub mod port_topology_cpp_h;
    pub mod port_wavecyclic_cpp_h;
    pub mod port_wavepci_cpp_h;
    pub mod port_wavert_cpp_h;
    pub mod registry_cpp_h;
    pub mod service_group_cpp_h;
    pub mod unregister_cpp_h;
    pub mod version_cpp_h;
    pub mod adapter_cpp_h;
    pub mod api_cpp_h;
    pub mod dispatcher_cpp_h;
    pub mod dll_cpp_h;
    pub mod drm_cpp_h;
    pub mod miniport_cpp_h;
    pub mod miniport_fmsynth_cpp_h;
    pub mod pool_cpp_h;
    pub mod port_cpp_h;
    pub mod power_cpp_h;
    pub mod propertyhandler_cpp_h;
    pub mod purecall_cpp_h;
    pub mod undoc_cpp_h;
    pub mod port_wavertstream_cpp_h;
    pub mod guid; // C data: `port data`
}

// staticlib needs a panic handler + eh personality (no_std cohab); std supplies them under test.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
