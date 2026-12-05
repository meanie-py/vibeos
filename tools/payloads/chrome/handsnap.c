/* handsnap: Crashpad's handle snapshot, against every process in the system.
 * Crashpad's handler (ProcessInfo::BuildHandleVector) lists the target's handles with
 * NtQuerySystemInformation(SystemExtendedHandleInformation), then for each one does
 * DuplicateHandle(target -> self, DUPLICATE_SAME_ACCESS), NtQueryObject(ObjectTypeInformation),
 * NtQueryObject(ObjectBasicInformation) and CloseHandle. A Chrome dump hung with the handler
 * stuck in NtClose (and the browser suspended for the dump, so its children timed out). On
 * Windows none of those calls block. This names the step and the object type that does:
 * a watchdog thread prints the step in flight if it has not finished within 5 seconds. */
#include <windows.h>
#include <stdio.h>

typedef LONG NTSTATUS;
typedef struct {
    PVOID Object;
    ULONG_PTR UniqueProcessId;
    ULONG_PTR HandleValue;
    ULONG GrantedAccess;
    USHORT CreatorBackTraceIndex;
    USHORT ObjectTypeIndex;
    ULONG HandleAttributes;
    ULONG Reserved;
} HANDLE_ENTRY_EX;
typedef struct {
    ULONG_PTR NumberOfHandles;
    ULONG_PTR Reserved;
    HANDLE_ENTRY_EX Handles[1];
} HANDLE_INFO_EX;
typedef struct {
    USHORT Length, MaximumLength;
    PWSTR Buffer;
} USTR;

typedef NTSTATUS(NTAPI *QSI)(ULONG, PVOID, ULONG, PULONG);
typedef NTSTATUS(NTAPI *QO)(HANDLE, ULONG, PVOID, ULONG, PULONG);

static volatile LONG step_seq;
static volatile const char *step_op = "start";
static volatile ULONG_PTR step_pid, step_handle;
static wchar_t step_type[64];

static void set_step(const char *op, ULONG_PTR pid, ULONG_PTR h)
{
    step_op = op;
    step_pid = pid;
    step_handle = h;
    InterlockedIncrement(&step_seq);
}

static DWORD WINAPI watchdog(void *arg)
{
    (void)arg;
    LONG seen = -1;
    int still = 0;
    for (;;) {
        Sleep(1000);
        LONG now = step_seq;
        if (now != seen) {
            seen = now;
            still = 0;
            continue;
        }
        if (++still == 5)
            printf("[HANDSNAP] STUCK >5s in %s pid=%lu handle=0x%lx type=%ls\n", step_op,
                   (unsigned long)step_pid, (unsigned long)step_handle, step_type);
    }
    return 0;
}

int main(void)
{
    HMODULE nt = GetModuleHandleA("ntdll.dll");
    QSI qsi = (QSI)GetProcAddress(nt, "NtQuerySystemInformation");
    QO qo = (QO)GetProcAddress(nt, "NtQueryObject");
    ULONG len = 1 << 20, need = 0;
    HANDLE_INFO_EX *info = NULL;
    NTSTATUS st;
    for (;;) {
        info = VirtualAlloc(NULL, len, MEM_COMMIT, PAGE_READWRITE);
        st = qsi(64 /* SystemExtendedHandleInformation */, info, len, &need);
        if (st != (NTSTATUS)0xC0000004)
            break;
        VirtualFree(info, 0, MEM_RELEASE);
        len *= 2;
    }
    printf("[HANDSNAP] SystemExtendedHandleInformation status=0x%lx handles=%lu\n",
           (unsigned long)st, st >= 0 ? (unsigned long)info->NumberOfHandles : 0ul);
    if (st < 0) {
        printf("[HANDSNAP] done VERDICT=FAIL\n");
        return 1;
    }
    CreateThread(NULL, 0, watchdog, NULL, 0, NULL);

    DWORD self = GetCurrentProcessId();
    ULONG_PTR last_pid = (ULONG_PTR)-1;
    HANDLE proc = NULL;
    unsigned long dups = 0, dupfail = 0, procs = 0;
    BYTE buf[1024];
    for (ULONG_PTR i = 0; i < info->NumberOfHandles; i++) {
        HANDLE_ENTRY_EX *e = &info->Handles[i];
        if (e->UniqueProcessId == self || e->UniqueProcessId == 0 || e->UniqueProcessId == 4)
            continue;
        if (e->UniqueProcessId != last_pid) {
            if (proc)
                CloseHandle(proc);
            last_pid = e->UniqueProcessId;
            set_step("OpenProcess", last_pid, 0);
            proc = OpenProcess(PROCESS_DUP_HANDLE | PROCESS_QUERY_INFORMATION, FALSE, (DWORD)last_pid);
            procs += proc != NULL;
        }
        if (!proc)
            continue;
        HANDLE dup = NULL;
        step_type[0] = 0;
        set_step("DuplicateHandle", e->UniqueProcessId, e->HandleValue);
        if (!DuplicateHandle(proc, (HANDLE)e->HandleValue, GetCurrentProcess(), &dup, 0, FALSE, DUPLICATE_SAME_ACCESS)) {
            dupfail++;
            continue;
        }
        dups++;
        set_step("NtQueryObject(ObjectTypeInformation)", e->UniqueProcessId, e->HandleValue);
        if (qo(dup, 2, buf, sizeof buf, &need) >= 0) {
            USTR *name = (USTR *)buf;
            int n = name->Length / 2 < 63 ? name->Length / 2 : 63;
            memcpy(step_type, name->Buffer, n * 2);
            step_type[n] = 0;
        }
        set_step("NtQueryObject(ObjectBasicInformation)", e->UniqueProcessId, e->HandleValue);
        qo(dup, 0, buf, sizeof buf, &need);
        set_step("CloseHandle", e->UniqueProcessId, e->HandleValue);
        CloseHandle(dup);
    }
    printf("[HANDSNAP] processes=%lu duplicated=%lu refused=%lu\n", procs, dups, dupfail);
    printf("[HANDSNAP] done VERDICT=PASS\n");
    return 0;
}
