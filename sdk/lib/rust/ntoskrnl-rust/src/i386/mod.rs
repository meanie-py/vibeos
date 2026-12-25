//! amd64 MM code that i386 shared — translated from C.

// page.c is shared between i386 and amd64
pub mod page;

// kd/i386/kdserial.c — used by BOTH i386 and amd64 (per ntos.cmake which fed
// the same .c file into both arches). Shared x86 COM-port glue.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub mod kdserial;
