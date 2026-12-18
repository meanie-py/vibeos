//! dmusicshared — dmusic's band.c / dmobject.c / wave.c (with download.c, whose `download`
//! struct wave.c reads), as ONE staticlib (libdmusicshared_rust.a) that the DirectMusic
//! siblings link. Wine compiles these four C files into dmusic AND, from ../dmusic, into
//! dmband, dmime, dmcompos, dmloader, dmstyle and dmscript. The translated bodies live once,
//! in dmusic-rust, and are path-included here with dmusic's own bindgen island, so their
//! layouts are dmusic's. They are not compiled into each sibling's crate, because every sibling
//! has its own pruned island the bodies would not resolve against. Each sibling's prelude
//! already declares these functions as `extern "C"` (the C shims used to define them). Now the
//! `engine:dmusicshared_rust` link entry defines them.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

// dmusic's island. The nested #[path]s inside it resolve against its own directory.
#[path = "../../dmusic-rust/src/types.rs"]
pub mod types;
#[macro_use]
pub mod prelude; // dmusic's prelude, minus the re-exports of modules not compiled here

// Top-level #[path]s: one inside an inline `mod dmusic {}` would resolve through a
// nonexistent src/dmusic/ directory. Re-exported under the `crate::dmusic::X` paths the
// bodies use for each other.
#[path = "../../dmusic-rust/src/dmusic/band.rs"]
pub mod dmusic_band;
#[path = "../../dmusic-rust/src/dmusic/dmobject.rs"]
pub mod dmusic_dmobject;
#[path = "../../dmusic-rust/src/dmusic/download.rs"]
pub mod dmusic_download;
#[path = "../../dmusic-rust/src/dmusic/wave.rs"]
pub mod dmusic_wave;
#[allow(clippy::module_inception)]
pub mod dmusic {
    pub use crate::dmusic_band as band;
    pub use crate::dmusic_dmobject as dmobject;
    pub use crate::dmusic_download as download;
    pub use crate::dmusic_wave as wave;
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
