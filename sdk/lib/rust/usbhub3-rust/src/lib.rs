//! usbhub3 — Rust translation of drivers/usb/usbhub3.
//! staticlib → libusbhub3_rust.a, cohab-linked into the cmake-built usbhub3
//! (kernel-mode module type `kmdfdriver`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 51 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]
// C++ member calls through an object pointer (`m_Port->m_Hub->RequestHubReset()`) become
// `(*(*p).m_Hub).RequestHubReset()`: the autoref names exactly the object the C++ called the
// method on, as in cicero-rust.
#![allow(dangerous_implicit_autorefs)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh usbhub3)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod usbhub3 {
    pub mod wdf_contexts; // generated: WDF_DECLARE_CONTEXT_TYPE (wdf_contexts.py)
    pub mod cpp_classes; // generated: rustconv port cppapp
    pub mod guid; // C data: `port data`
    pub mod hubutil_h_h;
    pub mod hubdriver_h_h;
    pub mod desccheck_h_h;
    pub mod smengine_h_h;
    pub mod hubsm_cpp_h;
    pub mod hubsm_h_h;
    pub mod fdo_cpp_h;
    pub mod hubregistry_cpp_h;
    pub mod hubreq_cpp_h;
    pub mod fanout_cpp_h;
    pub mod upstream_cpp_h;
    pub mod ucxlink_cpp_h;
    pub mod hubdrom_cpp_h;
    pub mod portsm_h_h;
    pub mod portsm_cpp_h;
    pub mod portsm_port_cpp_h;
    pub mod portsm_frames_cpp_h;
    pub mod hubport_cpp_h;
    pub mod portxfer_cpp_h;
    pub mod devsm_cpp_h;
    pub mod devsm_h_h;
    pub mod devsm_enum_cpp_h;
    pub mod devsm_desc_cpp_h;
    pub mod devsm_hub_cpp_h;
    pub mod devsm_zero_cpp_h;
    pub mod devsm_report_cpp_h;
    pub mod devsm_remove_cpp_h;
    pub mod devsm_config_cpp_h;
    pub mod devsm_lpm_cpp_h;
    pub mod devsm_boot_cpp_h;
    pub mod devsm_reenum_cpp_h;
    pub mod hubchild_cpp_h;
    pub mod childpdo_cpp_h;
    pub mod devmisc_cpp_h;
    pub mod devhcd_cpp_h;
    pub mod hubioctl_cpp_h;
    pub mod hubid_cpp_h;
    pub mod devreq_cpp_h;
    pub mod devlpm_cpp_h;
    pub mod devdesc_cpp_h;
    pub mod hubmsos_cpp_h;
    pub mod devconfig_cpp_h;
    pub mod bootdev_cpp_h;
    pub mod idlesm_cpp_h;
    pub mod idlesm_h_h;
    pub mod suspend_cpp_h;
    pub mod hubreq_h_h;
    pub mod fdo_h_h;
    pub mod hubport_h_h;
    pub mod hubchild_h_h;
    pub mod hubid_h_h;
    pub mod childpdo_h_h;
    pub mod desccheck_cpp_h;
    pub mod entry_cpp_h;
    pub mod errreport_cpp_h;
    pub mod hubregistry_h_h;
    pub mod hubtunnel_cpp_h;
    pub mod portconn_cpp_h;
    pub mod hubwmi_cpp_h;
    pub mod portacpi_cpp_h;
    pub mod devreq_h_h;
    pub mod hubdescval_cpp_h;
    pub mod hubsha1_cpp_h;
    pub mod hubutil_cpp_h;
    pub mod devsm_stopped_cpp_h;
    pub mod devsm_power_cpp_h;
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
