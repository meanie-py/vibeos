/* w11mach.c: IsWow64Process2 and GetProcessInformation(ProcessMachineTypeInfo), to diff
 * against winref. Built 64-bit (w11mach.exe) and 32-bit (w11mach32.exe), so one run covers a
 * native process and a WoW64 one. Each asks about itself through the pseudo handle, a
 * PROCESS_QUERY_LIMITED_INFORMATION handle and a bad handle, then the argument edge cases.
 * Machines print as hex; failures as err=<n>. Windows' answers: w11mach.win11.txt.
 */
#include <windows.h>
#include <stdio.h>

typedef BOOL (WINAPI *IsWow64Process2_t)(HANDLE, USHORT *, USHORT *);
typedef BOOL (WINAPI *GetProcessInformation_t)(HANDLE, int, LPVOID, DWORD);

#define ProcessMachineTypeInfo_ 9

static IsWow64Process2_t iwp2;
static GetProcessInformation_t gpi;

static void wow2(const char *label, HANDLE h, int want_machine, int want_native)
{
    USHORT m = 0xBEEF, n = 0xBEEF;
    if (!iwp2) {
        printf("  %-28s IsWow64Process2 missing\n", label);
        return;
    }
    if (!iwp2(h, want_machine ? &m : NULL, want_native ? &n : NULL))
        printf("  %-28s IsWow64Process2 err=%lu\n", label, GetLastError());
    else
        printf("  %-28s IsWow64Process2 process=0x%04x native=0x%04x\n", label,
               want_machine ? m : 0xFFFF, want_native ? n : 0xFFFF);
}

static void machine(const char *label, HANDLE h, DWORD size)
{
    struct { USHORT ProcessMachine, Res0; ULONG MachineAttributes; ULONG pad; } mi;
    memset(&mi, 0xCC, sizeof(mi));
    if (!gpi) {
        printf("  %-28s GetProcessInformation missing\n", label);
        return;
    }
    if (!gpi(h, ProcessMachineTypeInfo_, &mi, size))
        printf("  %-28s MachineTypeInfo size=%lu err=%lu\n", label, size, GetLastError());
    else
        /* Res0 is not printed: Windows leaves it unwritten on some paths (0xfb81 seen). */
        printf("  %-28s MachineTypeInfo size=%lu machine=0x%04x attrs=0x%lx\n", label, size,
               mi.ProcessMachine, mi.MachineAttributes);
}

int main(void)
{
    HMODULE k32 = GetModuleHandleW(L"kernel32.dll");
    setvbuf(stdout, NULL, _IONBF, 0); /* a fault must not take the buffered lines with it */
    iwp2 = (IsWow64Process2_t)GetProcAddress(k32, "IsWow64Process2");
    gpi = (GetProcessInformation_t)GetProcAddress(k32, "GetProcessInformation");
    HANDLE limited = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, GetCurrentProcessId());
    HANDLE none = OpenProcess(SYNCHRONIZE, FALSE, GetCurrentProcessId());
    printf("w11mach %d-bit\n", (int)(sizeof(void *) * 8));
    wow2("self", GetCurrentProcess(), 1, 1);
    wow2("self, machine only", GetCurrentProcess(), 1, 0);
    /* No "native only" case: pProcessMachine is not optional, and Windows faults on NULL. */
    wow2("limited handle", limited, 1, 1);
    wow2("synchronize-only handle", none, 1, 1);
    wow2("bad handle", (HANDLE)(ULONG_PTR)0x1234, 1, 1);
    machine("self", GetCurrentProcess(), 8);
    machine("self, size 4", GetCurrentProcess(), 4);
    machine("self, size 12", GetCurrentProcess(), 12);
    machine("limited handle", limited, 8);
    machine("synchronize-only handle", none, 8);
    machine("bad handle", (HANDLE)(ULONG_PTR)0x1234, 8);
    printf("w11mach done\n");
    return 0;
}
