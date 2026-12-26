/* 32-bit ntdll!pow (and _CIpow, which calls it) against Windows 11's own answers
 * (win11_pow.inc). Specials must match to the bit; ordinary results within one last digit.
 * Every row runs in all four x87 rounding modes: only an overflow may notice the mode.
 * Then ntdll's other maths functions (win11_math.inc) in the default mode: values (the exact
 * ones where Windows' are off, exact_trig.inc), stack and control word; how many leave other exception flags than Windows' is printed, not judged.
 * Then pow and fmod of msvcrt.dll, msvcrt20, msvcrt40 and crtdll: special cases and errno; and the
 * value and Invalid on a domain error of msvcrt's and ucrtbase's functions.
 * An emulated processor may differ from an x86 in two ways that no DLL can change: an invalid SSE
 * operation gives a NaN without the sign bit, and MXCSR keeps no exception flags. The program tries
 * both with instructions of its own; only where one is so, rows that are off by that alone are counted
 * apart. */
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

/* With NTPOW_ROWS (set for build.sh) every row that differs from Windows in any way is named, so that two
 * builds can be compared row by row: v value, d last digit, n NaN sign, f missing flags, e extra flags. */
#ifdef NTPOW_ROWS
static char line[200];
static unsigned used;
static void name_row(char kind, unsigned table, unsigned i, unsigned how)
{
    if (used > 170 || (!kind && used)) DbgPrint("[NTPOW] rows%s\n", line), used = 0;
    if (kind) used += wsprintfA(line + used, " %c%u.%u.%x", kind, table, i, how);
}
#else
#define name_row(kind, table, i, how) ((void)0)
#endif

static int plus_nan, no_flags;            /* what the processor does differently */
static unsigned nan_rows, flag_rows;      /* rows off by that alone */
static void probe(void)
{
    static const double zero = 0.0, one = 1.0;
    static const uint64_t inf = INFB, snan = 0x7ff0000000000001ull;
    static const unsigned clear = 0x1f80;
    uint64_t r;
    unsigned csr;
    __asm__ volatile("ldmxcsr %[c]\n movsd %[i], %%xmm0\n mulsd %[z], %%xmm0\n movsd %%xmm0, %[r]\n"
                     "movsd %[o], %%xmm0\n divsd %[z], %%xmm0\n stmxcsr %[s]\n ldmxcsr %[c]\n"
                     : [r] "=m"(r), [s] "=m"(csr)
                     : [c] "m"(clear), [i] "m"(inf), [z] "m"(zero), [o] "m"(one) : "xmm0", "memory");
    /* The _CI* functions get their argument loaded: loading a signalling NaN quiets it, and the
     * processor raises Invalid then. FEX does not, and the function cannot tell any more. */
    unsigned short sw;
    __asm__ volatile("fninit\n fldl %[n]\n fnstsw %[s]\n fninit\n" : [s] "=m"(sw) : [n] "m"(snan) : "memory");
    plus_nan = r == 0x7ff8000000000000ull;
    no_flags = !(csr & 0x3f);
    DbgPrint("[NTPOW] processor: inf*0 is %08x%08x, MXCSR after it and 1/0 is %04x, loading a signalling NaN raises %02x\n",
             (unsigned)(r >> 32), (unsigned)r, csr, sw & 0x3f);
}
/* The row's value differs from the wanted one only in the sign of an invalid operation's NaN. */
static int only_nan_sign(uint64_t want)
{
    if (!plus_nan || want != 0xfff8000000000000ull || RR != 0x7ff8000000000000ull) return 0;
    RR = want;
    nan_rows++;
    return 1;
}

static uint64_t dist(uint64_t a, uint64_t b)
{
    if ((a ^ b) >> 63) return (a & MAGN) + (b & MAGN);
    return a > b ? a - b : b - a;
}

/* The special cases of the CRT DLLs' own pow and fmod, errno included: Windows 11's answers, the
 * same from all four (sdk/lib/rust/crtpow-difftest/tests/win11_crt.txt grades every row on the
 * host; this proves the shipped DLLs carry that code). */
static const struct { int fmod; uint64_t x, y, r; int err; } C[] = {
    {0, 0x7ff8000000000000ull, 0x0000000000000000ull, 0x7ff8000000000000ull, 33}, /* pow(qNaN, 0) */
    {0, 0x3ff0000000000000ull, 0x7ff8000000000000ull, 0x7ff8000000000000ull, 33}, /* pow(1, qNaN) */
    {0, 0x7ff8000000000000ull, 0x7ff8000000001234ull, 0x7ff8000000001234ull, 33}, /* pow(qNaN, qNaN1234) */
    {0, 0x3ff0000000000000ull, 0xfff0000000000000ull, 0xfff8000000000000ull, 33}, /* pow(1, -inf) */
    {0, 0xbff0000000000000ull, 0xfff0000000000000ull, 0xfff8000000000000ull, 33}, /* pow(-1, -inf) */
    {0, 0xbff0000000000000ull, 0x7ff0000000000000ull, 0x3ff0000000000000ull, 0}, /* pow(-1, inf) */
    {0, 0x0000000000000000ull, 0xbff0000000000000ull, 0x7ff0000000000000ull, 34}, /* pow(0, -1) */
    {0, 0x0000000000000000ull, 0xfff0000000000000ull, 0x7ff0000000000000ull, 0}, /* pow(0, -inf) */
    {0, 0x4004000000000000ull, 0x7ff0000000000000ull, 0x7ff0000000000000ull, 0}, /* pow(2.5, inf) */
    {0, 0xbff0000000000000ull, 0x4004000000000000ull, 0xfff8000000000000ull, 33}, /* pow(-1, 2.5) */
    {1, 0x4004000000000000ull, 0x7ff0000000000000ull, 0xfff8000000000000ull, 33}, /* fmod(2.5, inf) */
    {1, 0x0000000000000000ull, 0xfff0000000000000ull, 0xfff8000000000000ull, 33}, /* fmod(0, -inf) */
    {1, 0x8000000000000000ull, 0x3ff0000000000000ull, 0x0000000000000000ull, 0}, /* fmod(-0, 1) */
    {1, 0xbff0000000000000ull, 0x3ff0000000000000ull, 0x8000000000000000ull, 0}, /* fmod(-1, 1) */
    {1, 0x4004000000000000ull, 0x0000000000000000ull, 0xfff8000000000000ull, 33}, /* fmod(2.5, 0) */
    {1, 0x7ff0000000000000ull, 0x3ff0000000000000ull, 0xfff8000000000000ull, 33}, /* fmod(inf, 1) */
    {1, 0x7ff8000000000000ull, 0x3ff0000000000000ull, 0x7ff8000000000000ull, 33}, /* fmod(qNaN, 1) */
    {1, 0xbff0000000000000ull, 0x4004000000000000ull, 0xbff0000000000000ull, 0}, /* fmod(-1, 2.5) */
};
static unsigned grade_crts(unsigned *rows)
{
    static const char *const D[] = {"msvcrt", "msvcrt20", "msvcrt40", "crtdll"};
    unsigned bad = 0;
    USHORT guest = 0, host = 0;
    BOOL(WINAPI *wow2)(HANDLE, USHORT *, USHORT *) = (void *)GetProcAddress(GetModuleHandleA("kernel32"), "IsWow64Process2");
    if (wow2) wow2(GetCurrentProcess(), &guest, &host);
    for (unsigned d = 0; d < 4; d++) {
        HMODULE h = LoadLibraryA(D[d]);
        /* An arm64 image has only the 32-bit DLLs that its test programs import. */
        if (!h && GetLastError() == ERROR_MOD_NOT_FOUND && host == IMAGE_FILE_MACHINE_ARM64 && d) {
            DbgPrint("[NTPOW] %s: not on this image\n", D[d]);
            continue;
        }
        void *f[2] = {h ? GetProcAddress(h, "pow") : 0, h ? GetProcAddress(h, "fmod") : 0};
        int *(__cdecl *err)(void) = h ? (void *)GetProcAddress(h, "_errno") : 0;
        if (!f[0] || !f[1] || !err) {
            bad++, DbgPrint("[NTPOW] FAIL %s: dll=%p pow=%p fmod=%p _errno=%p\n", D[d], h, f[0], f[1], err);
            continue;
        }
        for (unsigned i = 0; i < sizeof(C) / sizeof(C[0]); i++) {
            RX = C[i].x, RY = C[i].y, CW = 0x027f, F = f[C[i].fmod];
            *err() = 0;
            call_pow();
            int e = *err();
            ++*rows;
            only_nan_sign(C[i].r);
            if (RR != C[i].r || e != C[i].err || ((SW >> 11) & 7) != 7)
                bad++, DbgPrint("[NTPOW] FAIL %s!%s row %u got=%08x%08x errno %d want=%08x%08x errno %d\n", D[d],
                                C[i].fmod ? "fmod" : "pow", i, (unsigned)(RR >> 32), (unsigned)RR, e,
                                (unsigned)(C[i].r >> 32), (unsigned)C[i].r, C[i].err);
        }
    }
    return bad;
}

static const struct { const char *name; uint64_t x, r; unsigned flags; } M[] = {
#include "win11_math.inc"
};
static const struct { const char *name; uint64_t x, r, windows; } EXACT[] = {
#include "exact_trig.inc"
};
/* What a row is graded against: Windows' answer, or the exact one where Windows' is off. */
static uint64_t expected(const char *name, uint64_t x, uint64_t windows)
{
    if (name[0] == '_') name += 3; /* _CIsin */
    for (unsigned i = 0; i < sizeof(EXACT) / sizeof(EXACT[0]); i++)
        if (EXACT[i].x == x && !lstrcmpA(EXACT[i].name, name)) return EXACT[i].r;
    return windows;
}
static void call_one(int in_st0)
{
    __asm__ volatile(
        "fninit\n fldcw %[cw]\n"
        "testl %[st0], %[st0]\n jz 1f\n fldl %[x]\n call *%[f]\n jmp 2f\n"
        "1: pushl 4+%[x]\n pushl %[x]\n call *%[f]\n addl $8, %%esp\n"
        "2: fnstsw %[sw]\n fnstcw %[cwa]\n fstpl %[r]\n fninit\n"
        : [sw] "=m"(SW), [cwa] "=m"(CWAFTER), [r] "=m"(RR), [st0] "+S"(in_st0)
        : [cw] "m"(CW), [x] "m"(RX), [f] "m"(F)
        : "eax", "ecx", "edx", "memory", "cc");
}
static unsigned grade_others(HMODULE nt, unsigned *rows)
{
    unsigned bad = 0, off = 0, flags = 0, exact = 0;
    for (unsigned i = 0; i < sizeof(M) / sizeof(M[0]); i++) {
        F = GetProcAddress(nt, M[i].name);
        RX = M[i].x, CW = 0x027f;
        if (F) call_one(M[i].name[0] == '_');
        ++*rows;
        uint64_t want = expected(M[i].name, M[i].x, M[i].r);
        if (F && only_nan_sign(want)) name_row('n', 9, i, 0);
        uint64_t d = F ? dist(RR, want) : 9;
        int special = (want & MAGN) == 0 || (want & MAGN) >= INFB;
        exact += want != M[i].r;
        if (d == 1) off++;
        if (d) name_row(d == 1 ? 'd' : 'v', 9, i, 0);
        if (M[i].flags & ~SW & 0x1d) name_row('f', 9, i, M[i].flags & ~SW & 0x1d);
        if (SW & ~M[i].flags & 0x1d) name_row('e', 9, i, SW & ~M[i].flags & 0x1d);
        if (F && ((SW ^ M[i].flags) & 0x1d)) flags++;
        if (d > (special ? 0 : 1) || ((SW >> 11) & 7) != 7 || ((CWAFTER ^ CW) & 0x0f3f))
            bad++, DbgPrint("[NTPOW] FAIL %s(%08x%08x) got=%08x%08x want=%08x%08x sw=%04x cw=%04x%s\n", M[i].name,
                            (unsigned)(RX >> 32), (unsigned)RX, (unsigned)(RR >> 32), (unsigned)RR,
                            (unsigned)(want >> 32), (unsigned)want, SW, CWAFTER, F ? "" : " missing");
    }
    DbgPrint("[NTPOW] other functions: %u one last digit off, %u graded against the exact value, %u bad, %u with other exception flags\n",
             off, exact, bad, flags);
    return bad;
}

#define SAY DbgPrint
#include "crtflags.h"

void mainCRTStartup(void)
{
    static const unsigned short MODES[] = {0x027f, 0x067f, 0x0a7f, 0x0e7f};
    HMODULE nt = GetModuleHandleA("ntdll.dll");
    void *p = GetProcAddress(nt, "pow"), *ci = GetProcAddress(nt, "_CIpow");
    unsigned bad = 0, off = 0, rows = 0;
    probe();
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
                if (only_nan_sign(want)) name_row('n', c, i, m);
                uint64_t d = dist(RR, want);
                if (d) name_row(d == 1 ? 'd' : 'v', c, i, m);
                if (!c && (W[i].flags & ~SW & 0x1d)) name_row('f', m, i, W[i].flags & ~SW & 0x1d);
                if (!c && (SW & ~W[i].flags & 0x1d)) name_row('e', m, i, SW & ~W[i].flags & 0x1d);
                int missing = (W[i].flags & ~SW & 0x1d) && !c; /* Inexact exempt */
                if (missing && no_flags) flag_rows++, missing = 0;
                const char *why = 0;
                if (special ? d != 0 : d > 1) why = "value";
                else if ((SW & ~W[i].flags & 0x3d) && !c) why = "flag Windows does not raise";
                else if (missing) why = "flag missing";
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
    bad += grade_others(nt, &rows);
    bad += grade_crts(&rows);
    unsigned lacking = crt_domain_flags();
    bad += (lacking & 0xffff) + (no_flags ? 0 : lacking >> 16);
    name_row(0, 0, 0, 0);
    DbgPrint("[NTPOW] %u rows, %u one last digit off, %u bad; off by the processor alone: %u NaN signs, %u without flags\n",
             rows, off, bad, nan_rows, flag_rows);
    DbgPrint("[NTPOW] done %s\n", bad || !rows ? "FAIL" : "PASS");
    ExitProcess(bad || !rows);
}
