/* threadtoken: a token given to another process's thread. The thread's TEB says that it impersonates, and
 * the caller's own memory stays as it was, also at the address that the TEB has in the other process. The same
 * for the preferred processor. And TlsFree empties a slot in every thread. */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <string.h>

#ifdef _WIN64
typedef struct { LONG ExitStatus; void *Teb; void *Ids[2]; ULONG_PTR Affinity; LONG Priorities[2]; } THREADINFO;
typedef LONG(NTAPI *QUERY)(HANDLE, int, void *, ULONG, ULONG *);
#define IMPERSONATING 0x179c /* TEB.IsImpersonating */
#define AREA 0x20000
#define THREADS 100
#endif

static void say(const char *format, ...)
{
    char text[400];
    va_list list;
    va_start(list, format);
    vsnprintf(text, sizeof text, format, list);
    va_end(list);
    OutputDebugStringA(text);
    fputs(text, stdout);
    fflush(stdout);
}

#ifdef _WIN64
static int check(const char *what, HANDLE process, char *teb, DWORD on, unsigned char *own)
{
    DWORD now = 0xdead;
    SIZE_T i, changed = 0;
    int ok = ReadProcessMemory(process, teb + IMPERSONATING, &now, sizeof now, NULL) && now == on;
    for (i = 0; own && i < AREA; i++) changed += own[i] != 0x5a;
    say("[THREADTOKEN] %s: impersonating %lu, own bytes changed %u: %s\n", what, now,
        (unsigned)changed, ok && !changed ? "PASS" : "FAIL");
    return ok && !changed;
}
#endif

static DWORD slots[1100]; /* every slot this process can get */
static HANDLE filled, freed;
static int kept, emptied, count;

static DWORD WINAPI holder(void *unused)
{
    int i;
    for (i = 0; i < count; i++) TlsSetValue(slots[i], (void *)(ULONG_PTR)(i + 1));
    SetEvent(filled);
    WaitForSingleObject(freed, INFINITE);
    for (i = 0; i < count; i++) {
        ULONG_PTR value = (ULONG_PTR)TlsGetValue(slots[i]);
        if (slots[i] < 64) kept += value == i + 1;
        else emptied += value == 0;
    }
    return 0;
}

/* TlsFree empties the slot in every thread, and no other slot: the expansion slots go, the first 64 stay. */
static int check_slots(void)
{
    int i, low = 0, ok;
    HANDLE thread;
    filled = CreateEventA(NULL, FALSE, FALSE, NULL);
    freed = CreateEventA(NULL, FALSE, FALSE, NULL);
    while (count < 1100 && (slots[count] = TlsAlloc()) != TLS_OUT_OF_INDEXES) low += slots[count++] < 64;
    thread = CreateThread(NULL, 0, holder, NULL, 0, NULL);
    WaitForSingleObject(filled, INFINITE);
    for (i = 0; i < count; i++)
        if (slots[i] >= 64) TlsFree(slots[i]);
    SetEvent(freed);
    WaitForSingleObject(thread, INFINITE);
    ok = low && count > low && kept == low && emptied == count - low;
    say("[THREADTOKEN] another thread's slots: %d of %d kept, %d of %d emptied: %s\n", kept, low, emptied, count - low,
        ok ? "PASS" : "FAIL");
    return ok;
}

#ifndef _WIN64
/* The 32-bit program checks its slots only: they lie in its own, 32-bit TEB. */
int main(void)
{
    int ok = check_slots();
    say("[THREADTOKEN] done VERDICT=%s\n", ok ? "PASS" : "FAIL");
    return !ok;
}
#else
int main(void)
{
    QUERY query = (QUERY)(void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtQueryInformationThread");
    HANDLE primary, token;
    char self[MAX_PATH];
    int i, tested = 0, ok = 1;
    STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &primary) ||
        !DuplicateTokenEx(primary, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenImpersonation, &token)) {
        say("[THREADTOKEN] no token: %lu\n[THREADTOKEN] done VERDICT=FAIL\n", GetLastError());
        return 1;
    }
    GetSystemDirectoryA(self, sizeof self);
    strcat(self, "\\cmd.exe");
    /* The address of the other TEB must be free here. A child's first TEB can lie where this process has
     * its own, so its threads are tried one after the other. None of them ever runs. */
    if (!CreateProcessA(self, NULL, NULL, NULL, FALSE, CREATE_SUSPENDED | CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) {
        say("[THREADTOKEN] can't start %s: %lu\n[THREADTOKEN] done VERDICT=FAIL\n", self, GetLastError());
        return 1;
    }
    for (i = 0; i < THREADS && tested < 5; i++) {
        THREADINFO info;
        unsigned char *own;
        HANDLE thread = i ? CreateRemoteThread(pi.hProcess, NULL, 0, (LPTHREAD_START_ROUTINE)(void *)ExitThread, NULL,
                                               CREATE_SUSPENDED, NULL) : pi.hThread;
        if (!thread) {
            say("[THREADTOKEN] thread %d: %lu\n", i, GetLastError());
            ok = 0;
            break;
        }
        if (query(thread, 0, &info, sizeof info, NULL) >= 0 &&
            (own = VirtualAlloc((void *)((ULONG_PTR)info.Teb & ~(ULONG_PTR)0xffff), AREA, MEM_RESERVE | MEM_COMMIT,
                                PAGE_READWRITE))) {
            memset(own, 0x5a, AREA);
            tested++;
            if (!SetThreadToken(&thread, token)) { say("[THREADTOKEN] set: %lu\n", GetLastError()); ok = 0; }
            ok &= check("set", pi.hProcess, info.Teb, 1, own);
            if (!SetThreadToken(&thread, NULL)) { say("[THREADTOKEN] clear: %lu\n", GetLastError()); ok = 0; }
            ok &= check("cleared", pi.hProcess, info.Teb, 0, own);
            if (SetThreadIdealProcessor(thread, 0) == (DWORD)-1) { say("[THREADTOKEN] processor: %lu\n", GetLastError()); ok = 0; }
            ok &= check("preferred processor", pi.hProcess, info.Teb, 0, own);
            VirtualFree(own, 0, MEM_RELEASE);
        }
    }
    TerminateProcess(pi.hProcess, 0);
    if (!tested) say("[THREADTOKEN] no thread with its TEB at an address that is free here\n");
    /* The caller's own thread. */
    ok &= SetThreadToken(NULL, token) && check("own thread set", GetCurrentProcess(), (char *)NtCurrentTeb(), 1, NULL);
    ok &= SetThreadToken(NULL, NULL) && check("own thread cleared", GetCurrentProcess(), (char *)NtCurrentTeb(), 0, NULL);
    ok &= check_slots();
    say("[THREADTOKEN] %d threads, %d tested\n", i, tested);
    say("[THREADTOKEN] done VERDICT=%s\n", ok && tested ? "PASS" : "FAIL");
    return !(ok && tested);
}
#endif
