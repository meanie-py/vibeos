/* sendorder: several sends under way on one TCP connection arrive complete, once and in order, and each
 * one reports its full length. It connects to itself, so the same program runs on Windows 11.
 * Every byte's value follows from its place in the stream. A sent buffer is overwritten as soon as its
 * send has completed. */
#include <winsock2.h>
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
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
    struct reader r = { 0 };
    SOCKET c;
    HANDLE t;
    unsigned offset = 0, k;
    int i, bad = 0, refused = 0, taken = 0;
    DWORD start = GetTickCount();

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
    struct reader r = { 0 };
    struct writer w[2] = { { 0 } };
    HANDLE t, h[2];
    SOCKET c;
    int i;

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

int main(void)
{
    static const unsigned small[] = { 100, 1, 1460, 700, 3000 };
    static const unsigned mixed[] = { 3000, 20000, 100, 8192, 1, 65536, 5000, 8193, 4000 };
    static const unsigned large[] = { 100000, 30000 };
    WSADATA d;
    int nb;

    WSAStartup(MAKEWORD(2, 2), &d);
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
    say("done VERDICT=%s failures=%d", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
