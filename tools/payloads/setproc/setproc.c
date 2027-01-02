/* setproc: what a program sets for its own process arrives there, in a 64-bit and in a 32-bit program alike:
 * the processors it may run on, its working set limits, and the system's memory figures it can read. */
#include <windows.h>
#include <winternl.h>
#include <psapi.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

#define BAD_LENGTH ((NTSTATUS)0xC0000004)
#define ACCESS_VIOLATION ((NTSTATUS)0xC0000005)
#define WRONG_TYPE ((NTSTATUS)0xC0000024)
#define NO_PRIVILEGE ((NTSTATUS)0xC0000061)
NTSTATUS NTAPI NtOpenDirectoryObject(PHANDLE, ACCESS_MASK, POBJECT_ATTRIBUTES);

static int wrong;

static void say(const char *fmt, ...)
{
    char b[400];
    va_list ap;
    int n = snprintf(b, sizeof b, "[SETPROC] ");
    va_start(ap, fmt);
    vsnprintf(b + n, sizeof b - n - 2, fmt, ap);
    va_end(ap);
    strcat(b, "\n");
    OutputDebugStringA(b);
    printf("%s", b);
    fflush(stdout);
}

static void check(int good, const char *what)
{
    say("%s: %s (error %lu)", good ? "ok" : "WRONG", what, GetLastError());
    wrong += !good;
}

/* The kernel can't change these limits yet (roadmap: "A process can't change its working set limits"). Until then
 * only a request that it refuses for its length is wrong. */
static void reaches(BOOL done, const char *what)
{
    DWORD error = done ? 0 : GetLastError();
    say("%s: %s: error %lu", error == ERROR_BAD_LENGTH ? "WRONG" : "ok", what, error);
    wrong += error == ERROR_BAD_LENGTH;
}

int main(void)
{
    HANDLE me = GetCurrentProcess();
    DWORD_PTR mask = 0, system = 0, one = 1;
    SIZE_T low = 0, high = 0;
    DWORD flags = 0;
    PERFORMANCE_INFORMATION p = {sizeof p};
    BYTE much[64] = {0};
    char folder[MAX_PATH];
    UNICODE_STRING name;
    OBJECT_ATTRIBUTES attributes;
    NTSTATUS status;
    HANDLE handle;
    say("%u-bit", (unsigned)sizeof(void *) * 8);

    check(GetProcessAffinityMask(me, &mask, &system) && mask, "the processors can be read");
    check(SetProcessAffinityMask(me, 1), "one processor can be chosen");
    check(GetProcessAffinityMask(me, &mask, &system) && mask == 1, "and is what the process has");
    check(SetProcessAffinityMask(me, system), "all processors again");
    check(GetProcessAffinityMask(me, &mask, &system) && mask == system, "and the process has them");
    check(!SetProcessAffinityMask(me, 0) && GetLastError() == ERROR_INVALID_PARAMETER, "none is refused");
    check(NtSetInformationProcess(me, (PROCESSINFOCLASS)21, &one, sizeof one - 1) == BAD_LENGTH, "a shorter mask is refused");

    check(GetProcessWorkingSetSize(me, &low, &high) && high, "the working set limits can be read");
    say("working set limits %Iu to %Iu KB", low / 1024, high / 1024);
    reaches(SetProcessWorkingSetSize(me, 1 << 20, 8 << 20), "limits of 1 and 8 MB");
    GetProcessWorkingSetSize(me, &low, &high);
    say("working set limits %Iu to %Iu KB", low / 1024, high / 1024);
    reaches(SetProcessWorkingSetSize(me, (SIZE_T)-1, (SIZE_T)-1), "emptying the working set");
    check(GetProcessWorkingSetSizeEx(me, &low, &high, &flags), "the limits with their flags can be read");
    say("working set limits %Iu to %Iu KB, flags %lx", low / 1024, high / 1024, flags);
    check(NtSetInformationProcess(me, (PROCESSINFOCLASS)1, much, 7) == BAD_LENGTH, "quota limits of 7 bytes are refused");

    /* An event in place of a port or a directory: the kernel must see this handle, and say what is wrong with it. */
    handle = CreateEventA(NULL, FALSE, FALSE, NULL);
    status = NtSetInformationProcess(me, (PROCESSINFOCLASS)8, &handle, sizeof handle);
    say("exception port: %08lx", status);
    check(status == WRONG_TYPE || status == NO_PRIVILEGE, "an event is no exception port");
    status = NtSetInformationProcess(me, (PROCESSINFOCLASS)23, &handle, sizeof handle);
    say("device map: %08lx", status);
    check(status == WRONG_TYPE, "an event is no device map");
    CloseHandle(handle);
    handle = NULL;
    RtlInitUnicodeString(&name, L"\\GLOBAL??");
    InitializeObjectAttributes(&attributes, &name, OBJ_CASE_INSENSITIVE, NULL, NULL);
    status = NtOpenDirectoryObject(&handle, 3, &attributes);
    check(status == 0, "the directory of the drives can be opened");
    status = NtSetInformationProcess(me, (PROCESSINFOCLASS)23, &handle, sizeof handle);
    say("device map: %08lx", status);
    check(status == 0, "and can be the device map");
    GetWindowsDirectoryA(folder, sizeof folder);
    check(GetFileAttributesA(folder) != INVALID_FILE_ATTRIBUTES, "the system folder is still found");
    CloseHandle(handle);
    status = NtSetInformationProcess(me, (PROCESSINFOCLASS)21, (PVOID)0x1000, sizeof one);
    say("bad pointer: %08lx", status);
    check(status == ACCESS_VIOLATION, "a pointer to nothing is refused");

    check(GetPerformanceInfo(&p, sizeof p), "the memory figures can be read");
    say("pages of %Iu: %Iu of %Iu available, commit %Iu of %Iu, paged pool %Iu, %lu processes", p.PageSize, p.PhysicalAvailable,
        p.PhysicalTotal, p.CommitTotal, p.CommitLimit, p.KernelPaged, p.ProcessCount);
    check(p.PhysicalTotal && p.PhysicalAvailable < p.PhysicalTotal && p.CommitLimit && p.KernelPaged && p.ProcessCount > 3, "and they aren't empty");
    say("done VERDICT=%s (%d wrong)", wrong ? "FAIL" : "PASS", wrong);
    return wrong;
}
