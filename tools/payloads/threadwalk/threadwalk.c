/*
 * threadwalk: a thread or process that is still being created cannot be opened, so opening it
 * never makes its creation fail.
 *
 * ntdll walks the process's threads with NtGetNextThread when a DLL with thread-local storage
 * loads. When that met a thread its creator had not finished, the creator's CreateThread failed
 * with ERROR_INVALID_PARAMETER. Setup hung that way in a rare boot: the plug and play service
 * lost its RPC listener.
 *
 * Each round creates threads or processes on the first processor while a thread on the second
 * opens them. "listed" keeps the last one open and asks for the one after it, over and over, so it
 * meets each new one as soon as it is on the list. "by ID" guesses the next ID. Walking the whole
 * list each time, or waiting for each thread before making the next, passed on the unfixed kernel.
 * On one processor the test means little.
 *
 * Output: "[THREADWALK] <what>: ... PASS|FAIL" lines, then "[THREADWALK] done PASS|FAIL".
 */
#define _WIN32_WINNT 0x0600
#include <windows.h>
#include <string.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[THREADWALK] " __VA_ARGS__)

NTSTATUS NTAPI NtGetNextThread(HANDLE, HANDLE, ACCESS_MASK, ULONG, ULONG, PHANDLE);
NTSTATUS NTAPI NtGetNextProcess(HANDLE, ACCESS_MASK, ULONG, ULONG, PHANDLE);

#define EXIT_CODE 0x1234
#define ROUND_MS 15000
#define BATCH 32

static volatile LONG stop, opened, last_id;

static DWORD WINAPI follow_threads(void *unused)
{
    HANDLE prev = NULL, next;
    while (!stop)
        if (NtGetNextThread(GetCurrentProcess(), prev, THREAD_QUERY_INFORMATION, 0, 0, &next) >= 0) {
            if (prev) CloseHandle(prev);
            prev = next;
            InterlockedIncrement(&opened);
        }
    if (prev) CloseHandle(prev);
    return 0;
}

static DWORD WINAPI follow_processes(void *unused)
{
    HANDLE prev = NULL, next;
    while (!stop)
        if (NtGetNextProcess(prev, PROCESS_QUERY_INFORMATION, 0, 0, &next) >= 0) {
            if (prev) CloseHandle(prev);
            prev = next;
            InterlockedIncrement(&opened);
        }
    if (prev) CloseHandle(prev);
    return 0;
}

/* IDs are handed out in steps of 4 and the last one freed is reused first. */
static DWORD WINAPI guess_ids(void *process)
{
    while (!stop) {
        LONG id, base = last_id;
        for (id = base > 8 ? base - 8 : 4; id <= base + 8 && !stop; id += 4) {
            HANDLE h = process ? OpenProcess(PROCESS_QUERY_INFORMATION, FALSE, id)
                               : OpenThread(THREAD_QUERY_INFORMATION, FALSE, id);
            if (h) {
                CloseHandle(h);
                InterlockedIncrement(&opened);
            }
        }
    }
    return 0;
}

static DWORD WINAPI quick(void *unused) { return EXIT_CODE; }

/* Both leave the new thread suspended and return it in *t. */
static HANDLE create_thread(HANDLE *t)
{
    DWORD id;
    *t = CreateThread(NULL, 0, quick, NULL, CREATE_SUSPENDED, &id);
    if (*t) last_id = id;
    return *t;
}

static char self[MAX_PATH + 16];

static HANDLE create_process(HANDLE *t)
{
    STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi;
    if (!CreateProcessA(NULL, self, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, NULL, &si, &pi)) return NULL;
    last_id = pi.dwProcessId;
    *t = pi.hThread;
    return pi.hProcess;
}

static int round_(const char *what, LPTHREAD_START_ROUTINE opener, void *arg,
                  HANDLE (*create)(HANDLE *), BOOL (WINAPI *exit_code)(HANDLE, DWORD *), int batch)
{
    HANDLE opener_thread;
    DWORD start = GetTickCount(), error = 0;
    int i, n, made = 0, failed = 0, wrong = 0, good;

    stop = opened = 0;
    last_id = GetCurrentThreadId();
    opener_thread = CreateThread(NULL, 0, opener, arg, CREATE_SUSPENDED, NULL);
    SetThreadAffinityMask(opener_thread, 2);
    ResumeThread(opener_thread);
    while (GetTickCount() - start < ROUND_MS && failed < 20) {
        HANDLE h[BATCH], t[BATCH];
        for (n = i = 0; i < batch; i++)
            if ((h[n] = create(&t[n]))) {
                n++;
            } else {
                error = GetLastError();
                failed++;
            }
        made += n;
        for (i = 0; i < n; i++) ResumeThread(t[i]);
        for (i = 0; i < n; i++) {
            DWORD code = 0;
            if (WaitForSingleObject(h[i], 30000) || !exit_code(h[i], &code) || code != EXIT_CODE) wrong++;
            if (t[i] != h[i]) CloseHandle(t[i]);
            CloseHandle(h[i]);
        }
    }
    stop = 1;
    if (opener_thread) {
        WaitForSingleObject(opener_thread, INFINITE);
        CloseHandle(opener_thread);
    }
    good = opener_thread && !failed && !wrong && made >= 10 && opened > 0;
    SAY("%s: made %d, failed %d (last error %lu), did not run %d, handles opened %ld %s\n", what,
        made, failed, error, wrong, opened, good ? "PASS" : "FAIL");
    return good;
}

int main(int argc, char **argv)
{
    int good = 1;

    if (strstr(GetCommandLineA(), " child")) return EXIT_CODE;
    self[0] = '"';
    GetModuleFileNameA(NULL, self + 1, MAX_PATH);
    strcat(self, "\" child");

    SetThreadAffinityMask(GetCurrentThread(), 1);
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    good &= round_("threads, listed", follow_threads, NULL, create_thread, GetExitCodeThread, BATCH);
    good &= round_("threads, by ID", guess_ids, NULL, create_thread, GetExitCodeThread, BATCH);
    good &= round_("processes, listed", follow_processes, NULL, create_process, GetExitCodeProcess, 2);
    good &= round_("processes, by ID", guess_ids, self, create_process, GetExitCodeProcess, 2);
    SAY("done %s\n", good ? "PASS" : "FAIL");
    return 0;
}
