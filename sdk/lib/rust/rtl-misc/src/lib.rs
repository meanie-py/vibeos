//! rtl-misc: the genuinely-open rtl/ leaves (res / memstream / registry) not
//! covered by lane-C's rtl-diag / rtl-bootdata / rtl-rangelist / rtl-rxact sweep.
//! Banked Opus translations, DeepSeek-ground, reviewed against the C, smoked.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod shared;

#[cfg(feature = "cabi")]
pub mod res;
#[cfg(feature = "cabi")]
pub mod memstream;
#[cfg(feature = "cabi")]
pub mod registry;
#[cfg(feature = "cabi")]
pub mod memres;

/// `*destination = value` through a pointer the caller gave. A bad one faults there, where the
/// caller's own handler can take it, as in the C; the std stores panic and end the program.
#[cfg(feature = "cabi")]
pub(crate) unsafe fn store<T: Copy>(destination: *mut T, value: T) {
    ntkrnl_sys::rtl::RtlCopyMemory(destination.cast(), (&raw const value).cast(), core::mem::size_of::<T>());
}
