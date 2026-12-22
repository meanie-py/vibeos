/* Make a server routine fault while it holds its lock, then check that the lock came back.
 * The fault is real: one import slot of the server, used only inside that routine, is zeroed
 * for the length of one call. Run as an administrator (the Startup folder is). */
#include <windows.h>
#include <psapi.h>
#include <tlhelp32.h>
#include <winternl.h>

ULONG __cdecl DbgPrint(const char *, ...);
#define P(...) DbgPrint("[LOCKFAULT] " __VA_ARGS__)
#define NPROBE 4       /* a leaked exclusive lock lets its own thread back in, so ask from several */
#define WAIT_MS 120000 /* emulated CPUs are slow; a held lock never comes back at all */

typedef PVOID SAM_HANDLE;
static NTSTATUS(NTAPI *pSamConnect)(PUNICODE_STRING, SAM_HANDLE *, ACCESS_MASK, POBJECT_ATTRIBUTES);
static NTSTATUS(NTAPI *pSamOpenDomain)(SAM_HANDLE, ACCESS_MASK, PSID, SAM_HANDLE *);
static NTSTATUS(NTAPI *pSamOpenAlias)(SAM_HANDLE, ACCESS_MASK, ULONG, SAM_HANDLE *);
static NTSTATUS(NTAPI *pSamAddMemberToAlias)(SAM_HANDLE, PSID);
static NTSTATUS(NTAPI *pSamRemoveMemberFromAlias)(SAM_HANDLE, PSID);
static NTSTATUS(NTAPI *pSamCloseHandle)(SAM_HANDLE);

static struct { SID s; } Builtin = {{SID_REVISION, 1, {SECURITY_NT_AUTHORITY}, {SECURITY_BUILTIN_DOMAIN_RID}}};
/* S-1-5-18-77: no such account, so it is in no alias. */
static struct { BYTE rev, n, auth[6]; DWORD sub[2]; } Nobody = {SID_REVISION, 2, SECURITY_NT_AUTHORITY, {18, 77}};

static DWORD find_process(const WCHAR *name)
{
    PROCESSENTRY32W pe = {sizeof(pe)};
    HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    DWORD pid = 0;
    if (s == INVALID_HANDLE_VALUE) return 0;
    for (BOOL ok = Process32FirstW(s, &pe); ok && !pid; ok = Process32NextW(s, &pe))
        if (!lstrcmpiW(pe.szExeFile, name)) pid = pe.th32ProcessID;
    CloseHandle(s);
    return pid;
}

static BOOL rd(HANDLE p, const BYTE *at, void *to, SIZE_T n)
{
    SIZE_T got;
    return ReadProcessMemory(p, at, to, n, &got) && got == n;
}

/* The address of `func`'s import slot in `module` of process `p`. */
static BYTE *import_slot(HANDLE p, const WCHAR *module, const char *func)
{
    HMODULE m[256]; DWORD need = 0; WCHAR name[MAX_PATH]; BYTE *base = 0;
    if (!EnumProcessModules(p, m, sizeof(m), &need)) return 0;
    for (DWORD i = 0; i < need / sizeof(m[0]) && i < 256 && !base; i++)
        if (GetModuleBaseNameW(p, m[i], name, MAX_PATH) && !lstrcmpiW(name, module)) base = (BYTE *)m[i];
    IMAGE_DOS_HEADER dos; IMAGE_NT_HEADERS nt; IMAGE_IMPORT_DESCRIPTOR d;
    if (!base || !rd(p, base, &dos, sizeof(dos)) || !rd(p, base + dos.e_lfanew, &nt, sizeof(nt))) return 0;
    DWORD at = nt.OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT].VirtualAddress;
    for (; rd(p, base + at, &d, sizeof(d)) && d.Name; at += sizeof(d))
        for (DWORD i = 0;; i++) {
            ULONG_PTR t; char s[64] = {0};
            if (!rd(p, base + d.OriginalFirstThunk + i * sizeof(t), &t, sizeof(t)) || !t) break;
            if (t >> (sizeof(t) * 8 - 1)) continue; /* by ordinal */
            rd(p, base + t + 2, s, sizeof(s) - 1);
            if (!lstrcmpA(s, func)) return base + d.FirstThunk + i * sizeof(t);
        }
    return 0;
}

static BOOL poke(HANDLE p, BYTE *slot, ULONG_PTR v, ULONG_PTR *old)
{
    DWORD prot, x; SIZE_T n;
    if (old && !rd(p, slot, old, sizeof(*old))) return FALSE;
    if (!VirtualProtectEx(p, slot, sizeof(v), PAGE_READWRITE, &prot)) return FALSE;
    BOOL ok = WriteProcessMemory(p, slot, &v, sizeof(v), &n);
    VirtualProtectEx(p, slot, sizeof(v), prot, &x);
    return ok;
}

/* Each probe takes the server's lock exclusively over its own connection; 1 = the call came back. */
static DWORD WINAPI probe_services(void *unused)
{
    SC_HANDLE m = OpenSCManagerW(0, 0, SC_MANAGER_CONNECT), s = 0;
    (void)unused;
    if (m) s = OpenServiceW(m, L"RpcSs", SERVICE_QUERY_STATUS); /* ROpenServiceW: exclusive */
    return s ? 1 : 2;
}
static NTSTATUS open_admins(SAM_HANDLE *srv, SAM_HANDLE *dom, SAM_HANDLE *alias)
{
    OBJECT_ATTRIBUTES oa = {sizeof(oa)};
    NTSTATUS st = pSamConnect(0, srv, 0x21 /* CONNECT | LOOKUP_DOMAIN */, &oa);
    if (st >= 0) st = pSamOpenDomain(*srv, 0x200 /* DOMAIN_LOOKUP */, &Builtin, dom);
    if (st >= 0) st = pSamOpenAlias(*dom, 0x3 /* ADD_MEMBER | REMOVE_MEMBER */, DOMAIN_ALIAS_RID_ADMINS, alias);
    return st;
}
static SAM_HANDLE Alias[NPROBE]; /* opened before the lock is attacked */
static DWORD WINAPI probe_sam(void *i)
{
    NTSTATUS st = pSamRemoveMemberFromAlias(Alias[(ULONG_PTR)i], &Nobody); /* exclusive; removes nothing */
    return st < 0 ? 1 : 2;
}

static int lock_is_free(const char *what, LPTHREAD_START_ROUTINE probe)
{
    HANDLE t[NPROBE]; DWORD code; int back = 0;
    for (ULONG_PTR i = 0; i < NPROBE; i++) t[i] = CreateThread(0, 0, probe, (void *)i, 0, 0);
    DWORD start = GetTickCount();
    for (int i = 0; i < NPROBE; i++) {
        DWORD used = GetTickCount() - start;
        if (WaitForSingleObject(t[i], used < WAIT_MS ? WAIT_MS - used : 0) == WAIT_OBJECT_0 &&
            GetExitCodeThread(t[i], &code) && code == 1) back++;
    }
    P("%s: %d of %d later callers got the lock (%s)\n", what, back, NPROBE, back == NPROBE ? "PASS" : "FAIL");
    return back == NPROBE;
}

static HANDLE open_server(const WCHAR *exe)
{
    DWORD pid = find_process(exe);
    return pid ? OpenProcess(PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION | PROCESS_QUERY_INFORMATION, 0, pid) : 0;
}

static int test_services(void)
{
    HANDLE p = open_server(L"services.exe");
    BYTE *slot = p ? import_slot(p, L"services.exe", "RtlQuerySecurityObject") : 0;
    SC_HANDLE m = OpenSCManagerW(0, 0, SC_MANAGER_CONNECT), s = m ? OpenServiceW(m, L"RpcSs", READ_CONTROL) : 0;
    BYTE sd[1024]; DWORD need = 0; ULONG_PTR old;
    if (!slot || !s) return P("services: setup FAIL process=%p slot=%p service=%p err=%lu\n", p, slot, s, GetLastError()), 0;
    BOOL before = QueryServiceObjectSecurity(s, DACL_SECURITY_INFORMATION, sd, sizeof(sd), &need);
    if (!before || !poke(p, slot, 0, &old)) return P("services: setup FAIL query=%d err=%lu\n", before, GetLastError()), 0;
    BOOL ok = QueryServiceObjectSecurity(s, DACL_SECURITY_INFORMATION, sd, sizeof(sd), &need);
    DWORD err = GetLastError();
    if (!poke(p, slot, old, 0)) P("services: could not restore the import\n");
    P("services: the call that faulted returned %d, error %lu\n", ok, err);
    if (ok) return P("services: FAIL the broken import was not used\n"), 0;
    return lock_is_free("services, after a fault", probe_services);
}

static int test_sam(void)
{
    SAM_HANDLE srv, dom, low = 0; OBJECT_ATTRIBUTES oa = {sizeof(oa)}; ULONG_PTR old; int ok;
    HMODULE h = LoadLibraryW(L"samlib.dll");
#define G(n) if (!(p##n = (void *)GetProcAddress(h, #n))) return P("samsrv: setup FAIL no " #n "\n"), 0
    G(SamConnect); G(SamOpenDomain); G(SamOpenAlias); G(SamAddMemberToAlias); G(SamRemoveMemberFromAlias); G(SamCloseHandle);
    for (int i = 0; i < NPROBE; i++) {
        NTSTATUS st = open_admins(&srv, &dom, &Alias[i]);
        if (st < 0) return P("samsrv: setup FAIL open alias %08lx\n", st), 0;
    }
    HANDLE p = open_server(L"lsass.exe");
    BYTE *slot = p ? import_slot(p, L"samsrv.dll", "ConvertSidToStringSidW") : 0;
    if (!slot || !poke(p, slot, 0, &old)) return P("samsrv: setup FAIL process=%p slot=%p err=%lu\n", p, slot, GetLastError()), 0;
    NTSTATUS st = pSamAddMemberToAlias(Alias[0], &Nobody);
    if (!poke(p, slot, old, 0)) P("samsrv: could not restore the import\n");
    P("samsrv: the call that faulted returned %08lx\n", st);
    if (st >= 0) return P("samsrv: FAIL the broken import was not used\n"), 0;
    ok = lock_is_free("samsrv, after a fault", probe_sam);
    if (!ok) return 0; /* the next check could not tell its own leak from this one */

    /* No fault needed: a denied SamOpenDomain used to return with the lock held. */
    st = pSamConnect(0, &low, 0x1 /* CONNECT only */, &oa);
    if (st >= 0) st = pSamOpenDomain(low, 0x200, &Builtin, &dom);
    P("samsrv: SamOpenDomain without the right to look up domains returned %08lx\n", st);
    if (st != (NTSTATUS)0xC0000022) return P("samsrv: FAIL expected STATUS_ACCESS_DENIED\n"), 0;
    return lock_is_free("samsrv, after a denied open", probe_sam);
}

static void debug_privilege(void)
{
    HANDLE t; TOKEN_PRIVILEGES tp = {1, {{{0, 0}, SE_PRIVILEGE_ENABLED}}};
    if (OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &t) &&
        LookupPrivilegeValueW(0, L"SeDebugPrivilege", &tp.Privileges[0].Luid))
        AdjustTokenPrivileges(t, FALSE, &tp, 0, 0, 0);
}

int WINAPI WinMain(HINSTANCE a, HINSTANCE b, LPSTR c, int d)
{
    (void)a, (void)b, (void)c, (void)d;
    debug_privilege();
    int sam = test_sam(), svc = test_services(); /* services last: a stuck one stalls everything */
    P("done %s\n", sam && svc ? "PASS" : "FAIL");
    TerminateProcess(GetCurrentProcess(), !(sam && svc)); /* stuck probe threads must not hold the exit */
    return 0;
}
