/* sockwait: what a socket request does while it has to wait: timeouts end it, an overlapped one returns at once, its
 * event, completion routine or port says when it's done, and it can be cancelled. Runs on Windows 11 too. */
#define _WIN32_WINNT 0x0600
#include <winsock2.h>
#include <mswsock.h>
#include <windows.h>
#include <stdio.h>
#include <stdarg.h>

static int failures;
static void say(const char *kind, const char *f, va_list a)
{
    char b[512];
    int n = sprintf(b, "[SOCKWAIT] %s", kind);
    n += vsnprintf(b + n, sizeof b - n - 2, f, a);
    strcpy(b + n, "\n");
    OutputDebugStringA(b); printf("%s", b); fflush(stdout);
}
static void check(int ok, const char *f, ...)
{
    va_list a;
    if (!ok) failures++;
    va_start(a, f); say(ok ? "ok   " : "FAIL ", f, a); va_end(a);
}

/* Two connected sockets, or two datagram sockets with each other's address. */
static int pair(int type, SOCKET s[2])
{
    struct sockaddr_in a[2] = { { 0 } };
    int k, l = sizeof a[0];
    for (k = 0; k < 2; k++)
    {
        a[k].sin_family = AF_INET; a[k].sin_addr.s_addr = htonl(INADDR_LOOPBACK);
        s[k] = WSASocketW(AF_INET, type, 0, NULL, 0, WSA_FLAG_OVERLAPPED);
        if (type == SOCK_DGRAM || !k) { bind(s[k], (void *)&a[k], l); getsockname(s[k], (void *)&a[k], &l); }
    }
    if (type == SOCK_DGRAM) return !connect(s[0], (void *)&a[1], l) && !connect(s[1], (void *)&a[0], l);
    listen(s[0], 1);
    if (connect(s[1], (void *)&a[0], l)) return 0;
    { SOCKET c = accept(s[0], NULL, NULL); closesocket(s[0]); s[0] = c; }
    return s[0] != INVALID_SOCKET;
}

typedef struct { SOCKET s; int ms, n, error, form; char b[8]; volatile LONG done; DWORD took; } WAITER;
static DWORD WINAPI waits(void *p)
{
    WAITER *w = p;
    DWORD t = GetTickCount();
    setsockopt(w->s, SOL_SOCKET, SO_RCVTIMEO, (char *)&w->ms, sizeof w->ms);
    w->n = w->form ? recvfrom(w->s, w->b, 5, 0, NULL, NULL) : recv(w->s, w->b, 5, 0);
    w->error = w->n < 0 ? WSAGetLastError() : 0;
    w->took = GetTickCount() - t;
    w->done = 1;
    return 0;
}
static void timeouts(const char *name, int type)
{
    int k;
    for (k = 0; k < 2; k++)
    {
        SOCKET s[2];
        WAITER w = { 0 };
        HANDLE t;
        int ok = pair(type, s), late;
        w.s = s[0]; w.ms = 1000; w.form = k;
        t = CreateThread(NULL, 0, waits, &w, 0, NULL);
        late = WaitForSingleObject(t, 8000) != 0;
        check(ok && !late && w.n == -1 && w.error == WSAETIMEDOUT && w.took >= 900 && w.took < 5000,
              "%s: %s with a timeout of 1000 ms: %s, %d, error %d, after %lu ms", name, k ? "recvfrom" : "recv", late ? "still waits" : "ends", w.n, w.error, w.took);
        if (late) { send(s[1], "x", 1, 0); WaitForSingleObject(t, 5000); }
        CloseHandle(t); closesocket(s[0]); closesocket(s[1]);

        ok = pair(type, s); memset(&w, 0, sizeof w);
        w.s = s[0]; w.ms = 20000; w.form = k;
        t = CreateThread(NULL, 0, waits, &w, 0, NULL);
        Sleep(700); send(s[1], "hello", 5, 0);
        late = WaitForSingleObject(t, 8000) != 0;
        check(ok && !late && w.n == 5 && !memcmp(w.b, "hello", 5), "%s: %s before its timeout: %d, error %d, after %lu ms", name, k ? "recvfrom" : "recv", w.n, w.error, w.took);
        CloseHandle(t); closesocket(s[0]); closesocket(s[1]);
    }
}

static volatile LONG called;
static DWORD call_error, call_bytes;
static void CALLBACK routine(DWORD error, DWORD bytes, OVERLAPPED *o, DWORD flags)
{
    (void)o; (void)flags;
    call_error = error; call_bytes = bytes; InterlockedIncrement(&called);
}
/* An overlapped receive; the buffer list is overwritten as soon as the call is back. Returns 1 if it's under way. */
static int start(SOCKET s, int from, char *a, char *b, WSAOVERLAPPED *o, LPWSAOVERLAPPED_COMPLETION_ROUTINE r, struct sockaddr_in *who, int *wholen, DWORD *took, int *error)
{
    WSABUF v[2] = { { 2, a }, { 6, b } };
    static DWORD flags;
    DWORD t = GetTickCount();
    int n;
    flags = 0;
    n = from ? WSARecvFrom(s, v, from == 2 ? 1 : 2, NULL, &flags, (void *)who, wholen, o, r) : WSARecv(s, v, 2, NULL, &flags, o, r);
    *error = n ? WSAGetLastError() : 0;
    *took = GetTickCount() - t;
    memset(v, 0xCC, sizeof v);
    return n && *error == WSA_IO_PENDING;
}
/* Something for a receive that doesn't come back at once to end on. */
static SOCKET late_to;
static DWORD WINAPI sends_late(void *p) { Sleep(4000); if (!*(volatile LONG *)p) send(late_to, "late!", 5, 0); return 0; }

static void overlapped(const char *name, int type)
{
    static const char *const how[] = { "event", "completion routine", "completion port" };
    int k, from;
    for (from = 0; from < 2; from++) for (k = 0; k < 3; k++)
    {
        SOCKET s[2];
        WSAOVERLAPPED o = { 0 }, *po = NULL;
        struct sockaddr_in who = { 0 };
        int wholen = sizeof who, ok = pair(type, s), error, pending, datagram = type == SOCK_DGRAM;
        char a[3] = "", b[7] = "";
        DWORD took, n = 0, flags = 0, t0;
        ULONG_PTR key = 0;
        LONG back = 0;
        HANDLE port = NULL, t;
        const char *call = from ? "WSARecvFrom" : "WSARecv";

        if (k == 0) o.hEvent = CreateEventA(NULL, FALSE, FALSE, NULL); /* auto-reset: one signal per request */
        if (k == 2) port = CreateIoCompletionPort((HANDLE)s[0], NULL, 7, 0);
        called = 0; late_to = s[1];
        t = CreateThread(NULL, 0, sends_late, &back, 0, NULL);
        /* A datagram only fills the first of several buffers here (roadmap), so give it one. */
        pending = start(s[0], datagram ? 2 : from, a, b, &o, k == 1 ? routine : NULL, &who, &wholen, &took, &error);
        back = 1;
        check(ok && pending && took < 1500, "%s: %s, %s: returns after %lu ms with %d", name, call, how[k], took, error);
        if (!pending || took >= 1500) { WaitForSingleObject(t, 6000); goto next; }
        if (k == 0) check(WaitForSingleObject(o.hEvent, 300) == WAIT_TIMEOUT && !HasOverlappedIoCompleted(&o), "%s: %s, %s: still waits", name, call, how[k]);
        else if (k == 1) check(SleepEx(300, TRUE) == 0 && !called, "%s: %s, %s: still waits", name, call, how[k]);
        else check(!GetQueuedCompletionStatus(port, &n, &key, &po, 300) && !po, "%s: %s, %s: still waits", name, call, how[k]);
        send(s[1], datagram ? "he" : "hello", datagram ? 2 : 5, 0);
        if (k == 0)
        {
            DWORD first = WaitForSingleObject(o.hEvent, 5000), again = WaitForSingleObject(o.hEvent, 300);
            ok = WSAGetOverlappedResult(s[0], &o, &n, FALSE, &flags);
            check(!first && again == WAIT_TIMEOUT, "%s: %s, %s: signalled once: %lu, then %lu", name, call, how[k], first, again);
        }
        else if (k == 1)
        {
            for (t0 = GetTickCount(); !called && GetTickCount() - t0 < 5000;) SleepEx(100, TRUE);
            SleepEx(300, TRUE);
            ok = called == 1 && !call_error; n = call_bytes;
        }
        else ok = GetQueuedCompletionStatus(port, &n, &key, &po, 5000) && po == &o && key == 7;
        check(ok && n == (datagram ? 2u : 5u) && !memcmp(a, "he", 2) && (datagram || !memcmp(b, "llo", 3)), "%s: %s, %s: ends with %lu bytes '%.2s' '%.3s', called %ld times", name, call, how[k], n, a, b, called);
        if (datagram) check(who.sin_port != 0 && wholen == sizeof who, "%s: %s, %s: says who sent it", name, call, how[k]);

        /* Again, and cancelled. */
        memset(&o, 0, sizeof o); called = 0; po = NULL; n = 0;
        if (k == 0) o.hEvent = CreateEventA(NULL, FALSE, FALSE, NULL);
        pending = start(s[0], datagram ? 2 : from, a, b, &o, k == 1 ? routine : NULL, &who, &wholen, &took, &error);
        ok = pending && CancelIo((HANDLE)s[0]);
        error = 0;
        if (k == 0) { if (WaitForSingleObject(o.hEvent, 5000)) error = -1; else if (!WSAGetOverlappedResult(s[0], &o, &n, FALSE, &flags)) error = WSAGetLastError(); }
        else if (k == 1) { for (t0 = GetTickCount(); !called && GetTickCount() - t0 < 5000;) SleepEx(100, TRUE); error = called == 1 ? call_error : -1; }
        else if (!GetQueuedCompletionStatus(port, &n, &key, &po, 5000)) error = po == &o ? GetLastError() : -1;
        check(ok && error == WSA_OPERATION_ABORTED, "%s: %s, %s: cancelled: error %d", name, call, how[k], error);
    next:
        WaitForSingleObject(t, 6000); CloseHandle(t);
        closesocket(s[0]); closesocket(s[1]);
        if (port) CloseHandle(port);
    }
}

/* A send that has to wait because the other end doesn't read. */
static void sends(void)
{
    static char big[65536];
    SOCKET s[2];
    int ok = pair(SOCK_STREAM, s), ms = 1000, n = 0, e = 0, k, pending = 0;
    DWORD t, took, sent;
    WSAOVERLAPPED o[200];
    WSABUF v = { sizeof big, big };

    setsockopt(s[0], SOL_SOCKET, SO_SNDTIMEO, (char *)&ms, sizeof ms);
    for (k = 0, t = GetTickCount(); k < 1000; k++) { t = GetTickCount(); if ((n = send(s[0], big, sizeof big, 0)) < 0) break; }
    e = WSAGetLastError(); took = GetTickCount() - t;
    check(ok && n == -1 && e == WSAETIMEDOUT && took >= 900 && took < 5000, "stream: send with a timeout of 1000 ms: %d, error %d, after %lu ms and %d sends", n, e, took, k);
    closesocket(s[0]); closesocket(s[1]);

    ok = pair(SOCK_STREAM, s); memset(o, 0, sizeof o);
    for (k = 0, t = GetTickCount(); k < 200; k++)
    {
        o[k].hEvent = CreateEventA(NULL, TRUE, FALSE, NULL);
        if (WSASend(s[0], &v, 1, NULL, 0, &o[k], NULL) && WSAGetLastError() != WSA_IO_PENDING) break;
        if (!HasOverlappedIoCompleted(&o[k])) pending++;
    }
    took = GetTickCount() - t;
    check(ok && k == 200 && pending && took < 5000, "stream: %d overlapped sends return after %lu ms, %d of them wait", k, took, pending);
    for (n = 0, sent = 0; n < 200 * 65536;) { e = recv(s[1], big, sizeof big, 0); if (e <= 0) break; n += e; }
    check(n == 200 * 65536, "stream: all of it arrives: %d bytes", n);
    for (k = 0, e = 0; k < 200; k++) if (!WaitForSingleObject(o[k].hEvent, 3000) && WSAGetOverlappedResult(s[0], &o[k], &sent, FALSE, &t) && sent == sizeof big) e++;
    check(e == 200, "stream: %d of 200 sends end well", e);
    for (k = 0; k < 200; k++) CloseHandle(o[k].hEvent);
    closesocket(s[0]); closesocket(s[1]);
}

/* An AcceptEx that has to wait. */
static void accepts(void)
{
    GUID id = WSAID_ACCEPTEX;
    LPFN_ACCEPTEX accept_ex = NULL;
    struct sockaddr_in a = { 0 };
    int l = sizeof a, ok, e;
    DWORD n = 0, t, took, flags;
    char out[2 * (sizeof a + 16)];
    WSAOVERLAPPED o = { 0 };
    SOCKET s = socket(AF_INET, SOCK_STREAM, 0), c = socket(AF_INET, SOCK_STREAM, 0), x = socket(AF_INET, SOCK_STREAM, 0);

    a.sin_family = AF_INET; a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    bind(s, (void *)&a, l); getsockname(s, (void *)&a, &l); listen(s, 5);
    WSAIoctl(s, SIO_GET_EXTENSION_FUNCTION_POINTER, &id, sizeof id, &accept_ex, sizeof accept_ex, &n, NULL, NULL);
    if (!accept_ex) { check(0, "AcceptEx: not there, error %d", WSAGetLastError()); return; }
    o.hEvent = CreateEventA(NULL, TRUE, FALSE, NULL);
    /* Ours may not come back before somebody connects, so connect without waiting for the answer if it takes long. */
    { LONG back = 0; HANDLE h;
      extern DWORD WINAPI connects_late(void *);
      extern struct sockaddr_in connect_to; connect_to = a;
      h = CreateThread(NULL, 0, connects_late, &back, 0, NULL);
      t = GetTickCount(); ok = accept_ex(s, c, out, 0, sizeof a + 16, sizeof a + 16, &n, &o); e = ok ? 0 : WSAGetLastError(); took = GetTickCount() - t;
      InterlockedExchange(&back, 1);
      check(!ok && e == WSA_IO_PENDING && took < 1500, "AcceptEx: returns after %lu ms with %d", took, e);
      WaitForSingleObject(h, 6000); CloseHandle(h); }
    e = connect(x, (void *)&a, l);
    ok = !WaitForSingleObject(o.hEvent, 5000) && WSAGetOverlappedResult(s, &o, &n, FALSE, &flags);
    check(!e && ok, "AcceptEx: ends when somebody connects");
    closesocket(x); closesocket(c); closesocket(s); CloseHandle(o.hEvent);
}
struct sockaddr_in connect_to;
DWORD WINAPI connects_late(void *p)
{
    Sleep(4000);
    if (!*(volatile LONG *)p) { SOCKET s = socket(AF_INET, SOCK_STREAM, 0); connect(s, (void *)&connect_to, sizeof connect_to); Sleep(500); closesocket(s); }
    return 0;
}

/* An overlapped receive into a page that also has code, which ran before the receive and runs again after it. */
static void beside_code(void)
{
#if defined(__i386__) || defined(__x86_64__)
    static const unsigned char code[] = { 0xB8, 42, 0, 0, 0, 0xC3 }; /* mov eax, 42; ret */
    unsigned char *page = VirtualAlloc(NULL, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
    int (*run)(void) = (void *)page;
    SOCKET s[2];
    WSAOVERLAPPED *o = (void *)(page + 2048);
    WSABUF v = { 5, (char *)page + 1024 };
    int ok = page && pair(SOCK_STREAM, s), before, after, pending;
    DWORD flags = 0, n = 0;
    if (!ok) { check(0, "beside code: no page or no sockets"); return; }
    memcpy(page, code, sizeof code); before = run();
    o->hEvent = CreateEventA(NULL, TRUE, FALSE, NULL);
    late_to = s[1];
    { LONG back = 0; HANDLE t = CreateThread(NULL, 0, sends_late, &back, 0, NULL);
      pending = WSARecv(s[0], &v, 1, NULL, &flags, o, NULL) && WSAGetLastError() == WSA_IO_PENDING;
      back = 1; WaitForSingleObject(t, 6000); CloseHandle(t); }
    before += run(); /* while it waits */
    if (pending) send(s[1], "hello", 5, 0);
    ok = !WaitForSingleObject(o->hEvent, 5000) && WSAGetOverlappedResult(s[0], o, &n, FALSE, &flags);
    after = run();
    check(pending && ok && n == 5 && !memcmp(page + 1024, "hello", 5) && before == 84 && after == 42,
          "beside code: waits %d, ends %d with %lu bytes '%.5s', the code gives %d and %d", pending, ok, n, (char *)page + 1024, before, after);
    closesocket(s[0]); closesocket(s[1]);
#endif
}

/* A datagram that is too long for the buffers of a receive with a completion routine. */
static void too_long(void)
{
    SOCKET s[2];
    static WSAOVERLAPPED o; /* static: a receive that is never answered still has them */
    static char b[4];
    WSABUF v = { 3, b };
    DWORD flags = 0, t0;
    int ok = pair(SOCK_DGRAM, s), e;
    called = 0; call_error = 0;
    e = WSARecv(s[0], &v, 1, NULL, &flags, &o, routine) ? WSAGetLastError() : 0;
    send(s[1], "hello", 5, 0);
    for (t0 = GetTickCount(); !called && GetTickCount() - t0 < 5000;) SleepEx(100, TRUE);
    check(ok && e == WSA_IO_PENDING && called == 1 && call_error == WSAEMSGSIZE && !strcmp(b, "hel"),
          "a datagram too long for a receive with a completion routine: error %d, called %ld times with error %d, '%s'", e, called, (int)call_error, b);
    closesocket(s[0]); closesocket(s[1]);
}

/* The blocks in use per pool tag, paged and nonpaged together. The entry's size tells the layout: a 32-bit program may
 * get either. */
typedef struct { ULONG count; struct { ULONG tag, used; } t[8192]; } TAGS;
static void tags(TAGS *now)
{
    LONG (WINAPI *query)(int, void *, ULONG, ULONG *) = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtQuerySystemInformation");
    ULONG size = 1 << 20, i;
    char *b = calloc(1, size);
    LONG status = query(22 /* SystemPoolTagInformation */, b, size, &size);
    now->count = status ? 0 : *(ULONG *)b;
    if (now->count && now->count <= 8192)
    {
        ULONG entry = size / now->count, head = entry >= 40 ? 8 : 4;
        for (i = 0; i < now->count; i++)
        {
            ULONG *e = (ULONG *)(b + head + i * (entry >= 40 ? 40 : 28)), *n = e + (entry >= 40 ? 6 : 4);
            now->t[i].tag = e[0]; now->t[i].used = e[1] - e[2] + n[0] - n[1];
        }
    }
    else { check(0, "pool tags: %08lx, %lu of them", status, now->count); now->count = 0; }
    free(b);
}
/* A receive that is cancelled gives back all it held: no kind of block becomes more by one for each, round after round.
 * Other programs that start meanwhile take blocks too, and a busy start can last for all the rounds, so a count that
 * looks too high is taken again a little later: what isn't given back is missing every time. */
static void gives_back(const char *name, int type, int from)
{
    enum { ROUNDS = 4, COUNT = 300, TRIES = 5 };
    static TAGS now[ROUNDS + 1];
    SOCKET s[2];
    ULONG i, j, most = 0, which = 0;
    int ok = pair(type, s), ended = 0, r, k, tries;
    for (tries = 1; ; tries++)
    {
        ended = 0; most = which = 0;
        for (r = 0; r <= ROUNDS; r++)
        {
            /* Round 0 is short: what the first ones set up stays. */
            for (k = 0; ok && k < (r ? COUNT : 100); k++)
            {
                WSAOVERLAPPED o = { 0 };
                struct sockaddr_in who;
                char a[3], b[7];
                int wholen = sizeof who, error;
                DWORD took, n, flags;
                o.hEvent = WSACreateEvent();
                if (!start(s[0], from, a, b, &o, NULL, &who, &wholen, &took, &error) || took >= 1500) { closesocket(s[1]); s[1] = INVALID_SOCKET; ok = 0; }
                else
                {
                    CancelIo((HANDLE)s[0]);
                    if (!WaitForSingleObject(o.hEvent, 5000) && !WSAGetOverlappedResult(s[0], &o, &n, FALSE, &flags) && WSAGetLastError() == WSA_OPERATION_ABORTED) ended++;
                }
                CloseHandle(o.hEvent);
            }
            tags(&now[r]);
        }
        for (i = 0; i < now[0].count; i++)
        {
            LONG least = 0x7fffffff;
            ULONG used = now[0].t[i].used;
            for (r = 1; r <= ROUNDS; r++)
            {
                for (j = 0; j < now[r].count && now[r].t[j].tag != now[0].t[i].tag; j++) ;
                if (j == now[r].count) { least = 0; break; }
                if ((LONG)(now[r].t[j].used - used) < least) least = now[r].t[j].used - used;
                used = now[r].t[j].used;
            }
            if (least > (LONG)most) { most = least; which = now[0].t[i].tag; }
        }
        if (!ok || !now[0].count || ended != ROUNDS * COUNT + 100 || most < COUNT * 9 / 10 || tries == TRIES) break;
        { char b[200]; sprintf(b, "[SOCKWAIT] note %s: %lu blocks (%.4s) for every %d receives, counted again\n", name, most, (char *)&which, COUNT); OutputDebugStringA(b); printf("%s", b); }
        Sleep(15000);
    }
    check(ok && now[0].count && ended == ROUNDS * COUNT + 100 && most < COUNT * 9 / 10, "%s: %d receives cancelled; the most that a pool tag gets in every %d of them is %lu blocks (%.4s)",
          name, ended, COUNT, most, (char *)&which);
    closesocket(s[0]); closesocket(s[1]);
}

int main(void)
{
    WSADATA d;
    WSAStartup(MAKEWORD(2, 2), &d);
    timeouts("datagram", SOCK_DGRAM); timeouts("stream", SOCK_STREAM);
    overlapped("datagram", SOCK_DGRAM); overlapped("stream", SOCK_STREAM);
    too_long(); sends(); accepts(); beside_code();
    gives_back("datagram, WSARecvFrom", SOCK_DGRAM, 2); gives_back("datagram, WSARecv", SOCK_DGRAM, 0); gives_back("stream, WSARecv", SOCK_STREAM, 0);
    { char b[100]; sprintf(b, "[SOCKWAIT] done VERDICT=%s failures=%d (%d bit)\n", failures ? "FAIL" : "PASS", failures, (int)sizeof(void *) * 8); OutputDebugStringA(b); printf("%s", b); }
    return failures != 0;
}
