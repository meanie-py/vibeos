/* pipeattr.c: named-pipe process/session attributes, to diff against winref.
 * The probe (P) creates a pipe instance and asks, at each state (listening, connected,
 * disconnected), what GetNamedPipe{Server,Client}{ProcessId,SessionId} report on the server
 * handle, then the same from a client child (C) on its handle, which it writes back through
 * the pipe. Ids print as P / C / other, sessions as same / other, failures as err=<n>. The
 * raw FSCTLs follow, for the attribute-name matching rules the wrappers hide.
 * Usage: pipeattr.exe (probe). Internal: `pipeattr.exe client <pipe> <P pid>`.
 */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef BOOL (WINAPI *IdQuery_t)(HANDLE, PULONG);
typedef LONG (NTAPI *NtFsControlFile_t)(HANDLE, HANDLE, PVOID, PVOID, PIO_STATUS_BLOCK, ULONG,
                                        PVOID, ULONG, PVOID, ULONG);

static const char *names[4] = { "ServerProcessId", "ClientProcessId", "ServerSessionId",
                                "ClientSessionId" };

/* GetNamedPipe<names[i]>: looked up at run time, so a missing export prints instead of
 * failing to load. */
static void report(char *out, size_t cch, HANDLE h, DWORD ppid, DWORD cpid)
{
    char fn[64];
    DWORD session = 0;
    ProcessIdToSessionId(GetCurrentProcessId(), &session);
    out[0] = 0;
    for (int i = 0; i < 4; i++) {
        size_t used = strlen(out);
        _snprintf(fn, sizeof(fn), "GetNamedPipe%s", names[i]);
        IdQuery_t q = (IdQuery_t)GetProcAddress(GetModuleHandleW(L"kernel32.dll"), fn);
        ULONG v = 0xDEADBEEF;
        char val[32];
        if (!q)
            strcpy(val, "missing");
        else if (!q(h, &v))
            _snprintf(val, sizeof(val), "err=%lu", GetLastError());
        else if (i < 2)
            strcpy(val, v == ppid ? "P" : v == cpid ? "C" : "other");
        else
            strcpy(val, v == session ? "same" : "other");
        _snprintf(out + used, cch - used, " %s=%s", names[i], val);
    }
    out[cch - 1] = 0;
}

static void raw(HANDLE h)
{
    NtFsControlFile_t fsctl = (NtFsControlFile_t)GetProcAddress(GetModuleHandleW(L"ntdll.dll"),
                                                                "NtFsControlFile");
    static const struct { ULONG code; const char *label; const char *in; ULONG len; ULONG out; } c[] = {
        { 0x110028, "pipe ServerProcessId\\0", "ServerProcessId", 16, 4 },
        { 0x110028, "pipe ServerProcessId", "ServerProcessId", 15, 4 },
        { 0x110028, "pipe ServerSessionId\\0", "ServerSessionId", 16, 4 },
        { 0x110028, "pipe Server", "Server", 6, 4 },
        { 0x110028, "pipe ClientProcessId\\0", "ClientProcessId", 16, 4 },
        { 0x110028, "pipe Bogus\\0", "Bogus", 6, 4 },
        { 0x110028, "pipe ServerProcessId\\0 out=2", "ServerProcessId", 16, 2 },
        { 0x110028, "pipe ServerProcessId\\0 out=8", "ServerProcessId", 16, 8 },
        { 0x110030, "connection ServerProcessId\\0", "ServerProcessId", 16, 4 },
    };
    for (size_t i = 0; i < sizeof(c) / sizeof(c[0]); i++) {
        IO_STATUS_BLOCK io = { 0 };
        BYTE buf[8];
        memset(buf, 0xCC, sizeof(buf));
        LONG st = fsctl ? fsctl(h, NULL, NULL, NULL, &io, c[i].code, (PVOID)c[i].in, c[i].len,
                                buf, c[i].out)
                        : -1;
        printf("  raw %-30s status=0x%08lx info=%lu\n", c[i].label, (unsigned long)st,
               st >= 0 ? (unsigned long)io.Information : 0UL);
    }
}

static int client(wchar_t *pipe, DWORD ppid)
{
    char out[256];
    if (!WaitNamedPipeW(pipe, 10000))
        return 2;
    HANDLE h = CreateFileW(pipe, GENERIC_READ | GENERIC_WRITE, 0, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE)
        return 3;
    report(out, sizeof(out), h, ppid, GetCurrentProcessId());
    DWORD n;
    WriteFile(h, out, (DWORD)strlen(out) + 1, &n, NULL);
    /* Hold the connection until the server has asked its questions. */
    ReadFile(h, out, 1, &n, NULL);
    CloseHandle(h);
    return 0;
}

int wmain(int argc, wchar_t **argv)
{
    if (argc >= 4 && !wcscmp(argv[1], L"client"))
        return client(argv[2], wcstoul(argv[3], NULL, 10));

    DWORD ppid = GetCurrentProcessId(), cpid = 0;
    wchar_t pipe[64], cmd[MAX_PATH + 128], self[MAX_PATH];
    char out[256];
    _snwprintf(pipe, 64, L"\\\\.\\pipe\\pipeattr-%lu", (unsigned long)ppid);
    pipe[63] = 0;
    HANDLE s = CreateNamedPipeW(pipe, PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE | PIPE_WAIT, 1, 512,
                                512, 0, NULL);
    if (s == INVALID_HANDLE_VALUE) {
        printf("CreateNamedPipe err=%lu\n", GetLastError());
        return 1;
    }
    report(out, sizeof(out), s, ppid, cpid);
    printf("server, listening:%s\n", out);
    raw(s);

    GetModuleFileNameW(NULL, self, MAX_PATH);
    _snwprintf(cmd, sizeof(cmd) / sizeof(cmd[0]), L"\"%ls\" client %ls %lu", self, pipe,
               (unsigned long)ppid);
    cmd[sizeof(cmd) / sizeof(cmd[0]) - 1] = 0;
    STARTUPINFOW si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    if (!CreateProcessW(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        printf("CreateProcess err=%lu\n", GetLastError());
        return 1;
    }
    cpid = pi.dwProcessId;
    if (!ConnectNamedPipe(s, NULL) && GetLastError() != ERROR_PIPE_CONNECTED)
        printf("ConnectNamedPipe err=%lu\n", GetLastError());
    report(out, sizeof(out), s, ppid, cpid);
    printf("server, connected:%s\n", out);
    raw(s);
    char theirs[256] = { 0 };
    DWORD n = 0;
    if (ReadFile(s, theirs, sizeof(theirs) - 1, &n, NULL)) {
        /* The child said P / C relative to its own pid, which is C here. */
        printf("client, connected:%s\n", theirs);
    } else {
        printf("client report err=%lu\n", GetLastError());
    }
    WriteFile(s, "x", 1, &n, NULL);
    WaitForSingleObject(pi.hProcess, 10000);
    DWORD code = 0;
    GetExitCodeProcess(pi.hProcess, &code);
    if (code)
        printf("client exit=%lu\n", code);
    DisconnectNamedPipe(s);
    report(out, sizeof(out), s, ppid, cpid);
    printf("server, disconnected:%s\n", out);
    CloseHandle(s);
    printf("pipeattr done\n");
    return 0;
}
