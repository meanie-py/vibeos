/* The debug events a debugger gets for a process that starts two threads: one process-created
 * event for the first thread, then one thread-created event for each thread after it. */
#include <windows.h>
#include <stdio.h>

static DWORD WINAPI worker(void *argument)
{
    return PtrToUlong(argument);
}

static int child(void)
{
    ULONG_PTR i;

    for (i = 1; i <= 2; i++)
    {
        HANDLE thread = CreateThread(NULL, 0, worker, (void *)i, 0, NULL);

        if (!thread)
            return 90;
        WaitForSingleObject(thread, INFINITE);
        CloseHandle(thread);
    }
    return 7;
}

int main(int argc, char **argv)
{
    STARTUPINFOA startup = { sizeof(startup) };
    PROCESS_INFORMATION process;
    DEBUG_EVENT event;
    char command[MAX_PATH + 8];
    int processes = 0, threads = 0, dlls = 0, count = 0, i;
    DWORD ended[8], first = 0;

    if (argc > 1)
        return child();

    GetModuleFileNameA(NULL, command + 1, MAX_PATH);
    command[0] = '"';
    lstrcatA(command, "\" child");
    if (!CreateProcessA(NULL, command, NULL, NULL, FALSE, DEBUG_ONLY_THIS_PROCESS, NULL, NULL,
                        &startup, &process))
    {
        printf("create err=%lu\n", GetLastError());
        return 1;
    }
    for (;;)
    {
        DWORD answer = DBG_CONTINUE;

        if (!WaitForDebugEvent(&event, 30000))
        {
            printf("wait err=%lu\n", GetLastError());
            TerminateProcess(process.hProcess, 99);
            return 1;
        }
        if (!first)
            first = event.dwDebugEventCode;
        switch (event.dwDebugEventCode)
        {
            case CREATE_PROCESS_DEBUG_EVENT:
                processes++;
                printf("process created: first-event=%d main-thread=%d image=%d\n",
                       first == CREATE_PROCESS_DEBUG_EVENT, event.dwThreadId == process.dwThreadId,
                       event.u.CreateProcessInfo.lpBaseOfImage == (void *)GetModuleHandleA(NULL));
                CloseHandle(event.u.CreateProcessInfo.hFile);
                break;
            case CREATE_THREAD_DEBUG_EVENT:
                threads++;
                printf("thread created: after-process=%d main-thread=%d\n", processes == 1,
                       event.dwThreadId == process.dwThreadId);
                break;
            case EXIT_THREAD_DEBUG_EVENT:
                if (count < 8)
                    ended[count++] = event.u.ExitThread.dwExitCode;
                break;
            case LOAD_DLL_DEBUG_EVENT:
                dlls++;
                CloseHandle(event.u.LoadDll.hFile);
                break;
            case EXCEPTION_DEBUG_EVENT:
                if (event.u.Exception.ExceptionRecord.ExceptionCode != EXCEPTION_BREAKPOINT)
                {
                    printf("exception 0x%08lx\n", event.u.Exception.ExceptionRecord.ExceptionCode);
                    answer = DBG_EXCEPTION_NOT_HANDLED;
                }
                break;
        }
        ContinueDebugEvent(event.dwProcessId, event.dwThreadId, answer);
        if (event.dwDebugEventCode == EXIT_PROCESS_DEBUG_EVENT)
            break;
    }
    printf("processes=%d threads=%d dlls=%d\n", processes, threads, dlls > 0);
    for (i = 0; i < count; i++)
        printf("thread ended code=%lu\n", ended[i]);
    printf("process ended code=%lu\n", event.u.ExitProcess.dwExitCode);
    printf("probe done\n");
    fflush(stdout);
    return 0;
}
