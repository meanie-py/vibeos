//! The cpp.c/except.c (C++ EH) difftest. Its rows are in `cpp/win64.rs`: the pair is the
//! Win64 design, and build.rs leaves it out on a 32-bit x86 test target, because i386 C++ EH
//! is frame-based SEH (except_i386.c), a different reference nothing here models. This file
//! only picks the arch; `harness = false` needs a `main` either way.

#[cfg(not(target_arch = "x86"))]
#[path = "cpp/win64.rs"]
mod win64;

fn main() {
    #[cfg(not(target_arch = "x86"))]
    win64::main();
    #[cfg(target_arch = "x86")]
    println!("cpp: skipped on 32-bit x86 (Win64 C++ EH only; see tests/cpp.rs)");
}
