use crate::prelude::*;
use core::ffi::c_void;

// handle.c is one `#ifdef HAVE_LCMS2` from its includes to its end, and config.h leaves
// HAVE_LCMS2 undefined: the TU compiles to nothing. (The bought preamble had translated
// its handle tables and their critical section anyway.)
