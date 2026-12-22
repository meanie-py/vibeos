/* 32-bit ntdll!pow (and _CIpow, which calls it) against Windows 11's own answers
 * (win11_pow.inc). Specials must match to the bit; ordinary results within one last digit.
 * Every row runs in all four x87 rounding modes: only an overflow may notice the mode. */
#include <windows.h>
#include <stdint.h>
#include <stdio.h>

ULONG __cdecl DbgPrint(const char *, ...);

static const struct { uint64_t x, y, r; unsigned flags; } W[] = {
#include "win11_pow.inc"
};
#define N (sizeof(W) / sizeof(W[0]))
#define MAGN 0x7fffffffffffffffull
#define INFB 0x7ff0000000000000ull

static uint64_t RX, RY, RR;
static void *F;
static unsigned short CW, SW, CWAFTER;

static void call_pow(void)
{
    __asm__ volatile(
        "fninit\n fldcw %[cw]\n"
        "pushl 4+%[y]\n pushl %[y]\n pushl 4+%[x]\n pushl %[x]\n"
        "call *%[f]\n addl $16, %%esp\n"
        "fnstsw %[sw]\n fnstcw %[cwa]\n fstpl %[r]\n fninit\n"
        : [sw] "=m"(SW), [cwa] "=m"(CWAFTER), [r] "=m"(RR)
        : [cw] "m"(CW), [x] "m"(RX), [y] "m"(RY), [f] "m"(F)
        : "eax", "ecx", "edx", "memory", "cc");
}
/* _CIpow: x in st1, y in st0, result in st0. */
static void call_cipow(void)
{
    __asm__ volatile(
        "fninit\n fldcw %[cw]\n fldl %[x]\n fldl %[y]\n call *%[f]\n"
        "fnstsw %[sw]\n fnstcw %[cwa]\n fstpl %[r]\n fninit\n"
        : [sw] "=m"(SW), [cwa] "=m"(CWAFTER), [r] "=m"(RR)
        : [cw] "m"(CW), [x] "m"(RX), [y] "m"(RY), [f] "m"(F)
        : "eax", "ecx", "edx", "memory", "cc");
}

static uint64_t dist(uint64_t a, uint64_t b)
{
    if ((a ^ b) >> 63) return (a & MAGN) + (b & MAGN);
    return a > b ? a - b : b - a;
}

void mainCRTStartup(void)
{
    static const unsigned short MODES[] = {0x027f, 0x067f, 0x0a7f, 0x0e7f};
    HMODULE nt = GetModuleHandleA("ntdll.dll");
    void *p = GetProcAddress(nt, "pow"), *ci = GetProcAddress(nt, "_CIpow");
    unsigned bad = 0, off = 0, rows = 0;
    if (!p || !ci) bad++, DbgPrint("[NTPOW] FAIL export missing pow=%p _CIpow=%p\n", p, ci);
    for (unsigned m = 0; m < 4 && !bad; m++)
        for (unsigned i = 0; i < N; i++) {
            uint64_t want = W[i].r;
            unsigned mode = MODES[m] >> 10 & 3, neg = (unsigned)(want >> 63);
            /* An underflow (0x10) to zero is an ordinary rounding; any other zero is exact. */
            int special = ((want & MAGN) == 0 && !(W[i].flags & 0x10)) || (want & MAGN) >= INFB;
            if ((want & MAGN) == INFB && (W[i].flags & 0x08) /* Overflow */
                && (mode == 3 || (mode == 1 && !neg) || (mode == 2 && neg)))
                want--;
            for (unsigned c = 0; c < 2; c++) {
                /* _CIpow's operands arrive already loaded, which quiets a signalling NaN. */
                if (c && (((W[i].x & MAGN) > INFB && !(W[i].x >> 51 & 1)) ||
                          ((W[i].y & MAGN) > INFB && !(W[i].y >> 51 & 1))))
                    continue;
                RX = W[i].x, RY = W[i].y, CW = MODES[m], F = c ? ci : p;
                c ? call_cipow() : call_pow();
                rows++;
                uint64_t d = dist(RR, want);
                const char *why = 0;
                if (special ? d != 0 : d > 1) why = "value";
                else if ((SW & ~W[i].flags & 0x3d) && !c) why = "flag Windows does not raise";
                else if ((W[i].flags & ~SW & 0x1d) && !c) why = "flag missing"; /* Inexact exempt */
                else if (((SW >> 11) & 7) != 7) why = "x87 stack depth";
                else if ((CWAFTER ^ CW) & 0x0f3f) why = "control word not restored";
                if (d == 1) off++;
                if (why && bad++ < 20)
                    DbgPrint("[NTPOW] FAIL %s %s cw=%03x x=%08x%08x y=%08x%08x got=%08x%08x want=%08x%08x sw=%02x/%02x\n",
                             c ? "_CIpow" : "pow", why, CW, (unsigned)(RX >> 32), (unsigned)RX,
                             (unsigned)(RY >> 32), (unsigned)RY, (unsigned)(RR >> 32), (unsigned)RR,
                             (unsigned)(want >> 32), (unsigned)want, SW & 0x3d, W[i].flags);
            }
        }
    DbgPrint("[NTPOW] %u rows, %u one last digit off, %u bad\n", rows, off, bad);
    DbgPrint("[NTPOW] done %s\n", bad || !rows ? "FAIL" : "PASS");
    ExitProcess(bad || !rows);
}
