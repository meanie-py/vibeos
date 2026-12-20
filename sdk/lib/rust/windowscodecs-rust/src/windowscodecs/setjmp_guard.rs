//! The setjmp frames for libpng's and libjpeg's error paths (was rust_setjmp_shim.c).
//!
//! Both libraries report a fatal error by longjmp'ing to a setjmp in their caller. The
//! frame that calls setjmp cannot be ordinary Rust: setjmp "returns twice", which Rust has
//! no way to express, so the optimizer may keep values in registers the second return
//! clobbers. Each guard is therefore written in assembly. It owns the setjmp frame, runs
//! the Rust body (the C function's code that FOLLOWS its setjmp) as a callback, and reports
//! which way control came back:
//!
//! * `wincodecs_png_guard(png, body, ctx, hr)`: `if (setjmp(png_jmpbuf(png))) return 1;
//!   *hr = body(ctx); return 0;`
//! * `wincodecs_jmp_guard(body, ctx, hr)`: the same with a jmp_buf in its own frame, whose
//!   address `body` receives (libjpeg's error_exit_fn longjmps through it).
//!
//! The instruction sequences are the ones clang emits for that C on each target, so the
//! CRT sees the setjmp it expects: amd64 and arm64 call msvcrt's `_setjmp(buf, frame)`
//! with the frame's stack pointer after the prologue, and the unwinding `longjmp` walks
//! back to that frame through these functions' unwind info (the `.seh_*` directives
//! below, which must match the prologue exactly). i386 calls `_setjmp3(buf, 0)`, which
//! unwinds by the fs:0 registration chain and needs no tables.
//!
//! longjmp crosses only Rust frames that hold nothing to drop (the bodies are C
//! translations over raw pointers), and the libraries' own frames, as it did in the C.

use crate::prelude::*;

extern "C" {
    /// msvcrt's longjmp. Its address is also what `png_jmpbuf` registers with libpng.
    fn longjmp(buf: *mut c_void, value: c_int) -> !;
    #[cfg(not(target_arch = "x86"))]
    fn _setjmp(buf: *mut c_void, frame: *mut c_void) -> c_int;
    #[cfg(target_arch = "x86")]
    fn _setjmp3(buf: *mut c_void, count: c_int, ...) -> c_int;
}

/// `sizeof(jmp_buf)` (sdk/include/vcruntime/setjmp.h): `_JBLEN` slots of `_JBTYPE`.
#[cfg(target_arch = "x86_64")]
const JMP_BUF_SIZE: usize = 16 * 16; // _SETJMP_FLOAT128
#[cfg(target_arch = "aarch64")]
const JMP_BUF_SIZE: usize = 24 * 8; // unsigned __int64
#[cfg(target_arch = "x86")]
const JMP_BUF_SIZE: usize = 16 * 4; // int

/// libjpeg's error_exit_fn: `longjmp(*(jmp_buf*)cinfo->client_data, 1)`.
pub unsafe fn wincodecs_longjmp(jmpbuf: *mut c_void) -> ! {
    longjmp(jmpbuf, 1)
}

// Declared here, defined by the assembly below.
extern "C" {
    pub fn wincodecs_png_guard(
        png: png_structp,
        body: unsafe extern "C" fn(ctx: *mut c_void) -> HRESULT,
        ctx: *mut c_void,
        hr: *mut HRESULT,
    ) -> c_int;
    pub fn wincodecs_jmp_guard(
        body: unsafe extern "C" fn(ctx: *mut c_void, jmpbuf: *mut c_void) -> HRESULT,
        ctx: *mut c_void,
        hr: *mut HRESULT,
    ) -> c_int;
}

// amd64. png: three pushes + 32 bytes of home space, so the frame (rsp after the prologue)
// is 16-aligned and is what _setjmp records. jmp: the same plus the 256-byte jmp_buf at
// rsp+32.
#[cfg(target_arch = "x86_64")]
core::arch::global_asm!(
    ".globl wincodecs_png_guard",
    ".def wincodecs_png_guard; .scl 2; .type 32; .endef",
    ".p2align 4",
    "wincodecs_png_guard:",
    ".seh_proc wincodecs_png_guard",
    "    pushq %rsi",
    "    .seh_pushreg %rsi",
    "    pushq %rdi",
    "    .seh_pushreg %rdi",
    "    pushq %rbx",
    "    .seh_pushreg %rbx",
    "    subq $32, %rsp",
    "    .seh_stackalloc 32",
    "    .seh_endprologue",
    "    movq %r9, %rsi",           // hr
    "    movq %r8, %rbx",           // ctx
    "    movq %rdx, %rdi",          // body
    "    leaq {longjmp}(%rip), %rdx",
    "    movl ${jb}, %r8d",
    "    callq {png_set_longjmp_fn}", // png_jmpbuf(png)
    "    movq %rsp, %rdx",
    "    movq %rax, %rcx",
    "    callq {setjmp}",
    "    movl %eax, %ecx",
    "    movl $1, %eax",
    "    testl %ecx, %ecx",
    "    jne 2f",
    "    movq %rbx, %rcx",
    "    callq *%rdi",
    "    movl %eax, (%rsi)",
    "    xorl %eax, %eax",
    "2:",
    "    addq $32, %rsp",
    "    popq %rbx",
    "    popq %rdi",
    "    popq %rsi",
    "    retq",
    ".seh_endproc",
    "",
    ".globl wincodecs_jmp_guard",
    ".def wincodecs_jmp_guard; .scl 2; .type 32; .endef",
    ".p2align 4",
    "wincodecs_jmp_guard:",
    ".seh_proc wincodecs_jmp_guard",
    "    pushq %rsi",
    "    .seh_pushreg %rsi",
    "    pushq %rdi",
    "    .seh_pushreg %rdi",
    "    pushq %rbx",
    "    .seh_pushreg %rbx",
    "    subq ${frame}, %rsp",
    "    .seh_stackalloc {frame}",
    "    .seh_endprologue",
    "    movq %r8, %rsi",           // hr
    "    movq %rdx, %rbx",          // ctx
    "    movq %rcx, %rdi",          // body
    "    movq %rsp, %rdx",
    "    leaq 32(%rsp), %rcx",      // the jmp_buf
    "    callq {setjmp}",
    "    movl %eax, %ecx",
    "    movl $1, %eax",
    "    testl %ecx, %ecx",
    "    jne 2f",
    "    leaq 32(%rsp), %rdx",
    "    movq %rbx, %rcx",
    "    callq *%rdi",
    "    movl %eax, (%rsi)",
    "    xorl %eax, %eax",
    "2:",
    "    addq ${frame}, %rsp",
    "    popq %rbx",
    "    popq %rdi",
    "    popq %rsi",
    "    retq",
    ".seh_endproc",
    longjmp = sym longjmp,
    png_set_longjmp_fn = sym png_set_longjmp_fn,
    setjmp = sym _setjmp,
    jb = const JMP_BUF_SIZE,
    frame = const 32 + JMP_BUF_SIZE,
    options(att_syntax)
);

// arm64. The frame (sp after the prologue) is what _setjmp records; the epilogue is
// described too, as clang does.
#[cfg(target_arch = "aarch64")]
core::arch::global_asm!(
    ".globl wincodecs_png_guard",
    ".def wincodecs_png_guard; .scl 2; .type 32; .endef",
    ".p2align 2",
    "wincodecs_png_guard:",
    ".seh_proc wincodecs_png_guard",
    "    stp x19, x20, [sp, #-32]!",
    "    .seh_save_regp_x x19, 32",
    "    stp x21, x30, [sp, #16]",
    "    .seh_save_lrpair x21, 16",
    "    .seh_endprologue",
    "    mov x21, x2",              // ctx
    "    mov x20, x1",              // body
    "    adrp x1, {longjmp}",
    "    add x1, x1, :lo12:{longjmp}",
    "    mov w2, #{jb}",
    "    mov x19, x3",              // hr
    "    bl {png_set_longjmp_fn}",  // png_jmpbuf(png)
    "    mov x1, sp",
    "    bl {setjmp}",
    "    cbz w0, 2f",
    "    mov w0, #1",
    "    b 3f",
    "2:",
    "    mov x0, x21",
    "    blr x20",
    "    mov w8, w0",
    "    mov w0, wzr",
    "    str w8, [x19]",
    "3:",
    "    .seh_startepilogue",
    "    ldp x21, x30, [sp, #16]",
    "    .seh_save_lrpair x21, 16",
    "    ldp x19, x20, [sp], #32",
    "    .seh_save_regp_x x19, 32",
    "    .seh_endepilogue",
    "    ret",
    "    .seh_endfunclet",
    ".seh_endproc",
    "",
    ".globl wincodecs_jmp_guard",
    ".def wincodecs_jmp_guard; .scl 2; .type 32; .endef",
    ".p2align 2",
    "wincodecs_jmp_guard:",
    ".seh_proc wincodecs_jmp_guard",
    "    sub sp, sp, #{frame}",
    "    .seh_stackalloc {frame}",
    "    stp x19, x20, [sp, #{jb}]",
    "    .seh_save_regp x19, {jb}",
    "    stp x21, x30, [sp, #{jb16}]",
    "    .seh_save_lrpair x21, {jb16}",
    "    .seh_endprologue",
    "    mov x20, x0",              // body
    "    mov x0, sp",               // the jmp_buf
    "    mov x19, x2",              // hr
    "    mov x21, x1",              // ctx
    "    mov x1, sp",
    "    bl {setjmp}",
    "    cbz w0, 2f",
    "    mov w0, #1",
    "    b 3f",
    "2:",
    "    mov x1, sp",
    "    mov x0, x21",
    "    blr x20",
    "    mov w8, w0",
    "    mov w0, wzr",
    "    str w8, [x19]",
    "3:",
    "    .seh_startepilogue",
    "    ldp x21, x30, [sp, #{jb16}]",
    "    .seh_save_lrpair x21, {jb16}",
    "    ldp x19, x20, [sp, #{jb}]",
    "    .seh_save_regp x19, {jb}",
    "    add sp, sp, #{frame}",
    "    .seh_stackalloc {frame}",
    "    .seh_endepilogue",
    "    ret",
    "    .seh_endfunclet",
    ".seh_endproc",
    longjmp = sym longjmp,
    png_set_longjmp_fn = sym png_set_longjmp_fn,
    setjmp = sym _setjmp,
    jb = const JMP_BUF_SIZE,
    jb16 = const JMP_BUF_SIZE + 16,
    frame = const JMP_BUF_SIZE + 32,
);

// i386 (cdecl, so the symbols carry a leading underscore). _setjmp3(buf, 0) records
// ebp/ebx/esi/edi/esp/eip and the fs:0 registration; longjmp restores them and returns 1
// from the call, so the arguments are reloaded through ebp afterwards.
#[cfg(target_arch = "x86")]
core::arch::global_asm!(
    ".globl _wincodecs_png_guard",
    ".def _wincodecs_png_guard; .scl 2; .type 32; .endef",
    ".p2align 4",
    "_wincodecs_png_guard:",
    "    pushl %ebp",
    "    movl %esp, %ebp",
    "    pushl %esi",
    "    pushl ${jb}",
    "    pushl ${longjmp}",
    "    pushl 8(%ebp)",            // png
    "    calll {png_set_longjmp_fn}", // png_jmpbuf(png)
    "    addl $12, %esp",
    "    pushl $0",
    "    pushl %eax",
    "    calll {setjmp3}",
    "    addl $8, %esp",
    "    movl $1, %ecx",
    "    testl %eax, %eax",
    "    jne 2f",
    "    movl 20(%ebp), %esi",      // hr
    "    movl 12(%ebp), %eax",      // body
    "    pushl 16(%ebp)",           // ctx
    "    calll *%eax",
    "    addl $4, %esp",
    "    movl %eax, (%esi)",
    "    xorl %ecx, %ecx",
    "2:",
    "    movl %ecx, %eax",
    "    leal -4(%ebp), %esp",
    "    popl %esi",
    "    popl %ebp",
    "    retl",
    "",
    ".globl _wincodecs_jmp_guard",
    ".def _wincodecs_jmp_guard; .scl 2; .type 32; .endef",
    ".p2align 4",
    "_wincodecs_jmp_guard:",
    "    pushl %ebp",
    "    movl %esp, %ebp",
    "    pushl %edi",
    "    pushl %esi",
    "    subl ${jb}, %esp",
    "    movl %esp, %esi",          // the jmp_buf
    "    pushl $0",
    "    pushl %esi",
    "    calll {setjmp3}",
    "    addl $8, %esp",
    "    movl $1, %ecx",
    "    testl %eax, %eax",
    "    jne 2f",
    "    movl 16(%ebp), %edi",      // hr
    "    movl 8(%ebp), %eax",       // body
    "    pushl %esi",
    "    pushl 12(%ebp)",           // ctx
    "    calll *%eax",
    "    addl $8, %esp",
    "    movl %eax, (%edi)",
    "    xorl %ecx, %ecx",
    "2:",
    "    movl %ecx, %eax",
    "    leal -8(%ebp), %esp",
    "    popl %esi",
    "    popl %edi",
    "    popl %ebp",
    "    retl",
    longjmp = sym longjmp,
    png_set_longjmp_fn = sym png_set_longjmp_fn,
    setjmp3 = sym _setjmp3,
    jb = const JMP_BUF_SIZE,
    options(att_syntax)
);
