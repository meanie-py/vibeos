//! The shipping file with its own tests: gdiplus-rust itself does not build for the host.
#![cfg(test)]

#[path = "../../gdiplus-rust/src/gdiplus/halftone.rs"]
mod halftone;
