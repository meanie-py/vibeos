/* sendorder: several sends under way on one TCP connection arrive complete, once and in order, and each
 * one reports its full length. Then: how a connection ends, for the side that reads and the side that
 * closes. It connects to itself, so the same program runs on Windows 11.
 * Every byte's value follows from its place in the stream. A sent buffer is overwritten as soon as its
 * send has completed. */
#include <winsock2.h>
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define WAIT 60000
#define BLOCK 5000

NTSYSAPI ULONG __cdecl DbgPrint(const char *, ...);
static int failures;

static void say(const char *format, ...)
{
    char line[400];
    va_list args;

    va_start(args, format);
    _vsnprintf(line, sizeof line - 1, format, args);
    va_end(args);
    line[sizeof line - 1] = 0;
    DbgPrint("[SENDORDER] %s\n", line);
    printf("[SENDORDER] %s\n", line);
    fflush(stdout);
}

static void check(int good, const char *format, ...)
{
    char line[300];
    va_list args;

    va_start(args, format);
    _vsnprintf(line, sizeof line - 1, format, args);
    va_end(args);
    line[sizeof line - 1] = 0;
    if (!good)
        failures++;
    say("%s %s", good ? "ok  " : "FAIL", line);
}

static unsigned char at(unsigned offset)
{
    return (unsigned char)(offset * 31 + (offset >> 8) + (offset >> 16));
}

struct reader
{
    SOCKET s;
    int blocks;            /* blocks of two writers instead of one stream */
    unsigned total, wrong; /* wrong: place of the first wrong byte, or ~0 */
    unsigned next[2];
};

/* Reads until the other side closes. Starts late and pauses, so that sends pile up. */
static DWORD WINAPI reading(void *arg)
{
    struct reader *r = arg;
    static unsigned char block[BLOCK];
    unsigned char part[4096];
    int n, i;

    Sleep(300);
    while ((n = recv(r->s, (char *)part, sizeof part, 0)) > 0)
    {
        for (i = 0; i < n; i++, r->total++)
        {
            if (!r->blocks)
            {
                if (part[i] != at(r->total) && r->wrong == ~0u)
                    r->wrong = r->total;
                continue;
            }
            block[r->total % BLOCK] = part[i];
            if (r->total % BLOCK == BLOCK - 1)
            {
                int who = block[0] & 1, k;
                unsigned start = r->next[who]++ * BLOCK;

                for (k = 1; k < BLOCK; k++)
                    if (block[k] != (unsigned char)(at(start + k) ^ (who ? 0xff : 0)) && r->wrong == ~0u)
                        r->wrong = r->total;
            }
        }
        if (r->total % 7 == 0)
            Sleep(1);
    }
    return n;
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
    *client = WSASocketA(AF_INET, SOCK_STREAM, 0, NULL, 0, WSA_FLAG_OVERLAPPED);
    if (connect(*client, (struct sockaddr *)&a, sizeof a))
        return 0;
    *server = accept(l, NULL, NULL);
    closesocket(l);
    return *server != INVALID_SOCKET;
}

struct op
{
    WSAOVERLAPPED o;
    unsigned size;
    unsigned char *data;
    int done;
};

static void finish(struct op *op, int n, int *bad)
{
    if (op->done)
        return;
    op->done = 1;
    if (WaitForSingleObject(op->o.hEvent, WAIT) != WAIT_OBJECT_0)
        say("send %d of %u never completed", n, op->size), ++*bad;
    else
    {
        if (op->o.Internal || op->o.InternalHigh != op->size)
            say("send %d of %u: status %lx, %lu sent", n, op->size, (unsigned long)op->o.Internal,
                (unsigned long)op->o.InternalHigh),
                ++*bad;
        memset(op->data, 0xEE, op->size);
    }
}

/* `mixed`: plain non-blocking sends between the overlapped ones. */
static void overlapped(const char *name, const unsigned *sizes, int kinds, int count, int nonblocking, int mixed)
{
    static struct op ops[64];
    static struct reader r; /* static: a thread that never ends keeps using it */
    SOCKET c;
    HANDLE t;
    unsigned offset = 0, k;
    int i, bad = 0, refused = 0, taken = 0;
    DWORD start = GetTickCount();

    memset(&r, 0, sizeof r);
    if (!pair(&c, &r.s))
    {
        check(0, "%s: no connection, error %d", name, WSAGetLastError());
        return;
    }
    if (nonblocking)
    {
        u_long on = 1;
        ioctlsocket(c, FIONBIO, &on);
    }
    r.wrong = ~0u;
    t = CreateThread(NULL, 0, reading, &r, 0, NULL);
    memset(ops, 0, sizeof ops);
    for (i = 0; i < count; i++)
    {
        struct op *op = &ops[i];
        WSABUF b;
        DWORD sent = 0;

        op->size = sizes[i % kinds];
        op->data = HeapAlloc(GetProcessHeap(), 0, op->size);
        op->o.hEvent = CreateEventA(NULL, TRUE, FALSE, NULL);
        for (k = 0; k < op->size; k++)
            op->data[k] = at(offset + k);
        offset += op->size;
        b.len = op->size;
        b.buf = (char *)op->data;
        if (WSASend(c, &b, 1, &sent, 0, &op->o, NULL) && WSAGetLastError() != WSA_IO_PENDING)
        {
            say("send %d of %u: error %d", i, op->size, WSAGetLastError());
            op->done = 1;
            bad++;
        }
        if (mixed)
        {
            unsigned char small[700];
            int n;

            for (k = 0; k < sizeof small; k++)
                small[k] = at(offset + k);
            n = send(c, (char *)small, sizeof small, 0);
            if (n > 0)
                offset += n, taken++;
            else if (WSAGetLastError() == WSAEWOULDBLOCK)
                refused++;
            else
                say("plain send %d: error %d", i, WSAGetLastError()), bad++;
        }
        if (i % 5 == 4)
            Sleep(i % 3 * 20);
    }
    for (i = 0; i < count; i++)
        finish(&ops[i], i, &bad);
    shutdown(c, SD_SEND);
    if (WaitForSingleObject(t, WAIT) != WAIT_OBJECT_0)
        say("the reader is still waiting"), bad++;
    check(!bad && r.total == offset && r.wrong == ~0u,
          "%s: %d sends, %u of %u bytes arrived, first wrong %d, bad completions %d, plain %d taken %d refused, %lu ms",
          name, count, r.total, offset, (int)r.wrong, bad, taken, refused, GetTickCount() - start);
    closesocket(c);
    closesocket(r.s);
    for (i = 0; i < count; i++)
    {
        CloseHandle(ops[i].o.hEvent);
        if (!bad)
            HeapFree(GetProcessHeap(), 0, ops[i].data);
    }
}

struct writer
{
    SOCKET s;
    int who, count, bad;
};

static DWORD WINAPI writing(void *arg)
{
    struct writer *w = arg;
    unsigned char block[BLOCK];
    int i, k, n;

    for (i = 0; i < w->count; i++)
    {
        block[0] = (unsigned char)w->who;
        for (k = 1; k < BLOCK; k++)
            block[k] = (unsigned char)(at(i * BLOCK + k) ^ (w->who ? 0xff : 0));
        n = send(w->s, (char *)block, BLOCK, 0);
        if (n != BLOCK)
        {
            say("writer %d, block %d: %d sent, error %d", w->who, i, n, WSAGetLastError());
            w->bad++;
            if (n < 0)
                break;
        }
    }
    return 0;
}

static void two_threads(void)
{
    static struct reader r; /* static: a thread that never ends keeps using it */
    struct writer w[2] = { { 0 } };
    HANDLE t, h[2];
    SOCKET c;
    int i;

    memset(&r, 0, sizeof r);
    if (!pair(&c, &r.s))
    {
        check(0, "two threads: no connection, error %d", WSAGetLastError());
        return;
    }
    r.blocks = 1;
    r.wrong = ~0u;
    t = CreateThread(NULL, 0, reading, &r, 0, NULL);
    for (i = 0; i < 2; i++)
    {
        w[i].s = c;
        w[i].who = i;
        w[i].count = 60;
        h[i] = CreateThread(NULL, 0, writing, &w[i], 0, NULL);
    }
    if (WaitForMultipleObjects(2, h, TRUE, 2 * WAIT) == WAIT_TIMEOUT)
        say("a writer is still waiting"), w[0].bad++;
    shutdown(c, SD_SEND);
    if (WaitForSingleObject(t, WAIT) != WAIT_OBJECT_0)
        say("the reader is still waiting"), w[0].bad++;
    check(!w[0].bad && !w[1].bad && r.total == 120 * BLOCK && r.wrong == ~0u,
          "two threads: %u of %u bytes arrived, first wrong %d, bad sends %d and %d", r.total, 120 * BLOCK,
          (int)r.wrong, w[0].bad, w[1].bad);
    closesocket(c);
    closesocket(r.s);
}

/* The peer sends 10 bytes and closes, in order or with a reset. */
static DWORD WINAPI one_more(void *arg)
{
    struct reader *r = arg;
    char b[16];

    r->total = recv(r->s, b, sizeof b, 0);
    r->wrong = r->total == ~0u ? WSAGetLastError() : 0;
    return 0;
}

static void closing(const char *name, int reset, int pending, unsigned want, unsigned want_error)
{
    static struct reader r;
    struct linger hard = { 1, 0 };
    char b[16];
    HANDLE t = NULL;
    SOCKET c;
    int first;

    memset(&r, 0, sizeof r);
    if (!pair(&c, &r.s))
    {
        check(0, "%s: no connection, error %d", name, WSAGetLastError());
        return;
    }
    send(c, "0123456789", 10, 0);
    first = recv(r.s, b, sizeof b, 0);
    if (pending)
    {
        t = CreateThread(NULL, 0, one_more, &r, 0, NULL);
        Sleep(300);
    }
    if (reset)
        setsockopt(c, SOL_SOCKET, SO_LINGER, (char *)&hard, sizeof hard);
    closesocket(c);
    if (!pending)
    {
        Sleep(300);
        t = CreateThread(NULL, 0, one_more, &r, 0, NULL);
    }
    if (WaitForSingleObject(t, 10000) != WAIT_OBJECT_0)
        check(0, "%s: recv still waits after 10 s", name);
    else
        check(first == 10 && r.total == want && r.wrong == want_error, "%s: first %d bytes, then %d, error %u", name,
              first, (int)r.total, r.wrong);
    closesocket(r.s);
}

/* Reads to the end in parts of `part` bytes. Returns what the last recv did: 0, or its error. */
static int drain(SOCKET s, int part, unsigned *total, unsigned *wrong)
{
    static char b[4096];
    int n, i;

    *total = 0;
    *wrong = ~0u;
    while ((n = recv(s, b, part, 0)) > 0)
        for (i = 0; i < n; i++, ++*total)
            if ((unsigned char)b[i] != at(*total) && *wrong == ~0u)
                *wrong = *total;
    return n ? WSAGetLastError() : 0;
}

struct sender
{
    SOCKET s;
    unsigned size;
    int how; /* SD_SEND or SD_BOTH before closesocket, or -1 */
};

static DWORD WINAPI send_and_close(void *arg)
{
    struct sender *w = arg;
    static unsigned char data[200000];
    unsigned i, done = 0;
    int n;

    for (i = 0; i < w->size; i++)
        data[i] = at(i);
    while (done < w->size && (n = send(w->s, (char *)data + done, w->size - done, 0)) > 0)
        done += n;
    if (w->how >= 0)
        shutdown(w->s, w->how);
    closesocket(w->s);
    return done;
}

/* One side sends `size` bytes and closes at once. The other has perhaps ended its own stream before
 * (`half`), and reads `wait` ms later, `part` bytes at a time. */
static void ending(const char *name, unsigned size, int how, int half, DWORD wait, int part)
{
    static struct sender w;
    DWORD timeout = 20000, sent = 0;
    unsigned total, wrong;
    int end, again;
    char b[1];
    SOCKET c;
    HANDLE t;

    if (!pair(&c, &w.s))
    {
        check(0, "%s: no connection, error %d", name, WSAGetLastError());
        return;
    }
    w.size = size;
    w.how = how;
    if (half)
        shutdown(c, SD_SEND);
    t = CreateThread(NULL, 0, send_and_close, &w, 0, NULL);
    Sleep(wait);
    setsockopt(c, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
    end = drain(c, part, &total, &wrong);
    again = recv(c, b, 1, 0) ? WSAGetLastError() : 0;
    WaitForSingleObject(t, WAIT);
    GetExitCodeThread(t, &sent);
    check(sent == size && total == size && wrong == ~0u && !end && !again,
          "%s: %lu of %u sent, %u arrived, first wrong %d, end %d, once more %d", name, (unsigned long)sent, size, total,
          (int)wrong, end, again);
    closesocket(c);
}

/* The peer has ended its stream; ours goes on. */
static void still_sending(void)
{
    static struct sender w;
    DWORD timeout = 20000;
    unsigned total, wrong;
    int end, ours;
    char b[1];
    SOCKET c;

    if (!pair(&c, &w.s))
    {
        check(0, "send after the peer's end: no connection, error %d", WSAGetLastError());
        return;
    }
    shutdown(c, SD_SEND);
    ours = recv(w.s, b, 1, 0) ? WSAGetLastError() : 0;
    w.size = 100000;
    w.how = SD_SEND;
    CloseHandle(CreateThread(NULL, 0, send_and_close, &w, 0, NULL));
    setsockopt(c, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
    end = drain(c, 4096, &total, &wrong);
    check(!ours && total == 100000 && wrong == ~0u && !end, "send after the peer's end %d: %u arrived, first wrong %d, end %d",
          ours, total, (int)wrong, end);
    closesocket(c);
}

/* The peer closes with part of its data still in its own buffers, and we read a good minute later. */
static void read_late(void)
{
    static struct sender w;
    DWORD timeout = 20000;
    unsigned total, wrong;
    int end;
    SOCKET s;

    if (!pair(&w.s, &s))
    {
        check(0, "read 70 s later: no connection, error %d", WSAGetLastError());
        return;
    }
    w.size = 16000;
    w.how = -1;
    CloseHandle(CreateThread(NULL, 0, send_and_close, &w, 0, NULL));
    Sleep(70000);
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
    end = drain(s, 4096, &total, &wrong);
    check(total == 16000 && wrong == ~0u && !end, "read 70 s after the close: %u arrived, first wrong %d, end %d", total,
          (int)wrong, end);
    closesocket(s);
}

/* The peer connects, sends and closes before accept. */
static void before_accept(void)
{
    SOCKET l = socket(AF_INET, SOCK_STREAM, 0), c = socket(AF_INET, SOCK_STREAM, 0), s;
    static struct sender w;
    struct sockaddr_in a;
    int len = sizeof a, end;
    DWORD timeout = 20000;
    unsigned total, wrong;

    memset(&a, 0, sizeof a);
    a.sin_family = AF_INET;
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    bind(l, (struct sockaddr *)&a, sizeof a);
    listen(l, 5);
    getsockname(l, (struct sockaddr *)&a, &len);
    connect(c, (struct sockaddr *)&a, sizeof a);
    w.s = c;
    w.size = 1000;
    w.how = -1;
    send_and_close(&w);
    Sleep(1000);
    s = accept(l, NULL, NULL);
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
    end = drain(s, 4096, &total, &wrong);
    check(total == 1000 && wrong == ~0u && !end, "closed before accept: %u arrived, first wrong %d, end %d", total,
          (int)wrong, end);
    closesocket(s);
    closesocket(l);
}

/* A server closes its connection and its listener and listens on the same port again at once, as when
 * it restarts. `unread`: the old client has not yet read what it was sent, and still gets it. */
static void same_port(const char *name, int reuse, int unread)
{
    SOCKET l = socket(AF_INET, SOCK_STREAM, 0), again = socket(AF_INET, SOCK_STREAM, 0), s, c, c2, s2;
    static struct sender w;
    struct sockaddr_in a;
    int len = sizeof a, on = 1, bound, listening, joined, end;
    DWORD timeout = 10000;
    unsigned total, wrong;
    char b[4] = "";

    memset(&a, 0, sizeof a);
    a.sin_family = AF_INET;
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (reuse)
        setsockopt(l, SOL_SOCKET, SO_REUSEADDR, (char *)&on, sizeof on);
    bind(l, (struct sockaddr *)&a, sizeof a);
    listen(l, 5);
    getsockname(l, (struct sockaddr *)&a, &len);
    c = socket(AF_INET, SOCK_STREAM, 0);
    connect(c, (struct sockaddr *)&a, sizeof a);
    s = accept(l, NULL, NULL);
    setsockopt(c, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
    w.s = s;
    w.size = 9000;
    w.how = -1;
    send_and_close(&w);
    closesocket(l);
    if (!unread)
        drain(c, 4096, &total, &wrong);
    if (reuse)
        setsockopt(again, SOL_SOCKET, SO_REUSEADDR, (char *)&on, sizeof on);
    bound = bind(again, (struct sockaddr *)&a, sizeof a) ? WSAGetLastError() : 0;
    listening = listen(again, 5) ? WSAGetLastError() : 0;
    c2 = socket(AF_INET, SOCK_STREAM, 0);
    joined = connect(c2, (struct sockaddr *)&a, sizeof a) ? WSAGetLastError() : 0;
    if (!bound && !listening && !joined)
    {
        s2 = accept(again, NULL, NULL);
        send(c2, "new", 4, 0);
        setsockopt(s2, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
        recv(s2, b, sizeof b, 0);
        closesocket(s2);
    }
    end = unread ? drain(c, 4096, &total, &wrong) : 0;
    check(!bound && !listening && !joined && !strcmp(b, "new") && total == 9000 && wrong == ~0u && !end,
          "%s: bind %d, listen %d, connect %d, new one got '%s', old one %u bytes, first wrong %d, end %d", name, bound,
          listening, joined, b, total, (int)wrong, end);
    closesocket(c2);
    closesocket(c);
    closesocket(again);
}

/* `sendorder PORT EXITS`: connects, sends 10000 bytes, then exits without closing or waits to be killed. */
static int child(int port, int exits)
{
    SOCKET s = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in a;
    static char data[10000];

    memset(&a, 0, sizeof a);
    a.sin_family = AF_INET;
    a.sin_port = htons((u_short)port);
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (connect(s, (struct sockaddr *)&a, sizeof a))
        return 1;
    send(s, data, sizeof data, 0);
    if (!exits)
        Sleep(WAIT);
    ExitProcess(0);
}

static void process_ends(const char *name, int exits, int unread)
{
    SOCKET l = socket(AF_INET, SOCK_STREAM, 0), s;
    PROCESS_INFORMATION pi;
    STARTUPINFOA si = { sizeof si };
    struct sockaddr_in a;
    char path[MAX_PATH], line[MAX_PATH + 40], b[4096];
    int len = sizeof a, got = 0, n = 0, end;
    DWORD timeout = 20000;

    memset(&a, 0, sizeof a);
    a.sin_family = AF_INET;
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    bind(l, (struct sockaddr *)&a, sizeof a);
    listen(l, 1);
    getsockname(l, (struct sockaddr *)&a, &len);
    GetModuleFileNameA(NULL, path, sizeof path);
    sprintf(line, "\"%s\" %d %d", path, ntohs(a.sin_port), exits);
    if (!CreateProcessA(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
    {
        check(0, "%s: no process, error %lu", name, GetLastError());
        return;
    }
    s = accept(l, NULL, NULL);
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
    while (!unread && got < 10000 && (n = recv(s, b, sizeof b, 0)) > 0)
        got += n;
    Sleep(500);
    if (!exits)
        TerminateProcess(pi.hProcess, 0);
    WaitForSingleObject(pi.hProcess, WAIT);
    Sleep(500);
    while ((n = recv(s, b, sizeof b, 0)) > 0)
        got += n;
    end = n ? WSAGetLastError() : 0;
    /* Windows 11 drops what was unread when the reset came; vibeos still delivers it. */
    check((got == 10000 || (unread && !got)) && end == WSAECONNRESET, "%s: %d arrived, end %d", name, got, end);
    closesocket(s);
    closesocket(l);
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
}

static DWORD WINAPI close_it(void *s)
{
    closesocket((SOCKET)s);
    return 0;
}

/* A waiting recv is cancelled while the peer closes. Either may win, and it completes exactly once. */
static void cancelled(int count)
{
    int i, ended = 0, stopped = 0, other = 0, never = 0, twice = 0, after = 0;

    for (i = 0; i < count; i++)
    {
        static struct { WSAOVERLAPPED o; char b[16]; } r;
        WSABUF buffer = { sizeof r.b, r.b };
        OVERLAPPED *which = NULL;
        DWORD n = 0, flags = 0, timeout = 5000, error;
        ULONG_PTR key;
        SOCKET c, s;
        HANDLE port, t;
        BOOL ok;

        if (!pair(&c, &s))
        {
            other++;
            continue;
        }
        memset(&r, 0, sizeof r);
        port = CreateIoCompletionPort((HANDLE)c, NULL, 0, 1);
        if (WSARecv(c, &buffer, 1, NULL, &flags, &r.o, NULL) && WSAGetLastError() != WSA_IO_PENDING)
            other++;
        t = CreateThread(NULL, 0, close_it, (void *)s, 0, NULL);
        if (i % 4 == 1)
            Sleep(0);
        else if (i % 4 == 2)
            Sleep(1);
        else if (i % 4 == 3)
            WaitForSingleObject(t, WAIT);
        CancelIoEx((HANDLE)c, &r.o);
        ok = GetQueuedCompletionStatus(port, &n, &key, &which, 10000);
        error = ok ? 0 : GetLastError();
        if (!which)
            never++;
        else if (ok && !n)
            ended++;
        else if (error == ERROR_OPERATION_ABORTED)
            stopped++;
        else
            other++;
        WaitForSingleObject(t, WAIT);
        which = NULL;
        GetQueuedCompletionStatus(port, &n, &key, &which, 20);
        if (which)
            twice++;
        setsockopt(c, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
        if (recv(c, r.b, sizeof r.b, 0))
            after++;
        closesocket(c);
        CloseHandle(port);
        CloseHandle(t);
    }
    check(ended + stopped == count && !twice && !after,
          "recv cancelled while the peer closes, %d times: %d ended, %d cancelled, %d other, %d never, %d twice, then no end %d",
          count, ended, stopped, other, never, twice, after);
}

int main(int argc, char **argv)
{
    static const unsigned small[] = { 100, 1, 1460, 700, 3000 };
    static const unsigned mixed[] = { 3000, 20000, 100, 8192, 1, 65536, 5000, 8193, 4000 };
    static const unsigned large[] = { 100000, 30000 };
    WSADATA d;
    int nb;

    WSAStartup(MAKEWORD(2, 2), &d);
    if (argc == 3)
        return child(atoi(argv[1]), atoi(argv[2]));
    for (nb = 0; nb < 2; nb++)
    {
        const char *kind = nb ? "non-blocking" : "blocking";
        char name[60];

        sprintf(name, "%s, small", kind);
        overlapped(name, small, 5, 60, nb, 0);
        sprintf(name, "%s, mixed sizes", kind);
        overlapped(name, mixed, 9, 45, nb, 0);
        sprintf(name, "%s, large", kind);
        overlapped(name, large, 2, 6, nb, 0);
    }
    overlapped("non-blocking, plain sends between", mixed, 9, 45, 1, 1);
    two_threads();
    ending("shutdown, closesocket", 200000, SD_SEND, 0, 0, 4096);
    ending("closesocket at once", 200000, -1, 0, 0, 4096);
    ending("closesocket at once, read later", 40000, -1, 0, 2000, 4096);
    ending("closesocket at once, small parts", 5000, -1, 0, 500, 7);
    ending("shutdown both", 40000, SD_BOTH, 0, 500, 4096);
    ending("our end first", 40000, -1, 1, 500, 4096);
    ending("our end first, read 15 s later", 40000, -1, 1, 15000, 4096);
    /* All of it fits in the receiver's buffers, so its connection is over long before the read. */
    ending("our end first, 14000 read 15 s later", 14000, -1, 1, 15000, 4096);
    still_sending();
    read_late();
    before_accept();
    closing("closed while recv waits", 0, 1, 0, 0);
    closing("closed before recv", 0, 0, 0, 0);
    closing("reset while recv waits", 1, 1, ~0u, WSAECONNRESET);
    closing("reset before recv", 1, 0, ~0u, WSAECONNRESET);
    same_port("same port again", 0, 0);
    same_port("same port again, SO_REUSEADDR", 1, 0);
    same_port("same port again, old data unread", 0, 1);
    same_port("same port again, old data unread, SO_REUSEADDR", 1, 1);
    process_ends("process killed", 0, 0);
    process_ends("process killed, data unread", 0, 1);
    process_ends("process exits", 1, 0);
    process_ends("process exits, data unread", 1, 1);
    cancelled(400);
    say("done VERDICT=%s failures=%d", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
