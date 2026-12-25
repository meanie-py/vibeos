/* Does QueryPerformanceCounter run forward when a thread moves between processors? One thread visits the
 * processors in turn and reads the counter on each: every reading comes after the one before it. Then the
 * rate: ten seconds of the counter against the system time. */
#include <windows.h>
#include <stdio.h>
#ifndef __aarch64__
#include <cpuid.h>
#endif
static void say(const char *f, ...)
{
    char b[400]; DWORD n; va_list v; va_start(v, f); _vsnprintf(b, sizeof b - 1, f, v); va_end(v); b[sizeof b - 1] = 0;
    OutputDebugStringA(b); WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), b, strlen(b), &n, NULL);
}
static LONGLONG now(void) { LARGE_INTEGER t; QueryPerformanceCounter(&t); return t.QuadPart; }
int main(void)
{
    SYSTEM_INFO si; LARGE_INTEGER f, f2; DWORD_PTR mine, all; unsigned a, b, c, d = 0; int n = 0, i, round, cpu[64], ok = 1; LONGLONG last, t, back = 0, worst = 0, fwd = 0;
    GetSystemInfo(&si); GetProcessAffinityMask(GetCurrentProcess(), &mine, &all); QueryPerformanceFrequency(&f);
    for (i = 0; i < (int)sizeof(mine) * 8; i++) if (mine >> i & 1) cpu[n++] = i;
#ifndef __aarch64__
    __get_cpuid(0x80000007, &a, &b, &c, &d);
#else
    a = b = c = 0; d = 1u << 8; /* the generic timer is invariant by definition */
    (void)a; (void)b; (void)c;
#endif
    say("[QPCSYNC] %d-bit, %d processors, %I64d ticks per second, invariant TSC %d\n", (int)sizeof(void *) * 8, n, f.QuadPart, d >> 8 & 1);
    SetThreadAffinityMask(GetCurrentThread(), (DWORD_PTR)1 << cpu[0]); last = now();
    for (round = 0; round < 2000; round++) for (i = 0; i < n; i++) {
        SetThreadAffinityMask(GetCurrentThread(), (DWORD_PTR)1 << cpu[i]);
        if (GetCurrentProcessorNumber() != (DWORD)cpu[i]) { say("[QPCSYNC] on processor %lu instead of %d\n", GetCurrentProcessorNumber(), cpu[i]); ok = 0; }
        t = now();
        if (t < last) { if (back++ < 4) say("[QPCSYNC] back by %I64d us on arriving at processor %d\n", (last - t) * 1000000 / f.QuadPart, cpu[i]); if (last - t > worst) worst = last - t; }
        else if (t - last > fwd) fwd = t - last;
        last = t;
    }
    say("[QPCSYNC] %d moves: %I64d backwards, at most %I64d us back, longest step forward %I64d us\n", 2000 * n, back, worst * 1000000 / f.QuadPart, fwd * 1000000 / f.QuadPart);
    if (back) ok = 0;
    /* The rate on each processor. Printed only: on an emulated machine under load the system time itself
     * loses ticks, up to 4 % measured. */
    for (i = 0; i < n; i++) {
        ULONGLONG w0, w1; LONGLONG q0, q1, ppm; SetThreadAffinityMask(GetCurrentThread(), (DWORD_PTR)1 << cpu[i]);
        for (w0 = GetTickCount64(); GetTickCount64() == w0; ) {} w0 = GetTickCount64(); q0 = now(); Sleep(10000);
        for (w1 = GetTickCount64(); GetTickCount64() == w1; ) {} w1 = GetTickCount64(); q1 = now();
        ppm = ((q1 - q0) * 1000 / (LONGLONG)(w1 - w0) - f.QuadPart) * 1000000 / f.QuadPart;
        say("[QPCSYNC] processor %d: the counter runs %I64d ppm off the system time\n", cpu[i], ppm);
    }
    QueryPerformanceFrequency(&f2); if (f2.QuadPart != f.QuadPart) { say("[QPCSYNC] the frequency changed\n"); ok = 0; }
    say("[QPCSYNC] all done %s\n", ok ? "PASS" : "FAIL"); return !ok;
}
