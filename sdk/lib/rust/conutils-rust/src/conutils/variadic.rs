//! sdk/lib/conutils/conutils_variadic_shims.c as Rust on STABLE (1.92): the six `...` console
//! entry points as per-arch asm trampolines. Stable Rust cannot define a C-variadic function
//! (c_variadic is stable from 1.100: swap these for `args: ...` definitions then,
//! rust-1.100-bump-plan.md §3c). Each trampoline builds the `va_list`
//! exactly as the C compiler's `va_start` would and calls a plain Rust function with the fixed
//! arguments plus that `va_list`:
//!
//! - i386 cdecl: the `va_list` is the address of the first variadic stack slot.
//! - amd64 (MS x64): spill rcx/rdx/r8/r9 to their home slots, so register and stack varargs are
//!   contiguous; the `va_list` points at the first variadic home slot. A real frame (32 bytes of
//!   shadow space, two outgoing stack slots, 16-aligned): the callee owns the home area, so a
//!   tail jump would let the core overwrite the very slots the `va_list` points into.
//! - arm64 (Windows): variadic arguments, floats included, travel in x0-x7 then the stack; spill
//!   x0-x7 to a 64-byte block directly below the incoming stack arguments, and the `va_list`
//!   is a `char*` into it.
//!
//! amd64 and arm64 carry .seh_* unwind records (the crt-shared-rust except_*.rs precedent):
//! these are non-leaf frames, and without .pdata RtlVirtualUnwind would treat them as leaves and
//! mis-unwind through them. i386 SEH is frame-based (fs:[0]) and needs none.

use core::ffi::c_void;
use ntdll_sys::nt::*;

use crate::conutils::outstream::{
    ConMsgPrintfV, ConPrintfV, ConResMsgPrintfExV, ConResMsgPrintfV, ConResPrintfExV,
    ConResPrintfV,
};
use crate::conutils::stream::CON_STREAM;

/// The C clears it before forwarding: the arguments are a va_list, never an array.
const FORMAT_MESSAGE_ARGUMENT_ARRAY: u32 = 0x0000_2000;

// The three Msg variants mask the flag and pass a POINTER to the va_list, as the C does.
unsafe extern "C" fn msg_printf(
    Stream: *mut CON_STREAM,
    dwFlags: u32,
    lpSource: *const c_void,
    dwMessageId: u32,
    dwLanguageId: u32,
    mut va: va_list,
) -> i32 {
    ConMsgPrintfV(
        Stream,
        dwFlags & !FORMAT_MESSAGE_ARGUMENT_ARRAY,
        lpSource,
        dwMessageId,
        dwLanguageId,
        &mut va,
    )
}

unsafe extern "C" fn res_msg_printf_ex(
    Stream: *mut CON_STREAM,
    hInstance: HINSTANCE,
    dwFlags: u32,
    uID: u32,
    LanguageId: LANGID,
    mut va: va_list,
) -> i32 {
    ConResMsgPrintfExV(
        Stream,
        hInstance,
        dwFlags & !FORMAT_MESSAGE_ARGUMENT_ARRAY,
        uID,
        LanguageId,
        &mut va,
    )
}

unsafe extern "C" fn res_msg_printf(
    Stream: *mut CON_STREAM,
    dwFlags: u32,
    uID: u32,
    mut va: va_list,
) -> i32 {
    ConResMsgPrintfV(Stream, dwFlags & !FORMAT_MESSAGE_ARGUMENT_ARRAY, uID, &mut va)
}

// ---- i386 ----------------------------------------------------------------------------------
// At entry [esp] = return address, [esp+4+4k] = argument k. Push the va_list then the fixed
// arguments last to first, call, and let the caller pop its own arguments (cdecl).
#[cfg(target_arch = "x86")]
macro_rules! trampoline {
    ($name:literal, 2, $t:path) => {
        core::arch::global_asm!(
            ".text", ".p2align 4",
            concat!(".globl _", $name),
            concat!(".def _", $name, "; .scl 2; .type 32; .endef"),
            concat!("_", $name, ":"),
            "push ebp", "mov ebp, esp",
            "lea eax, [ebp + 16]", "push eax",
            "push dword ptr [ebp + 12]", "push dword ptr [ebp + 8]",
            "call {t}", "mov esp, ebp", "pop ebp", "ret",
            t = sym $t,
        );
    };
    ($name:literal, 3, $t:path) => {
        core::arch::global_asm!(
            ".text", ".p2align 4",
            concat!(".globl _", $name),
            concat!(".def _", $name, "; .scl 2; .type 32; .endef"),
            concat!("_", $name, ":"),
            "push ebp", "mov ebp, esp",
            "lea eax, [ebp + 20]", "push eax",
            "push dword ptr [ebp + 16]", "push dword ptr [ebp + 12]", "push dword ptr [ebp + 8]",
            "call {t}", "mov esp, ebp", "pop ebp", "ret",
            t = sym $t,
        );
    };
    ($name:literal, 4, $t:path) => {
        core::arch::global_asm!(
            ".text", ".p2align 4",
            concat!(".globl _", $name),
            concat!(".def _", $name, "; .scl 2; .type 32; .endef"),
            concat!("_", $name, ":"),
            "push ebp", "mov ebp, esp",
            "lea eax, [ebp + 24]", "push eax",
            "push dword ptr [ebp + 20]", "push dword ptr [ebp + 16]",
            "push dword ptr [ebp + 12]", "push dword ptr [ebp + 8]",
            "call {t}", "mov esp, ebp", "pop ebp", "ret",
            t = sym $t,
        );
    };
    ($name:literal, 5, $t:path) => {
        core::arch::global_asm!(
            ".text", ".p2align 4",
            concat!(".globl _", $name),
            concat!(".def _", $name, "; .scl 2; .type 32; .endef"),
            concat!("_", $name, ":"),
            "push ebp", "mov ebp, esp",
            "lea eax, [ebp + 28]", "push eax",
            "push dword ptr [ebp + 24]", "push dword ptr [ebp + 20]", "push dword ptr [ebp + 16]",
            "push dword ptr [ebp + 12]", "push dword ptr [ebp + 8]",
            "call {t}", "mov esp, ebp", "pop ebp", "ret",
            t = sym $t,
        );
    };
}

// ---- amd64 ---------------------------------------------------------------------------------
// After `sub rsp, 56` the caller's frame is at rsp+56: return address at +56, argument k at
// rsp+64+8k (k = 0..3 the home slots just spilled). The fixed register arguments are still in
// rcx/rdx/r8/r9; the va_list goes in argument slot N.
#[cfg(target_arch = "x86_64")]
macro_rules! x64_prologue {
    ($name:literal) => {
        concat!(
            ".text\n.p2align 4\n.globl ", $name, "\n.def ", $name,
            "; .scl 2; .type 32; .endef\n.seh_proc ", $name, "\n", $name, ":\n",
            "mov [rsp + 8], rcx\nmov [rsp + 16], rdx\nmov [rsp + 24], r8\nmov [rsp + 32], r9\n",
            "sub rsp, 56\n.seh_stackalloc 56\n.seh_endprologue\n"
        )
    };
}
#[cfg(target_arch = "x86_64")]
macro_rules! trampoline {
    ($name:literal, 2, $t:path) => {
        core::arch::global_asm!(
            x64_prologue!($name),
            "lea r8, [rsp + 80]",
            "call {t}", "add rsp, 56", "ret", ".seh_endproc",
            t = sym $t,
        );
    };
    ($name:literal, 3, $t:path) => {
        core::arch::global_asm!(
            x64_prologue!($name),
            "lea r9, [rsp + 88]",
            "call {t}", "add rsp, 56", "ret", ".seh_endproc",
            t = sym $t,
        );
    };
    ($name:literal, 4, $t:path) => {
        core::arch::global_asm!(
            x64_prologue!($name),
            "lea rax, [rsp + 96]", "mov [rsp + 32], rax",
            "call {t}", "add rsp, 56", "ret", ".seh_endproc",
            t = sym $t,
        );
    };
    ($name:literal, 5, $t:path) => {
        core::arch::global_asm!(
            x64_prologue!($name),
            "mov rax, [rsp + 96]", "mov [rsp + 32], rax",
            "lea rax, [rsp + 104]", "mov [rsp + 40], rax",
            "call {t}", "add rsp, 56", "ret", ".seh_endproc",
            t = sym $t,
        );
    };
}

// ---- arm64 ---------------------------------------------------------------------------------
// Spill x0-x7 to [sp, sp+64) just below the incoming stack arguments, then save fp/lr below
// that: the spill block starts at sp+16 and the va_list for N fixed arguments is sp+16+8N,
// passed in xN (fixed arguments x0..x(N-1) are untouched).
#[cfg(target_arch = "aarch64")]
macro_rules! a64_tramp {
    ($name:literal, $va:literal, $t:path) => {
        core::arch::global_asm!(
            ".text", ".p2align 2",
            concat!(".globl ", $name),
            concat!(".def ", $name, "; .scl 2; .type 32; .endef"),
            concat!(".seh_proc ", $name),
            concat!($name, ":"),
            "sub sp, sp, #64", ".seh_stackalloc 64",
            "stp x0, x1, [sp, #0]", ".seh_nop",
            "stp x2, x3, [sp, #16]", ".seh_nop",
            "stp x4, x5, [sp, #32]", ".seh_nop",
            "stp x6, x7, [sp, #48]", ".seh_nop",
            "stp x29, x30, [sp, #-16]!", ".seh_save_fplr_x 16",
            ".seh_endprologue",
            $va,
            "bl {t}",
            "ldp x29, x30, [sp], #16",
            "add sp, sp, #64",
            "ret",
            ".seh_endproc",
            t = sym $t,
        );
    };
}
#[cfg(target_arch = "aarch64")]
macro_rules! trampoline {
    ($name:literal, 2, $t:path) => { a64_tramp!($name, "add x2, sp, #32", $t); };
    ($name:literal, 3, $t:path) => { a64_tramp!($name, "add x3, sp, #40", $t); };
    ($name:literal, 4, $t:path) => { a64_tramp!($name, "add x4, sp, #48", $t); };
    ($name:literal, 5, $t:path) => { a64_tramp!($name, "add x5, sp, #56", $t); };
}

// The six entry points: name, number of fixed arguments, the va_list function they call.
trampoline!("ConPrintf", 2, ConPrintfV); // (Stream, szStr, ...)
trampoline!("ConResPrintf", 2, ConResPrintfV); // (Stream, uID, ...)
trampoline!("ConResPrintfEx", 4, ConResPrintfExV); // (Stream, hInstance, uID, LanguageId, ...)
trampoline!("ConMsgPrintf", 5, msg_printf); // (Stream, dwFlags, lpSource, dwMessageId, dwLanguageId, ...)
trampoline!("ConResMsgPrintf", 3, res_msg_printf); // (Stream, dwFlags, uID, ...)
trampoline!("ConResMsgPrintfEx", 5, res_msg_printf_ex); // (Stream, hInstance, dwFlags, uID, LanguageId, ...)
