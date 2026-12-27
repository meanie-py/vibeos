//! ob-rust — the Object Manager (Ob*/Obp*), extracted from ntoskrnl-rust
//! (crate-split Phase 1b). #[no_mangle] Ob*/Obp* symbols link via `extern crate
//! ob_rust`. No per-crate barrier (dead-mechanism; statics survive via callers).
#![no_std]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_assignments)]
#![allow(unused_mut)]
#![allow(unused_imports)]

pub use dbgprint_rust::dbg_print;

mod badclose;
pub mod devicemap;
mod dos_name;
mod ownership;
pub mod inherit_list;
pub mod obdir;
pub mod obhandle;
pub mod obinit;
pub mod oblife;
mod type_name;
pub mod oblink;
pub mod obname;
pub mod obref;
pub mod obsdcach;
pub mod obsecure;
pub mod obwait;
pub mod inlines;

/// Snapshot the ABI fields without borrowing the buffer or granting access.
/// Each caller must still justify its own unsafe `with_units` call.
#[inline]
fn unicode_parts(name: ntkrnl_sys::ddk::UNICODE_STRING) -> kernel_safety::UnicodeParts {
    kernel_safety::UnicodeParts {
        buffer: name.Buffer,
        length: name.Length,
        maximum_length: name.MaximumLength,
    }
}

// One ordinary Object Manager pointer reference per successful handle lookup.
pub(crate) const HANDLE_REFS: kernel_safety::ObjectReferences = kernel_safety::ObjectReferences {
    reference: ntkrnl_sys::ob::ObReferenceObject,
    dereference: ntkrnl_sys::ob::ObDereferenceObject,
};
