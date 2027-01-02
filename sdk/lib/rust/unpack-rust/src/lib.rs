//! Archives unpack inside the chosen folder. What zipfldr, cabview, extrac32, cabinet's Extract, rapps and
//! setup16 share for that.
#![cfg_attr(not(test), no_std)]

#[cfg(windows)]
pub mod file;
pub mod name;

#[cfg(windows)]
pub use file::Pending;
pub use name::below;
