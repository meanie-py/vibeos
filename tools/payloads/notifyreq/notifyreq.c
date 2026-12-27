/* notifyreq, first half: the control codes of \Device\WMIDataDevice (sdk/include/reactos/wmiioctl.h): each one
 * with a buffer of the right size and with one that is too small, what comes back in the status
 * block and in the output buffer, and a waiting notification request that is cancelled by its
 * thread, by another thread, by the end of its thread and by the end of its process.
 * Second half: requests waiting at the mount manager on two handles, in turn, and what becomes of
 * them when one handle is closed, and when two threads close both at once. */
#define WIN32_NO_STATUS
#include <windows.h>
#include <winternl.h>
#include <winioctl.h>
#include <stdio.h>
#undef WIN32_NO_STATUS
#include <ntstatus.h>
#include "../../../sdk/include/reactos/wmiioctl.h"

ULONG __cdecl DbgPrint(const char *f, ...);
NTSTATUS NTAPI NtCancelIoFile(HANDLE, PIO_STATUS_BLOCK);
static int bad;
#define SAY(...) do { char l_[256]; snprintf(l_, sizeof l_, "[NOTIFYREQ] " __VA_ARGS__); DbgPrint("%s", l_); fputs(l_, stdout); fflush(stdout); } while (0)

typedef struct { BYTE b[96]; } BUF;
static HANDLE dev;

static HANDLE open_device(ACCESS_MASK access)
{
    static WCHAR n[] = L"\\Device\\WMIDataDevice";
    UNICODE_STRING name = {sizeof n - 2, sizeof n, n};
    OBJECT_ATTRIBUTES oa = {.Length = sizeof oa, .ObjectName = &name, .Attributes = OBJ_CASE_INSENSITIVE};
    IO_STATUS_BLOCK io;
    HANDLE h = NULL;
    NTSTATUS s = NtOpenFile(&h, access, &oa, &io, FILE_SHARE_READ | FILE_SHARE_WRITE, 0);
    if (s) SAY("open %08x: %08lx\n", (UINT)access, (ULONG)s);
    return s ? NULL : h;
}

/* One request with its own event; the output buffer starts out as 0xaa and `*end` is one past the
 * last byte that changed. */
static NTSTATUS ask(HANDLE h, ULONG code, void *in, ULONG in_len, BUF *out, ULONG out_len, ULONG_PTR *info, int *end)
{
    HANDLE ev = CreateEventA(NULL, TRUE, FALSE, NULL);
    IO_STATUS_BLOCK io = {{(NTSTATUS)0x11111111}, 0x22222222};
    NTSTATUS s;
    int i;
    memset(out, 0xaa, sizeof *out);
    s = NtDeviceIoControlFile(h, ev, NULL, NULL, &io, code, in, in_len, out, out_len);
    if (s == STATUS_PENDING)
    {
        IO_STATUS_BLOCK c;
        if (WaitForSingleObject(ev, 200) == WAIT_TIMEOUT) { NtCancelIoFile(h, &c); WaitForSingleObject(ev, 5000); }
        s = io.Status;
    }
    *info = NT_ERROR(s) ? 0 : io.Information;
    for (i = sizeof *out; i && out->b[i - 1] == 0xaa; i--) ;
    *end = i;
    CloseHandle(ev);
    return s;
}

/* `want_info` is also the most the output buffer may change. */
static void check(const char *what, ULONG code, void *in, ULONG in_len, ULONG out_len, NTSTATUS want, ULONG_PTR want_info)
{
    BUF out;
    ULONG_PTR info;
    int end;
    NTSTATUS s = ask(dev, code, in, in_len, &out, out_len, &info, &end);
    int ok;
#ifdef ON_WINDOWS /* Windows 11's device no longer knows these */
    if (code == IOCTL_WMI_REGISTER_GUIDS || code == IOCTL_WMI_UNREGISTER_GUIDS || code == IOCTL_WMI_5a || code == IOCTL_WMI_SET_MARK)
        want = STATUS_INVALID_DEVICE_REQUEST, want_info = 0;
#endif
    ok = s == want && info == want_info && end <= (int)want_info;
    if (!ok) bad++;
    SAY("%06x in %2u out %2u %-26s %08x info %u changed %d %s\n", (UINT)code, (UINT)in_len, (UINT)out_len, what, (UINT)s, (UINT)info, end, ok ? "ok" : "BAD");
    if (!s && info == 24)
    {
        HANDLE got = *(HANDLE *)(out.b + (code == IOCTL_WMI_OPEN_GUID_FOR_EVENTS ? 8 : 0));
        NTSTATUS c = NtClose(got);
        if (c) { bad++; SAY("  the handle it returned: NtClose %08x BAD\n", (UINT)c); }
    }
}

/* ---- a waiting request ---- */
typedef struct { HANDLE ev; IO_STATUS_BLOCK io; BUF buf; } WAITING;

static NTSTATUS wait_for_events(HANDLE h, WAITING *w)
{
    memset(&w->buf, 0, sizeof w->buf);
    w->io.Status = 0x11111111;
    w->io.Information = 0;
    return NtDeviceIoControlFile(h, w->ev, NULL, NULL, &w->io, IOCTL_WMI_RECEIVE_NOTIFICATIONS, &w->buf, 24, &w->buf, 0x38);
}

static void cancelled(const char *what, WAITING *w, int n)
{
    int i, wrong = 0;
    for (i = 0; i < n; i++)
        if (WaitForSingleObject(w[i].ev, 5000) || w[i].io.Status != STATUS_CANCELLED) wrong++;
    if (wrong) bad++;
    SAY("%-40s %d of %d wrong %s\n", what, wrong, n, wrong ? "BAD" : "ok");
}

static WAITING left[4];
static DWORD WINAPI leaves_requests(void *p)
{
    int i;
    for (i = 0; i < 4; i++) if (wait_for_events(dev, &left[i]) != STATUS_PENDING) return 1;
    return 0;
}

static volatile LONG over, hits;
static WAITING ball;
static DWORD WINAPI canceller(void *p)
{
    int i, k;
    for (i = 0; !over; i++)
    {
        if (CancelIoEx(dev, (OVERLAPPED *)&ball.io)) hits++;
        for (k = i % 200; k; k--) YieldProcessor();
    }
    return 0;
}

/* ---- the mount manager ---- */
#define CHANGE_NOTIFY CTL_CODE('m', 8, METHOD_BUFFERED, FILE_READ_ACCESS) /* ddk/mountmgr.h */
#define EACH 8
typedef struct { HANDLE ev; IO_STATUS_BLOCK io; ULONG epic; } CHANGE;
static CHANGE changes[2][EACH];

static HANDLE open_mountmgr(void)
{
    static WCHAR n[] = L"\\Device\\MountPointManager";
    UNICODE_STRING name = {sizeof n - 2, sizeof n, n};
    OBJECT_ATTRIBUTES oa = {.Length = sizeof oa, .ObjectName = &name, .Attributes = OBJ_CASE_INSENSITIVE};
    IO_STATUS_BLOCK io;
    HANDLE h = NULL;
    NTSTATUS s = NtOpenFile(&h, FILE_READ_DATA | SYNCHRONIZE, &oa, &io, FILE_SHARE_READ | FILE_SHARE_WRITE, 0);
    if (s) SAY("open the mount manager: %08lx\n", (ULONG)s);
    return s ? NULL : h;
}

/* A request with another number than the current one is answered at once, with the current one. */
static NTSTATUS wait_for_change(HANDLE h, CHANGE *c)
{
    static ULONG epic;
    int tries;
    for (tries = 0; tries < 10; tries++)
    {
        NTSTATUS s;
        c->io.Status = 0x11111111;
        c->epic = epic;
        s = NtDeviceIoControlFile(h, c->ev, NULL, NULL, &c->io, CHANGE_NOTIFY, &c->epic, 4, &c->epic, 4);
        if (s != STATUS_SUCCESS) return s;
        epic = c->epic;
    }
    return STATUS_SUCCESS;
}

static int not_cancelled(CHANGE *c)
{
    int i, wrong = 0;
    for (i = 0; i < EACH; i++) wrong += WaitForSingleObject(c[i].ev, 5000) || c[i].io.Status != STATUS_CANCELLED;
    return wrong;
}

static volatile LONG round_no, closed;
static HANDLE second;
static DWORD WINAPI closer(void *p)
{
    LONG seen = 0;
    while (seen >= 0)
    {
        if (round_no == seen) { YieldProcessor(); continue; }
        seen = round_no;
        if (seen > 0) { NtClose(second); InterlockedExchange(&closed, seen); }
    }
    return 0;
}

static void mount_manager(void)
{
    HANDLE a = open_mountmgr(), b = open_mountmgr(), t;
    int i, j, wrong = 0;
    if (!a || !b) { bad++; return; }
    for (i = 0; i < 2; i++) for (j = 0; j < EACH; j++) changes[i][j].ev = CreateEventA(NULL, TRUE, FALSE, NULL);
    for (j = 0; j < EACH; j++)
    {
        NTSTATUS sa = wait_for_change(a, &changes[0][j]), sb = wait_for_change(b, &changes[1][j]);
        if (sa != STATUS_PENDING || sb != STATUS_PENDING) { bad++; SAY("mount manager, request %d: %08x %08x BAD\n", j, (UINT)sa, (UINT)sb); return; }
    }
    NtClose(a);
    wrong = not_cancelled(changes[0]);
    if (wrong) bad++;
    SAY("closed handle: its requests              %d of %d wrong %s\n", wrong, EACH, wrong ? "BAD" : "ok");
    for (j = wrong = 0; j < EACH; j++) wrong += WaitForSingleObject(changes[1][j].ev, 0) != WAIT_TIMEOUT;
    if (wrong) bad++;
    SAY("closed handle: the other one's go on     %d of %d wrong %s\n", wrong, EACH, wrong ? "BAD" : "ok");
    NtClose(b);
    wrong = not_cancelled(changes[1]);
    if (wrong) bad++;
    SAY("closed handle: then those                %d of %d wrong %s\n", wrong, EACH, wrong ? "BAD" : "ok");

    t = CreateThread(NULL, 0, closer, NULL, 0, NULL);
    for (i = 1, wrong = 0; i <= 3000 && !wrong; i++)
    {
        a = open_mountmgr(); second = open_mountmgr();
        for (j = 0; j < EACH; j++)
            wrong += (wait_for_change(a, &changes[0][j]) != STATUS_PENDING) + (wait_for_change(second, &changes[1][j]) != STATUS_PENDING);
        InterlockedExchange(&round_no, i);
        NtClose(a);
        while (closed != i) YieldProcessor();
        wrong += not_cancelled(changes[0]) + not_cancelled(changes[1]);
    }
    InterlockedExchange(&round_no, -1);
    WaitForSingleObject(t, INFINITE); CloseHandle(t);
    if (wrong) bad++;
    SAY("two handles closed at once               %d wrong in %d rounds %s\n", wrong, i - 1, wrong ? "BAD" : "ok");
}

int main(int argc, char **argv)
{
    static WCHAR good[] = L"\\WmiGuid\\01234567-89ab-cdef-0123-456789abcdef";
    static WCHAR prefix[] = L"\\WmiGoid\\01234567-89ab-cdef-0123-456789abcdef";
    UNICODE_STRING name = {sizeof good - 2, sizeof good, good}, wrong = {sizeof prefix - 2, sizeof prefix, prefix}, cut = {sizeof good - 4, sizeof good, good};
    OBJECT_ATTRIBUTES oa = {.Length = sizeof oa, .ObjectName = &name};
    SYSTEM_INFO si;
    OBJECT_ATTRIBUTES oa_wrong = {.Length = sizeof oa, .ObjectName = &wrong}, oa_cut = {.Length = sizeof oa, .ObjectName = &cut};
    struct { OBJECT_ATTRIBUTES *oa; ULONG u[5], pad; ULONG size, next, path, mof, guids, pad2, more[4]; } reg = {&oa};
    struct { OBJECT_ATTRIBUTES *oa; ACCESS_MASK access; ULONG u[2]; } ev = {&oa, 4};
    ULONG mark[16] = {0};
    BUF none = {{0}};
    WAITING w[8];
    HANDLE t, reader;
    DWORD r;
    int i, wrongs, by_other;

    dev = open_device(FILE_READ_DATA | FILE_WRITE_DATA | SYNCHRONIZE);
    if (!dev) { SAY("done VERDICT=FAIL\n"); return 1; }
    /* Its threads spin while they wait for each other: on one processor that takes hours. */
    GetSystemInfo(&si);
    if (si.dwNumberOfProcessors < 2) { SAY("needs two processors, run it with --smp 2\n"); SAY("done VERDICT=FAIL\n"); return 1; }
    if (argc > 1) /* the child: ends with requests waiting */
    {
        HANDLE up = OpenEventA(EVENT_MODIFY_STATE, FALSE, "notifyreq-up");
        for (i = 0; i < 4; i++) left[i].ev = CreateEventA(NULL, TRUE, FALSE, NULL);
        i = leaves_requests(NULL);
        SetEvent(up);
        if (i) return 1;
        Sleep(INFINITE);
    }

    reg.size = 24; reg.guids = 1;
    check("good", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 96, 0, 24);
    check("output just large enough", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 24, 0, 24);
    check("output too small", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 23, STATUS_UNSUCCESSFUL, 0);
    check("no output", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 0, STATUS_UNSUCCESSFUL, 0);
    check("input too small", IOCTL_WMI_REGISTER_GUIDS, &reg, 55, 96, STATUS_UNSUCCESSFUL, 0);
    check("no input", IOCTL_WMI_REGISTER_GUIDS, NULL, 0, 96, STATUS_UNSUCCESSFUL, 0);
    reg.size = 25;
    check("size past the input", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 96, STATUS_UNSUCCESSFUL, 0);
    reg.size = 24; reg.guids = 0;
    check("no GUID", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 96, STATUS_UNSUCCESSFUL, 0);
    reg.guids = 0x10001;
    check("too many GUIDs", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 96, STATUS_UNSUCCESSFUL, 0);
    reg.guids = 1; reg.oa = &oa_cut;
    check("name too short", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 96, STATUS_INVALID_PARAMETER, 0);
    reg.oa = &oa_wrong;
    check("another directory", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 96, STATUS_INVALID_PARAMETER, 0);
    reg.oa = NULL;
    check("no attributes", IOCTL_WMI_REGISTER_GUIDS, &reg, 56, 96, STATUS_ACCESS_VIOLATION, 0);

    check("good", IOCTL_WMI_OPEN_GUID_FOR_EVENTS, &ev, 24, 24, 0, 24);
    check("input too small", IOCTL_WMI_OPEN_GUID_FOR_EVENTS, &ev, 23, 24, STATUS_UNSUCCESSFUL, 0);
    check("output too small", IOCTL_WMI_OPEN_GUID_FOR_EVENTS, &ev, 24, 23, STATUS_UNSUCCESSFUL, 0);
    check("output too large", IOCTL_WMI_OPEN_GUID_FOR_EVENTS, &ev, 24, 25, STATUS_UNSUCCESSFUL, 0);

    check("good", IOCTL_WMI_UNREGISTER_GUIDS, &none, 32, 96, 0, 0);
    check("does nothing", IOCTL_WMI_5a, &none, 32, 96, 0, 0);
    check("good", IOCTL_WMI_SET_MARK, mark, 8, 96, 0, 0);
    check("input too small", IOCTL_WMI_SET_MARK, mark, 3, 96, STATUS_UNSUCCESSFUL, 0);
#ifndef ON_WINDOWS /* does nothing here yet; there it would write into the system's log */
    check("good", IOCTL_WMI_TRACE_EVENT, &none, 0x30, 0, 0, 0);
    check("input too small", IOCTL_WMI_TRACE_EVENT, &none, 0x2f, 0, STATUS_INVALID_DEVICE_REQUEST, 0);
    check("good", IOCTL_WMI_TRACE_USER_MESSAGE, &none, 0x30, 0, 0, 0);
    check("input too small", IOCTL_WMI_TRACE_USER_MESSAGE, &none, 0x2f, 0, STATUS_INVALID_DEVICE_REQUEST, 0);
#endif
    check("not a code", CTL_CODE(FILE_DEVICE_UNKNOWN, 0x7ff, METHOD_BUFFERED, FILE_ANY_ACCESS), &none, 32, 96, STATUS_INVALID_DEVICE_REQUEST, 0);
    check("input too small", IOCTL_WMI_RECEIVE_NOTIFICATIONS, &none, 15, 0x38, STATUS_INVALID_DEVICE_REQUEST, 0);
    check("output too small", IOCTL_WMI_RECEIVE_NOTIFICATIONS, &none, 24, 0x37, STATUS_INVALID_DEVICE_REQUEST, 0);
    check("cancelled after 200 ms", IOCTL_WMI_RECEIVE_NOTIFICATIONS, &none, 24, 0x38, STATUS_CANCELLED, 0);

    reader = open_device(FILE_READ_DATA | SYNCHRONIZE);
    if (reader)
    {
        BUF out; ULONG_PTR info; int end;
        NTSTATUS s = ask(reader, IOCTL_WMI_RECEIVE_NOTIFICATIONS, &none, 24, &out, 0x38, &info, &end);
        if (s != STATUS_ACCESS_DENIED) bad++;
        SAY("a handle without write access: %08x %s\n", (UINT)s, s == STATUS_ACCESS_DENIED ? "ok" : "BAD");
        NtClose(reader);
    }

    for (i = wrongs = 0; i < 8; i++) { w[i].ev = CreateEventA(NULL, TRUE, FALSE, NULL); wrongs += wait_for_events(dev, &w[i]) != STATUS_PENDING; }
    if (wrongs) { bad++; SAY("%d of 8 requests did not wait (%08x) BAD\n", wrongs, (UINT)w[0].io.Status); }
    else
    {
        IO_STATUS_BLOCK c;
        NtCancelIoFile(dev, &c);
        cancelled("cancelled by their thread", w, 8);

        {
            STARTUPINFOA si = {sizeof si};
            PROCESS_INFORMATION pi;
            char self[MAX_PATH + 8];
            HANDLE up = CreateEventA(NULL, FALSE, FALSE, "notifyreq-up");
            GetModuleFileNameA(NULL, self + 1, MAX_PATH); self[0] = '"'; strcat(self, "\" child");
            for (i = wrongs = 0; i < 20; i++)
            {
                if (!CreateProcessA(NULL, self, NULL, NULL, FALSE, DETACHED_PROCESS, NULL, NULL, &si, &pi)) { wrongs++; continue; }
                if (WaitForSingleObject(up, 30000)) { wrongs++; SAY("child %d made no requests\n", i); }
                TerminateProcess(pi.hProcess, 7);
                if (WaitForSingleObject(pi.hProcess, 30000)) { wrongs++; SAY("child %d did not end\n", i); }
                else if (!GetExitCodeProcess(pi.hProcess, &r) || r != 7) { wrongs++; SAY("child %d ended with %08x\n", i, (UINT)r); }
                CloseHandle(pi.hThread); CloseHandle(pi.hProcess);
                if (wrongs) break;
            }
            if (wrongs) bad++;
            SAY("ended with their process                 %d of 20 wrong %s\n", wrongs, wrongs ? "BAD" : "ok");
        }

        for (i = 0; i < 4; i++) left[i].ev = CreateEventA(NULL, TRUE, FALSE, NULL);
        t = CreateThread(NULL, 0, leaves_requests, NULL, 0, NULL);
        WaitForSingleObject(t, INFINITE); GetExitCodeThread(t, &r); CloseHandle(t);
        if (r) { bad++; SAY("the thread's requests did not wait BAD\n"); }
        cancelled("cancelled by the end of their thread", left, 4);

        /* Another thread cancels while the request is being made. */
        ball.ev = CreateEventA(NULL, TRUE, FALSE, NULL);
        t = CreateThread(NULL, 0, canceller, NULL, 0, NULL);
        for (i = wrongs = by_other = 0; i < 20000; i++)
        {
            NTSTATUS s = wait_for_events(dev, &ball);
            int k;
            if (s == STATUS_CANCELLED) { by_other++; continue; }
            if (s != STATUS_PENDING) { wrongs++; continue; }
            for (k = i % 400; k; k--) YieldProcessor();
            if (WaitForSingleObject(ball.ev, 0) == 0) by_other++;
            else NtCancelIoFile(dev, &c);
            if (WaitForSingleObject(ball.ev, 5000) || ball.io.Status != STATUS_CANCELLED) wrongs++;
        }
        over = 1;
        WaitForSingleObject(t, INFINITE); CloseHandle(t);
        if (wrongs) bad++;
        SAY("cancelled by two threads at once         %d of 20000 wrong, %d by the other thread (%d) %s\n", wrongs, by_other, (int)hits, wrongs ? "BAD" : "ok");
    }
    NtClose(dev);
    mount_manager();
    SAY("done VERDICT=%s\n", bad ? "FAIL" : "PASS");
    return bad;
}
