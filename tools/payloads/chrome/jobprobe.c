/* jobprobe: the job-object sequence Chrome's sandbox broker runs on every renderer launch
 * (sandbox quest, step 10). After the suspended target is in its job, the broker queries
 * JobObjectExtendedLimitInformation, adds JOB_OBJECT_LIMIT_ACTIVE_PROCESS with
 * ActiveProcessLimit 0 (no further process may start), and sets it back. On vibeos one of
 * the two would end the launch in SBOX_ERROR_CANNOT_UPDATE_JOB_PROCESS_LIMIT (it did not: the
 * real failure was the apphelp PEB write, checked last). On Windows every step succeeds. */
#include <windows.h>
#include <stdio.h>
#include <string.h>

static int fails;

static void report(const char *what, BOOL ok)
{
    DWORD e = ok ? 0 : GetLastError();
    printf("[JOBPROBE] %-60s %s (err=%lu)\n", what, ok ? "ok" : "FAILED", e);
    if (!ok)
        fails++;
}

int main(int argc, char **argv)
{
    if (argc > 1 && !strcmp(argv[1], "child"))
        return 0;

    HANDLE job = CreateJobObjectW(NULL, NULL);
    report("CreateJobObject", job != NULL);
    if (!job)
        goto done;

    /* The renderer's lockdown job (sandbox/win/src/job.cc, JobLevel::kLockdown). */
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION jeli;
    memset(&jeli, 0, sizeof jeli);
    jeli.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION | JOB_OBJECT_LIMIT_JOB_MEMORY;
    jeli.JobMemoryLimit = (SIZE_T)8 << 30;
    report("SetInformationJobObject(extended, kill-on-close|die|job-memory)",
           SetInformationJobObject(job, JobObjectExtendedLimitInformation, &jeli, sizeof jeli));
    JOBOBJECT_BASIC_UI_RESTRICTIONS ui = { JOB_OBJECT_UILIMIT_ALL };
    report("SetInformationJobObject(BasicUIRestrictions=ALL)",
           SetInformationJobObject(job, JobObjectBasicUIRestrictions, &ui, sizeof ui));

    char self[MAX_PATH], cmd[MAX_PATH + 16];
    GetModuleFileNameA(NULL, self, sizeof self);
    snprintf(cmd, sizeof cmd, "\"%s\" child", self);
    STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi = { 0 };
    BOOL ok = CreateProcessA(NULL, cmd, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, NULL, &si, &pi);
    report("CreateProcess(suspended child)", ok);
    if (!ok)
        goto done;
    report("AssignProcessToJobObject", AssignProcessToJobObject(job, pi.hProcess));

    /* The broker's step, exactly: query, add the active-process limit at 0, set. */
    memset(&jeli, 0, sizeof jeli);
    DWORD ret = 0;
    ok = QueryInformationJobObject(job, JobObjectExtendedLimitInformation, &jeli, sizeof jeli, &ret);
    report("QueryInformationJobObject(extended)", ok);
    printf("[JOBPROBE] queried LimitFlags=0x%lx ActiveProcessLimit=%lu JobMemoryLimit=0x%llx ret=%lu\n",
           jeli.BasicLimitInformation.LimitFlags, jeli.BasicLimitInformation.ActiveProcessLimit,
           (unsigned long long)jeli.JobMemoryLimit, ret);
    jeli.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
    jeli.BasicLimitInformation.ActiveProcessLimit = 0;
    report("SetInformationJobObject(queried | ACTIVE_PROCESS, limit 0)",
           SetInformationJobObject(job, JobObjectExtendedLimitInformation, &jeli, sizeof jeli));

    /* Then the broker's apphelp step (sandbox_policy_base.cc ApplyZeroAppShimToSuspendedProcess):
     * ProcessBasicInformation must return exactly its size, and 8 zero bytes go to the
     * child's PEB at pShimData (+0x2d8 on x64). vibeos refused the WriteProcessMemory
     * (NtProtectVirtualMemory on the NoChange PEB VAD): SBOX_ERROR_DISABLING_APPHELP. */
    typedef LONG (WINAPI *nqip_fn)(HANDLE, int, PVOID, ULONG, PULONG);
    nqip_fn nqip = (nqip_fn)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtQueryInformationProcess");
    struct { LONG ExitStatus; PVOID Peb; ULONG_PTR Affinity; LONG Prio; ULONG_PTR Pid, Parent; } pbi;
    ULONG got = 0;
    LONG st = nqip ? nqip(pi.hProcess, 0, &pbi, sizeof pbi, &got) : -1;
    report("NtQueryInformationProcess(BasicInformation) returns its size", st == 0 && got == sizeof pbi);
    if (st == 0) {
        SIZE_T zero = 0, written = 0;
        ok = WriteProcessMemory(pi.hProcess, (char *)pbi.Peb + 0x2d8, &zero, sizeof zero, &written);
        report("WriteProcessMemory(child PEB + 0x2d8, pShimData = 0)", ok && written == sizeof zero);
    }

    TerminateProcess(pi.hProcess, 0);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
done:
    printf("[JOBPROBE] done VERDICT=%s\n", fails ? "FAIL" : "PASS");
    return fails ? 1 : 0;
}
