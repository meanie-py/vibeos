/* recvsize: a receive buffer's size changes without losing data. Every byte's value follows from its
 * place in the stream, every datagram carries its number. It connects to itself, so the same program
 * runs on Windows 11. Lines with "note" are for comparing, not judged. */
#include <winsock2.h>
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

#define WAIT 20000

NTSYSAPI ULONG __cdecl DbgPrint(const char *, ...);
static int failures;

static void say(const char *kind, const char *format, va_list args)
{
    char line[300];

    _vsnprintf(line, sizeof line - 1, format, args);
    line[sizeof line - 1] = 0;
    DbgPrint("[RECVSIZE] %s %s\n", kind, line);
    printf("[RECVSIZE] %s %s\n", kind, line);
    fflush(stdout);
}
static void note(const char *format, ...)
{
    va_list args;
    va_start(args, format); say("note", format, args); va_end(args);
}
static void check(int good, const char *format, ...)
{
    va_list args;
    if (!good) failures++;
    va_start(args, format); say(good ? "ok  " : "FAIL", format, args); va_end(args);
}

static unsigned char at(unsigned offset)
{
    return (unsigned char)(offset * 31 + (offset >> 8) + (offset >> 16));
}
static int resize(SOCKET s, int size)
{
    return setsockopt(s, SOL_SOCKET, SO_RCVBUF, (char *)&size, sizeof size);
}
static int size_of(SOCKET s)
{
    int size = -1, len = sizeof size;
    getsockopt(s, SOL_SOCKET, SO_RCVBUF, (char *)&size, &len);
    return size;
}
static void timeouts(SOCKET s)
{
    int ms = WAIT;
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&ms, sizeof ms);
    setsockopt(s, SOL_SOCKET, SO_SNDTIMEO, (char *)&ms, sizeof ms);
}
static int pair(SOCKET *client, SOCKET *server)
{
    SOCKET l = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in a;
    int len = sizeof a;

    memset(&a, 0, sizeof a);
    a.sin_family = AF_INET;
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(l, (struct sockaddr *)&a, sizeof a) || listen(l, 1) || getsockname(l, (struct sockaddr *)&a, &len))
        return 0;
    *client = socket(AF_INET, SOCK_STREAM, 0);
    if (connect(*client, (struct sockaddr *)&a, sizeof a))
        return 0;
    *server = accept(l, NULL, NULL);
    closesocket(l);
    if (*server == INVALID_SOCKET)
        return 0;
    timeouts(*client); timeouts(*server);
    return 1;
}

struct stream { SOCKET s; unsigned from, count; int result; };

static DWORD WINAPI sending(void *arg)
{
    struct stream *w = arg;
    static unsigned char part[3000];
    unsigned done = 0, i, n;

    while (done < w->count)
    {
        n = min(w->count - done, sizeof part);
        for (i = 0; i < n; i++) part[i] = at(w->from + done + i);
        if (send(w->s, (char *)part, n, 0) != (int)n) { w->result = WSAGetLastError(); return 1; }
        done += n;
    }
    w->result = 0;
    return 0;
}
/* Reads `count` bytes; the place of the first wrong one, -1 if all are right, -2 if they don't come. */
static int reads(SOCKET s, unsigned from, unsigned count, unsigned step)
{
    unsigned char part[4096];
    unsigned done = 0;
    int n, i, wrong = -1;

    while (done < count)
    {
        n = recv(s, (char *)part, min(count - done, min(step, sizeof part)), 0);
        if (n <= 0) { note("recv gave %d, error %d, after %u of %u bytes", n, WSAGetLastError(), done, count); return -2; }
        for (i = 0; i < n; i++)
            if (part[i] != at(from + done + i) && wrong < 0) wrong = done + i;
        done += n;
    }
    return wrong;
}
static int writes(SOCKET s, unsigned from, unsigned count)
{
    struct stream w = { s, from, count, -1 };
    sending(&w);
    return w.result == 0;
}

/* `before` bytes lie unread and `used` of them are read; then the size changes, more comes, all is read. */
static void unread(int first, int second, unsigned before, unsigned used, int close_early)
{
    SOCKET c, s;
    int wrong = -1, rc, now;
    u_long waiting = 0;

    if (!pair(&c, &s)) { check(0, "no connection, error %d", WSAGetLastError()); return; }
    if (first) resize(s, first);
    if (!writes(c, 0, before)) wrong = -3;
    Sleep(200);
    if (used) wrong = reads(s, 0, used, used);
    if (close_early) { shutdown(c, SD_SEND); Sleep(200); }
    rc = resize(s, second); now = size_of(s);
    ioctlsocket(s, FIONREAD, &waiting);
    if (wrong == -1) wrong = reads(s, used, before - used, 700);
    if (wrong == -1 && !close_early)
        wrong = writes(c, before, 5000) ? reads(s, before, 5000, 4096) : -3;
    check(rc == 0 && now == second && wrong == -1, "tcp %d to %d with %u unread%s: rc %d, size %d, waiting %lu, first wrong %d",
          first, second, before - used, close_early ? " after the other side closed" : "", rc, now, waiting, wrong);
    closesocket(c); closesocket(s);
}

struct reader { SOCKET s; unsigned count; int wrong; };
static DWORD WINAPI reading(void *arg)
{
    struct reader *r = arg;
    r->wrong = reads(r->s, 0, r->count, 4096);
    return 0;
}
/* A reader waits in recv while the size changes. */
static void waiting_reader(int second)
{
    SOCKET c, s;
    struct reader r;
    HANDLE t;
    int rc, sent;

    if (!pair(&c, &s)) { check(0, "no connection"); return; }
    r.s = s; r.count = 20000; r.wrong = -9;
    t = CreateThread(NULL, 0, reading, &r, 0, NULL);
    Sleep(200);
    rc = resize(s, second);
    sent = writes(c, 0, r.count);
    WaitForSingleObject(t, WAIT + 5000);
    check(rc == 0 && sent && r.wrong == -1, "tcp to %d while a reader waits: first wrong %d", second, r.wrong);
    closesocket(c); closesocket(s); CloseHandle(t);
}
/* The size changes all the time while a stream flows; `pause` lets data pile up. */
static void changing(unsigned count, int pause)
{
    static const int sizes[] = { 1, 8192, 100, 4096, 8191, 512, 8192, 3000, 7 };
    struct stream w;
    SOCKET c, s;
    HANDLE t;
    unsigned done = 0, n, i = 0;
    int wrong = -1, failed = 0;

    if (!pair(&c, &s)) { check(0, "no connection"); return; }
    w.s = c; w.from = 0; w.count = count; w.result = -1;
    t = CreateThread(NULL, 0, sending, &w, 0, NULL);
    while (done < count && wrong == -1)
    {
        if (resize(s, sizes[i % 9])) failed++;
        if (i % 3 == 0) resize(s, sizes[(i * 5 + 2) % 9]);
        if (pause && i % 8 == 0) Sleep(pause);
        n = min(count - done, 1 + i * 37 % 4000);
        wrong = reads(s, done, n, n);
        done += n; i++;
    }
    WaitForSingleObject(t, WAIT + 5000);
    check(wrong == -1 && w.result == 0 && !failed, "tcp %u bytes, %u changes on the way%s: first wrong %d, sender %d, %d refused",
          count, i, pause ? ", with pauses" : "", wrong, w.result, failed);
    closesocket(c); closesocket(s); CloseHandle(t);
}

static SOCKET bound(struct sockaddr_in *a)
{
    SOCKET s = socket(AF_INET, SOCK_DGRAM, 0);
    int len = sizeof *a;

    memset(a, 0, sizeof *a);
    a->sin_family = AF_INET;
    a->sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    bind(s, (struct sockaddr *)a, sizeof *a);
    getsockname(s, (struct sockaddr *)a, &len);
    return s;
}
static void put(SOCKET s, const struct sockaddr_in *to, unsigned number, int size)
{
    unsigned char data[8000];
    int i;
    for (i = 0; i < size; i++) data[i] = at(number * 1000 + i);
    data[0] = (unsigned char)number;
    sendto(s, (char *)data, size, 0, (const struct sockaddr *)to, sizeof *to);
}
/* The number of the next datagram of `size` bytes, -1 if none comes in `ms`, -2 if it's not intact. */
static int get(SOCKET s, int size, int ms)
{
    unsigned char data[8000];
    int n, i;

    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&ms, sizeof ms);
    n = recv(s, (char *)data, sizeof data, 0);
    if (n < 0) { if (WSAGetLastError() != WSAETIMEDOUT) note("udp recv error %d", WSAGetLastError()); return -1; }
    if (n != size) { note("udp %d bytes instead of %d", n, size); return -2; }
    for (i = 1; i < n; i++) if (data[i] != at(data[0] * 1000 + i)) return -2;
    return data[0];
}
/* Datagrams wait, the size changes, they come in order, and so does one sent afterwards. */
static void datagrams(int second, int count, int size)
{
    struct sockaddr_in to, from;
    SOCKET s = bound(&to), c = bound(&from);
    int i, bad = 0, rc, now, after;

    for (i = 0; i < count; i++) put(c, &to, i, size);
    Sleep(200);
    rc = resize(s, second); now = size_of(s);
    for (i = 0; i < count; i++) if (get(s, size, 3000) != i) bad++;
    put(c, &to, 77, min(size, second)); after = get(s, min(size, second), 3000);
    check(rc == 0 && now == second && !bad && after == 77, "udp to %d with %d of %d bytes waiting: size %d, %d bad, the next one %d",
          second, count, size, now, bad, after);
    closesocket(s); closesocket(c);
}
/* More comes than the buffer takes. What fits comes in order, and afterwards the socket still receives. */
static void full(int second)
{
    struct sockaddr_in to, from;
    SOCKET s = bound(&to), c = bound(&from);
    int i, last = -1, n, got = 0, order = 1, after;

    if (second) resize(s, second);
    for (i = 0; i < 100; i++) put(c, &to, i, 1000);
    Sleep(200);
    while ((n = get(s, 1000, 1000)) >= 0) { if (n <= last) order = 0; last = n; got++; }
    put(c, &to, 200, 500); after = get(s, 500, 3000);
    check(got > 0 && order && n == -1 && after == 200, "udp full at size %d, read empty: %s, the next one %d",
          second, order && n == -1 ? "in order" : "WRONG", after);
    note("udp size %d took %d of 100 datagrams of 1000 bytes", second, got);
    closesocket(s); closesocket(c);
}
/* Datagrams larger than the buffer. */
static void larger(int second, int size)
{
    struct sockaddr_in to, from;
    SOCKET s = bound(&to), c = bound(&from);
    int first, again, after;

    resize(s, second);
    put(c, &to, 1, size); first = get(s, size, 1000);
    put(c, &to, 2, size); again = get(s, size, 1000);
    put(c, &to, 3, second / 2); after = get(s, second / 2, 3000);
    check(after == 3, "udp size %d, after two of %d bytes one of %d comes: %d", second, size, second / 2, after);
    note("udp size %d: the two of %d bytes gave %d and %d", second, size, first, again);
    closesocket(s); closesocket(c);
}
/* The size changes between datagrams while another thread sends them. */
struct sender { SOCKET s; struct sockaddr_in to; int count; };
static DWORD WINAPI putting(void *arg)
{
    struct sender *p = arg;
    int i;
    for (i = 0; i < p->count; i++) { put(p->s, &p->to, i, 900); if (i % 3 == 0) Sleep(1); }
    return 0;
}
static void changing_datagrams(void)
{
    struct sender p;
    struct sockaddr_in from;
    SOCKET s = bound(&p.to);
    HANDLE t;
    int i, n, last = -1, got = 0, bad = 0, after;

    p.s = bound(&from); p.count = 250;
    t = CreateThread(NULL, 0, putting, &p, 0, NULL);
    for (i = 0; (n = get(s, 900, 1000)) != -1; i++)
    {
        if (n == -2 || n <= last) bad++; else last = n;
        got++;
        resize(s, i % 2 ? 8192 : 1000 + i % 5 * 1000);
    }
    WaitForSingleObject(t, WAIT); CloseHandle(t);
    put(p.s, &p.to, 251, 900); after = get(s, 900, 3000);
    check(got > 20 && !bad && after == 251, "udp size changes between datagrams: %s, %d bad, the next one %d", got > 20 ? "over 20" : "too few", bad, after);
    note("udp %d of 250 datagrams came", got);
    closesocket(s); closesocket(p.s);
}

static void callers_value(void)
{
    SOCKET c, s;
    int size = 20000, rc;

    if (!pair(&c, &s)) { check(0, "no connection"); return; }
    rc = setsockopt(s, SOL_SOCKET, SO_RCVBUF, (char *)&size, sizeof size);
    check(rc == 0 && size == 20000, "the caller's value stays %d", size);
    note("asked for 20000, size %d", size_of(s));
    closesocket(c); closesocket(s);
}

int main(void)
{
    WSADATA d;
    SOCKET s;

    WSAStartup(0x202, &d);
    s = socket(AF_INET, SOCK_DGRAM, 0); note("default size udp %d", size_of(s)); closesocket(s);
    s = socket(AF_INET, SOCK_STREAM, 0); note("default size tcp %d", size_of(s)); closesocket(s);
    callers_value();
    unread(0, 4096, 0, 0, 0);
    unread(0, 4096, 3000, 0, 0);
    unread(0, 1000, 6000, 0, 0);
    unread(0, 1000, 6000, 5500, 0);
    unread(0, 1000, 6000, 5000, 0);
    unread(0, 1, 5000, 100, 0);
    unread(1000, 8192, 0, 0, 0);
    unread(1000, 8192, 1000, 0, 0);
    unread(1000, 8192, 1000, 300, 0);
    unread(8192, 8192, 6000, 0, 0);
    unread(0, 1000, 6000, 0, 1);
    unread(1000, 8192, 900, 100, 1);
    waiting_reader(500);
    waiting_reader(8192);
    changing(400000, 0);
    changing(60000, 20);
    datagrams(4096, 0, 1000);
    datagrams(2000, 5, 1000);
    datagrams(8192, 5, 1000);
    datagrams(500, 3, 1400);
    full(0);
    full(2000);
    larger(1000, 1400);
    larger(1000, 3000); /* its note tells whether datagrams larger than a packet arrive */
    changing_datagrams();
    check(1, "all cases ran");
    DbgPrint("[RECVSIZE] done VERDICT=%s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    printf("[RECVSIZE] done VERDICT=%s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
