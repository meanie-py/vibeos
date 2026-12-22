/* Prints what the running Windows' 32-bit DLLs return for probe.h's rows, for the reference
 * table: result bits, and the x87/SSE exception flags raised.
 *   <dll>:<fn> <control word> <row> <result> <flags> */
#include <windows.h>
#include <stdio.h>
#include "probe.h"

typedef double (__cdecl *fn2)(double, double);
static uint64_t RX, RY, RR;
static fn2 F;
static unsigned short CW, SW;
static unsigned MX;

/* Everything through memory by fildq/fistpq-free moves: args are pushed as integers and the
 * result is stored from st0. st1.. must be empty again, so the depth is checked too. */
static void call_plain(void)
{
    __asm__ volatile(
        "fninit\n fldcw %[cw]\n"
        "pushl 4+%[y]\n pushl %[y]\n pushl 4+%[x]\n pushl %[x]\n"
        "call *%[f]\n addl $16, %%esp\n"
        "fnstsw %[sw]\n fstpl %[r]\n fninit\n"
        : [sw] "=m"(SW), [r] "=m"(RR)
        : [cw] "m"(CW), [x] "m"(RX), [y] "m"(RY), [f] "m"(F)
        : "eax", "ecx", "edx", "memory", "cc");
}

int main(void)
{
    static const struct { const char *dll, *fn; } T[] = {
        {"ntdll", "pow"}, {"msvcrt", "pow"}, {"ucrtbase", "pow"}, {"msvcrt", "fmod"}, {"ucrtbase", "fmod"},
    };
    /* PC=53 nearest/down/up/zero (Windows' default precision), then PC=64 and PC=24
     * (what Direct3D leaves behind) to nearest. */
    static const unsigned short CWS[] = {0x027f, 0x067f, 0x0a7f, 0x0e7f, 0x037f, 0x007f};
    static char buf[1 << 16];
    setvbuf(stdout, buf, _IOFBF, sizeof buf);
    for (unsigned t = 0; t < sizeof T / sizeof *T; t++) {
        HMODULE h = LoadLibraryA(T[t].dll);
        F = h ? (fn2)GetProcAddress(h, T[t].fn) : 0;
        printf("FN %s:%s %s\n", T[t].dll, T[t].fn, F ? "present" : "ABSENT");
        if (!F) continue;
        for (unsigned c = 0; c < 6; c++) {
            if (t > 0 && c > 0 && c < 5) continue; /* the CRT columns only cross-check the default mode */
            CW = CWS[c];
            /* MXCSR rounding follows, as _controlfp sets both on 32-bit Windows. */
            MX = 0x1f80 | ((CW & 0x0c00) << 3);
            /* 5 rows a line: the relay is a serial port. */
            for (unsigned i = 0; i < NROWS; i++) {
                unsigned mx;
                row(i, &RX, &RY);
                __asm__ volatile("ldmxcsr %0" :: "m"(MX));
                call_plain();
                __asm__ volatile("stmxcsr %0" : "=m"(mx));
                if (i % 5 == 0) printf("%s%u.%x.%u", i ? "\n" : "", t, CW, i);
                printf(" %08x%08x/%02x/%02x/%u", (unsigned)(RR >> 32), (unsigned)RR, SW & 0x3d, mx & 0x3d,
                       (SW >> 11) & 7);
            }
            printf("\n");
        }
    }
    { unsigned d = 0x1f80; __asm__ volatile("ldmxcsr %0" :: "m"(d)); }
    printf("NTPOW-REF done\n");
    fflush(stdout);
    return 0;
}
