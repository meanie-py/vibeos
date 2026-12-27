/* Domain errors of msvcrt's and ucrtbase's own functions: the value, and Invalid in the x87 status
 * word or in MXCSR. Included by ntpow.c and by winflags.c, which prints Windows' answers.
 * Needs SAY(format, ...). */
static const struct { const char *name; uint64_t x, y; } DOM[] = {
    {"log", 0xbff0000000000000ull, 0},                      /* log(-1) */
    {"sqrt", 0xbff0000000000000ull, 0},                     /* sqrt(-1) */
    {"sin", 0x7ff0000000000000ull, 0},                      /* sin(inf) */
    {"cos", 0x7ff0000000000000ull, 0},                      /* cos(inf) */
    {"tan", 0x7ff0000000000000ull, 0},                      /* tan(inf) */
    {"pow", 0xbff0000000000000ull, 0x4004000000000000ull},  /* pow(-1, 2.5) */
};
/* Prints every row; returns how many lack the negative NaN (bit 0-15) or Invalid (16-31). */
static unsigned crt_domain_flags(void)
{
    static const char *const D[] = {"msvcrt", "ucrtbase"};
    static const unsigned clear = 0x1f80;
    static const unsigned short cw = 0x027f;
    unsigned lacking = 0;
    for (unsigned d = 0; d < 2; d++) {
        HMODULE h = LoadLibraryA(D[d]);
        if (!h) {
            SAY("[NTPOW] %s: not on this image\n", D[d]);
            continue;
        }
        for (unsigned i = 0; i < sizeof(DOM) / sizeof(DOM[0]); i++) {
            void *f = GetProcAddress(h, DOM[i].name);
            static uint64_t x, y, r;
            static unsigned mx;
            static unsigned short sw;
            x = DOM[i].x, y = DOM[i].y, r = 0, mx = 0, sw = 0;
            if (f)
                __asm__ volatile(
                    "fninit\n fldcw %[cw]\n ldmxcsr %[c]\n"
                    "pushl 4+%[y]\n pushl %[y]\n pushl 4+%[x]\n pushl %[x]\n"
                    "call *%[f]\n addl $16, %%esp\n"
                    "fnstsw %[sw]\n stmxcsr %[mx]\n fstpl %[r]\n fninit\n ldmxcsr %[c]\n"
                    : [sw] "=m"(sw), [mx] "=m"(mx), [r] "=m"(r)
                    : [cw] "m"(cw), [c] "m"(clear), [x] "m"(x), [y] "m"(y), [f] "r"(f)
                    : "eax", "ecx", "edx", "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6",
                      "xmm7", "memory", "cc");
            int value = r == 0xfff8000000000000ull, invalid = (sw | mx) & 1;
            SAY("[NTPOW] %s!%s domain error: %08x%08x, x87 %02x, MXCSR %02x%s\n", D[d], DOM[i].name,
                (unsigned)(r >> 32), (unsigned)r, sw & 0x3f, mx & 0x3f, value && invalid ? "" : " <-");
            lacking += !value + (!invalid << 16);
        }
    }
    return lacking;
}
