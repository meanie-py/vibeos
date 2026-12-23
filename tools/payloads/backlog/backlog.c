/*
 * backlog: what a client sees when a listening socket's backlog is full.
 *
 * For each listen(n), 40 non-blocking connects go to a loopback listener that does not
 * accept. Then it accepts what is queued, and one more client connects. PASS means the
 * counts are Windows 11's (backlog.win11.txt); how long a refusal takes is only printed.
 */
#define FD_SETSIZE 128
#include <winsock2.h>
#include <ws2tcpip.h>
#include <mswsock.h>
#include <stdarg.h>
#include <stdio.h>

#define CLIENTS 40
#ifndef SOMAXCONN_HINT
#define SOMAXCONN_HINT(b) (-(b)) /* ws2def.h */
#endif

ULONG __cdecl DbgPrint(const char *Format, ...);
LONG NTAPI NtQuerySystemInformation(int Class, void *Buffer, ULONG Length, ULONG *Returned);

static int failures;

static void say(const char *fmt, ...)
{
    char buf[400];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof(buf), fmt, ap);
    va_end(ap);
    printf("%s", buf);
    fflush(stdout);
    DbgPrint("[BACKLOG] %s", buf);
}

/* SystemPerformanceInformation: AvailablePages at 44, NonPagedPoolPages at 116. */
static void memory(const char *when)
{
    ULONG info[128] = {0}, got = 0;
    LONG st = NtQuerySystemInformation(2, info, sizeof(info), &got);
    say("memory %s: available=%lu nonpaged=%lu pages (status %lx)\n", when, info[11], info[29], st);
}

/* SystemPoolTagInformation. The rest of the boot allocates too, so the total alone can't
 * say whether the sockets are what grew. */
typedef struct
{
    ULONG Tag, PagedAllocs, PagedFrees;
    SIZE_T PagedUsed;
    ULONG NonPagedAllocs, NonPagedFrees;
    SIZE_T NonPagedUsed;
} POOLTAG;
typedef struct
{
    ULONG Count;
    POOLTAG TagInfo[4000];
} POOLTAGS;

static POOLTAGS before, now;

static void tags(POOLTAGS *t)
{
    ULONG got = 0;
    LONG st = NtQuerySystemInformation(22, t, sizeof(*t), &got);
    if (st)
    {
        t->Count = 0;
        say("pool tags: status %lx, %lu bytes\n", st, got);
    }
}

/* Tags whose nonpaged use grew by 8 KB or more since `before`. AFD's (Af..) must not: it is
 * idle between rounds, and one block kept per connection is a leak. */
static void grown(void)
{
    ULONG i, j;
    tags(&now);
    for (i = 0; i < now.Count; i++)
    {
        POOLTAG *n = &now.TagInfo[i], none = {0}, *b = &none;
        for (j = 0; j < before.Count; j++)
            if (before.TagInfo[j].Tag == n->Tag)
                b = &before.TagInfo[j];
        if (n->NonPagedUsed >= b->NonPagedUsed + 8192)
            say("tag %.4s: nonpaged %lu -> %lu bytes, %ld -> %ld blocks\n", (char *)&n->Tag,
                (ULONG)b->NonPagedUsed, (ULONG)n->NonPagedUsed,
                (long)(b->NonPagedAllocs - b->NonPagedFrees), (long)(n->NonPagedAllocs - n->NonPagedFrees));
        if (!memcmp(&n->Tag, "Af", 2) &&
            n->NonPagedAllocs - n->NonPagedFrees >= b->NonPagedAllocs - b->NonPagedFrees + CLIENTS / 2)
        {
            say("tag %.4s: LEAK in afd\n", (char *)&n->Tag);
            failures++;
        }
    }
}

/* expect: how many of the clients Windows 11 lets wait. */
static int run(int backlog, const char *name, int expect)
{
    SOCKET l = socket(AF_INET, SOCK_STREAM, 0), c[CLIENTS], a;
    struct sockaddr_in sa = {0};
    int len = sizeof(sa), i, ok = 0, refused = 0, other = 0, last = 0, accepted = 0, r;
    DWORD first = 0, final = 0, t0;
    u_long on = 1;
    char state[CLIENTS] = {0};

    sa.sin_family = AF_INET;
    sa.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(l, (struct sockaddr *)&sa, sizeof(sa)) || getsockname(l, (struct sockaddr *)&sa, &len) ||
        listen(l, backlog))
    {
        failures++;
        say("backlog %s: setup failed %d\n", name, WSAGetLastError());
        return 1;
    }
    t0 = GetTickCount();
    for (i = 0; i < CLIENTS; i++)
    {
        c[i] = socket(AF_INET, SOCK_STREAM, 0);
        ioctlsocket(c[i], FIONBIO, &on);
        connect(c[i], (struct sockaddr *)&sa, sizeof(sa));
    }
    while (GetTickCount() - t0 < 30000 && ok + refused + other < CLIENTS)
    {
        fd_set w, e;
        struct timeval tv = {0, 100000};
        FD_ZERO(&w);
        FD_ZERO(&e);
        for (i = 0; i < CLIENTS; i++)
            if (!state[i])
            {
                FD_SET(c[i], &w);
                FD_SET(c[i], &e);
            }
        if (select(0, NULL, &w, &e, &tv) <= 0)
            continue;
        for (i = 0; i < CLIENTS; i++)
        {
            if (state[i])
                continue;
            if (FD_ISSET(c[i], &w))
            {
                state[i] = 1;
                ok++;
            }
            else if (FD_ISSET(c[i], &e))
            {
                int err = 0, el = sizeof(err);
                getsockopt(c[i], SOL_SOCKET, SO_ERROR, (char *)&err, &el);
                state[i] = 2;
                if (err == WSAECONNREFUSED)
                    refused++;
                else
                {
                    other++;
                    last = err;
                }
                if (!first)
                    first = GetTickCount() - t0;
                final = GetTickCount() - t0;
            }
        }
    }
    memory("with the backlog full");
    say("backlog %s: connected=%d refused=%d other=%d (err %d) pending=%d; failures from %lu to %lu ms\n",
           name, ok, refused, other, last, CLIENTS - ok - refused - other, first, final);

    ioctlsocket(l, FIONBIO, &on);
    while ((a = accept(l, NULL, NULL)) != INVALID_SOCKET)
    {
        accepted++;
        closesocket(a);
    }
    for (i = 0; i < CLIENTS; i++)
        closesocket(c[i]);
    a = socket(AF_INET, SOCK_STREAM, 0);
    r = connect(a, (struct sockaddr *)&sa, sizeof(sa));
    /* `other` too: SO_ERROR is 0 here after a failed connect (roadmap), which is its own bug. */
    if (ok != expect || refused + other != CLIENTS - expect || accepted != expect || r)
        failures++;
    say("backlog %s: accepted=%d; one more connect after draining: %s\n", name, accepted,
           r ? "failed" : "ok");
    closesocket(a);
    closesocket(l);
    return 0;
}

static SOCKET listener(struct sockaddr_in *sa, int backlog)
{
    SOCKET l = socket(AF_INET, SOCK_STREAM, 0);
    int len = sizeof(*sa);
    memset(sa, 0, sizeof(*sa));
    sa->sin_family = AF_INET;
    sa->sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(l, (struct sockaddr *)sa, sizeof(*sa)) || getsockname(l, (struct sockaddr *)sa, &len) ||
        listen(l, backlog))
    {
        failures++;
        say("listener: setup failed %d\n", WSAGetLastError());
    }
    return l;
}

/* The ways a connection leaves the queue without an ordinary accept(). `reset`: the clients
 * reset first and the server then accepts what it is given. Otherwise the listener closes with
 * all of them waiting. How many accepts succeed after a reset is only printed. */
static void abandoned(int reset)
{
    struct sockaddr_in sa;
    SOCKET l = listener(&sa, CLIENTS), c[CLIENTS], a;
    struct linger hard = {1, 0};
    u_long on = 1;
    int i, ok = 0, accepted = 0;

    for (i = 0; i < CLIENTS; i++)
    {
        c[i] = socket(AF_INET, SOCK_STREAM, 0);
        ok += !connect(c[i], (struct sockaddr *)&sa, sizeof(sa));
    }
    Sleep(1000);
    if (reset)
    {
        for (i = 0; i < CLIENTS; i++)
        {
            setsockopt(c[i], SOL_SOCKET, SO_LINGER, (char *)&hard, sizeof(hard));
            closesocket(c[i]);
        }
        Sleep(1000);
        ioctlsocket(l, FIONBIO, &on);
        while (accepted < 2 * CLIENTS && (a = accept(l, NULL, NULL)) != INVALID_SOCKET)
        {
            accepted++;
            closesocket(a);
        }
    }
    closesocket(l);
    if (!reset)
        for (i = 0; i < CLIENTS; i++)
            closesocket(c[i]);
    if (ok != CLIENTS || accepted > CLIENTS)
        failures++;
    say("%s: connected=%d accepted=%d\n", reset ? "clients reset before accept" : "listener closed with clients waiting",
        ok, accepted);
}

/* AcceptEx cancelled before anyone connects; the next client must still reach accept(). */
static void cancelled(void)
{
    struct sockaddr_in sa;
    SOCKET l = listener(&sa, 5);
    int i, ok = 0;

    for (i = 0; i < CLIENTS; i++)
    {
        SOCKET a = socket(AF_INET, SOCK_STREAM, 0), c = socket(AF_INET, SOCK_STREAM, 0), b;
        char addrs[2 * (sizeof(sa) + 16)];
        OVERLAPPED ov = {0};
        DWORD got = 0;
        BOOL r;

        ov.hEvent = CreateEventW(NULL, TRUE, FALSE, NULL);
        r = AcceptEx(l, a, addrs, 0, sizeof(sa) + 16, sizeof(sa) + 16, &got, &ov);
        if (r || WSAGetLastError() != ERROR_IO_PENDING)
        {
            say("cancel %d: AcceptEx error %d\n", i, WSAGetLastError());
            failures++;
            break;
        }
        CancelIo((HANDLE)l);
        if (WaitForSingleObject(ov.hEvent, 10000))
        {
            /* The request still points at this stack frame: stop here. */
            say("cancel %d: never completed\n", i);
            say("done VERDICT=FAIL (cancel)\n");
            ExitProcess(1);
        }
        r = GetOverlappedResult((HANDLE)l, &ov, &got, FALSE);
        connect(c, (struct sockaddr *)&sa, sizeof(sa));
        b = accept(l, NULL, NULL);
        ok += !r && b != INVALID_SOCKET;
        CloseHandle(ov.hEvent);
        closesocket(a);
        closesocket(b);
        closesocket(c);
    }
    closesocket(l);
    if (ok != CLIENTS)
        failures++;
    say("AcceptEx cancelled, then accept(): %d of %d\n", ok, CLIENTS);
}

/* AcceptEx waiting before each client connects: afd takes these off the queue on another path. */
static void acceptex(void)
{
    struct sockaddr_in sa;
    SOCKET l = listener(&sa, 5);
    int i, ok = 0;

    for (i = 0; i < CLIENTS; i++)
    {
        SOCKET a = socket(AF_INET, SOCK_STREAM, 0), c = socket(AF_INET, SOCK_STREAM, 0);
        char addrs[2 * (sizeof(sa) + 16)];
        OVERLAPPED ov = {0};
        DWORD got = 0;
        BOOL r;

        ov.hEvent = CreateEventW(NULL, TRUE, FALSE, NULL);
        r = AcceptEx(l, a, addrs, 0, sizeof(sa) + 16, sizeof(sa) + 16, &got, &ov);
        if (!r && WSAGetLastError() != ERROR_IO_PENDING)
        {
            say("AcceptEx %d: error %d\n", i, WSAGetLastError());
            failures++;
            break;
        }
        connect(c, (struct sockaddr *)&sa, sizeof(sa));
        if (WaitForSingleObject(ov.hEvent, 10000))
        {
            /* The request still points at this stack frame: stop here. */
            say("AcceptEx %d: never completed\n", i);
            say("done VERDICT=FAIL (AcceptEx)\n");
            ExitProcess(1);
        }
        ok += GetOverlappedResult((HANDLE)l, &ov, &got, FALSE) != 0;
        CloseHandle(ov.hEvent);
        closesocket(a);
        closesocket(c);
    }
    closesocket(l);
    if (ok != CLIENTS)
        failures++;
    say("AcceptEx: %d of %d completed\n", ok, CLIENTS);
}

int main(void)
{
    WSADATA d;
    int i;
    WSAStartup(MAKEWORD(2, 2), &d);
    memory("before");
    run(-1, "-1", CLIENTS);
    run(0, "0", 1);
    run(1, "1", 1);
    run(5, "5", 5);
    run(16, "16", 16);
    run(SOMAXCONN, "SOMAXCONN", CLIENTS);
    run(SOMAXCONN_HINT(20), "SOMAXCONN_HINT(20)", CLIENTS);
    memory("after");
    tags(&before);
    acceptex();
    cancelled();
    abandoned(0);
    abandoned(1);
    /* A leak grows by the same amount each round; pool kept for reuse levels off. */
    for (i = 0; i < 6; i++)
    {
        run(CLIENTS, "again", CLIENTS);
        Sleep(5000);
        memory("5 s after another 40");
    }
    grown();
    say("done VERDICT=%s (%d failures)\n", failures ? "FAIL" : "PASS", failures);
    return 0;
}
