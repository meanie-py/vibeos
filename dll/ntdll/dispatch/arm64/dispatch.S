/*
 * PROJECT:         ReactOS NT Library
 * LICENSE:         GPL-2.0-or-later
 * FILE:            dll/ntdll/dispatch/arm64/dispatch.S
 * PURPOSE:         User-Mode Dispatchers for ARM64
 */

.text

/*
 * VOID LdrInitializeThunk(PCONTEXT NormalContext, PVOID SystemArgument1,
 *                         PVOID SystemArgument2, PVOID SystemArgument3)
 * x0 = context, received in x9 per APC calling convention
 */
.globl LdrInitializeThunk
LdrInitializeThunk:
    mov x29, #0
    mov x0, x9          /* Context from APC parameter */
    b LdrpInit

/*
 * VOID KiUserApcDispatcher(PVOID NormalContext, PVOID SystemArgument1,
 *                          PVOID SystemArgument2, PKNORMAL_ROUTINE NormalRoutine)
 *
 * On entry: sp points to a CONTEXT structure, followed by APC parameters.
 * x0 = NormalContext, x1 = SystemArgument1, x2 = SystemArgument2,
 * x3 = NormalRoutine (the APC function to call)
 */
.globl KiUserApcDispatcher
KiUserApcDispatcher:
    /* In an x86-64 guest process wowx64.dll fills WowX64UserApcHook
     * (dispatch/mod.rs): the routine may be guest x86-64 code, which it runs
     * itself and never comes back from. It returns only for a native routine,
     * so the four APC registers are kept across it and the call below is
     * exactly the hookless one. */
    adrp x10, WowX64UserApcHook
    ldr x10, [x10, :lo12:WowX64UserApcHook]
    cbz x10, 1f
    stp x0, x1, [sp, #-32]!
    stp x2, x3, [sp, #16]
    add x4, sp, #32     /* CONTEXT */
    blr x10
    ldp x2, x3, [sp, #16]
    ldp x0, x1, [sp], #32
1:
    /* Save CONTEXT pointer for NormalRoutine (e.g., LdrInitializeThunk reads x9) */
    mov x9, sp

    /* Call the APC routine: NormalRoutine(NormalContext, SysArg1, SysArg2,
     * Context) -- the CONTEXT as a 4th argument, as the amd64 dispatcher passes
     * it in r9 (and Windows on both): wow64.dll's Wow64ApcRoutine resumes it. */
    mov x16, x3
    mov x3, sp
    blr x16

    /* After APC routine returns, call NtContinue to resume */
    mov x0, sp          /* PCONTEXT */
    mov w1, #1          /* TestAlert = TRUE */
    bl NtContinue

    /* Should not return; break if it does */
    brk #0xF000

/*
 * VOID KiUserExceptionDispatcher(PEXCEPTION_RECORD ExceptionRecord, PCONTEXT Context)
 *
 * On entry from kernel: x0 = ExceptionRecord, x1 = Context, sp = user exception stack.
 * Dispatches exception to user-mode handlers via RtlDispatchException.
 *
 * sp is at the CONTEXT itself (KUSER_EXCEPTION_STACK_ARM64). .seh_context says so to the
 * unwinder, which gets from here to the interrupted code: RtlUnwindEx starts below this frame,
 * and so does an exception raised inside a handler.
 */
.globl KiUserExceptionDispatcher
.seh_proc KiUserExceptionDispatcher
KiUserExceptionDispatcher:
    .seh_context
    stp x29, x30, [sp, #-32]!
    .seh_save_fplr_x 32
    mov x29, sp
    .seh_set_fp
    stp x19, x20, [sp, #16]    /* save ExcRec/Ctx across calls */
    .seh_save_regp x19, 16
    .seh_endprologue
    mov x19, x0                 /* x19 = ExceptionRecord */
    mov x20, x1                 /* x20 = Context */

    bl RtlDispatchException     /* RtlDispatchException(ExcRec, Ctx) */

    cbz w0, .LRaiseException

    mov x0, x20                 /* Context */
    mov w1, #0                  /* TestAlert = FALSE */
    bl NtContinue
    brk #0xF003                 /* should not return */

.LRaiseException:
    /* No handler took it: raise it second chance, as Windows does. Do not resume
     * here -- every Win32 thread runs under kernel32's top-level __except, and a
     * resumed int3 or guard-page fault just hides the bug. */
    mov x0, x19                 /* ExceptionRecord */
    mov x1, x20                 /* Context */
    mov w2, #0                  /* FirstChance = FALSE */
    bl NtRaiseException
    brk #0xF003                 /* should not return */
.seh_endproc

/*
 * KiUserCallbackDispatcher: the kernel's KeUserModeCallback enters here. sp is at its
 * USER_CALLOUT_FRAME: the arguments' address, their length and the function's number, the
 * caller's lr at 0x18 and, as a machine frame, its sp and pc at 0x20. The codes below tell the
 * unwinder so; the nops stand for the instructions that would have built the frame.
 */
.globl KiUserCallbackDispatcher
.seh_proc KiUserCallbackDispatcher
KiUserCallbackDispatcher:
    .seh_pushframe
    nop
    .seh_stackalloc 0x20
    nop
    .seh_save_reg x30, 0x18
    .seh_endprologue
    ldr w0, [sp, #12]           /* Index */
    bl KiUserCallbackRoutine
    mov x8, x0
    ldr x0, [sp]                /* Argument */
    ldp w1, w2, [sp, #8]        /* ArgumentLength, Index */
    blr x8

    mov w2, w0                  /* the callback's status */
    mov x0, #0
    mov w1, #0
    bl ZwCallbackReturn
    bl RtlRaiseStatus           /* the kernel refused, as when no callback is active */
    brk #0xF003                 /* does not return */
.seh_endproc

/* EOF */
