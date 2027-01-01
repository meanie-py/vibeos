/* AcceptEx with a receive buffer, and a storm of cancelled receives and accepts. On Windows
 * 11 every line says ok; run it there with a console and read stdout. */
#include <winsock2.h>
#include <mswsock.h>
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

__declspec(dllimport) ULONG __cdecl DbgPrint(const char *, ...);

#define ROOM ((DWORD)sizeof(struct sockaddr_in) + 16)
#define DATA 200
enum { CANCEL_EX, CANCEL_IO, CLOSE_ACCEPTED, CLOSE_CLIENT, SEND };
static const char *const END[] = { "CancelIoEx", "CancelIo", "accepted socket closed", "client closed", "client sends" };

static SOCKET listener;
static struct sockaddr_in at;
static int bad;

static void say(int ok, const char *fmt, ...)
{
    char line[300];
    va_list args;
    va_start(args, fmt);
    _vsnprintf(line, sizeof line - 1, fmt, args);
    line[sizeof line - 1] = 0;
    va_end(args);
    bad += !ok;
    DbgPrint("[ACCEPTCANCEL] %s %s\n", line, ok ? "ok" : "WRONG");
    printf("[ACCEPTCANCEL] %s %s\n", line, ok ? "ok" : "WRONG");
    fflush(stdout);
}

static SOCKET tcp(void)
{
    return WSASocketW(AF_INET, SOCK_STREAM, IPPROTO_TCP, NULL, 0, WSA_FLAG_OVERLAPPED);
}

static void one(int connected, int end)
{
    /* The call gets DATA + 2 * ROOM bytes of it. */
    unsigned char buf[DATA + 2 * ROOM + DATA];
    OVERLAPPED ov = { 0 };
    SOCKET accepted = tcp(), client = tcp();
    DWORD got = 0, wait, timeout = 1000;
    ULONG want = end <= CANCEL_IO ? 0xC0000120 : end == CLOSE_ACCEPTED ? 0xC0000241 : 0;
    int i, others = 0, r = 0, err = 0;
    char c;

    memset(buf, 0xA5, sizeof buf);
    ov.hEvent = CreateEventW(NULL, TRUE, FALSE, NULL);
    if (AcceptEx(listener, accepted, buf, DATA, ROOM, ROOM, &got, &ov) || WSAGetLastError() != ERROR_IO_PENDING) {
        say(0, "AcceptEx did not wait: %d", WSAGetLastError());
        return;
    }
    if (connected) {
        if (connect(client, (struct sockaddr *)&at, sizeof at))
            say(0, "connect: %d", WSAGetLastError());
        wait = WaitForSingleObject(ov.hEvent, 200);
        if (wait != WAIT_TIMEOUT)
            say(0, "done before there was data: %08lx", (ULONG)ov.Internal);
    }
    switch (end) {
    case CANCEL_EX: r = !CancelIoEx((HANDLE)listener, &ov); break;
    case CANCEL_IO: r = !CancelIo((HANDLE)listener); break;
    case CLOSE_ACCEPTED: r = closesocket(accepted); accepted = INVALID_SOCKET; break;
    case CLOSE_CLIENT: r = closesocket(client); client = INVALID_SOCKET; break;
    case SEND: r = send(client, "hello", 5, 0) != 5; break;
    }
    wait = WaitForSingleObject(ov.hEvent, 5000);
    for (i = DATA + 2 * ROOM; i < (int)sizeof buf; i++)
        others += buf[i] != 0xA5;
    say(!r && wait == WAIT_OBJECT_0 && (ULONG)ov.Internal == want && ov.InternalHigh == (end == SEND ? 5 : 0) && !others,
        "client %s, %s: wait %lu, status %08lx, %lu bytes, %d other bytes changed",
        connected ? "there" : "absent", END[end], wait, (ULONG)ov.Internal, (ULONG)ov.InternalHigh, others);
    if (wait != WAIT_OBJECT_0)
        return; /* the request still uses buf and ov */
    if (end == SEND) {
        struct sockaddr *local = NULL, *remote = NULL;
        struct sockaddr_in me;
        int nl = 0, nr = 0, n = sizeof me;
        GetAcceptExSockaddrs(buf, DATA, ROOM, ROOM, &local, &nl, &remote, &nr);
        getsockname(client, (struct sockaddr *)&me, &n);
        say(!memcmp(buf, "hello", 5) && buf[5] == 0xA5, "the data stands at the start of the buffer");
        say(remote && ((struct sockaddr_in *)remote)->sin_port == me.sin_port && ((struct sockaddr_in *)local)->sin_port == at.sin_port,
            "both addresses are right");
    }
    if (connected && end <= CANCEL_IO) {
        /* The connection stays: the client hears nothing. */
        setsockopt(client, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
        r = recv(client, &c, 1, 0);
        err = WSAGetLastError();
        say(r == SOCKET_ERROR && err == WSAETIMEDOUT, "   the client's recv: %d (%d)", r, err);
    }
    if (connected && (end <= CANCEL_IO || end == SEND)) {
        /* What the client sends afterwards comes too, to a plain recv. */
        static const char *const more[] = { "second", "third" };
        char in[16];
        setsockopt(accepted, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
        for (i = 0; i < 2; i++) {
            send(client, more[i], (int)strlen(more[i]), 0);
            r = recv(accepted, in, sizeof in, 0);
            say(r == (int)strlen(more[i]) && !memcmp(in, more[i], r), "   the %s block after it: %d", more[i], r);
        }
    }
    if (accepted != INVALID_SOCKET)
        closesocket(accepted);
    if (client != INVALID_SOCKET)
        closesocket(client);
    CloseHandle(ov.hEvent);
}

/* The other thread cancels while a request is being made: none may be left. */
static struct { SOCKET s; OVERLAPPED *ov; volatile LONG go, stop; } cancel;

static DWORD WINAPI canceller(void *arg)
{
    (void)arg;
    while (!cancel.stop) {
        if (!cancel.go)
            continue;
        CancelIoEx((HANDLE)cancel.s, cancel.ov);
        InterlockedExchange(&cancel.go, 0);
    }
    return 0;
}

static void storm(int rounds)
{
    SOCKET a = tcp(), b;
    char buf[64];
    int i, cancelled = 0, left = 0, other = 0;
    HANDLE t;

    connect(a, (struct sockaddr *)&at, sizeof at);
    b = accept(listener, NULL, NULL);
    t = CreateThread(NULL, 0, canceller, NULL, 0, NULL);
    for (i = 0; i < rounds; i++) {
        OVERLAPPED *ov = calloc(1, sizeof *ov);
        WSABUF w = { sizeof buf, buf };
        DWORD n, flags = 0;
        ov->hEvent = CreateEventW(NULL, TRUE, FALSE, NULL);
        cancel.s = a;
        cancel.ov = ov;
        InterlockedExchange(&cancel.go, 1);
        WSARecv(a, &w, 1, &n, &flags, ov, NULL);
        while (cancel.go)
            ;
        if (WaitForSingleObject(ov->hEvent, 20) != WAIT_OBJECT_0) {
            /* The cancel came first and found nothing. A second one must find it. */
            CancelIoEx((HANDLE)a, ov);
            if (WaitForSingleObject(ov->hEvent, 2000) != WAIT_OBJECT_0) {
                left++;
                break;
            }
        }
        if ((ULONG)ov->Internal == 0xC0000120)
            cancelled++;
        else
            other++;
        CloseHandle(ov->hEvent);
        free(ov);
    }
    cancel.stop = 1;
    WaitForSingleObject(t, 5000);
    CloseHandle(t);
    say(!left && !other, "receives cancelled by another thread: %d rounds, %d cancelled, %d otherwise, %d left behind", i, cancelled, other, left);
    closesocket(a);
    closesocket(b);
}

int main(void)
{
    WSADATA d;
    int len = sizeof at, i, pass;

    if (WSAStartup(MAKEWORD(2, 2), &d))
        say(0, "WSAStartup");
    listener = tcp();
    at.sin_family = AF_INET;
    at.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(listener, (struct sockaddr *)&at, sizeof at) || getsockname(listener, (struct sockaddr *)&at, &len) || listen(listener, 5))
        say(0, "listen: %d", WSAGetLastError());
    for (pass = 0; pass < 3; pass++) {
        one(0, CANCEL_EX);
        one(0, CANCEL_IO);
        for (i = CANCEL_EX; i <= SEND; i++)
            one(1, i);
    }
    storm(2000);
    DbgPrint("[ACCEPTCANCEL] done VERDICT=%s\n", bad ? "FAIL" : "PASS");
    printf("[ACCEPTCANCEL] done VERDICT=%s\n", bad ? "FAIL" : "PASS");
    return bad != 0;
}
