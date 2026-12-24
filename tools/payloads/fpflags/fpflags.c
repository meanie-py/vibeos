/* Do a thread's floating-point flags stay its own? Some threads hold two flags and look at
 * the x87 status word and MXCSR over and over; others keep raising every flag beside them. */
#include <windows.h>
#include <stdio.h>
#include <stddef.h>
#include <string.h>

#define KEEP 0x30 /* inexact and underflow, in both words */
#define SECONDS 60
static volatile LONG stop, reports, bad_x87, bad_sse, bad_cw;
static volatile LONG64 looks;
static void say(const char *fmt, ...)
{
    char b[300]; va_list v; va_start(v, fmt); _vsnprintf(b, sizeof b - 1, fmt, v); va_end(v); b[sizeof b - 1] = 0; OutputDebugStringA(b);
}
static unsigned x87(void) { unsigned short s; __asm__ volatile("fnstsw %0" : "=m"(s)); return s; }
static unsigned cw(void) { unsigned short s; __asm__ volatile("fnstcw %0" : "=m"(s)); return s; }
static unsigned sse(void) { unsigned s; __asm__ volatile("stmxcsr %0" : "=m"(s)); return s; }
static void set(unsigned flags)
{
    struct { unsigned control, status, rest[5]; } env; unsigned m = 0x1f80 | flags;
    __asm__ volatile("fnstenv %0" : "=m"(env)); env.control = 0x037f; env.status = flags;
    __asm__ volatile("fldenv %0" : : "m"(env)); __asm__ volatile("ldmxcsr %0" : : "m"(m));
}
static HANDLE ball[2];
static const char *const how[] = { "only looking", "yielding", "waking another", "waking another" };
static DWORD WINAPI hold(void *arg)
{
    int i, which = (int)(INT_PTR)arg; LONG64 n = 0;
    while (!stop) {
        set(KEEP);
        for (i = 0; i < 20000; i++) {
            unsigned a = x87(), m = sse(), c = cw();
            n++;
            if ((a & 0x3f) == KEEP && m == (0x1f80 | KEEP) && c == 0x037f) {
                if (which == 1 && !(i & 63)) SwitchToThread();
                /* The two pass a ball: each wakes the other and then waits. */
                if (which >= 2 && !(i & 15)) SignalObjectAndWait(ball[which - 2], ball[3 - which], 100, FALSE);
                continue;
            }
            if ((a & 0x3f) != KEEP) InterlockedIncrement(&bad_x87);
            if (m != (0x1f80 | KEEP)) InterlockedIncrement(&bad_sse);
            if (c != 0x037f) InterlockedIncrement(&bad_cw);
            if (InterlockedIncrement(&reports) <= 20)
                say("[FPFLAGS] %s, look %d: x87 status %04x control %04x, mxcsr %04x\n", how[which], i, a, c, m);
            break;
        }
    }
    InterlockedExchangeAdd64(&looks, n); return 0;
}
/* The stretch of Wine's test_fenv in which the flag appeared, with ucrtbase's own functions.
 * It should leave inexact and underflow alone (3 in the C runtime's numbering). */
static volatile LONG stretches, bad_stretch;
static DWORD WINAPI stretch(void *arg)
{
    typedef struct { unsigned long ctl, stat; } env_t; HMODULE m = LoadLibraryA("ucrtbase.dll"); env_t e, e2; unsigned long all = 0; int r;
    unsigned (__cdecl *clear)(void) = (void *)GetProcAddress(m, "_clearfp");
    int (__cdecl *getenv_)(env_t *) = (void *)GetProcAddress(m, "fegetenv"), (__cdecl *setenv_)(const env_t *) = (void *)GetProcAddress(m, "fesetenv");
    int (__cdecl *round)(int) = (void *)GetProcAddress(m, "fesetround"), (__cdecl *rounding)(void) = (void *)GetProcAddress(m, "fegetround");
    int (__cdecl *setflag)(const unsigned long *, int) = (void *)GetProcAddress(m, "fesetexceptflag"), (__cdecl *test)(int) = (void *)GetProcAddress(m, "fetestexcept");
    (void)arg;
    if (!clear || !getenv_ || !setenv_ || !round || !rounding || !setflag || !test) { say("[FPFLAGS] ucrtbase lacks a function\n"); return 0; }
    all = sizeof(void *) == 4 ? 0x1f1f001f : 0x1f00001f;
    while (!stop) {
        unsigned a, s;
        clear(); getenv_(&e); round(0x200); getenv_(&e2); setenv_(&e); rounding(); setflag(&all, 3); r = test(0x1f); a = x87(); s = sse();
        InterlockedIncrement(&stretches);
        if ((r != 3 || e.stat) && InterlockedIncrement(&bad_stretch) <= 20) say("[FPFLAGS] ucrtbase: flags %x (3 expected), before %lx, x87 status %04x, mxcsr %04x\n", r, e.stat, a, s);
    }
    return 0;
}
static DWORD WINAPI disturb(void *which)
{
    volatile int i;
    while (!stop) {
        set(0x3f); for (i = 0; i < 3000; i++) ;
        if (which) Sleep((int)(INT_PTR)which - 1); /* 1: only yields. 2: waits */
    }
    return 0;
}
static int flags(void)
{
    HANDLE t[8]; int i, n = 0; SYSTEM_INFO si; GetSystemInfo(&si); stop = 0;
    say("[FPFLAGS] %d-bit, %lu processors\n", (int)sizeof(void *) * 8, si.dwNumberOfProcessors);
    ball[0] = CreateEventA(NULL, FALSE, FALSE, NULL); ball[1] = CreateEventA(NULL, FALSE, FALSE, NULL);
    t[n++] = CreateThread(NULL, 0, stretch, NULL, 0, NULL);
    for (i = 0; i < 4; i++) t[n++] = CreateThread(NULL, 0, hold, (void *)(INT_PTR)i, 0, NULL);
    for (i = 0; i < 3; i++) t[n++] = CreateThread(NULL, 0, disturb, (void *)(INT_PTR)i, 0, NULL);
    Sleep(SECONDS * 1000); stop = 1; WaitForMultipleObjects(n, t, TRUE, 60000);
    for (i = 0; i < n; i++) CloseHandle(t[i]);
    say("[FPFLAGS] %d-bit: %ld million looks, wrong: x87 status %ld, mxcsr %ld, x87 control %ld\n", (int)sizeof(void *) * 8, (long)(looks / 1000000), bad_x87, bad_sse, bad_cw);
    say("[FPFLAGS] %d-bit: %ld times the stretch of ucrtbase misc, wrong: %ld\n", (int)sizeof(void *) * 8, stretches, bad_stretch);
    return !(bad_x87 || bad_sse || bad_cw || !looks || bad_stretch || !stretches);
}
/* ---- The whole register state, by threads that share one processor ---- */
#ifdef _WIN64
#define XMMS 16
#else
#define XMMS 8
#endif
typedef struct {
    struct { unsigned control, status, tags, pointers[4]; unsigned char reg[80]; } x87; /* as fnsave stores it: 108 bytes */
    unsigned mxcsr;
    unsigned char ymm[16][32];
} state;
static int avx;
static void make(state *s, int who)
{
    static const double numbers[2] = { 1.5, -3.25 }; int i, j; long double n;
    memset(s, 0, sizeof *s);
    s->x87.control = 0xffff0000 | (who ? 0x087f : 0x027f); /* up and 24 bits, or nearest and 53 */
    s->x87.status = 0xffff0000 | (who ? 0x0d : 0x30); s->x87.tags = 0xffff0000;
    for (i = 0; i < 8; i++) { n = numbers[who] * (i + 1); memcpy(s->x87.reg + 10 * i, &n, 10); }
    s->mxcsr = who ? 0x5f8d : 0x1fb0;
    for (i = 0; i < 16; i++) for (j = 0; j < 32; j++) s->ymm[i][j] = (unsigned char)((who ? 0x80 : 0) + i * 7 + j);
}
#define LOAD8(op, r, b) \
    op " 112+" b "(%[in])," r "0\n" op " 144+" b "(%[in])," r "1\n" op " 176+" b "(%[in])," r "2\n" op " 208+" b "(%[in])," r "3\n" \
    op " 240+" b "(%[in])," r "4\n" op " 272+" b "(%[in])," r "5\n" op " 304+" b "(%[in])," r "6\n" op " 336+" b "(%[in])," r "7\n"
#define STORE8(op, r, b) \
    op " " r "0,112+" b "(%[out])\n" op " " r "1,144+" b "(%[out])\n" op " " r "2,176+" b "(%[out])\n" op " " r "3,208+" b "(%[out])\n" \
    op " " r "4,240+" b "(%[out])\n" op " " r "5,272+" b "(%[out])\n" op " " r "6,304+" b "(%[out])\n" op " " r "7,336+" b "(%[out])\n"
#ifdef _WIN64
#define HIGH(op, from) \
    op(" 368", "8") op(" 400", "9") op(" 432", "10") op(" 464", "11") op(" 496", "12") op(" 528", "13") op(" 560", "14") op(" 592", "15")
#define LS(at, r) "movups" at "(%[in]),%%xmm" r "\n"
#define SS(at, r) "movups %%xmm" r "," at "(%[out])\n"
#define LY(at, r) "vmovups" at "(%[in]),%%ymm" r "\n"
#define SY(at, r) "vmovups %%ymm" r "," at "(%[out])\n"
#define MORE , "xmm8", "xmm9", "xmm10", "xmm11", "xmm12", "xmm13", "xmm14", "xmm15"
#else
#define HIGH(op, from) ""
#define MORE
#endif
#define ROUND(load, store, l, r, ls, ss) \
    __asm__ volatile("frstor (%[in])\nldmxcsr 108(%[in])\n" LOAD8(load, r, "0") HIGH(ls, 0) \
        "1: subl $1,%[n]\njnz 1b\n" \
        STORE8(store, r, "0") HIGH(ss, 0) "stmxcsr 108(%[out])\nfnsave (%[out])\n" \
        : [n] "+r"(spins) : [in] "r"(in), [out] "r"(out) \
        : "memory", "cc", "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6", "xmm7" MORE)
/* Load everything, count down without a call, store everything. */
static void hold_all(const state *in, state *out, int spins)
{
    if (avx) { ROUND("vmovups", "vmovups", 0, "%%ymm", LY, SY); __asm__ volatile("vzeroupper" : : : "memory"); }
    else ROUND("movups", "movups", 0, "%%xmm", LS, SS);
}
_Static_assert(sizeof(((state *)0)->x87) == 108 && offsetof(state, mxcsr) == 108 && offsetof(state, ymm) == 112, "the offsets above");

enum { CONTROL, STATUS, TAGS, STACK, MXCSR, XMM, YMM, CALL_CW, CALL_MXCSR, CALL_XMM, KINDS };
static const char *const kinds[KINDS] = { "x87 control", "x87 status", "x87 tags", "x87 registers", "mxcsr", "xmm", "ymm upper halves",
    "x87 control over a call", "mxcsr control over a call", "xmm6-15 over a call" };
static volatile LONG wrong[KINDS], rounds[2], shown;
static void off(int kind, int who, unsigned got, unsigned want)
{
    InterlockedIncrement(&wrong[kind]);
    if (InterlockedIncrement(&shown) <= 20) say("[FPFLAGS] %s of thread %d: %x, not %x\n", kinds[kind], who, got, want);
}
static DWORD WINAPI spin_all(void *arg)
{
    int i, who = (int)(INT_PTR)arg & 1; state in, *out = VirtualAlloc(NULL, sizeof *out, MEM_COMMIT, PAGE_READWRITE);
    make(&in, who);
    while (!stop) {
        memset(out, 0, sizeof *out); hold_all(&in, out, 2000000 + who * 700001);
        if ((out->x87.control & 0xffff) != (in.x87.control & 0xffff)) off(CONTROL, who, out->x87.control & 0xffff, in.x87.control & 0xffff);
        if ((out->x87.status & 0xffff) != (in.x87.status & 0xffff)) off(STATUS, who, out->x87.status & 0xffff, in.x87.status & 0xffff);
        if ((out->x87.tags & 0xffff) != 0) off(TAGS, who, out->x87.tags & 0xffff, 0);
        if (memcmp(out->x87.reg, in.x87.reg, 80)) off(STACK, who, *(unsigned *)(out->x87.reg + 6), *(unsigned *)(in.x87.reg + 6));
        if (out->mxcsr != in.mxcsr) off(MXCSR, who, out->mxcsr, in.mxcsr);
        for (i = 0; i < XMMS; i++) {
            if (memcmp(out->ymm[i], in.ymm[i], 16)) off(XMM, who, out->ymm[i][0], in.ymm[i][0]);
            if (avx && memcmp(out->ymm[i] + 16, in.ymm[i] + 16, 16)) off(YMM, who, out->ymm[i][16], in.ymm[i][16]);
        }
        InterlockedIncrement(&rounds[0]);
    }
    return 0;
}
/* A switch that the thread asks for: only what a call must keep. */
static void switch_now(void *arg)
{
    int who = (int)(INT_PTR)arg; static volatile LONG turn;
    if (InterlockedIncrement(&turn) & 1) Sleep(0); else SignalObjectAndWait(ball[who], ball[1 - who], 20, FALSE);
}
static DWORD WINAPI call_all(void *arg)
{
    int who = (int)(INT_PTR)arg & 1; state in, out; make(&in, who); memset(&out, 0, sizeof out);
    while (!stop) {
        unsigned m = who ? 0x5f80 : 0x1f80; unsigned short c = who ? 0x087f : 0x027f;
        __asm__ volatile("fninit\nfldcw %0\nldmxcsr %1" : : "m"(c), "m"(m));
#ifdef _WIN64
        {
            register void *f __asm__("rax") = (void *)switch_now; register void *a __asm__("rcx") = (void *)(INT_PTR)who;
            __asm__ volatile("movups 304(%[in]),%%xmm6\nmovups 336(%[in]),%%xmm7\n" HIGH(LS, 0)
                "movq %%rsp,%%r14\nandq $-16,%%rsp\nsubq $32,%%rsp\ncall *%%rax\nmovq %%r14,%%rsp\n"
                "movups %%xmm6,304(%[out])\nmovups %%xmm7,336(%[out])\n" HIGH(SS, 0)
                : "+r"(f), "+r"(a) : [in] "r"(&in), [out] "r"(&out)
                : "memory", "cc", "rdx", "r8", "r9", "r10", "r11", "r14", "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6", "xmm7" MORE);
            for (int i = 6; i < 16; i++) if (memcmp(out.ymm[i], in.ymm[i], 16)) off(CALL_XMM, who, out.ymm[i][0], in.ymm[i][0]);
        }
#else
        switch_now((void *)(INT_PTR)who);
#endif
        if (cw() != c) off(CALL_CW, who, cw(), c);
        if ((sse() & 0xffc0) != m) off(CALL_MXCSR, who, sse() & 0xffc0, m);
        __asm__ volatile("fninit\nldmxcsr %0" : : "m"((unsigned){ 0x1f80 })); InterlockedIncrement(&rounds[1]);
    }
    return 0;
}
/* What a new thread starts with, after one on the same processor has changed everything. */
static state first;
static DWORD WINAPI newborn(void *arg)
{
    __asm__ volatile("fnsave (%0)\nstmxcsr 108(%0)" : : "r"(&first) : "memory"); (void)arg; return 0;
}
static DWORD WINAPI dirty(void *arg)
{
    state in, out; (void)arg; make(&in, 1); hold_all(&in, &out, 1000);
    __asm__ volatile("frstor (%0)\nldmxcsr 108(%0)" : : "r"(&in) : "memory"); return 0; /* and ends like that */
}
static void on_cpu0(DWORD (WINAPI *f)(void *), int i, HANDLE *t)
{
    *t = CreateThread(NULL, 0, f, (void *)(INT_PTR)i, CREATE_SUSPENDED, NULL); SetThreadAffinityMask(*t, 1); ResumeThread(*t);
}
static int registers(void)
{
    HANDLE t[4]; int i, n, ok = 1, seconds = 20; unsigned lo = 0, hi, a = 1, b = 0, c = 0, d; char starts[4][90]; int kinds_seen = 0;
    __asm__ volatile("cpuid" : "+a"(a), "+b"(b), "+c"(c), "=d"(d));
    if ((c & (3u << 27)) == (3u << 27)) __asm__ volatile("xgetbv" : "=a"(lo), "=d"(hi) : "c"(0));
    avx = (lo & 6) == 6; say("[FPFLAGS] xsave %d, enabled by the system %d, avx %d\n", c >> 26 & 1, c >> 27 & 1, avx);
    for (n = 0; n < 2; n++) { /* one processor, then wherever they go */
        memset((void *)wrong, 0, sizeof wrong); rounds[0] = rounds[1] = shown = stop = 0;
        for (i = 0; i < 4; i++) if (!n) on_cpu0(i < 2 ? spin_all : call_all, i, &t[i]); else t[i] = CreateThread(NULL, 0, i < 2 ? spin_all : call_all, (void *)(INT_PTR)i, 0, NULL);
        Sleep(seconds * 1000); stop = 1; WaitForMultipleObjects(4, t, TRUE, 60000); for (i = 0; i < 4; i++) CloseHandle(t[i]);
        say("[FPFLAGS] %d-bit, %s: %ld rounds by timer, %ld by call\n", (int)sizeof(void *) * 8, n ? "any processor" : "one processor", rounds[0], rounds[1]);
        for (i = 0; i < KINDS; i++) if (wrong[i]) { ok = 0; say("[FPFLAGS]   wrong: %s, %ld times\n", kinds[i], wrong[i]); }
        if (!rounds[0] || !rounds[1]) ok = 0;
        /* One verdict for each part, since each can fail alone. */
        say("[FPFLAGS] %d-bit, %s: x87 %s, sse %s, avx %s, over a call %s\n", (int)sizeof(void *) * 8, n ? "any processor" : "one processor",
            wrong[CONTROL] || wrong[STATUS] || wrong[TAGS] || wrong[STACK] ? "LOST" : "kept", wrong[MXCSR] || wrong[XMM] ? "LOST" : "kept",
            !avx ? "not there" : wrong[YMM] ? "LOST" : "kept", wrong[CALL_CW] || wrong[CALL_MXCSR] || wrong[CALL_XMM] ? "LOST" : "kept");
    }
    for (n = 0; n < 200; n++) {
        char b[90];
        on_cpu0(dirty, 0, &t[0]); WaitForSingleObject(t[0], 60000); CloseHandle(t[0]); on_cpu0(newborn, 0, &t[0]); WaitForSingleObject(t[0], 60000); CloseHandle(t[0]);
        sprintf(b, "x87 control %04x status %04x tags %04x, mxcsr %04x", first.x87.control & 0xffff, first.x87.status & 0xffff, first.x87.tags & 0xffff, first.mxcsr);
        for (i = 0; i < kinds_seen && strcmp(starts[i], b); i++) ;
        if (i == kinds_seen && i < 4) strcpy(starts[kinds_seen++], b);
    }
    for (i = 0; i < kinds_seen; i++) {
        say("[FPFLAGS] %d-bit, a new thread starts with: %s\n", (int)sizeof(void *) * 8, starts[i]);
        if (strcmp(starts[i], "x87 control 027f status 0000 tags ffff, mxcsr 1f80")) ok = 0;
    }
    return ok;
}
/* Runs a program with its output in a file; prints that when it fails. */
static DWORD run(const char *command, char *out)
{
    SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE }; STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi; DWORD code = 0xbad, n = 0; char line[200]; HANDLE f;
    f = CreateFileA("C:\\TEMP\\fpflags.txt", GENERIC_READ | GENERIC_WRITE, 7, &sa, CREATE_ALWAYS, 0, NULL);
    si.dwFlags = STARTF_USESTDHANDLES; si.hStdOutput = si.hStdError = f; strcpy(line, command); out[0] = 0;
    if (!CreateProcessA(NULL, line, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) { CloseHandle(f); return GetLastError() + 100000; }
    if (WaitForSingleObject(pi.hProcess, 300000)) TerminateProcess(pi.hProcess, 0xdead);
    GetExitCodeProcess(pi.hProcess, &code); CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
    if (code) { SetFilePointer(f, 0, NULL, FILE_BEGIN); ReadFile(f, out, 900, &n, NULL); out[n] = 0; }
    CloseHandle(f); return code;
}
/* What a switch costs: two threads on one processor wake each other in turn. */
static HANDLE turn_of[2];
static volatile LONG handovers;
static DWORD WINAPI hand_over(void *arg)
{
    int me = (int)(INT_PTR)arg;
    while (!stop) { SignalObjectAndWait(turn_of[1 - me], turn_of[me], 100, FALSE); InterlockedIncrement(&handovers); }
    return 0;
}
static void cost(void)
{
    LARGE_INTEGER f, a, b; HANDLE t[2]; int i, n; LONG was; double best = 1e12, ns;
    for (i = 0; i < 2; i++) turn_of[i] = CreateEventA(NULL, FALSE, FALSE, NULL);
    /* On one processor for this: the counter can differ between processors. */
    DWORD_PTR all = SetThreadAffinityMask(GetCurrentThread(), 1);
    QueryPerformanceFrequency(&f); stop = 0; for (i = 0; i < 2; i++) on_cpu0(hand_over, i, &t[i]);
    for (n = 0; n < 10; n++) {
        was = handovers; QueryPerformanceCounter(&a); Sleep(1000); QueryPerformanceCounter(&b);
        ns = (double)(b.QuadPart - a.QuadPart) * 1e9 / (double)f.QuadPart / (double)(handovers - was ? handovers - was : 1); if (ns < best) best = ns;
    }
    stop = 1; WaitForMultipleObjects(2, t, TRUE, 60000); for (i = 0; i < 2; i++) { CloseHandle(t[i]); CloseHandle(turn_of[i]); }
    SetThreadAffinityMask(GetCurrentThread(), all);
    say("[FPFLAGS] %d-bit, a wake-up with a switch takes %ld ns (best second of 10)\n", (int)sizeof(void *) * 8, (long)best);
}
/* The 64-bit program is in the Startup folder and starts the 32-bit one, which gets an argument. */
int main(int argc, char **argv)
{
    int ok; static char out[1000]; DWORD code; (void)argv;
    cost(); ok = registers() & flags();
    if (argc > 1) return !ok;
    code = run("\"X:\\fpflags\\fpflags32.exe\" alone", out); if (code) { say("[FPFLAGS] 32-bit: exit code %lx\n", code); ok = 0; }
    /* TODO: a CONTEXT has no x87 and no upper ymm halves here, so this isn't part of the verdict yet (Windows 11 keeps 100 of each). */
    for (int i = 0; i < 2; i++) if ((code = run(i ? "\"X:\\fpflags\\fpexc64.exe\"" : "\"X:\\fpflags\\fpexc32.exe\"", out))) say("[FPFLAGS] todo, exceptions, program %d: exit code %lx\n", i, code);
    say("[FPFLAGS] all done %s\n", ok ? "PASS" : "FAIL"); return 0;
}
