/* Many short processes, each with several threads that end while the process does. csrss gets the
 * message for the process and those for its threads at the same time and has to take both from one list.
 * Without arguments: the parent, which keeps LANES children going for SECONDS. With one: a child. */
#include <windows.h>
#include <stdlib.h>
ULONG __cdecl DbgPrint(const char *f, ...);
#define LANES 6
#define THREADS 8
#define SECONDS 90
static HANDLE go;
static volatile LONG up;
static DWORD WINAPI brief(void *p) { InterlockedIncrement(&up); WaitForSingleObject(go, INFINITE); return (DWORD)(ULONG_PTR)p; }

static int child(int kind)
{
    int i;
    go = CreateEventA(NULL, TRUE, FALSE, NULL);
    for (i = 0; i < THREADS; i++)
    {
        HANDLE t = CreateThread(NULL, 65536, brief, NULL, STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
        if (!t) return 2;
        CloseHandle(t);
    }
    while (up < THREADS) Sleep(0);
    if (kind != 1) SetEvent(go); /* 0 and 2: the threads end by themselves; 1: the process takes them along */
    if (kind == 2) Sleep(0);
    ExitProcess(0);
}

int main(int argc, char **argv)
{
    HANDLE run[LANES] = {0};
    char self[MAX_PATH], line[MAX_PATH + 8];
    DWORD begin = GetTickCount(), code;
    int n = 0, ended = 0, bad = 0, i, stop = 0;
    if (argc > 1) return child(atoi(argv[1]));
    GetModuleFileNameA(NULL, self, sizeof self);
    DbgPrint("[EXITSTORM] start\n");
    while (!stop)
    {
        stop = GetTickCount() - begin >= SECONDS * 1000;
        for (i = 0; i < LANES; i++)
        {
            STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi;
            if (run[i])
            {
                if (WaitForSingleObject(run[i], stop ? 30000 : 0) != WAIT_OBJECT_0)
                {
                    if (stop) { bad++; DbgPrint("[EXITSTORM] a child doesn't end\n"); }
                    continue;
                }
                if (!GetExitCodeProcess(run[i], &code) || code) { bad++; DbgPrint("[EXITSTORM] exit code %lx\n", code); }
                CloseHandle(run[i]); run[i] = NULL; ended++;
            }
            if (stop) continue;
            wsprintfA(line, "\"%s\" %d", self, n % 3);
            if (!CreateProcessA(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
            {
                bad++; stop = 1; DbgPrint("[EXITSTORM] CreateProcess %d: error %lu\n", n, GetLastError()); continue;
            }
            CloseHandle(pi.hThread); run[i] = pi.hProcess;
            if (++n % 200 == 0) DbgPrint("[EXITSTORM] %d started, %lu s\n", n, (GetTickCount() - begin) / 1000);
        }
        Sleep(1);
    }
    DbgPrint("[EXITSTORM] %s: %d started, %d ended, %d bad\n", n > 100 && !bad && ended == n ? "PASS" : "FAIL", n, ended, bad);
    DbgPrint("[EXITSTORM] done\n");
    return 0;
}
