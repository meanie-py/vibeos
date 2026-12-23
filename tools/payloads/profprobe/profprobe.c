/* profprobe — does NtStartProfile count where a thread spends its time?
 *
 * Profiles this executable's own image while one of its functions spins for a set time.
 * ntdll_apitest NtStartProfile asks the same with a fixed 5 billion steps, which emulation
 * makes far too slow.
 *
 *   count     the buffer gains counts while the profile runs
 *   interval  a 1 ms interval counts several times as fast as the 7.8 ms default
 *   stop      a stopped profile gains nothing
 *
 * Verdict: "[PROFPROBE] done VERDICT=PASS". */
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <winternl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
NTSTATUS NTAPI NtCreateProfile(PHANDLE, HANDLE, PVOID, SIZE_T, ULONG, PULONG, ULONG, ULONG, KAFFINITY);
NTSTATUS NTAPI NtStartProfile(HANDLE);
NTSTATUS NTAPI NtStopProfile(HANDLE);
NTSTATUS NTAPI NtSetIntervalProfile(ULONG, ULONG);
NTSTATUS NTAPI NtQueryIntervalProfile(ULONG, PULONG);

extern IMAGE_DOS_HEADER __ImageBase;

#define BUCKET_SHIFT 8
#define SPIN_MS 3000
static ULONG g_buckets[4096];
static volatile ULONG g_sink;

static __declspec(noinline) void spin(DWORD ms)
{
    DWORD start = GetTickCount();
    do
    {
        ULONG i;
        for (i = 0; i < 1000000; i++)
            g_sink += i;
    } while (GetTickCount() - start < ms);
}

static ULONG total(void)
{
    ULONG i, n = 0;
    for (i = 0; i < ARRAYSIZE(g_buckets); i++)
        n += g_buckets[i];
    return n;
}

int main(void)
{
    IMAGE_NT_HEADERS *nt = (IMAGE_NT_HEADERS *)((BYTE *)&__ImageBase + __ImageBase.e_lfanew);
    HANDLE profile = NULL;
    ULONG normal, fast, stopped, interval = 0, restored = 0;
    NTSTATUS create, start, set, stop;
    int count_ok, interval_ok, stop_ok;

    DbgPrint("[PROFPROBE] begin\n");
    NtQueryIntervalProfile(0, &interval);
    create = NtCreateProfile(&profile, GetCurrentProcess(), &__ImageBase, nt->OptionalHeader.SizeOfImage,
                             BUCKET_SHIFT, g_buckets, sizeof(g_buckets), 0, (KAFFINITY)-1);
    start = NtStartProfile(profile);
    spin(SPIN_MS);
    normal = total();
    count_ok = create >= 0 && start >= 0 && normal != 0;
    DbgPrint("[PROFPROBE] count %s (create %08lx, start %08lx, %lu counts in %u ms at %lu x 100 ns)\n",
             count_ok ? "PASS" : "FAIL", create, start, normal, SPIN_MS, interval);

    set = NtSetIntervalProfile(10000, 0);
    spin(SPIN_MS);
    fast = total() - normal;
    interval_ok = set >= 0 && fast > 3 * normal;
    DbgPrint("[PROFPROBE] interval %s (set %08lx, %lu counts in %u ms at 1 ms)\n",
             interval_ok ? "PASS" : "FAIL", set, fast, SPIN_MS);
    NtSetIntervalProfile(interval, 0);

    stop = NtStopProfile(profile);
    stopped = total();
    spin(SPIN_MS / 3);
    stop_ok = stop >= 0 && total() == stopped;
    NtQueryIntervalProfile(0, &restored);
    DbgPrint("[PROFPROBE] stop %s (stop %08lx, %lu counts after it)\n", stop_ok ? "PASS" : "FAIL", stop,
             total() - stopped);
    CloseHandle(profile);
    DbgPrint("[PROFPROBE] done VERDICT=%s\n", count_ok && interval_ok && stop_ok ? "PASS" : "FAIL");
    return 0;
}
