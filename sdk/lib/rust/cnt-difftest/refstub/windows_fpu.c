/* The FPU environment a Windows thread starts in, for the i686 test target only.
 *
 * Windows starts every thread with the x87 control word 0x027F (53-bit precision, round
 * to nearest, all exceptions masked); Linux starts at 0x037F (64-bit extended). cnt-rust's
 * i386 `sqrt` is x87 `fsqrt` followed by `fstp`, which double-rounds at extended precision
 * (sqrt 0x7fefffffffffffff came out 1 ulp off the correctly rounded reference) and is exact
 * in the guest's 53-bit mode. The harness grades the code in the guest's FPU environment,
 * so this sets it before main. It is a constructor in the always-linked reference objects
 * (build.rs) so no harness Rust needs an `unsafe` block for it. */
#if defined(__i386__)
__attribute__((constructor)) static void cnt_difftest_windows_x87_control_word(void)
{
    unsigned short cw = 0x027F;
    __asm__ __volatile__("fldcw %0" : : "m"(cw));
}
#endif
