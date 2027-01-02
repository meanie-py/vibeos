/* What closing a socket gives back: its handles and memory, its port, and for a listening socket the
 * connections that come after it. A connection that was accepted, and a socket that another process has as
 * well, go on. Runs on Windows 11 too. */
#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *, ...);
static int failures, still_open;

static void say(const char *what, const char *f, va_list a)
{
    char b[400];
    vsnprintf(b, sizeof b, f, a);
    DbgPrint("[SOCKCLOSE] %s%s\n", what, b);
    printf("[SOCKCLOSE] %s%s\n", what, b);
    fflush(stdout);
}
static void note(const char *f, ...) { va_list a; va_start(a, f); say("note ", f, a); va_end(a); }
static void check(int ok, const char *f, ...)
{
    va_list a;
    if (!ok) failures++;
    va_start(a, f); say(ok ? "ok   " : "FAIL ", f, a); va_end(a);
}

/* What Windows 11 does and we don't yet: the roadmap has each of these. */
static void known(int ok, const char *f, ...)
{
    va_list a;
    if (!ok) still_open++;
    va_start(a, f); say(ok ? "ok   " : "OPEN ", f, a); va_end(a);
}

/* Nonpaged pool in use, in KB. Asked of ntdll, since GetPerformanceInfo fails in our 32-bit programs (roadmap). */
static long pool(void)
{
    LONG (WINAPI *query)(ULONG, void *, ULONG, ULONG *) =
        (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtQuerySystemInformation");
    ULONG info[312 / sizeof(ULONG)], size = 0; /* SYSTEM_PERFORMANCE_INFORMATION; NonPagedPoolPages is at 116 */
    LONG status = query(2, info, sizeof info, &size);
    return status >= 0 ? (long)(info[116 / sizeof(ULONG)] * 4) : -1;
}
static DWORD handles(void) { DWORD n = 0; GetProcessHandleCount(GetCurrentProcess(), &n); return n; }

static struct sockaddr_in local(int port)
{
    struct sockaddr_in a = { 0 };
    a.sin_family = AF_INET; a.sin_addr.s_addr = htonl(INADDR_LOOPBACK); a.sin_port = htons(port);
    return a;
}
static int port_of(SOCKET s) { struct sockaddr_in a; int l = sizeof a; return getsockname(s, (void *)&a, &l) ? 0 : ntohs(a.sin_port); }
/* Whether something arrives within 15 seconds. SO_RCVTIMEO has no effect in our 32-bit programs (roadmap), so select. */
static int comes(SOCKET s)
{
    fd_set r;
    struct timeval t = { 15, 0 };
    int n;
    FD_ZERO(&r); FD_SET(s, &r);
    n = select(0, &r, NULL, NULL, &t);
    if (!n) WSASetLastError(WSAETIMEDOUT);
    return n > 0;
}
static int take(SOCKET s, char *b, int size) { return comes(s) ? recv(s, b, size, 0) : -1; }
/* Bound to `port`; *error is 0 or why not. */
static SOCKET bound(int type, int port, int *error)
{
    SOCKET s = socket(AF_INET, type, 0);
    struct sockaddr_in a = local(port);
    *error = bind(s, (void *)&a, sizeof a) ? WSAGetLastError() : 0;
    return s;
}
static SOCKET listening(int *port)
{
    int e;
    SOCKET s = bound(SOCK_STREAM, *port, &e);
    if (!e && listen(s, 5)) e = WSAGetLastError();
    if (e) { note("listening on port %d: error %d", *port, e); closesocket(s); return INVALID_SOCKET; }
    *port = port_of(s);
    return s;
}
static SOCKET reach(int port, int *error)
{
    SOCKET s = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in a = local(port);
    *error = connect(s, (void *)&a, sizeof a) ? WSAGetLastError() : 0;
    return s;
}

enum { ROUNDS = 1000 };
/* 1: many sockets, one after the other. */
static void many(const char *name, int type, int listens)
{
    int k, e, tries, wrong = 0;
    long grown = 0, before;
    DWORD first, last;

    for (k = 0; k < 20; k++) closesocket(bound(type, 0, &e));
    first = handles();
    for (tries = 0; tries < 3; tries++) /* the rest of the system uses pool as well */
    {
        Sleep(500); before = pool();
        for (k = 0; k < ROUNDS; k++)
        {
            SOCKET s = bound(type, 0, &e);
            if (e || (listens && listen(s, 5)) || closesocket(s)) wrong++;
        }
        Sleep(500); grown = pool() - before;
        if (grown < 10 * ROUNDS) break;
    }
    last = handles();
    check(!wrong, "%s: %d sockets bound and closed, %d wrong", name, ROUNDS, wrong);
    check(last <= first + 10, "%s: handles %lu before, %lu after", name, first, last);
    check(before > 0 && grown < 10 * ROUNDS, "%s: %ld KB more nonpaged pool for %d sockets", name, grown, ROUNDS);
}

/* 2: the port is free at once. */
static void port_again(const char *name, int type)
{
    int k, e, e2, wrong = 0, last = 0;
    SOCKET s = bound(type, 0, &e), t;
    int port = port_of(s);

    t = bound(type, port, &e2); closesocket(t);
    known(e2 == WSAEADDRINUSE, "%s: a second socket on the same port while the first is open: error %d", name, e2);
    closesocket(s);
    for (k = 0; k < 200; k++)
    {
        s = bound(type, port, &e);
        if (e) { wrong++; last = e; }
        closesocket(s);
    }
    check(!wrong, "%s: port bound again right after closing, 200 times: %d wrong, last error %d", name, wrong, last);
}

static int talks(SOCKET a, SOCKET b)
{
    char c[4] = "";
    return send(a, "one", 3, 0) == 3 && take(b, c, 3) == 3 && !memcmp(c, "one", 3)
        && send(b, "two", 3, 0) == 3 && take(a, c, 3) == 3 && !memcmp(c, "two", 3);
}

/* 3: a closed listener takes no more connections, the one it accepted stays. */
static void listener(void)
{
    int port = 0, e, e2, n;
    char c;
    SOCKET l = listening(&port), a = reach(port, &e), b = accept(l, NULL, NULL), waiting, again, x;

    check(!e && talks(a, b), "listener: an accepted connection works");
    waiting = reach(port, &e); /* not accepted */
    closesocket(l);
    x = reach(port, &e2);
    check(e2 == WSAECONNREFUSED, "listener: connecting after it is closed: error %d", e2);
    closesocket(x);
    check(talks(a, b), "listener: the accepted connection goes on after it is closed");
    n = take(waiting, &c, 1);
    check(!e && n == SOCKET_ERROR && WSAGetLastError() == WSAECONNRESET, "listener: a connection it never accepted ends: %d, error %d", n, n < 0 ? WSAGetLastError() : 0);
    closesocket(waiting);
    closesocket(a); closesocket(b);

    /* The same port again, with no connection of the old listener left. */
    port = 0; l = listening(&port); closesocket(l);
    again = listening(&port);
    check(again != INVALID_SOCKET, "listener: the port listens again right after closing");
    a = reach(port, &e); b = accept(again, NULL, NULL);
    check(!e && talks(a, b), "listener: the second one takes connections");
    closesocket(a); closesocket(b); closesocket(again);
}

/* 4: the other process. It says when it has the socket, waits until this one has closed its own, and answers. */
static int other(char **v)
{
    HANDLE ready = (HANDLE)(ULONG_PTR)_strtoui64(v[3], NULL, 16);
    int stream = !strcmp(v[4], "stream");
    SOCKET s, c;
    char b[16];
    struct sockaddr_in from;
    int l = sizeof from, n;

    if (!strcmp(v[1], "inherited")) s = (SOCKET)_strtoui64(v[2], NULL, 16);
    else
    {
        WSAPROTOCOL_INFOW info;
        unsigned i, x;
        for (i = 0; i < sizeof info; i++) { sscanf(v[2] + 2 * i, "%2x", &x); ((unsigned char *)&info)[i] = x; }
        s = WSASocketW(FROM_PROTOCOL_INFO, FROM_PROTOCOL_INFO, FROM_PROTOCOL_INFO, &info, 0, 0);
        if (s == INVALID_SOCKET) return 10;
    }
    if (!port_of(s)) return 11;
    SetEvent(ready);
    if (stream)
    {
        if ((c = accept(s, NULL, NULL)) == INVALID_SOCKET) return 12;
        if ((n = take(c, b, sizeof b)) <= 0 || send(c, b, n, 0) != n) return 13;
        take(c, b, sizeof b); /* until the other end closes */
        closesocket(c);
    }
    else
    {
        if (!comes(s) || (n = recvfrom(s, b, sizeof b, 0, (void *)&from, &l)) <= 0) return 14;
        if (sendto(s, b, n, 0, (void *)&from, l) != n) return 15;
    }
    return closesocket(s) ? WSAGetLastError() : 0;
}
static void shared(int inherited, int type)
{
    static char line[4096];
    const char *name = type == SOCK_STREAM ? "stream" : "datagram", *how = inherited ? "inherited" : "duplicated";
    SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE };
    HANDLE ready = CreateEventA(&sa, TRUE, FALSE, NULL), wait[2];
    STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi;
    struct sockaddr_in to;
    char me[MAX_PATH], b[8] = "";
    DWORD code = 99;
    int e, n = -1, port, k;
    SOCKET s = bound(type, 0, &e), c;

    port = port_of(s); to = local(port);
    if (type == SOCK_STREAM) listen(s, 5);
    GetModuleFileNameA(NULL, me, sizeof me);
    k = sprintf(line, "\"%s\" %s ", me, how);
    if (inherited)
    {
        SetHandleInformation((HANDLE)s, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
        k += sprintf(line + k, "%llx", (unsigned long long)s);
        sprintf(line + k, " %llx %s", (unsigned long long)(ULONG_PTR)ready, name);
        e = !CreateProcessA(me, line, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi);
    }
    else
    {
        /* Duplicating needs the process's id, so what it says goes through shared memory. */
        HANDLE map = CreateFileMappingA(INVALID_HANDLE_VALUE, &sa, PAGE_READWRITE, 0, 4096, NULL);
        char *view = MapViewOfFile(map, FILE_MAP_WRITE, 0, 0, 0);
        WSAPROTOCOL_INFOW info;
        unsigned i;
        sprintf(line + k, "@%llx %llx %s", (unsigned long long)(ULONG_PTR)map, (unsigned long long)(ULONG_PTR)ready, name);
        e = !CreateProcessA(me, line, NULL, NULL, TRUE, CREATE_SUSPENDED, NULL, NULL, &si, &pi);
        if (!e && (e = WSADuplicateSocketW(s, pi.dwProcessId, &info))) { note("WSADuplicateSocket: %d", WSAGetLastError()); TerminateProcess(pi.hProcess, 98); }
        for (i = 0; i < sizeof info; i++) sprintf(view + 2 * i, "%02x", ((unsigned char *)&info)[i]);
        if (!e) ResumeThread(pi.hThread);
        UnmapViewOfFile(view); CloseHandle(map);
    }
    if (e) { check(0, "%s %s: the other process doesn't start", how, name); closesocket(s); return; }
    wait[0] = ready; wait[1] = pi.hProcess;
    if (WaitForMultipleObjects(2, wait, FALSE, 30000) != 0) note("%s %s: the other process doesn't get that far", how, name);
    closesocket(s);

    if (type == SOCK_STREAM)
    {
        c = reach(port, &e);
        if (!e && send(c, "three", 5, 0) == 5) n = take(c, b, 5);
    }
    else
    {
        c = bound(type, 0, &e);
        sendto(c, "three", 5, 0, (void *)&to, sizeof to);
        n = take(c, b, 5);
    }
    if (n < 0) e = WSAGetLastError();
    (inherited ? known : check)(n == 5 && !strcmp(b, "three"), "%s %s: the other process answers after this one closed it: %d, error %d", how, name, n, n < 0 ? e : 0);
    closesocket(c);
    if (WaitForSingleObject(pi.hProcess, 30000)) TerminateProcess(pi.hProcess, 97);
    GetExitCodeProcess(pi.hProcess, &code);
    (inherited || type == SOCK_STREAM ? known : check)(!code, "%s %s: the other process ends with %lu", how, name, code);
    c = bound(type, port, &e);
    if (type == SOCK_STREAM) note("%s %s: the port after both have closed: error %d", how, name, e);
    else check(!e, "%s %s: the port is free after both have closed: error %d", how, name, e);
    closesocket(c);
    CloseHandle(pi.hProcess); CloseHandle(pi.hThread); CloseHandle(ready);
}

/* 5: closing twice, and under a request that waits. */
typedef struct { SOCKET s; int accepts, result, error; } WAITING;
static DWORD WINAPI waits(void *p)
{
    WAITING *w = p;
    char c;
    w->result = w->accepts ? (int)accept(w->s, NULL, NULL) : recv(w->s, &c, 1, 0);
    w->error = w->result < 0 ? WSAGetLastError() : 0;
    return 0;
}
static void twice_and_waiting(void)
{
    static const char *const name[] = { "datagram receive", "accept", "stream receive" };
    int e, k, r, port;
    SOCKET s = bound(SOCK_DGRAM, 0, &e), l = INVALID_SOCKET, other_end = INVALID_SOCKET;

    r = closesocket(s);
    k = closesocket(s);
    e = WSAGetLastError();
    check(!r && k == SOCKET_ERROR && e == WSAENOTSOCK, "closing twice: %d, then %d, error %d", r, k, e);
    for (k = 0; k < 3; k++)
    {
        WAITING w = { INVALID_SOCKET, k == 1, 0, 0 };
        HANDLE t;
        DWORD ended;
        port = 0;
        if (k == 0) w.s = bound(SOCK_DGRAM, 0, &e);
        else if (k == 1) w.s = listening(&port);
        else { l = listening(&port); w.s = reach(port, &e); other_end = accept(l, NULL, NULL); }
        t = CreateThread(NULL, 0, waits, &w, 0, NULL);
        Sleep(500);
        r = closesocket(w.s);
        ended = WaitForSingleObject(t, 10000);
        check(!r && !ended && w.result < 0, "closing under a waiting %s: %d, it ends with %d, error %d", name[k], r, ended ? 99 : w.result, w.error);
        if (ended) TerminateThread(t, 0);
        CloseHandle(t);
    }
    closesocket(l); closesocket(other_end);
}

int main(int n, char **v)
{
    WSADATA d;

    WSAStartup(0x202, &d);
    if (n == 5)
    {
        if (v[2][0] == '@')
        {
            char *view = MapViewOfFile((HANDLE)(ULONG_PTR)_strtoui64(v[2] + 1, NULL, 16), FILE_MAP_READ, 0, 0, 0);
            if (!view) ExitProcess(9);
            v[2] = view;
        }
        ExitProcess(other(v));
    }
    many("datagram", SOCK_DGRAM, 0);
    many("stream", SOCK_STREAM, 0);
    many("listening", SOCK_STREAM, 1);
    port_again("datagram", SOCK_DGRAM);
    port_again("stream", SOCK_STREAM);
    listener();
    shared(1, SOCK_DGRAM); shared(1, SOCK_STREAM);
    shared(0, SOCK_DGRAM); shared(0, SOCK_STREAM);
    twice_and_waiting();
    DbgPrint("[SOCKCLOSE] done VERDICT=%s failures=%d open=%d\n", failures ? "FAIL" : "PASS", failures, still_open);
    printf("[SOCKCLOSE] done VERDICT=%s failures=%d open=%d\n", failures ? "FAIL" : "PASS", failures, still_open);
    return failures != 0;
}
