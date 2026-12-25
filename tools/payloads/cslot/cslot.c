/*
 * cslot: a critical section's debug entry belongs to that section alone. Threads set up and
 * delete critical sections all the time, few enough that every entry comes from ntdll's table
 * of 64; an entry handed out twice names the section that got it last. rtl-sync-difftest runs
 * the same check on the host; this one runs the ntdll of the media, on each arch.
 */
#include <windows.h>
#include <stdio.h>

NTSYSAPI ULONG __cdecl DbgPrint(const char *, ...);
NTSYSAPI LONG NTAPI RtlInitializeCriticalSection(RTL_CRITICAL_SECTION *);
NTSYSAPI LONG NTAPI RtlDeleteCriticalSection(RTL_CRITICAL_SECTION *);

#define THREADS 6
#define SECTIONS 6
#define SECONDS 10

static HANDLE go;
static volatile LONG shared, rounds, noentry;

static DWORD WINAPI worker(void *arg)
{
    RTL_CRITICAL_SECTION cs[SECTIONS];
    DWORD start;
    int i;

    (void)arg;
    WaitForSingleObject(go, INFINITE);
    start = GetTickCount();
    while (!shared && GetTickCount() - start < SECONDS * 1000) {
        for (i = 0; i < SECTIONS; i++)
            RtlInitializeCriticalSection(&cs[i]);
        for (i = 0; i < SECTIONS; i++) {
            if (!cs[i].DebugInfo || cs[i].DebugInfo == (void *)(LONG_PTR)-1)
                InterlockedIncrement(&noentry);
            else if (cs[i].DebugInfo->CriticalSection != &cs[i])
                InterlockedIncrement(&shared);
        }
        /* deleting a shared one would write through a dead list entry */
        for (i = 0; i < SECTIONS && !shared; i++)
            RtlDeleteCriticalSection(&cs[i]);
        InterlockedIncrement(&rounds);
    }
    return 0;
}

int main(void)
{
    HANDLE t[THREADS];
    SYSTEM_INFO si;
    DWORD wait;
    int i, ok;

    GetSystemInfo(&si);
    DbgPrint("[CSLOT] start bits=%d cpus=%lu threads=%d\n", (int)sizeof(void *) * 8,
             si.dwNumberOfProcessors, THREADS);
    go = CreateEventW(NULL, TRUE, FALSE, NULL);
    for (i = 0; i < THREADS; i++) {
        t[i] = CreateThread(NULL, 0, worker, NULL, 0, NULL);
        if (!t[i]) {
            DbgPrint("[CSLOT] done FAIL no thread, error %lu\n", GetLastError());
            ExitProcess(1);
        }
    }
    SetEvent(go);
    wait = WaitForMultipleObjects(THREADS, t, TRUE, 120 * 1000);
    ok = wait < THREADS && !shared && !noentry && rounds >= THREADS;
    DbgPrint("[CSLOT] done %s bits=%d rounds=%ld shared=%ld noentry=%ld wait=%lx\n",
             ok ? "PASS" : "FAIL", (int)sizeof(void *) * 8, rounds, shared, noentry, wait);
    ExitProcess(!ok);
}
