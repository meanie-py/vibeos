/*
 * PROJECT:         ReactOS Kernel
 * LICENSE:         GPL-2.0-or-later
 * FILE:            ntoskrnl/ke/arm64/usercall_asm.S
 * PURPOSE:         ARM64 User-Mode Callback setjmp/longjmp
 *
 * KiCallUserMode  — setjmp: saves callee-saved regs into KCALLOUT_FRAME,
 *                   calls KiUserModeCallout which erets to user mode.
 * KiCallbackReturn — longjmp: restores SP to KCALLOUT_FRAME and jumps
 *                    back to KiCallUserModeReturn.
 */

.text

/* KCALLOUT_FRAME offsets (from ndk/arm64/ketypes.h) */
.equ CfX19,           0x00
.equ CfX20,           0x08
.equ CfX21,           0x10
.equ CfX22,           0x18
.equ CfX23,           0x20
.equ CfX24,           0x28
.equ CfX25,           0x30
.equ CfX26,           0x38
.equ CfX27,           0x40
.equ CfX28,           0x48
.equ CfFp,            0x50
.equ CfLr,            0x58
.equ CfOutputBuffer,  0x60
.equ CfOutputLength,  0x68
.equ CfSize,          0x90   /* 144 bytes, 16-byte aligned */

.equ KTRAP_FRAME_LENGTH, 0x160  /* checked against the type in usercall.rs */


/*
 * NTSTATUS
 * NTAPI
 * KiCallUserMode(
 *     _Out_ PVOID *OutputBuffer,   // x0
 *     _Out_ PULONG OutputLength)   // x1
 *
 * Allocates a KCALLOUT_FRAME on the kernel stack and saves callee-saved
 * registers into it.  Calls KiUserModeCallout(CalloutFrame) which erets
 * to user mode and DOES NOT RETURN through the normal call path.
 *
 * Returns here ONLY via KiCallbackReturn (longjmp from NtCallbackReturn)
 * with the callback status in x0.
 *
 * If KiUserModeCallout returns an error (e.g. stack growth failure),
 * that error is returned directly.
 */
.globl KiCallUserMode
KiCallUserMode:
    /* d8-d15 are callee-saved (AAPCS64) and the callback runs arbitrary user
     * code plus nested traps before we return. KCALLOUT_FRAME has a fixed
     * ketypes.h layout, so they go in their own area just above it;
     * KiCallbackReturn lands on the frame and the return below pops both. */
    stp     d8,  d9,  [sp, #-64]!
    stp     d10, d11, [sp, #16]
    stp     d12, d13, [sp, #32]
    stp     d14, d15, [sp, #48]

    /* Allocate KCALLOUT_FRAME on kernel stack */
    sub     sp, sp, #CfSize

    /* Save callee-saved registers */
    stp     x19, x20, [sp, #CfX19]
    stp     x21, x22, [sp, #CfX21]
    stp     x23, x24, [sp, #CfX23]
    stp     x25, x26, [sp, #CfX25]
    stp     x27, x28, [sp, #CfX27]
    stp     x29, x30, [sp, #CfFp]       /* FP and LR */

    /* Save output pointers for NtCallbackReturn to store results */
    str     x0, [sp, #CfOutputBuffer]
    str     x1, [sp, #CfOutputLength]

    /* Call KiUserModeCallout(CalloutFrame = sp).
     * On success this does NOT return (erets to user mode).
     * On failure (stack growth) it returns NTSTATUS in x0.
     *
     * It builds the callback's KTRAP_FRAME directly below the KCALLOUT_FRAME.
     * Reserve that space here, so that its own stack frame, and that of an
     * interrupt it takes, lie below the KTRAP_FRAME and not inside it. */
    mov     x0, sp
    sub     sp, sp, #KTRAP_FRAME_LENGTH
    bl      KiUserModeCallout

    /* If we reach here, KiUserModeCallout returned an error.
     * Fall through to restore and return the error status. */
    add     sp, sp, #KTRAP_FRAME_LENGTH

/* === LONGJMP TARGET ===
 * Reached via KiCallbackReturn: sp = KCALLOUT_FRAME, x0 = status */
.globl KiCallUserModeReturn
KiCallUserModeReturn:

    /* Restore callee-saved registers */
    ldp     x19, x20, [sp, #CfX19]
    ldp     x21, x22, [sp, #CfX21]
    ldp     x23, x24, [sp, #CfX23]
    ldp     x25, x26, [sp, #CfX25]
    ldp     x27, x28, [sp, #CfX27]
    ldp     x29, x30, [sp, #CfFp]       /* Restore FP and LR */

    /* Deallocate KCALLOUT_FRAME */
    add     sp, sp, #CfSize

    ldp     d10, d11, [sp, #16]
    ldp     d12, d13, [sp, #32]
    ldp     d14, d15, [sp, #48]
    ldp     d8,  d9,  [sp], #64

    /* Return to KeUserModeCallback with status in x0 */
    ret


/*
 * DECLSPEC_NORETURN
 * VOID
 * KiCallbackReturn(
 *     _In_ PKCALLOUT_FRAME CalloutFrame,   // x0
 *     _In_ NTSTATUS CallbackStatus)         // w1
 *
 * Longjmp back to KiCallUserMode by restoring SP to the saved
 * KCALLOUT_FRAME and branching to KiCallUserModeReturn.
 */
.globl KiCallbackReturn
KiCallbackReturn:
    /* Restore kernel SP to the KCALLOUT_FRAME */
    mov     sp, x0

    /* Set return value (status) in x0 */
    mov     w0, w1

    /* Jump to the restore/return sequence */
    b       KiCallUserModeReturn


/*
 * DECLSPEC_NORETURN
 * VOID
 * KiUserCallbackExit(
 *     _In_ PKTRAP_FRAME TrapFrame)   // x0
 *
 * Enters the callback with x19-x28 and the vector registers at zero. x29 is the caller's own,
 * out of the trap frame: a stack walk from inside the callback goes on into the functions that
 * made the call, and one whose frame is in x29 can be unwound only with it. This follows amd64,
 * where it was measured on Windows 11 (payload cbframe); on arm64 it wasn't.
 */
.globl KiUserCallbackExit
KiUserCallbackExit:
    mov     x19, xzr
    mov     x20, xzr
    mov     x21, xzr
    mov     x22, xzr
    mov     x23, xzr
    mov     x24, xzr
    mov     x25, xzr
    mov     x26, xzr
    mov     x27, xzr
    mov     x28, xzr
.irp n, 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
    movi    v\n\().2d, #0
.endr
    mov     x1, xzr                     /* no KEXCEPTION_FRAME */
    b       KiExceptionExit

/* EOF */
