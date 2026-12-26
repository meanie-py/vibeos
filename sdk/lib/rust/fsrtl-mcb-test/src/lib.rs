//! The shipping file itself; its tests stand at its end.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_imports
)]
#![cfg(test)]

extern crate generictable;
extern crate splaytree;

#[path = "../../fsrtl-rust/src/largemcb.rs"]
mod largemcb;
