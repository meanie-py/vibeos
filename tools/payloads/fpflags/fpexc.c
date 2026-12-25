/* Does interrupted code find its floating-point registers unchanged after an exception whose
 * handler overwrote them all and let it continue? x87 (values, control, status), SSE, MXCSR and
 * the upper halves of the ymm registers. Prints; the CONTEXT work decides when it has to pass. */
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <cpuid.h>

static int avx, calls;
static void say(const char *f, ...)
{
    char b[400]; DWORD n; va_list v; va_start(v, f); _vsnprintf(b, sizeof b - 1, f, v); va_end(v); b[sizeof b - 1] = 0;
    OutputDebugStringA(b); WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), b, strlen(b), &n, NULL);
}
static int has_avx(void)
{
    unsigned a, b, c, d, lo, hi;
    if (!__get_cpuid(1, &a, &b, &c, &d) || !(c & (1u << 27)) || !(c & (1u << 28))) return 0;
    __asm__ volatile("xgetbv" : "=a"(lo), "=d"(hi) : "c"(0)); return (lo & 6) == 6;
}
static BYTE junk[32];
static LONG CALLBACK handler(EXCEPTION_POINTERS *e)
{
    DWORD csr = 0x7fbf; WORD cw = 0x0c7f;
    if (e->ExceptionRecord->ExceptionCode != EXCEPTION_ILLEGAL_INSTRUCTION) return EXCEPTION_CONTINUE_SEARCH;
#ifdef _WIN64
    e->ContextRecord->Rip += 2;
#else
    e->ContextRecord->Eip += 2;
#endif
    calls++;
    __asm__ volatile("fninit; fldcw %0; fldz; fldz; fldz; fldz; fldz; fldz; fldz; fldz; fldz; ldmxcsr %1" : : "m"(cw), "m"(csr)); /* the ninth overflows: status flags too */
    if (avx) __asm__ volatile("vmovdqu %0, %%ymm6; vmovdqu %0, %%ymm7" : : "m"(junk) : "xmm6", "xmm7");
    else __asm__ volatile("movdqu %0, %%xmm6; movdqu %0, %%xmm7" : : "m"(junk) : "xmm6", "xmm7");
    return EXCEPTION_CONTINUE_EXECUTION;
}
static struct { BYTE ymm[64]; long double st[2]; WORD cw, sw; DWORD csr; } in, out;
int main(void)
{
    int i, round, x87 = 0, control = 0, sse = 0, upper = 0, mxcsr = 0;
    avx = has_avx(); memset(junk, 0xee, 32); AddVectoredExceptionHandler(1, handler);
    for (i = 0; i < 64; i++) in.ymm[i] = i + 1;
    in.st[0] = 1.25L; in.st[1] = -3.5L; in.cw = 0x0e7f; in.csr = 0x3f80 | 1;
    for (round = 0; round < 100; round++) {
        memset(&out, 0, sizeof out);
#define BLOCK(load, store) __asm__ volatile("fninit; fldcw %[icw]; fldt %[i0]; fldt %[i1]; ldmxcsr %[icsr];" load "ud2;" store \
            "stmxcsr %[ocsr]; fnstcw %[ocw]; fnstsw %[osw]; fstpt %[o1]; fstpt %[o0]; fninit" \
            : [ocsr] "=m"(out.csr), [ocw] "=m"(out.cw), [osw] "=m"(out.sw), [o0] "=m"(out.st[0]), [o1] "=m"(out.st[1]), [oy] "=m"(out.ymm) \
            : [icw] "m"(in.cw), [icsr] "m"(in.csr), [i0] "m"(in.st[0]), [i1] "m"(in.st[1]), [iy] "m"(in.ymm) : "xmm6", "xmm7", "cc")
        if (avx) BLOCK("vmovdqu %[iy], %%ymm6; vmovdqu 32+%[iy], %%ymm7;", "vmovdqu %%ymm6, %[oy]; vmovdqu %%ymm7, 32+%[oy];");
        else BLOCK("movdqu %[iy], %%xmm6; movdqu 32+%[iy], %%xmm7;", "movdqu %%xmm6, %[oy]; movdqu %%xmm7, 32+%[oy];");
        { DWORD csr = 0x1f80; __asm__ volatile("ldmxcsr %0" : : "m"(csr)); }
        x87 += out.st[0] == in.st[0] && out.st[1] == in.st[1] && !(out.sw & 0x7f) && (out.sw >> 11 & 7) == 6;
        control += out.cw == in.cw; mxcsr += out.csr == in.csr;
        sse += !memcmp(out.ymm, in.ymm, 16) && !memcmp(out.ymm + 32, in.ymm + 32, 16);
        upper += !memcmp(out.ymm + 16, in.ymm + 16, 16) && !memcmp(out.ymm + 48, in.ymm + 48, 16);
    }
    say("[FPEXC] %d-bit, %d exceptions: x87 kept %d, control word %d, sse %d, mxcsr %d, avx %s %d; last: control %04x status %04x mxcsr %04lx\n",
        (int)sizeof(void *) * 8, calls, x87, control, sse, mxcsr, avx ? "upper halves" : "not there", avx ? upper : 0, out.cw, out.sw, out.csr);
    return 0;
}
