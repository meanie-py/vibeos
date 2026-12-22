/* pow and fmod of every CRT DLL on the running Windows: result bits, FP flags, errno. */
#include <windows.h>
#include <stdio.h>
#include "probe.h"
#define ROWS (NSPECIAL * NSPECIAL + 300)
typedef double (__cdecl *fn2)(double, double);
typedef int *(__cdecl *errfn)(void);
static uint64_t RX, RY, RR; static fn2 F; static unsigned FL;
static void call(void)
{
#ifdef __i386__
    static unsigned short CW = 0x027f, SW;
    __asm__ volatile("fninit\n fldcw %[cw]\n pushl 4+%[y]\n pushl %[y]\n pushl 4+%[x]\n pushl %[x]\n"
        "call *%[f]\n addl $16, %%esp\n fnstsw %[sw]\n fstpl %[r]\n fninit\n fldcw %[cw]\n"
        : [sw] "=m"(SW), [r] "=m"(RR) : [cw] "m"(CW), [x] "m"(RX), [y] "m"(RY), [f] "m"(F)
        : "eax", "ecx", "edx", "memory", "cc");
    FL = SW & 0x3d;
#else
    du a, b, r; a.u = RX; b.u = RY; r.d = F(a.d, b.d); RR = r.u; FL = 0;
#endif
}
int main(void)
{
    static const char *D[] = {"ntdll", "msvcrt", "ucrtbase", "msvcrt20", "msvcrt40", "crtdll"}, *N[] = {"pow", "fmod"};
    static char buf[1 << 16]; setvbuf(stdout, buf, _IOFBF, sizeof buf);
    for (unsigned d = 0; d < 6; d++) for (unsigned n = 0; n < 2; n++) {
        HMODULE h = LoadLibraryA(D[d]); errfn e = h ? (errfn)GetProcAddress(h, "_errno") : 0;
        F = h ? (fn2)GetProcAddress(h, N[n]) : 0;
        printf("FN %u %s %s %s errno=%d\n", (unsigned)sizeof(void *) * 8, D[d], N[n], F ? "present" : "ABSENT", e != 0);
        if (!F) continue;
        for (unsigned i = 0; i < ROWS; i++) {
            unsigned mx = 0x1f80; int er = -1;
            row(i, &RX, &RY); if (e) *e() = 0;
            __asm__ volatile("ldmxcsr %0" :: "m"(mx)); call(); __asm__ volatile("stmxcsr %0" : "=m"(mx));
            if (e) er = *e();
            if (i % 6 == 0) printf("%s%u%u%u.%u", i ? "\n" : "", (unsigned)sizeof(void *) / 4, d, n, i);
            printf(" %08x%08x/%02x/%d", (unsigned)(RR >> 32), (unsigned)RR, FL | (mx & 0x3d), er);
        }
        printf("\n");
    }
    printf("CRTPROBE %u done\n", (unsigned)sizeof(void *) * 8); fflush(stdout); return 0;
}
