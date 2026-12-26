/* modrun probe: where the PEBs of new processes lie, and the thread pool's work items. */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>

#define CHILDREN 20
#define ITEMS 200

static LONG done;
static HANDLE all_done;

static DWORD WINAPI item(void *arg)
{
    if (InterlockedIncrement(&done) == (LONG)(LONG_PTR)arg)
        SetEvent(all_done);
    return 0;
}

/* `flags` as for QueueUserWorkItem. Every item runs exactly once. */
static void pool(const char *what, ULONG flags)
{
    int i, queued = 0;
    BOOL finished;
    done = 0;
    ResetEvent(all_done);
    for (i = 0; i < ITEMS; i++)
        queued += QueueUserWorkItem(item, (void *)(LONG_PTR)ITEMS, flags) != 0;
    finished = WaitForSingleObject(all_done, 30000) == WAIT_OBJECT_0;
    Sleep(50); /* one item too many would show now */
    printf("%s: queued=%d finished=%d ran=%ld\n", what, queued, finished, done);
}

int main(void)
{
    ULONG_PTR lowest = ~(ULONG_PTR)0, highest = 0;
    int i, started = 0, moved = 0;
    wchar_t self[MAX_PATH], line[MAX_PATH + 8];
    ULONG_PTR last = 0;

    if (GetCommandLineW()[0] && wcsstr(GetCommandLineW(), L" child"))
        return 0;
    setvbuf(stdout, NULL, _IONBF, 0);
    GetModuleFileNameW(NULL, self, MAX_PATH);
    for (i = 0; i < CHILDREN; i++) {
        STARTUPINFOW si = { sizeof(si) };
        PROCESS_INFORMATION pi;
        PROCESS_BASIC_INFORMATION basic = { 0 };
        ULONG_PTR peb;
        wsprintfW(line, L"\"%s\" child", self);
        if (!CreateProcessW(NULL, line, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, NULL, &si, &pi))
            continue;
        NtQueryInformationProcess(pi.hProcess, ProcessBasicInformation, &basic, sizeof(basic), NULL);
        peb = (ULONG_PTR)basic.PebBaseAddress;
        started += peb != 0;
        moved += last && peb != last;
        last = peb;
        if (peb < lowest) lowest = peb;
        if (peb > highest) highest = peb;
        ResumeThread(pi.hThread);
        WaitForSingleObject(pi.hProcess, 30000);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        Sleep(20); /* more than one tick */
    }
    printf("peb: started=%d more-than-one-place=%d within-16-pages=%d\n", started, moved > 0,
           highest - lowest <= 16 * 0x1000);
    if (highest - lowest > 16 * 0x1000)
        printf("peb: from %p to %p\n", (void *)lowest, (void *)highest);

    all_done = CreateEventW(NULL, TRUE, FALSE, NULL);
    pool("default", WT_EXECUTEDEFAULT);
    pool("io", WT_EXECUTEINIOTHREAD);
    pool("persistent", WT_EXECUTEINPERSISTENTTHREAD);
    pool("long", WT_EXECUTELONGFUNCTION);
    puts("probe done");
    return 0;
}
