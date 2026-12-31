/* What msvcrt, ucrtbase and ntdll answer, by value: math, conversions, strings, printf, scanf.
 * One source, two programs. With -DRECORD it runs on real Windows (`vibeos-cli winref run`) and
 * prints the table; without, it runs in our guest and checks itself against that table, linked in
 * from win11-x64.txt (win11-x86.txt for i386). A row is one export of one DLL; its tokens are the results of the inputs
 * below, in order, so both sides must be built from the same source.
 * Formatting is done here, never by the CRT under test.
 * With -DHOST it is part of sdk/lib/rust/msvcrt-difftest: our msvcrt's Rust, on Linux. */
#include <windows.h>
#include <stdarg.h>
#include <stdint.h>
ULONG __cdecl DbgPrint(const char *, ...);
#ifndef FLATVA
#define FLATVA
#endif
typedef union { double d; uint64_t u; } du;
typedef union { float f; uint32_t u; } fu;
#define N(a) (sizeof(a) / sizeof((a)[0]))

/* ---- output: tokens separated by spaces, one row per line ---- */
static char Row[1 << 20], Arg[512]; static unsigned Rn, An;
static char Name[64]; static const char *Dll; static void *F;
static void rc(char c) { if (Rn < sizeof Row - 1) Row[Rn++] = c; }
static void hexn(uint64_t v, int digits) { while (digits--) rc("0123456789abcdef"[(v >> (digits * 4)) & 15]); }
static void dec(int64_t v)
{
    char t[24]; int n = 0; uint64_t u = v < 0 ? 0 - (uint64_t)v : (uint64_t)v;
    if (v < 0) rc('-');
    do t[n++] = '0' + u % 10; while (u /= 10);
    while (n) rc(t[--n]);
}
static void ch(unsigned c)
{
    if (c > 0xff) { rc('%'); rc('u'); hexn(c, 4); }
    else if (c <= 0x20 || c >= 0x7f || c == '%' || c == '/') { rc('%'); hexn(c, 2); }
    else rc((char)c);
}
static void arg0(void) { An = 0; Arg[0] = 0; }
static void argc_(char c) { if (An < sizeof Arg - 1) { Arg[An++] = c; Arg[An] = 0; } }
static void args(const char *s) { argc_(' '); for (; *s; s++) if (*s >= 0x20 && *s < 0x7f) argc_(*s); else { argc_('\\'); argc_("0123456789abcdef"[(*s >> 4) & 15]); argc_("0123456789abcdef"[*s & 15]); } }
static void argx(uint64_t v) { int i = 60; argc_(' '); argc_('0'); argc_('x'); while (i && !(v >> i)) i -= 4; for (; i >= 0; i -= 4) argc_("0123456789abcdef"[(v >> i) & 15]); }

#ifdef RECORD
static HANDLE Out;
static void begin_row(void) { Rn = 0; }
static void tok(void) { rc(' '); }
static void end_row(void)
{
    DWORD n; rc('\n');
    WriteFile(Out, Dll, lstrlenA(Dll), &n, 0); WriteFile(Out, " ", 1, &n, 0);
    WriteFile(Out, Name, lstrlenA(Name), &n, 0); WriteFile(Out, " ", 1, &n, 0); WriteFile(Out, Row, Rn, &n, 0);
}
#else
#ifdef __i386__
#define WIN11 "win11-x86.txt"
#else
#define WIN11 "win11-x64.txt"
#endif
#ifdef HOST
#define RDATA ".section .rodata"
#else
#define RDATA ".section .rdata,\"dr\""
#endif
__asm__(RDATA "\n.globl Table\nTable:\n.incbin \"" WIN11 "\"\n.byte 0\n.text\n");
#ifdef __i386__
extern const char Table[] __asm__("Table");
#else
extern const char Table[];
#endif
#ifdef HOST
#define EXAMPLES 1000
#else
#define EXAMPLES 20 /* a row; the serial line is slow */
#endif
static const char *Want; static unsigned Tn, Bad, Kept[26], Rows, RowsBad, Total, TotBad, TotKept;
static char Last[26][160]; /* the last such difference of each kind, shown when there are too many */
static uint64_t unhex(const char **p) { uint64_t v = 0; int c; for (;; ++*p) { c = **p; if (c >= '0' && c <= '9') c -= '0'; else if (c >= 'a' && c <= 'f') c -= 'a' - 10; else return v; v = v << 4 | c; } }
static void begin_row(void)
{
    char key[80]; int k = 0; const char *p = Table;
    for (const char *s = Dll; *s;) key[k++] = *s++;
    key[k++] = ' ';
    for (const char *s = Name; *s;) key[k++] = *s++;
    key[k++] = ' ';
    Rn = Tn = Bad = 0; for (int i = 0; i < 26; i++) Kept[i] = 0; Want = 0;
    while (*p) {
        int i = 0; while (i < k && p[i] == key[i]) i++;
        if (i == k) { Want = p + k; return; }
        while (*p && *p != '\n') p++;
        if (*p) p++;
    }
}
static int has(const char *s, const char *t) { for (; *s; s++) { int i = 0; while (t[i] && s[i] == t[i]) i++; if (!t[i]) return 1; } return 0; }
static int is(const char *n) { int i = 0; while (n[i] && Name[i] == n[i]) i++; return !n[i] && !Name[i]; }
/* How many results of each function may differ, per letter and arch: more fails the run, fewer asks for
 * the number to be lowered. A pair that isn't listed may have none. `build.sh known` writes it. */
static const struct { const char *f; char why; unsigned short n; } KNOWN[] = {
#if defined(__aarch64__)
#define K(f, why, arm64, amd64, i386) { f, why, arm64 },
#elif defined(__x86_64__)
#define K(f, why, arm64, amd64, i386) { f, why, amd64 },
#else
#define K(f, why, arm64, amd64, i386) { f, why, i386 },
#endif
#include "known.inc"
};
static unsigned allowed(char why)
{
    for (unsigned i = 0; i < N(KNOWN); i++) {
        const char *f = KNOWN[i].f, *d = Dll, *n = Name;
        while (*d && *f == *d) f++, d++;
        if (*d || *f++ != '!') continue;
        while (*n && *f == *n) f++, n++;
        if (!*n && !*f && KNOWN[i].why == why) return KNOWN[i].n;
    }
    return 0;
}
/* Differences we know of, each with the letter known.inc counts it under. Deliberate: s e b l h x a c f w.
 * Open: m (an export we lack) and p. */
static char known(const char *g, const char *w)
{
    int num = g[0] == w[0] && (g[0] == 'd' || g[0] == 'f');
    const char *a = g + 1, *b = w + 1; uint64_t x = num ? unhex(&a) : 0, y = num ? unhex(&b) : 0, gap = x > y ? x - y : y - x;
    /* A signalling NaN: Windows' functions differ, one from the next, in whether they quiet it and
     * report it. Ours mostly quiet it. */
    if (has(Arg, " 0x7ff0000000000001") || has(Arg, " 0x7f800001")) return 's';
    /* fma of an invalid operation: EDOM here, as Wine's test expects; none on Windows 11. */
    if (is("fma") || is("fmaf")) { while (*g && *g != '/') g++; while (*w > ' ' && *w != '/') w++; if (g[0] == '/' && g[1] == '3' && g[2] == '3' && w[0] == '/' && w[1] == '0') return 'e'; }
    /* Bessel functions: ours are FDLIBM's, and the more accurate of the two; Microsoft's lose digits near
     * the zeros and for large arguments. */
    if (num && Name[0] == '_' && (Name[1] == 'j' || Name[1] == 'y') && a[0] == b[0] && a[1] == b[1]) return 'b';
    /* A few units in the last place, in functions neither side rounds correctly. */
    if (num && gap <= 16 && (has(Name, "gamma") || has(Name, "erf") || has(Name, "atanh"))) return 'l';
    /* Halving the largest subnormal: ours rounds to even, Windows' _scalb loses a bit more. */
    if (is("_scalb") && g[0] == 'd' && x == 0x0008000000000000ull) return 'h';
#ifdef __i386__
    /* 32-bit Windows uses the x87's fsin/fcos/fptan, whose pi has 66 bits, so its digits run out near a
     * multiple of pi and for large arguments; ours are right. */
    if (num && (is("sin") || is("cos") || is("tan")) && (y & ~(1ull << 63)) < 0x7ff0000000000000ull && a[0] == b[0] && a[1] == b[1]) {
        const char *p = Arg + 3; uint64_t v = unhex(&p) & ~(1ull << 63);
        if (v >= 0x41d0000000000000ull || v == 0x3ff921fb54442d18ull || v == 0x400921fb54442d18ull) return 'x';
    }
#endif
#ifdef __aarch64__
    /* REASONED, not measured, as the table is from x64: a conversion out of range saturates on Arm. */
    if ((is("llrint") || is("llround")) && has(Arg, " 0x43e0000000000000")) return 'a';
#endif
    /* Our character types cover more of Unicode than Windows 11's do, and 85 Cherokee letters are
     * uppercase here (docs/engineering/crt-kept-differences.md). iswascii uses no table. */
    if (!is("iswascii") && Name[0] == 'i' && Name[1] == 's' && Name[2] == 'w') return 'c';
    if (Dll[0] == 'n') {
        if (is("towupper")) return 'w'; /* ours has newer characters */
        if (g[0] == 'A' && g[1] == 'B') return 'm'; /* exported for newer Windows versions than we report */
        if (is("sscanf") && (w[0] == 'd' || w[0] == 'f')) return 'f'; /* Windows' ntdll cannot scan a float at all */
        if (is("sscanf") && has(Arg, "0x %x")) return 'p'; /* -1 there, 0 here: the kernel's engine too */
    }
    return 0;
}
/* 0 differs, 1 same, or the letter it is counted under: u one ulp apart, n NaNs of opposite sign, or known()'s.
 * `d`/`f` tokens are result bits, then /errno. */
static int judge(const char *g, const char *w, int wn)
{
    int gn = Rn, i = 0; while (i < gn && i < wn && g[i] == w[i]) i++;
    if (i == gn && gn == wn) return 1;
    if ((g[0] == 'd' || g[0] == 'f') && g[0] == w[0]) {
        const char *a = g + 1, *b = w + 1; uint64_t x = unhex(&a), y = unhex(&b);
        uint64_t s = g[0] == 'd' ? 1ull << 63 : 1u << 31, e = g[0] == 'd' ? 0x7ffull << 52 : 0xffu << 23;
        while (a < g + gn && b < w + wn && *a == *b) a++, b++;
        if (a == g + gn && b == w + wn) {
            if ((x & ~s) > e && (y & ~s) > e && (x ^ y) == s) return 'n';
            if ((x & ~s) <= e && (y & ~s) <= e && !((x ^ y) & s) && (x - y == 1 || y - x == 1)) return 'u';
        }
    }
    return known(g, w);
}
static void tok(void)
{
    Row[Rn] = 0; Tn++;
    if (Want) {
        const char *e = Want; char w[200]; int wn = 0; while (*e > ' ') e++;
        int j = judge(Row, Want, (int)(e - Want));
        while (Want + wn < e && wn < 199) { w[wn] = Want[wn]; wn++; } w[wn] = 0;
        if (j > 1) {
            const char *part[] = { "(", Arg, " ) = ", Row, ", Windows ", w }; char *l = Last[j - 'a']; int n = 0;
            for (int i = 0; i < 6; i++) for (const char *s = part[i]; *s && n < (int)sizeof Last[0] - 1; s++) l[n++] = *s;
            l[n] = 0; Kept[j - 'a']++;
        } else if (!j && Bad++ < EXAMPLES) {
            Row[Rn < 200 ? Rn : 200] = 0;
            DbgPrint("[CRTVALUE] %s!%s(%s ) = %s, Windows %s\n", Dll, Name, Arg, Row, w);
        }
        Want = *e == ' ' ? e + 1 : e;
    }
    Rn = 0;
}
static void end_row(void)
{
    if (!Want) { Bad++; DbgPrint("[CRTVALUE] %s!%s: no row in the table; record it again\n", Dll, Name); }
    else if (*Want > ' ' && F) { Bad++; DbgPrint("[CRTVALUE] %s!%s: the table has more tokens; record it again\n", Dll, Name); }
    for (int i = 0; i < 26; i++) {
        char why[2] = { (char)('a' + i), 0 }; unsigned n = Kept[i];
        if (n) DbgPrint("[CRTVALUE] KEPT %s!%s %s %u\n", Dll, Name, why, n);
        TotKept += n;
#ifndef HOST
        unsigned may = allowed(why[0]);
        if (n > may) { Bad += n - may; DbgPrint("[CRTVALUE] %s!%s: %u differences of kind %s, known.inc allows %u; the last: %s\n", Dll, Name, n, why, may, Last[i]); }
        if (n < may) DbgPrint("[CRTVALUE] LOWER %s!%s %s to %u in known.inc (now %u)\n", Dll, Name, why, n, may);
#endif
    }
    Rows++; Total += Tn; TotBad += Bad; RowsBad += Bad != 0;
    if (Bad) DbgPrint("[CRTVALUE] ROW %s!%s n=%u diff=%u\n", Dll, Name, Tn, Bad);
}
#endif

/* A crash in one export costs that row, not the rest of the run: back to where open_fn was called,
 * which now says no. Not on x86, whose RtlCaptureContext returns to the caller's caller. */
static CONTEXT Back; static volatile int Armed, Crashed;
static LONG CALLBACK on_fault(EXCEPTION_POINTERS *e)
{
    if (!Armed || e->ExceptionRecord->ExceptionCode < 0xC0000000u) return EXCEPTION_CONTINUE_SEARCH;
    Armed = 0; Crashed = 1; *e->ContextRecord = Back; return EXCEPTION_CONTINUE_EXECUTION;
}

/* ---- the DLL under test ---- */
static HMODULE H; static int *(__cdecl *Errno)(void);
static void seterr(void) { if (Errno) *Errno() = 0; }
static void err(void) { rc('/'); if (Errno) dec(*Errno()); else rc('-'); }
static int open_row(const char *n)
{
    int i = 0; while (n[i] && i < 63) { Name[i] = n[i]; i++; } Name[i] = 0;
    F = (void *)GetProcAddress(H, n); begin_row(); arg0();
#ifndef RECORD
    if (Want && Want[0] == 'A' && Want[1] == 'B') return 0; /* Windows has no such export: nothing to grade */
#endif
#ifdef HOST
    if (!F) return 0;
#endif
    if (F && !Crashed) { Armed = 1; return 1; }
    Rn = 0; for (const char *s = Crashed ? "CRASHED" : "ABSENT"; *s;) rc(*s++);
    Crashed = 0; tok();
#ifndef RECORD
    Want = "";
#endif
    end_row(); return 0;
}
#ifdef __i386__
#define open_fn(n) open_row(n)
#else
#define open_fn(n) (Armed = 0, RtlCaptureContext(&Back), open_row(n))
#endif
static void dbl(double v) { du r; r.d = v; rc('d'); hexn(r.u, 16); }
static void flt(float v) { fu r; r.f = v; rc('f'); hexn(r.u, 8); }
static void str(const char *s, int n) { for (int i = 0; i < n; i++) ch((unsigned char)s[i]); }
static void wst(const WCHAR *s, int n) { for (int i = 0; i < n; i++) ch(s[i]); }
static int len(const char *s) { int n = 0; while (s[n]) n++; return n; }
static int wlen(const WCHAR *s) { int n = 0; while (s[n]) n++; return n; }
static WCHAR *wide(WCHAR *d, const char *s) { WCHAR *r = d; do *d++ = (unsigned char)*s; while (*s++); return r; }
static void fill(void *p, int n) { volatile char *c = p; while (n--) *c++ = 0x55; }
static int sgn(int v) { return (v > 0) - (v < 0); }

/* ---- math ---- */
static const uint64_t D[] = {
    0, 1ull << 63, 1, 0x000fffffffffffffull, 0x0010000000000000ull, 0x3e10000000000000ull,
    0x3fb999999999999aull, 0x3fd3333333333333ull, 0x3fe0000000000000ull, 0xbfe0000000000000ull, 0x3fe921fb54442d18ull,
    0x3fefffffffffffffull, 0x3ff0000000000000ull, 0xbff0000000000000ull, 0x3ff0000000000001ull, 0x3ff8000000000000ull,
    0x3ff921fb54442d18ull, 0x4000000000000000ull, 0xc000000000000000ull, 0x4004000000000000ull, 0xc004000000000000ull,
    0x400921fb54442d18ull, 0x4005bf0a8b145769ull, 0x4024000000000000ull, 0xc024cccccccccccdull, 0x4059000000000000ull,
    0x40862e42fefa39efull, 0x40862e42fefa39f0ull, 0xc0874910d52d3052ull, 0x40c81c8000000000ull, 0x41dfffffffc00000ull,
    0x4330000000000001ull, 0x4340000000000000ull, 0x43e0000000000000ull, 0x54b249ad2594c37dull,
    0x7fefffffffffffffull, 0xffefffffffffffffull, 0x7ff0000000000000ull, 0xfff0000000000000ull,
    0x7ff8000000000000ull, 0xfff8000000000000ull, 0x7ff8000000001234ull, 0x7ff0000000000001ull };
static const uint32_t S[] = {
    0, 0x80000000, 1, 0x007fffff, 0x00800000, 0x3dcccccd, 0x3f000000, 0xbf000000, 0x3f490fdb, 0x3f7fffff, 0x3f800000, 0xbf800000,
    0x3f800001, 0x3fc90fdb, 0x40000000, 0xc0000000, 0x40200000, 0x40490fdb, 0x41200000, 0x42b17218, 0x42b17219, 0xc2cff1b5,
    0x47c35000, 0x4b800000, 0x5f000000, 0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000, 0x7fc00000, 0xffc00000, 0x7fc01234, 0x7f800001 };
/* Bits, and not a double, because passing a signalling NaN about in C may quiet it. */
static double D_(unsigned i) { du v; v.u = D[i]; return v.d; }
static float S_(unsigned i) { fu v; v.u = S[i]; return v.f; }
static void math(void)
{
    static const char *D1[] = { "acos","asin","atan","ceil","cos","cosh","exp","fabs","floor","log","log10","sin","sinh","sqrt","tan","tanh",
        "_logb","_j0","_j1","_y0","_y1","_chgsign","acosh","asinh","atanh","cbrt","erf","erfc","exp2","expm1","lgamma","log1p","log2","logb",
        "nearbyint","rint","round","tgamma","trunc" };
    static const char *F1[] = { "acosf","asinf","atanf","ceilf","cosf","coshf","expf","fabsf","floorf","logf","log10f","sinf","sinhf","sqrtf",
        "tanf","tanhf","_logbf","acoshf","asinhf","atanhf","cbrtf","erff","erfcf","exp2f","expm1f","lgammaf","log1pf","log2f","logbf",
        "nearbyintf","rintf","roundf","tgammaf","truncf" };
    static const char *D2[] = { "atan2","fmod","pow","_hypot","_copysign","_nextafter","copysign","fdim","fmax","fmin","hypot","nextafter","remainder" };
    static const char *F2[] = { "atan2f","fmodf","powf","_hypotf","_copysignf","_nextafterf","copysignf","fdimf","fmaxf","fminf","nextafterf","remainderf" };
    static const char *DI[] = { "_fpclass","_finite","_isnan","ilogb","lrint","lround","_dclass","_dsign" };
    static const char *DL[] = { "llrint","llround" };
    static const int E[] = { 0, 1, -1, 10, -1074, 1023, 1024, -2000, 0x7fffffff };
    unsigned i, j;
    for (unsigned f = 0; f < N(D1); f++) if (open_fn(D1[f])) {
        for (i = 0; i < N(D); i++) { arg0(); argx(D[i]); seterr(); double r = ((double (__cdecl *)(double))F)(D_(i)); dbl(r); err(); tok(); }
        end_row(); }
    for (unsigned f = 0; f < N(F1); f++) if (open_fn(F1[f])) {
        for (i = 0; i < N(S); i++) { arg0(); argx(S[i]); seterr(); float r = ((float (__cdecl *)(float))F)(S_(i)); flt(r); err(); tok(); }
        end_row(); }
    for (unsigned f = 0; f < N(D2); f++) if (open_fn(D2[f])) {
        for (i = 0; i < N(D); i += 2) for (j = f & 1; j < N(D); j += 2) { arg0(); argx(D[i]); argx(D[j]); seterr();
            double r = ((double (__cdecl *)(double, double))F)(D_(i), D_(j)); dbl(r); err(); tok(); }
        end_row(); }
    for (unsigned f = 0; f < N(F2); f++) if (open_fn(F2[f])) {
        for (i = 0; i < N(S); i += 2) for (j = f & 1; j < N(S); j += 2) { arg0(); argx(S[i]); argx(S[j]); seterr();
            float r = ((float (__cdecl *)(float, float))F)(S_(i), S_(j)); flt(r); err(); tok(); }
        end_row(); }
    for (unsigned f = 0; f < N(DI); f++) if (open_fn(DI[f])) {
        for (i = 0; i < N(D); i++) { arg0(); argx(D[i]); seterr(); int r = f == 6 ? ((short (__cdecl *)(double))F)(D_(i)) : ((int (__cdecl *)(double))F)(D_(i)); dec(r); err(); tok(); } /* _dclass is short */
        end_row(); }
    for (unsigned f = 0; f < N(DL); f++) if (open_fn(DL[f])) {
        for (i = 0; i < N(D); i++) { arg0(); argx(D[i]); seterr(); int64_t r = ((int64_t (__cdecl *)(double))F)(D_(i)); dec(r); err(); tok(); }
        end_row(); }
    static const char *LD[] = { "ldexp", "_scalb" };
    for (unsigned f = 0; f < 2; f++) if (open_fn(LD[f])) {
        for (i = 0; i < N(D); i++) for (j = 0; j < N(E); j++) { arg0(); argx(D[i]); argx((unsigned)E[j]); seterr();
            double r = ((double (__cdecl *)(double, int))F)(D_(i), E[j]); dbl(r); err(); tok(); }
        end_row(); }
    if (open_fn("frexp")) {
        for (i = 0; i < N(D); i++) { int e = 77; arg0(); argx(D[i]); seterr(); double r = ((double (__cdecl *)(double, int *))F)(D_(i), &e);
            dbl(r); err(); tok(); if ((D[i] >> 52 & 0x7ff) != 0x7ff) dec(e); else rc('*'); tok(); }
        end_row(); }
    if (open_fn("modf")) {
        for (i = 0; i < N(D); i++) { double e = 77; arg0(); argx(D[i]); seterr(); double r = ((double (__cdecl *)(double, double *))F)(D_(i), &e);
            dbl(r); err(); tok(); dbl(e); tok(); }
        end_row(); }
    if (open_fn("remquo")) {
        for (i = 0; i < N(D); i += 2) for (j = 0; j < N(D); j += 2) { int q = 77; arg0(); argx(D[i]); argx(D[j]); seterr();
            double r = ((double (__cdecl *)(double, double, int *))F)(D_(i), D_(j), &q); dbl(r); err(); tok(); dec(q); tok(); }
        end_row(); }
    if (open_fn("remquof")) {
        for (i = 0; i < N(S); i += 2) for (j = 1; j < N(S); j += 2) { int q = 77; arg0(); argx(S[i]); argx(S[j]); seterr();
            float r = ((float (__cdecl *)(float, float, int *))F)(S_(i), S_(j), &q); flt(r); err(); tok(); dec(q); tok(); }
        end_row(); }
    /* fma: a zero, a number, and everything that isn't finite, in each of the three places */
    static const uint64_t A3[] = { 0, 0xbff0000000000000ull, 0x7ff0000000000000ull, 0xfff0000000000000ull, 0x7ff8000000000000ull, 0xfff8000000000000ull, 0x7ff8000000001234ull, 0x7ff0000000000001ull };
    static const uint32_t B3[] = { 0, 0xbf800000, 0x7f800000, 0xff800000, 0x7fc00000, 0xffc00000, 0x7fc01234, 0x7f800001 };
    if (open_fn("fma")) {
        for (i = 0; i < 512; i++) { du a, b, c; a.u = A3[i >> 6]; b.u = A3[i >> 3 & 7]; c.u = A3[i & 7]; arg0(); argx(a.u); argx(b.u); argx(c.u); seterr();
            double r = ((double (__cdecl *)(double, double, double))F)(a.d, b.d, c.d); dbl(r); err(); tok(); }
        end_row(); }
    if (open_fn("fmaf")) {
        for (i = 0; i < 512; i++) { fu a, b, c; a.u = B3[i >> 6]; b.u = B3[i >> 3 & 7]; c.u = B3[i & 7]; arg0(); argx(a.u); argx(b.u); argx(c.u); seterr();
            float r = ((float (__cdecl *)(float, float, float))F)(a.f, b.f, c.f); flt(r); err(); tok(); }
        end_row(); }
    static const char *JN[] = { "_jn", "_yn" };
    for (unsigned f = 0; f < 2; f++) if (open_fn(JN[f])) {
        for (i = 6; i < 30; i++) for (int n = 0; n < 5; n++) { arg0(); argx(n); argx(D[i]); seterr();
            double r = ((double (__cdecl *)(int, double))F)(n, D_(i)); dbl(r); err(); tok(); }
        end_row(); }
}

/* ---- conversions ---- */
static const char *NUM[] = { "", " ", "0", "-0", "+7", "  \t\n42abc", "0x1F", "0X1fg", "0x", "017", "08", "2147483647", "2147483648", "-2147483648",
    "-2147483649", "4294967295", "4294967296", "-4294967295", "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809",
    "18446744073709551615", "18446744073709551616", "99999999999999999999999", "zz", "Z9", "--5", "+-5", "1e5", "1.5", ".5", "5.", ".", "1e", "1e+", "1e-5x", "1d3", "1D3",
    "3.14159265358979323846", "0.1", "1e308", "1.7976931348623157e308", "1.7976931348623159e308", "1e309", "-1e309", "2.2250738585072014e-308", "2.2250738585072011e-308", "4.9e-324", "2.4e-324", "1e-400",
    "9007199254740993", "9007199254740992.5", "123456789012345678901234567890", "0.000000000000000000000000000001", "1e23", "8.5e22", "inf", "-INF", "infinity", "nan", "NAN(123)", "nan(ind)", "1#INF", "0x1.8p3", "0x1p-1074", "0x.8", "0x1.fffffffffffff8p0", "1,000", "1e5e5", "\x31\xa0" };
static void conv(void)
{
    static const char *A1[] = { "atoi", "atol", "_wtoi", "_wtol" }, *A8[] = { "_atoi64", "_wtoi64", "atoll", "_wtoll" };
    static const char *SL[] = { "strtol", "strtoul", "wcstol", "wcstoul" }, *SQ[] = { "_strtoi64", "_strtoui64", "_wcstoi64", "_wcstoui64", "strtoll", "strtoull", "wcstoll", "wcstoull" };
    static const int B[] = { 0, 2, 8, 10, 16, 36 };
    static const int64_t V[] = { 0, 1, -1, 9, 10, 255, 256, -255, 0x7fffffff, -0x7fffffffll - 1, 0xffffffffll, 0x100000000ll, 0x7fffffffffffffffll, -0x7fffffffffffffffll - 1, 1234567890123456789ll };
    static const int R[] = { 2, 3, 8, 10, 16, 36 };
    WCHAR w[128]; char b[400]; WCHAR wb[400]; unsigned i, j;
#define EACH for (i = 0; i < N(NUM); i++) if (arg0(), args(NUM[i]), wide(w, NUM[i]), seterr(), 1)
    for (unsigned f = 0; f < N(A1); f++) if (open_fn(A1[f])) {
        EACH { int r = f & 2 ? ((int (__cdecl *)(WCHAR *))F)(w) : ((int (__cdecl *)(const char *))F)(NUM[i]); dec(r); err(); tok(); } end_row(); }
    for (unsigned f = 0; f < N(A8); f++) if (open_fn(A8[f])) {
        EACH { int64_t r = f & 1 ? ((int64_t (__cdecl *)(WCHAR *))F)(w) : ((int64_t (__cdecl *)(const char *))F)(NUM[i]); dec(r); err(); tok(); } end_row(); }
    for (unsigned f = 0; f < N(SL); f++) if (open_fn(SL[f])) {
        for (j = 0; j < N(B); j++) EACH { void *e = 0; int n; argx(B[j]);
            long r = f & 2 ? ((long (__cdecl *)(WCHAR *, void **, int))F)(w, &e, B[j]) : ((long (__cdecl *)(const char *, void **, int))F)(NUM[i], &e, B[j]);
            n = f & 2 ? (int)((WCHAR *)e - w) : (int)((char *)e - NUM[i]); dec(r); rc(':'); dec(n); err(); tok(); } end_row(); }
    for (unsigned f = 0; f < N(SQ); f++) if (open_fn(SQ[f])) { int wd = SQ[f][0] == 'w' || SQ[f][1] == 'w';
        for (j = 0; j < N(B); j++) EACH { void *e = 0; int n; argx(B[j]);
            int64_t r = wd ? ((int64_t (__cdecl *)(WCHAR *, void **, int))F)(w, &e, B[j]) : ((int64_t (__cdecl *)(const char *, void **, int))F)(NUM[i], &e, B[j]);
            n = wd ? (int)((WCHAR *)e - w) : (int)((char *)e - NUM[i]); dec(r); rc(':'); dec(n); err(); tok(); } end_row(); }
    if (open_fn("atof")) { EACH { double r = ((double (__cdecl *)(const char *))F)(NUM[i]); dbl(r); err(); tok(); } end_row(); }
    if (open_fn("_wtof")) { EACH { double r = ((double (__cdecl *)(WCHAR *))F)(w); dbl(r); err(); tok(); } end_row(); }
    if (open_fn("strtod")) { EACH { char *e = 0; double r = ((double (__cdecl *)(const char *, char **))F)(NUM[i], &e); dbl(r); err(); tok(); dec(e - NUM[i]); tok(); } end_row(); }
    if (open_fn("wcstod")) { EACH { WCHAR *e = 0; double r = ((double (__cdecl *)(WCHAR *, WCHAR **))F)(w, &e); dbl(r); err(); tok(); dec(e - w); tok(); } end_row(); }
    if (open_fn("strtof")) { EACH { char *e = 0; float r = ((float (__cdecl *)(const char *, char **))F)(NUM[i], &e); flt(r); err(); tok(); dec(e - NUM[i]); tok(); } end_row(); }
    static const char *T4[] = { "_itoa", "_ltoa", "_ultoa", "_itow", "_ltow", "_ultow" }, *T8[] = { "_i64toa", "_ui64toa", "_i64tow", "_ui64tow" };
    for (unsigned f = 0; f < N(T4); f++) if (open_fn(T4[f])) {
        for (i = 0; i < N(V); i++) for (j = 0; j < N(R); j++) { arg0(); argx((uint32_t)V[i]); argx(R[j]);
            if (f < 3) { ((char *(__cdecl *)(long, char *, int))F)((long)V[i], b, R[j]); str(b, len(b)); }
            else { ((WCHAR *(__cdecl *)(long, WCHAR *, int))F)((long)V[i], wb, R[j]); wst(wb, wlen(wb)); } tok(); } end_row(); }
    for (unsigned f = 0; f < N(T8); f++) if (open_fn(T8[f])) {
        for (i = 0; i < N(V); i++) for (j = 0; j < N(R); j++) { arg0(); argx(V[i]); argx(R[j]);
            if (f < 2) { ((char *(__cdecl *)(int64_t, char *, int))F)(V[i], b, R[j]); str(b, len(b)); }
            else { ((WCHAR *(__cdecl *)(int64_t, WCHAR *, int))F)(V[i], wb, R[j]); wst(wb, wlen(wb)); } tok(); } end_row(); }
    static const int P[] = { 0, 1, 5, 15, 17, 25 };
    static const char *EF[] = { "_ecvt", "_fcvt" };
    for (unsigned f = 0; f < 2; f++) if (open_fn(EF[f])) {
        for (i = 0; i < N(D); i++) if (f == 0 || (D[i] >> 52 & 0x7ff) < 0x440) for (j = 0; j < N(P); j++) { int dp = 77, sg = 77; arg0(); argx(D[i]); argx(P[j]);
            char *r = ((char *(__cdecl *)(double, int, int *, int *))F)(D_(i), P[j], &dp, &sg); str(r, len(r)); rc(':'); dec(dp); rc(':'); dec(sg != 0); tok(); } end_row(); }
    if (open_fn("_gcvt")) {
        for (i = 0; i < N(D); i++) for (j = 1; j < 5; j++) { arg0(); argx(D[i]); argx(P[j]); ((char *(__cdecl *)(double, int, char *))F)(D_(i), P[j], b); str(b, len(b)); tok(); } end_row(); }
    static const char *MB[] = { "", "abc", "a\xe9z", "\x80\xff" };
    if (open_fn("mbstowcs")) { for (i = 0; i < N(MB); i++) for (j = 0; j < 5; j++) { fill(wb, 32); arg0(); args(MB[i]); argx(j); seterr();
        int r = (int)((size_t (__cdecl *)(WCHAR *, const char *, size_t))F)(wb, MB[i], j); dec(r); rc(':'); wst(wb, 6); err(); tok(); } end_row(); }
    static const WCHAR *WM[] = { L"", L"abc", L"a\x00e9z", L"\x20ac", L"a\x4e2d" };
    if (open_fn("wcstombs")) { for (i = 0; i < N(WM); i++) for (j = 0; j < 5; j++) { fill(b, 16); arg0(); argx(i); argx(j); seterr();
        int r = (int)((size_t (__cdecl *)(char *, const WCHAR *, size_t))F)(b, WM[i], j); dec(r); rc(':'); str(b, 6); err(); tok(); } end_row(); }
}

/* ---- strings and characters ---- */
static const char *STR[] = { "", "a", "A", "b", "ab", "aB", "abc", "abcabc", "ABCabd", "hello, world", "o, w", "z", "a\xe9", "a\xc9", "\x80", "\xff", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab", "aaaaaaaaaaaaaaaab", "[", "_" };
static void strings(void)
{
    /* Compares: the sign only. The standard promises no more, and Windows' arm64 and x64 bodies differ. */
    static const char *C2[] = { "strcmp", "_stricmp", "_strcmpi", "strcoll", "wcscmp", "_wcsicmp", "wcscoll" };
    static const char *C3[] = { "strncmp", "_strnicmp", "memcmp", "_memicmp", "wcsncmp", "_wcsnicmp" };
    static const char *P2[] = { "strstr", "strpbrk", "wcsstr", "wcspbrk" }, *N2[] = { "strspn", "strcspn", "wcsspn", "wcscspn" };
    static const char *CH[] = { "strchr", "strrchr", "wcschr", "wcsrchr" }, *CASE[] = { "_strlwr", "_strupr", "_strrev", "_wcslwr", "_wcsupr", "_wcsrev" };
    static const char *CP[] = { "strncpy", "strncat", "wcsncpy", "wcsncat" }, *CS[] = { "strcpy_s", "strcat_s", "wcscpy_s", "wcscat_s" };
    static const char *IS[] = { "isalnum","isalpha","iscntrl","isdigit","isgraph","islower","isprint","ispunct","isspace","isupper","isxdigit","isblank","__isascii","__iscsym","__iscsymf" };
    static const char *TO[] = { "tolower", "toupper", "_tolower", "_toupper", "__toascii" };
    static const char *IW[] = { "iswalnum","iswalpha","iswascii","iswcntrl","iswdigit","iswgraph","iswlower","iswprint","iswpunct","iswspace","iswupper","iswxdigit","iswblank","towlower","towupper" };
    WCHAR a[128], c[128], w[256]; char b[256]; unsigned i, j, f;
#define PAIR for (i = 0; i < N(STR); i++) for (j = 0; j < N(STR); j++) if (arg0(), args(STR[i]), args(STR[j]), wide(a, STR[i]), wide(c, STR[j]), 1)
#define WD(t) ((t)[0] == 'w' || (t)[1] == 'w')
    for (f = 0; f < N(C2); f++) if (open_fn(C2[f])) { PAIR { int r = WD(C2[f]) ? ((int (__cdecl *)(WCHAR *, WCHAR *))F)(a, c) : ((int (__cdecl *)(const char *, const char *))F)(STR[i], STR[j]); dec(sgn(r)); tok(); } end_row(); }
    for (f = 0; f < N(C3); f++) if (open_fn(C3[f])) for (int n = 0;; n++) { static const int K[] = { 0, 1, 2, 17 }; if (n == 4) { end_row(); break; }
        PAIR { int k = K[n]; if ((C3[f][0] == 'm' || C3[f][1] == 'm') && (len(STR[i]) < k || len(STR[j]) < k)) continue; argx(k);
            int r = WD(C3[f]) ? ((int (__cdecl *)(WCHAR *, WCHAR *, size_t))F)(a, c, k) : ((int (__cdecl *)(const char *, const char *, size_t))F)(STR[i], STR[j], k); dec(sgn(r)); tok(); } }
    for (f = 0; f < N(P2); f++) if (open_fn(P2[f])) { PAIR { void *r = ((void *(__cdecl *)(const void *, const void *))F)(WD(P2[f]) ? (void *)a : (void *)STR[i], WD(P2[f]) ? (void *)c : (void *)STR[j]);
        dec(!r ? -1 : WD(P2[f]) ? (WCHAR *)r - a : (char *)r - STR[i]); tok(); } end_row(); }
    for (f = 0; f < N(N2); f++) if (open_fn(N2[f])) { PAIR { size_t r = ((size_t (__cdecl *)(const void *, const void *))F)(WD(N2[f]) ? (void *)a : (void *)STR[i], WD(N2[f]) ? (void *)c : (void *)STR[j]); dec(r); tok(); } end_row(); }
    static const int K[] = { 0, 'a', 'b', 'o', 0xe9, 0xff, 0x161 };
    for (f = 0; f < N(CH); f++) if (open_fn(CH[f])) { for (i = 0; i < N(STR); i++) for (j = 0; j < N(K); j++) { arg0(); args(STR[i]); argx(K[j]); wide(a, STR[i]);
        void *r = ((void *(__cdecl *)(const void *, int))F)(WD(CH[f]) ? (void *)a : (void *)STR[i], K[j]); dec(!r ? -1 : WD(CH[f]) ? (WCHAR *)r - a : (char *)r - STR[i]); tok(); } end_row(); }
    for (f = 0; f < N(CASE); f++) if (open_fn(CASE[f])) { for (i = 0; i < N(STR); i++) { arg0(); args(STR[i]); wide(a, STR[i]); for (j = 0; (b[j] = STR[i][j]); j++);
        if (WD(CASE[f])) { ((void *(__cdecl *)(WCHAR *))F)(a); wst(a, wlen(a)); } else { ((void *(__cdecl *)(char *))F)(b); str(b, len(b)); } tok(); } end_row(); }
    for (f = 0; f < N(CP); f++) if (open_fn(CP[f])) { for (i = 0; i < N(STR); i++) for (j = 0; j < 9; j += 2) { arg0(); args(STR[i]); argx(j); fill(b, 40); fill(w, 80); wide(a, STR[i]);
        if (f & 1) { b[2] = 0; w[2] = 0; }
        if (WD(CP[f])) { ((void *(__cdecl *)(WCHAR *, WCHAR *, size_t))F)(w, a, j); wst(w, 12); } else { ((void *(__cdecl *)(char *, const char *, size_t))F)(b, STR[i], j); str(b, 12); } tok(); } end_row(); }
    for (f = 0; f < N(CS); f++) if (open_fn(CS[f])) { for (i = 0; i < N(STR); i++) for (j = 1; j < 9; j += 2) { int r; arg0(); args(STR[i]); argx(j); fill(b, 40); fill(w, 80); wide(a, STR[i]); b[0] = 0; w[0] = 0;
        seterr(); r = WD(CS[f]) ? ((int (__cdecl *)(WCHAR *, size_t, WCHAR *))F)(w, j, a) : ((int (__cdecl *)(char *, size_t, const char *))F)(b, j, STR[i]);
        dec(r); rc(':'); if (WD(CS[f])) wst(w, wlen(w) < 12 ? wlen(w) : 12); else str(b, len(b) < 12 ? len(b) : 12); err(); tok(); } end_row(); }
    static const char *TK[] = { "strtok", "wcstok" };
    for (f = 0; f < 2; f++) if (open_fn(TK[f])) { arg0(); wide(w, ",a, bc,,d ,"); for (i = 0; i < 11; i++) b[i] = ",a, bc,,d ,"[i]; b[11] = 0;
        for (i = 0; i < 6; i++) { argx(i); char *r = !f ? ((char *(__cdecl *)(char *, const char *))F)(i ? 0 : b, ", ") : (char *)(H == GetModuleHandleW(L"ucrtbase.dll") ?
            ((WCHAR *(__cdecl *)(WCHAR *, const WCHAR *, WCHAR **))F)(i ? 0 : w, L", ", 0) : ((WCHAR *(__cdecl *)(WCHAR *, const WCHAR *))F)(i ? 0 : w, L", "));
            if (!r) rc('-'); else if (f) wst((WCHAR *)r, wlen((WCHAR *)r)); else str(r, len(r)); tok(); } end_row(); }
    for (f = 0; f < N(IS); f++) if (open_fn(IS[f])) { for (int k = -1; k < 256; k++) { arg0(); argx((unsigned)k); dec(((int (__cdecl *)(int))F)(k) != 0); tok(); } end_row(); }
    for (f = 0; f < N(TO); f++) if (open_fn(TO[f])) { for (int k = -1; k < 256; k++) { arg0(); argx((unsigned)k); dec(((int (__cdecl *)(int))F)(k)); tok(); } end_row(); }
    /* 65536 characters: one hash per 256, enough to name the page that differs. */
    for (f = 0; f < N(IW); f++) if (open_fn(IW[f])) { for (int p = 0; p < 256; p++) { uint32_t h = 2166136261u; arg0(); argx(p << 8);
        for (int k = 0; k < 256; k++) { int r = ((int (__cdecl *)(int))F)(p << 8 | k); h = (h ^ (f >= 13 ? (WCHAR)r : r != 0)) * 16777619u; } hexn(h, 8); tok(); } end_row(); }
}

/* ---- printf and scanf: through the va_list entry each DLL has ---- */
static int FLATVA vfmt(int w, void *b, size_t n, const void *f, ...)
{
    va_list v; int r; va_start(v, f);
    if (Name[0] == '_' && Name[1] == '_') /* ucrtbase: options 1 = legacy vsnprintf termination */
        r = ((int (__cdecl *)(uint64_t, void *, size_t, const void *, void *, va_list))F)(1, b, n, f, 0, v);
    else r = ((int (__cdecl *)(void *, size_t, const void *, va_list))F)(b, n, f, v);
    va_end(v); (void)w; return r;
}
static void show(int w, const char *f, int r, void *b, int n)
{
    int l = 0; (void)f; dec(r); rc(':');
    if (w) { WCHAR *p = b; while (l < n && p[l]) l++; wst(p, l); } else { char *p = b; while (l < n && p[l]) l++; str(p, l); }
    rc(l < n ? '.' : '!'); tok();
}
static void printfs(void)
{
    static const char *FN[] = { "_vsnprintf", "_vsnwprintf", "__stdio_common_vsprintf", "__stdio_common_vswprintf" };
    static const char *FI[] = { "%d", "%5d", "%-5d|", "%05d", "%+d", "% d", "%.3d", "%8.3d", "%-8.3d|", "%.0d", "%i", "%u", "%o", "%#o", "%x", "%#x", "%#X", "%#08x", "%hd", "%hhd", "%hu", "%c", "%lc", "%3c|", "%-3c|", "%ld", "%lx", "%+.3d", "%0-5d|", "%k", "%5%|" };
    static const char *FQ[] = { "%I64d", "%lld", "%I64x", "%#I64X", "%llu", "%I64o", "%020I64d", "%-22I64d|", "%p", "%Iu", "%Id", "%zd", "%jd", "%td" };
    static const char *FD[] = { "%f", "%e", "%g", "%E", "%G", "%a", "%A", "%.0f", "%#.0f", "%.1f", "%.2e", "%.0e", "%#.0e", "%.3g", "%#g", "%.0g", "%.17g", "%.20f", "%15.3f|", "%-15.3f|", "%015.3f", "%+.2f", "% .2f", "%.30e", "%.3a", "%.0a", "%Lf", "%lf", "%F" };
    static const char *FS[] = { "%s", "%5s|", "%-5s|", "%.2s", "%5.1s|", "%.0s", "%05s" };
    static const int I[] = { 0, 1, -1, 42, -12345, 0x7fffffff, (int)0x80000000, 65 };
    static const int64_t Q[] = { 0, 1, -1, 1234567890123ll, 0x7fffffffffffffffll, (int64_t)(1ull << 63) };
    static const uint64_t X[] = { 0, 1ull << 63, 0x3ff0000000000000ull, 0xbfe0000000000000ull, 0x3fb999999999999aull, 0x3ff8000000000000ull, 0x4004000000000000ull, 0x4023ffffffffffffull,
        0x405edd2f1a9fbe77ull, 0x3f1a36e2eb1c432dull, 0x3ee4f8b588e368f1ull, 0x412e848000000000ull, 0x416312d000000000ull, 0x4341c37937e08000ull, 0x54b249ad2594c37dull, 0x7fefffffffffffffull, 1, 0x7ff0000000000000ull, 0xfff0000000000000ull, 0x7ff8000000000000ull, 0xfff8000000000000ull, 0x7ff8000000001234ull };
    static const char *T[] = { "", "a", "hello", 0 };
    static const int Z[] = { 0, 1, 3, 5, 6, 20 };
    static WCHAR buf[2048]; WCHAR wf[64], ws[64]; unsigned i, j;
    for (unsigned f = 0; f < N(FN); f++) if (open_fn(FN[f])) { int w = f & 1; const void *fm;
#define FMT(t) (arg0(), args(t), fm = w ? (void *)wide(wf, t) : (void *)(t), fill(buf, 1024))
#define SZ (w ? 1000 : 2000)
        for (i = 0; i < N(FI); i++) for (j = 0; j < N(I); j++) { FMT(FI[i]); argx((unsigned)I[j]); show(w, 0, vfmt(w, buf, SZ, fm, I[j]), buf, 400); }
        for (i = 0; i < N(FQ); i++) for (j = 0; j < N(Q); j++) { FMT(FQ[i]); argx(Q[j]); show(w, 0, vfmt(w, buf, SZ, fm, Q[j]), buf, 400); }
        for (i = 0; i < N(FD); i++) for (j = 0; j < N(X); j++) { du v; v.u = X[j]; FMT(FD[i]); argx(X[j]); show(w, 0, vfmt(w, buf, SZ, fm, v.d), buf, 400); }
        for (i = 0; i < N(FS); i++) for (j = 0; j < N(T); j++) { FMT(FS[i]); if (T[j]) args(T[j]); const void *s = !T[j] ? 0 : w ? (void *)wide(ws, T[j]) : (void *)T[j]; show(w, 0, vfmt(w, buf, SZ, fm, s), buf, 400); }
        FMT("%hs|%ls|%S|%hS"); show(w, 0, vfmt(w, buf, SZ, fm, "nar", L"wid", w ? (void *)"opp" : (void *)L"opp", "nar"), buf, 400);
        FMT("%*d|%-*d|%.*f"); show(w, 0, vfmt(w, buf, SZ, fm, 6, 42, 6, 43, 2, 3.14159), buf, 400); FMT("%*d|%.*f"); show(w, 0, vfmt(w, buf, SZ, fm, -6, 42, -2, 3.14159), buf, 400);
        FMT("%d %s %g %I64d %c"); show(w, 0, vfmt(w, buf, SZ, fm, 7, w ? (void *)L"mix" : (void *)"mix", 0.25, 1ll << 40, 'q'), buf, 400);
        for (i = 0; i < N(Z); i++) { FMT("%s"); argx(Z[i]); show(w, 0, vfmt(w, buf, Z[i], fm, w ? (void *)L"abcde" : (void *)"abcde"), buf, 8); FMT("%d"); argx(Z[i]); show(w, 0, vfmt(w, buf, Z[i], fm, 12345), buf, 8); }
        end_row(); }
}
static int FLATVA vscn(const void *s, size_t n, const void *f, ...)
{
    va_list v; int r; va_start(v, f);
    if (Name[0] == '_') r = ((int (__cdecl *)(uint64_t, const void *, size_t, const void *, void *, va_list))F)(0, s, n, f, 0, v);
    else { void *p = va_arg(v, void *), *q = va_arg(v, void *); r = ((int (__cdecl *)(const void *, const void *, ...))F)(s, f, p, q); }
    va_end(v); return r;
}
static void scanfs(void)
{
    static const char *FN[] = { "sscanf", "swscanf", "__stdio_common_vsscanf", "__stdio_common_vswscanf" };
    static const char *C[][2] = { { "42", "%d" }, { " -42x", "%d" }, { "0x1f", "%i" }, { "017", "%i" }, { "0x1f", "%x" }, { "777", "%o" }, { "12345", "%3d%d" }, { "12,34", "%d,%d" }, { "12;34", "%d,%d" }, { "", "%d" }, { "x", "%d" },
        { "99999999999", "%d" }, { "4294967295", "%u" }, { "-1", "%u" }, { "300", "%hhd" }, { "70000", "%hd" }, { "9223372036854775807", "%I64d" }, { "123456789012", "%lld" }, { "a b", "%*c%n" }, { "12 34", "%*d%d" }, { "5%", "%d%%" },
        { "abc", "%n" }, { "12ab", "%d%n" }, { "+7", "%d" }, { "0x", "%x" }, { "0xg", "%x" }, { "-0x10", "%i" } };
    static const char *G[] = { "1.5", "-2e3", "1e", "1e+x", ".5", "5.", ".", "inf", "nan", "0x1p3", "1e400", "1e-400", "0.1", "123456789.123456789", "1.5.5", "--1", "" };
    static const char *K[][2] = { { "hello world", "%s" }, { "  hello", "%3s" }, { "abc123", "%[a-z]" }, { "abc123", "%[^0-9]" }, { "]x", "%[]x]" }, { "abc", "%2c" }, { "  ab", "%c" }, { "a-b", "%[a-]" }, { "123", "%[a-z]" }, { "", "%s" }, { "ABC", "%[C-A]" } };
    WCHAR a[64], b[64]; unsigned i;
    for (unsigned f = 0; f < N(FN); f++) if (open_fn(FN[f])) { int w = f & 1;
#define SRC(t) (arg0(), args((t)[0]), args((t)[1]), wide(a, (t)[0]), wide(b, (t)[1]))
#define CALL(t, p, q) vscn(w ? (void *)a : (void *)(t)[0], len((t)[0]), w ? (void *)b : (void *)(t)[1], p, q)
        for (i = 0; i < N(C); i++) { int64_t x = 0x5555555555555555ll, y = x; SRC(C[i]); int r = CALL(C[i], &x, &y); dec(r); rc(':'); hexn(x, 16); rc(':'); hexn(y, 16); tok(); }
        for (i = 0; i < N(G); i++) { const char *t[2] = { G[i], "%lf" }; double d = 77; int64_t y = 0; SRC(t); int r = CALL(t, &d, &y); dbl(d); rc('/'); dec(r); tok(); t[1] = "%f%n"; fu g; g.f = 77; y = -1; SRC(t); r = CALL(t, &g, &y); flt(g.f); rc('/'); dec(r); rc(':'); dec((int)y); tok(); }
        for (i = 0; i < N(K); i++) { WCHAR o[32]; int64_t y = 0; fill(o, 64); SRC(K[i]); int r = CALL(K[i], o, &y); dec(r); rc(':'); if (w) wst(o, 12); else str((char *)o, 12); tok(); }
        end_row(); }
}

static void __cdecl quiet(const WCHAR *a, const WCHAR *b, const WCHAR *c, unsigned d, uintptr_t e) { (void)a, (void)b, (void)c, (void)d, (void)e; }
static void run(void)
{
    AddVectoredExceptionHandler(1, on_fault);
    static const char *DLLS[] = { "msvcrt",
#ifndef HOST
        "ucrtbase", "ntdll"
#endif
    };
    for (unsigned d = 0; d < N(DLLS); d++) {
        Dll = DLLS[d]; H = LoadLibraryA(Dll);
        Errno = (void *)GetProcAddress(H, "_errno");
        void *(__cdecl *h)(void *) = (void *)GetProcAddress(H, "_set_invalid_parameter_handler");
        if (h) h((void *)quiet);
#ifndef RECORD
        DbgPrint("[CRTVALUE] %s\n", Dll);
#endif
        math(); conv(); strings(); printfs(); scanfs();
    }
}
#ifdef RECORD
int main(void) { Out = GetStdHandle(STD_OUTPUT_HANDLE); run(); DWORD n; WriteFile(Out, "END\n", 4, &n, 0); return 0; }
#elif defined(HOST)
ULONG DbgPrint(const char *f, ...)
{
    char t[4096]; size_t n = 0; __builtin_va_list v; __builtin_va_start(v, f);
    for (; *f && n < sizeof t - 12; f++) {
        if (*f != '%') t[n++] = *f;
        else if (*++f == 's') for (const char *s = __builtin_va_arg(v, const char *); *s && n < sizeof t - 12; s++) t[n++] = *s;
        else { char d[12]; int k = 0; unsigned u = __builtin_va_arg(v, unsigned); do d[k++] = '0' + u % 10; while (u /= 10); while (k) t[n++] = d[--k]; }
    }
    __builtin_va_end(v); host_print(t, n); return 0;
}
int crtvalue_host(void) { run(); return TotBad; }
#else
/* printf's %n, asked of Windows 11 on 2026-12-23 (32-bit and 64-bit): msvcrt always refuses it;
 * ucrtbase until _set_printf_count_output(1). Refused is -1, EINVAL, the text before it, nothing
 * stored. Not in the recorded table, since the answer depends on that switch. */
static void percent_n(const char *dll, const char *fn, int switched)
{
    static const char *FN[] = { "a%nb", "a%hnb", "a%hhnb", "a%lnb", "a%llnb", "a%I64nb" };
    int (__cdecl *set)(int); char b[16]; int allowed = 0;
    H = LoadLibraryA(dll); F = (void *)GetProcAddress(H, fn); Errno = (void *)GetProcAddress(H, "_errno");
    set = (void *)GetProcAddress(H, "_set_printf_count_output");
    if (!F || !Errno || !set != !switched) { TotBad++; DbgPrint("[CRTVALUE] FAIL %s: exports for %%n\n", dll); return; }
    unsigned k = 0; do Name[k] = fn[k]; while (fn[k++]);
    do {
        if (switched) set(allowed);
        for (unsigned i = 0; i < N(FN); i++) {
            int64_t n = -1; fill(b, sizeof b); *Errno() = 0;
            int r = vfmt(0, b, sizeof b, FN[i], &n);
            int good = allowed ? r == 2 && !*Errno() && (n & 0xff) == 1 && b[1] == 'b' : r == -1 && *Errno() == 22 && n == -1;
            Total++;
            if (!good || b[0] != 'a') { TotBad++; DbgPrint("[CRTVALUE] FAIL %s %s allowed=%d: %d errno %d\n", dll, FN[i], allowed, r, *Errno()); }
        }
    } while (switched && !allowed++);
    if (switched) set(0);
}
int WINAPI WinMain(HINSTANCE a, HINSTANCE b, LPSTR c, int d)
{
    (void)a, (void)b, (void)c, (void)d; run();
    percent_n("msvcrt", "_vsnprintf", 0); percent_n("ucrtbase", "__stdio_common_vsprintf", 1);
    DbgPrint("[CRTVALUE] rows=%u bad=%u values=%u diff=%u kept=%u\n", Rows, RowsBad, Total, TotBad, TotKept);
    DbgPrint("[CRTVALUE] done %s\n", TotBad ? "FAIL" : "PASS");
    return TotBad != 0;
}
#endif
