/* pipeeof -- does a blocked ReadFile on an anonymous pipe see EOF (ERROR_BROKEN_PIPE) once
 * the last write handle is gone? Windows: yes, as soon as the last write handle closes.
 *
 * tools/payloads/vamods hung on i386 (2026-12-21): it spawned `cmd.exe /c dir` with stdout and
 * stderr on an inheritable CreatePipe write end (STARTF_USESTDHANDLES, CREATE_NO_WINDOW),
 * closed its own write end, and ReadFile never returned although cmd.exe had exited.
 *
 * Each case reads on a worker thread (so a missing EOF is a timeout, not a hang) and, after
 * the writer side should be gone, takes a SystemHandleInformation census of the write end's
 * FILE_OBJECT: a surviving handle names the process that keeps the pipe open; none left
 * means npfs did not complete the read on the last close.
 *   nochild   CreatePipe, close the write end, then ReadFile
 *   pending   ReadFile pending first, then close the write end
 *   nowindow  child cmd.exe /c exit, CREATE_NO_WINDOW        (the vamods case)
 *   noflags   the same with no creation flags
 *   detached  the same with DETACHED_PROCESS
 *   dir0      child cmd.exe /c dir C:\ in C:\ (output!), CREATE_NO_WINDOW, default pipe size
 *   dir64k    the same on a 64 KiB pipe
 *   dir8k     the same, reading into an 8 KiB buffer the way vamods' first run() did: once
 *             the buffer is full the loop issues zero-length reads
 *   zero      a zero-length ReadFile, with data buffered and the writer still open, then
 *             with the writer gone
 */
#include <windows.h>
#include <winternl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[PIPEEOF] " __VA_ARGS__)

typedef struct {
    USHORT UniqueProcessId, CreatorBackTraceIndex;
    UCHAR ObjectTypeIndex, HandleAttributes;
    USHORT HandleValue;
    PVOID Object;
    ULONG GrantedAccess;
} HANDLE_ENTRY;
typedef struct { ULONG NumberOfHandles; HANDLE_ENTRY Handles[1]; } HANDLE_INFO;

static HANDLE_INFO *snapshot(void)
{
    ULONG size = 1 << 20;
    for (;;) {
        HANDLE_INFO *hi = VirtualAlloc(NULL, size, MEM_COMMIT, PAGE_READWRITE);
        ULONG need = 0;
        NTSTATUS st = NtQuerySystemInformation((SYSTEM_INFORMATION_CLASS)16, hi, size, &need);
        if (st >= 0) return hi;
        VirtualFree(hi, 0, MEM_RELEASE);
        if (st != (NTSTATUS)0xC0000004 /* STATUS_INFO_LENGTH_MISMATCH */ || size >= (64u << 20)) {
            SAY("SystemHandleInformation failed %08lx\n", (ULONG)st);
            return NULL;
        }
        size *= 2;
    }
}

/* The FILE_OBJECT behind one of our own handles. */
static PVOID object_of(HANDLE h)
{
    HANDLE_INFO *hi = snapshot();
    PVOID o = NULL;
    if (!hi) return NULL;
    for (ULONG i = 0; i < hi->NumberOfHandles; i++)
        if (hi->Handles[i].UniqueProcessId == (USHORT)GetCurrentProcessId() &&
            hi->Handles[i].HandleValue == (USHORT)(ULONG_PTR)h)
            o = hi->Handles[i].Object;
    VirtualFree(hi, 0, MEM_RELEASE);
    return o;
}

/* Every process that still has a handle to `obj`. Returns how many. */
static int census(const char *tag, PVOID obj)
{
    HANDLE_INFO *hi = snapshot();
    int n = 0;
    if (!hi || !obj) return -1;
    for (ULONG i = 0; i < hi->NumberOfHandles; i++)
        if (hi->Handles[i].Object == obj) {
            n++;
            SAY("%s: write end still open in pid %u handle %x access %08lx\n", tag,
                hi->Handles[i].UniqueProcessId, hi->Handles[i].HandleValue,
                hi->Handles[i].GrantedAccess);
        }
    VirtualFree(hi, 0, MEM_RELEASE);
    return n;
}

typedef struct { HANDLE r; DWORD err; DWORD bytes; DWORD cap; } READER;
static char g_buf[8192];
static DWORD WINAPI reader(void *p)
{
    READER *rd = p;
    DWORD n;
    if (rd->cap) { /* vamods' first loop: fill a fixed buffer; at the end ask for 0 bytes */
        while (ReadFile(rd->r, g_buf + rd->bytes, rd->cap - rd->bytes, &n, NULL) && n)
            rd->bytes += n;
    } else {
        while (ReadFile(rd->r, g_buf, 512, &n, NULL) && n) rd->bytes += n;
    }
    rd->err = GetLastError();
    return 0;
}

static int g_fail, g_cases;
static void verdict(const char *tag, READER *rd, HANDLE th, PVOID wobj)
{
    DWORD w = WaitForSingleObject(th, 10000);
    int ok = w == WAIT_OBJECT_0 && rd->err == ERROR_BROKEN_PIPE;
    g_cases++;
    if (w != WAIT_OBJECT_0) {
        int left = census(tag, wobj);
        SAY("%s: NO EOF after 10 s (%lu bytes read); %d write handle(s) left\n", tag, rd->bytes, left);
        /* unblock the reader so the next case starts clean */
        CancelSynchronousIo(th);
        WaitForSingleObject(th, 2000);
    } else {
        SAY("%s: read ended, error %lu, %lu bytes\n", tag, rd->err, rd->bytes);
    }
    if (!ok) g_fail++;
    SAY("%s %s\n", tag, ok ? "PASS" : "FAIL");
    CloseHandle(th);
}

static void nochild(int pending)
{
    const char *tag = pending ? "pending" : "nochild";
    SECURITY_ATTRIBUTES sa = { sizeof(sa), NULL, TRUE };
    HANDLE r, w;
    READER rd = { 0 };
    HANDLE th;
    PVOID wobj;
    CreatePipe(&r, &w, &sa, 0);
    wobj = object_of(w);
    rd.r = r;
    if (pending) {
        th = CreateThread(NULL, 0, reader, &rd, 0, NULL);
        Sleep(500);
        CloseHandle(w);
    } else {
        CloseHandle(w);
        th = CreateThread(NULL, 0, reader, &rd, 0, NULL);
    }
    verdict(tag, &rd, th, wobj);
    CloseHandle(r);
}

static void child_ex(const char *tag, DWORD flags, const char *cmd, DWORD size, const char *cwd,
                     DWORD cap)
{
    SECURITY_ATTRIBUTES sa = { sizeof(sa), NULL, TRUE };
    STARTUPINFOA si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    char line[128];
    HANDLE r, w, th;
    READER rd = { 0 };
    PVOID wobj;
    lstrcpynA(line, cmd, sizeof(line));
    CreatePipe(&r, &w, &sa, size);
    SetHandleInformation(r, HANDLE_FLAG_INHERIT, 0);
    wobj = object_of(w);
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdInput = NULL;
    si.hStdOutput = si.hStdError = w;
    if (!CreateProcessA(NULL, line, NULL, NULL, TRUE, flags, NULL, cwd, &si, &pi)) {
        SAY("%s: CreateProcess %lu\n", tag, GetLastError());
        g_fail++;
        g_cases++;
        return;
    }
    CloseHandle(w);
    rd.r = r;
    rd.cap = cap;
    th = CreateThread(NULL, 0, reader, &rd, 0, NULL);
    if (WaitForSingleObject(pi.hProcess, 20000) != WAIT_OBJECT_0) SAY("%s: child did not exit\n", tag);
    else SAY("%s: child pid %lu exited\n", tag, pi.dwProcessId);
    verdict(tag, &rd, th, wobj);
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
    CloseHandle(r);
}

static void child(const char *tag, DWORD flags)
{
    child_ex(tag, flags, "cmd.exe /c exit 0", 65536, NULL, 0);
}

/* A zero-length read must complete at once: with data buffered, and with the writer gone. */
static void zero(void)
{
    HANDLE r, w;
    DWORD n;
    READER rd = { 0 };
    HANDLE th;
    char c = 'x';
    CreatePipe(&r, &w, NULL, 0);
    WriteFile(w, &c, 1, &n, NULL);
    rd.r = r;
    rd.cap = 1; /* one read of 1 byte, then reads of 0 bytes */
    th = CreateThread(NULL, 0, reader, &rd, 0, NULL);
    if (WaitForSingleObject(th, 3000) != WAIT_OBJECT_0) {
        SAY("zero: a 0-byte ReadFile with the writer open blocked (after %lu bytes)\n", rd.bytes);
        CloseHandle(w);
        w = NULL;
    }
    verdict("zero-open", &rd, th, NULL);
    /* the writer is closed now (or the case above closed it): EOF must follow */
    if (w) CloseHandle(w);
    rd.bytes = 0;
    rd.err = 0;
    th = CreateThread(NULL, 0, reader, &rd, 0, NULL);
    verdict("zero-closed", &rd, th, NULL);
    CloseHandle(r);
}

int main(void)
{
    SAY("start (pid %lu)\n", GetCurrentProcessId());
    nochild(0);
    nochild(1);
    child("nowindow", CREATE_NO_WINDOW);
    child("noflags", 0);
    child("detached", DETACHED_PROCESS);
    child_ex("dir0", CREATE_NO_WINDOW, "cmd.exe /c dir C:\\", 0, "C:\\", 0);
    child_ex("dir64k", CREATE_NO_WINDOW, "cmd.exe /c dir C:\\", 65536, "C:\\", 0);
    child_ex("dir8k", CREATE_NO_WINDOW, "cmd.exe /c dir C:\\", 65536, "C:\\", sizeof(g_buf) - 1);
    zero();
    SAY("done %s (%d/%d)\n", g_fail ? "FAIL" : "PASS", g_cases - g_fail, g_cases);
    return g_fail != 0;
}
