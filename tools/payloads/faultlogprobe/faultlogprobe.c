/*
 * faultlogprobe — provoke the two failures whose logs used to name nobody.
 *
 * 1. An RPC server routine that faults. This process serves a two-call interface to itself
 *    over ncalrpc, with no MIDL: call 1 answers, call 0 writes through a bad pointer. The
 *    client must get ERROR_NOACCESS, and the server must still answer afterwards.
 * 2. A device installer that does not finish. The livecd installs devices while this runs,
 *    so hold one rundll32 for 40 s and let it go: umpnpmgr must still be waiting for it
 *    (its wait has no timeout), and says so every 30 s.
 */
#include <windows.h>
#include <rpc.h>
#include <rpcndr.h>
#include <tlhelp32.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

#define BAD_ADDRESS ((volatile int *)0x10)
#define HOLD_MS 40000

static RPC_BINDING_HANDLE binding;

static void __RPC_STUB FaultingCall(PRPC_MESSAGE msg)
{
    (void)msg;
    *BAD_ADDRESS = 42;
}

static void __RPC_STUB AnsweringCall(PRPC_MESSAGE msg)
{
    msg->BufferLength = 0;
    I_RpcGetBuffer(msg);
}

static RPC_DISPATCH_FUNCTION calls[] = { FaultingCall, AnsweringCall, NULL };
static RPC_DISPATCH_TABLE dispatch = { 2, calls, 0 };

#define PROBE_SYNTAX { { 0x7c1b7d52, 0x3f0e, 0x4d8a, { 0x9a, 0x41, 0x5e, 0x26, 0x10, 0x8b, 0x77, 0xf3 } }, { 1, 0 } }
#define NDR_SYNTAX   { { 0x8a885d04, 0x1ceb, 0x11c9, { 0x9f, 0xe8, 0x08, 0x00, 0x2b, 0x10, 0x48, 0x60 } }, { 2, 0 } }

static RPC_SERVER_INTERFACE server_if =
    { sizeof(RPC_SERVER_INTERFACE), PROBE_SYNTAX, NDR_SYNTAX, &dispatch, 0, NULL, NULL, NULL, 0 };
static RPC_CLIENT_INTERFACE client_if =
    { sizeof(RPC_CLIENT_INTERFACE), PROBE_SYNTAX, NDR_SYNTAX, NULL, 0, NULL, 0, NULL, 0 };

static RPC_STATUS call(unsigned int proc)
{
    RPC_MESSAGE msg = { 0 };
    RPC_STATUS status;

    msg.Handle = binding;
    msg.DataRepresentation = NDR_LOCAL_DATA_REPRESENTATION;
    msg.ProcNum = proc | RPC_FLAGS_VALID_BIT;
    msg.RpcInterfaceInformation = &client_if;
    status = I_RpcGetBuffer(&msg);
    if (status == RPC_S_OK) {
        status = I_RpcSendReceive(&msg);
        I_RpcFreeBuffer(&msg);
    }
    return status;
}

static int test_rpc_fault(void)
{
    static unsigned char protseq[] = "ncalrpc", endpoint[] = "faultlogprobe";
    unsigned char *text = NULL;
    RPC_STATUS up, before, fault, after;

    up = RpcServerUseProtseqEpA(protseq, 20, endpoint, NULL);
    if (!up) up = RpcServerRegisterIf(&server_if, NULL, NULL);
    if (!up) up = RpcServerListen(1, 20, TRUE);
    if (!up) up = RpcStringBindingComposeA(NULL, protseq, NULL, endpoint, NULL, &text);
    if (!up) up = RpcBindingFromStringBindingA(text, &binding);
    if (up) {
        DbgPrint("[FAULTLOG] rpc: setup failed, status %ld (FAIL)\n", up);
        return 0;
    }
    before = call(1);
    DbgPrint("[FAULTLOG] rpc: pid %lu calls ProcNum 0, which writes to %p\n",
             GetCurrentProcessId(), BAD_ADDRESS);
    fault = call(0);
    after = call(1);
    DbgPrint("[FAULTLOG] rpc: before=%ld fault=%ld after=%ld (%s)\n", before, fault, after,
             !before && fault == ERROR_NOACCESS && !after ? "PASS" : "FAIL");
    return !before && fault == ERROR_NOACCESS && !after;
}

/* The process umpnpmgr runs in: rundll32 has other users, and holding theirs proves nothing. */
static DWORD plugplay_pid(void)
{
    SERVICE_STATUS_PROCESS st = { 0 };
    DWORD need;
    SC_HANDLE scm = OpenSCManagerA(NULL, NULL, SC_MANAGER_CONNECT);
    SC_HANDLE svc = scm ? OpenServiceA(scm, "PlugPlay", SERVICE_QUERY_STATUS) : NULL;

    if (svc) {
        QueryServiceStatusEx(svc, SC_STATUS_PROCESS_INFO, (BYTE *)&st, sizeof st, &need);
        CloseServiceHandle(svc);
    }
    if (scm) CloseServiceHandle(scm);
    return st.dwProcessId;
}

static DWORD find_child(DWORD parent, const char *name)
{
    PROCESSENTRY32 pe = { sizeof pe };
    HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    DWORD pid = 0;

    if (snap == INVALID_HANDLE_VALUE)
        return 0;
    if (Process32First(snap, &pe))
        do {
            if (pe.th32ParentProcessID == parent && !_stricmp(pe.szExeFile, name))
                pid = pe.th32ProcessID;
        } while (!pid && Process32Next(snap, &pe));
    CloseHandle(snap);
    return pid;
}

/* Suspend (or resume) every thread of `pid`; how many it reached. */
static int each_thread(DWORD pid, DWORD (WINAPI *act)(HANDLE))
{
    THREADENTRY32 te = { sizeof te };
    HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
    int n = 0;

    if (snap == INVALID_HANDLE_VALUE)
        return 0;
    if (Thread32First(snap, &te))
        do {
            HANDLE h;
            if (te.th32OwnerProcessID != pid)
                continue;
            h = OpenThread(THREAD_SUSPEND_RESUME, FALSE, te.th32ThreadID);
            if (!h)
                continue;
            n += act(h) != (DWORD)-1;
            CloseHandle(h);
        } while (Thread32Next(snap, &te));
    CloseHandle(snap);
    return n;
}

static int test_stuck_installer(void)
{
    DWORD t0 = GetTickCount(), pid = 0, wait;
    HANDLE process;
    int held, resumed, ok;

    while (!pid && GetTickCount() - t0 < 120000) {
        DWORD pnp = plugplay_pid();
        if (pnp) pid = find_child(pnp, "rundll32.exe");
        if (!pid) Sleep(5);
    }
    process = pid ? OpenProcess(SYNCHRONIZE, FALSE, pid) : NULL;
    if (!process) {
        DbgPrint("[FAULTLOG] installer: no rundll32 to hold, pid %lu (FAIL)\n", pid);
        return 0;
    }
    held = each_thread(pid, SuspendThread);
    DbgPrint("[FAULTLOG] installer: holding rundll32 pid %lu, %d thread(s), for %u s\n",
             pid, held, HOLD_MS / 1000);
    Sleep(HOLD_MS);
    resumed = each_thread(pid, ResumeThread);
    wait = WaitForSingleObject(process, 60000);
    CloseHandle(process);
    ok = held && resumed == held && wait == WAIT_OBJECT_0;
    DbgPrint("[FAULTLOG] installer: held=%d resumed=%d exited=%d (%s)\n", held, resumed,
             wait == WAIT_OBJECT_0, ok ? "PASS" : "FAIL");
    return ok;
}

int main(void)
{
    int installer = test_stuck_installer(); /* first: the installs end about 30 s in */
    int rpc = test_rpc_fault();

    DbgPrint("[FAULTLOG] done VERDICT=%s\n", installer && rpc ? "PASS" : "FAIL");
    return installer && rpc ? 0 : 1;
}
