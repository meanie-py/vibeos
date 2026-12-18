//! `guard_check_icall.c`: no-op Control Flow Guard hooks. llvm-mingw's libc++/libc++abi
//! are compiled with CFG and reference these; ReactOS does not use CFG.

/// The check hook: validates an indirect call target, which without CFG means nothing.
unsafe extern "C" fn __guard_check_icall_nop() {}

#[no_mangle]
pub static mut __guard_check_icall_fptr: unsafe extern "C" fn() = __guard_check_icall_nop;

// The dispatch hook must CALL the target, which arrives in a register (rax on amd64, ecx on
// i386, x15 on arm64): a naked tail jump, as the C's `__attribute__((naked))` bodies are.
// rustc does not decorate names inside asm, so i386 spells the C symbol `___guard_...`.
#[cfg(target_arch = "x86_64")]
core::arch::global_asm!(
    ".text",
    ".globl __guard_dispatch_icall_nop",
    "__guard_dispatch_icall_nop:",
    "jmp rax",
);
#[cfg(target_arch = "x86")]
core::arch::global_asm!(
    ".text",
    ".globl ___guard_dispatch_icall_nop",
    "___guard_dispatch_icall_nop:",
    "jmp ecx",
);
#[cfg(target_arch = "aarch64")]
core::arch::global_asm!(
    ".text",
    ".globl __guard_dispatch_icall_nop",
    "__guard_dispatch_icall_nop:",
    "br x15",
);

extern "C" {
    fn __guard_dispatch_icall_nop();
}

#[no_mangle]
pub static mut __guard_dispatch_icall_fptr: unsafe extern "C" fn() = __guard_dispatch_icall_nop;
