/* vashape — varargs-rust's va_entry! thunks (the mechanism every rust_varargs_shim.c module moves
 * onto) must hand each body the same arguments a C va_start would, in every shape the 61 live
 * `...` entry points have: 1-6 and 9 fixed arguments, all pointer- or int-sized (none fixed
 * double/float/64-bit in that set). The variadic tails mix int, negative int, __int64, double
 * (amd64 also passes it in a GP register; arm64 only in x-registers), pointers and strings, and
 * run long enough to reach the stack on every arch. ve6 goes through VaArgs + the rust-pullers
 * readers, as the converted modules do.
 *
 * Each Rust export writes its fixed ints and formatted tail; the expected text comes from an
 * ordinary C function of the same shape (C va_start into the same _vsnprintf), plus one literal.
 * Verdict: "[VASHAPE] done VERDICT=PASS|FAIL". */
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

int __cdecl ve1(const char *fmt, ...);
int __cdecl ve2(char *out, const char *fmt, ...);
int __cdecl ve3(char *out, int x1, const char *fmt, ...);
int __cdecl ve4(char *out, int x1, int x2, const char *fmt, ...);
int __cdecl ve5(char *out, int x1, int x2, int x3, const char *fmt, ...);
int __cdecl ve6(char *out, int x1, int x2, int x3, int x4, int count, ...);
int __cdecl ve9(char *out, int x1, int x2, int x3, int x4, int x5, int x6, int x7, const char *fmt, ...);
const char *ve_global(void);

static void SAY(const char *fmt, ...)
{
    char line[1200];
    va_list args;
    DWORD n;
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    int len = lstrlenA(lstrcpyA(line, "[VASHAPE] "));
    va_start(args, fmt);
    _vsnprintf(line + len, sizeof(line) - len - 1, fmt, args);
    line[sizeof(line) - 1] = 0;
    va_end(args);
    DbgPrint("%s\n", line);
    if (out && out != INVALID_HANDLE_VALUE)
        WriteFile(out, line, lstrlenA(line), &n, NULL);
}

/* ---- the C oracle: same shapes, ordinary va_start ---- */
static char want[512];
static void emit_c(char *out, const int *xs, int n, const char *fmt, va_list va)
{
    int i, len;
    out[0] = 0;
    for (i = 0; i < n; i++)
    {
        len = (int)strlen(out);
        _snprintf(out + len, 512 - len, "%d,", xs[i]);
    }
    len = (int)strlen(out);
    _vsnprintf(out + len, 512 - 1 - len, fmt, va);
}
static void c1(const char *fmt, ...) { va_list v; va_start(v, fmt); emit_c(want, NULL, 0, fmt, v); va_end(v); }
static void c2(char *o, const char *fmt, ...) { va_list v; va_start(v, fmt); emit_c(o, NULL, 0, fmt, v); va_end(v); }
static void c3(char *o, int a, const char *fmt, ...)
{ int x[] = { a }; va_list v; va_start(v, fmt); emit_c(o, x, 1, fmt, v); va_end(v); }
static void c4(char *o, int a, int b, const char *fmt, ...)
{ int x[] = { a, b }; va_list v; va_start(v, fmt); emit_c(o, x, 2, fmt, v); va_end(v); }
static void c5(char *o, int a, int b, int c, const char *fmt, ...)
{ int x[] = { a, b, c }; va_list v; va_start(v, fmt); emit_c(o, x, 3, fmt, v); va_end(v); }
static void c9(char *o, int a, int b, int c, int d, int e, int f, int g, const char *fmt, ...)
{ int x[] = { a, b, c, d, e, f, g }; va_list v; va_start(v, fmt); emit_c(o, x, 7, fmt, v); va_end(v); }

static int failures, checks;
static char got[512];

static void verdict(const char *what, const char *g, const char *w)
{
    checks++;
    if (strcmp(g, w) != 0 || !w[0])
    {
        failures++;
        SAY("FAIL %s\n  got:  %s\n  want: %s\n", what, g, w);
    }
    else
        SAY("ok   %s: %s\n", what, g);
}

/* A tail that reaches the stack on every arch, with every promoted type the shims pass. */
#define TFMT "%d %d %I64d %.3f %s %p %x %I64x %.1f %u %s"
#define TARGS -7, 123456, (__int64)-1234567890123LL, 2.5, "str", (void *)0x1234, 0xBEEFu, \
              0x0123456789ABCDEFULL, -0.5, 4000000000u, "end"

int main(void)
{
    SAY("start (sizeof(void*)=%d)\n", (int)sizeof(void *));

    ve1(TFMT, TARGS); c1(TFMT, TARGS); verdict("1 fixed", ve_global(), want);
    ve2(got, TFMT, TARGS); c2(want, TFMT, TARGS); verdict("2 fixed", got, want);
    ve3(got, -1, TFMT, TARGS); c3(want, -1, TFMT, TARGS); verdict("3 fixed", got, want);
    ve4(got, 11, -22, TFMT, TARGS); c4(want, 11, -22, TFMT, TARGS); verdict("4 fixed", got, want);
    ve5(got, 1, 2, -3, TFMT, TARGS); c5(want, 1, 2, -3, TFMT, TARGS); verdict("5 fixed", got, want);
    ve9(got, 1, -2, 3, -4, 5, -6, 7, TFMT, TARGS);
    c9(want, 1, -2, 3, -4, 5, -6, 7, TFMT, TARGS);
    verdict("9 fixed", got, want);
    /* The literal, so the oracle cannot agree with a shared mistake. */
    ve9(got, 1, -2, 3, -4, 5, -6, 7, "%d %I64d %.3f %s %I64x %u", -7, (__int64)-1234567890123LL, 2.5,
        "str", 0x0123456789ABCDEFULL, 4000000000u);
    verdict("9 fixed vs literal", got, "1,-2,3,-4,5,-6,7,-7 -1234567890123 2.500 str 123456789abcdef 4000000000");
    /* ve6: the generated-module path (_v + VaArgs pullers): int, __int64, string, unsigned. */
    ve6(got, 10, -20, 30, -40, 4, -5, (__int64)-9876543210LL, "pulled", 3000000000u);
    verdict("6 fixed via VaArgs pullers", got, "10,-20,30,-40,|-5 -9876543210 pulled 3000000000");

    SAY("done VERDICT=%s (%d/%d)\n", failures ? "FAIL" : "PASS", checks - failures, checks);
    return failures;
}
