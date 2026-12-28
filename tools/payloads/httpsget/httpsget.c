/* httpsget: wininet downloads from the host (server.py), so no result depends on the internet.
 * Each round fetches SIZE bytes over http and over https and checks every byte. Then: downloads whose
 * end is the server closing the connection, uploads (the server checks them), a reader that pauses with
 * a full window, and 4 and then MANY downloads at once, with the longest a thread of normal priority was
 * kept from running meanwhile.
 * Verdict: "[HTTPSGET] done VERDICT=PASS|FAIL". */
#include <windows.h>
#include <wininet.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>

#define SIZE 2400000
#define ROUNDS 5
#define MANY 12
#define PAUSE 5000

static LONG failures;
static HINTERNET session;

static void say(const char *fmt, ...)
{
    char line[400];
    int n = sprintf(line, "[HTTPSGET] ");
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line + n, sizeof line - n, fmt, ap);
    va_end(ap);
    OutputDebugStringA(line);
}

static BYTE pattern(DWORD at) /* the server repeats a 64 KB block */
{
    at &= 0xffff;
    return (BYTE)(at * 31 + (at >> 8));
}

static void fetch(const char *kind, int round, BOOL tls, BOOL until_close, DWORD pause)
{
    BYTE buf[4096];
    HINTERNET conn, req = NULL;
    DWORD flags = 0, len = sizeof flags, got = 0, total = 0, start = GetTickCount(), last = start, gap = 0, i;
    BOOL ok = FALSE;
    char path[32];

    sprintf(path, until_close ? "/close/%d" : "/%d", SIZE);
    conn = InternetConnectA(session, "10.0.2.2", tls ? 18443 : 18080, NULL, NULL, INTERNET_SERVICE_HTTP, 0, 0);
    if (conn)
        req = HttpOpenRequestA(conn, "GET", path, NULL, NULL, NULL,
                               INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | (tls ? INTERNET_FLAG_SECURE : 0), 0);
    if (req && tls && InternetQueryOptionA(req, INTERNET_OPTION_SECURITY_FLAGS, &flags, &len)) {
        /* The server's certificate is its own; this test is about the transfer. */
        flags |= SECURITY_FLAG_IGNORE_UNKNOWN_CA | SECURITY_FLAG_IGNORE_CERT_CN_INVALID | SECURITY_FLAG_IGNORE_REVOCATION;
        InternetSetOptionA(req, INTERNET_OPTION_SECURITY_FLAGS, &flags, sizeof flags);
    }
    if (!req || !HttpSendRequestA(req, NULL, 0, NULL, 0)) {
        say("FAIL %s round %d: no answer, err=%lu after %lums\n", kind, round, GetLastError(), GetTickCount() - start);
        goto out;
    }
    while ((ok = InternetReadFile(req, buf, sizeof buf, &got)) && got) {
        DWORD now = GetTickCount();
        if (now - last > gap) gap = now - last;
        last = now;
        for (i = 0; i < got; i++) {
            if (buf[i] != pattern(total + i)) {
                say("FAIL %s round %d: wrong byte at %lu\n", kind, round, total + i);
                goto out;
            }
        }
        total += got;
        if (pause) { Sleep(pause); last = GetTickCount(); pause = 0; }
    }
    if (ok && total == SIZE) {
        say("%s round %d: %lu bytes in %lums, longest gap %lums\n", kind, round, total, GetTickCount() - start, gap);
        InternetCloseHandle(req);
        InternetCloseHandle(conn);
        return;
    }
    say("FAIL %s round %d: %lu of %d bytes, err=%lu after %lums\n", kind, round, total, SIZE,
        ok ? 0 : GetLastError(), GetTickCount() - start);
out:
    InterlockedIncrement(&failures);
    if (req) InternetCloseHandle(req);
    if (conn) InternetCloseHandle(conn);
}

/* Sends SIZE bytes; the server answers "good" if every one is right. */
static void upload(int round)
{
    HINTERNET conn = InternetConnectA(session, "10.0.2.2", 18080, NULL, NULL, INTERNET_SERVICE_HTTP, 0, 0), req = NULL;
    BYTE *data = malloc(SIZE);
    char answer[8] = "";
    DWORD i, got = 0, start;

    for (i = 0; data && i < SIZE; i++) data[i] = pattern(i);
    if (conn) req = HttpOpenRequestA(conn, "POST", "/upload", NULL, NULL, NULL, INTERNET_FLAG_RELOAD, 0);
    start = GetTickCount();
    if (data && req && HttpSendRequestA(req, NULL, 0, data, SIZE) && InternetReadFile(req, answer, 4, &got) &&
        !strcmp(answer, "good"))
        say("upload round %d: %d bytes in %lums\n", round, SIZE, GetTickCount() - start);
    else {
        say("FAIL upload round %d: answer '%s', err=%lu after %lums\n", round, answer, GetLastError(), GetTickCount() - start);
        InterlockedIncrement(&failures);
    }
    if (req) InternetCloseHandle(req);
    if (conn) InternetCloseHandle(conn);
    free(data);
}

static DWORD WINAPI parallel(void *n)
{
    fetch("parallel http", (int)(INT_PTR)n, FALSE, FALSE, 0);
    return 0;
}

static volatile LONG ticking;
static DWORD WINAPI ticker(void *longest) /* wakes every millisecond, like a window with work to do */
{
    DWORD last = GetTickCount(), now;
    while (ticking) {
        Sleep(1);
        now = GetTickCount();
        if (now - last > *(DWORD *)longest) *(DWORD *)longest = now - last;
        last = now;
    }
    return 0;
}

static void at_once(int count)
{
    HANDLE thread[MANY], tick;
    DWORD longest = 0, start;
    int i;

    ticking = 1;
    tick = CreateThread(NULL, 0, ticker, &longest, 0, NULL);
    start = GetTickCount();
    for (i = 0; i < count; i++)
        thread[i] = CreateThread(NULL, 0, parallel, (void *)(INT_PTR)(i + 1), 0, NULL);
    WaitForMultipleObjects(count, thread, TRUE, INFINITE);
    ticking = 0;
    WaitForSingleObject(tick, INFINITE);
    say("%d at once: %lums, a normal thread waited at most %lums\n", count, GetTickCount() - start, longest);
}

int WINAPI WinMain(HINSTANCE inst, HINSTANCE prev, LPSTR cmd, int show)
{
    int round;

    session = InternetOpenA("httpsget", INTERNET_OPEN_TYPE_DIRECT, NULL, NULL, 0);
    say("start\n");
    if (!session) {
        say("FAIL InternetOpen err=%lu\n", GetLastError());
        failures++;
    } else {
        /* wininet allows two connections to one server. */
        DWORD most = MANY;
        InternetSetOptionA(NULL, INTERNET_OPTION_MAX_CONNS_PER_SERVER, &most, sizeof most);
        InternetSetOptionA(NULL, INTERNET_OPTION_MAX_CONNS_PER_1_0_SERVER, &most, sizeof most);
        for (round = 1; round <= ROUNDS; round++) {
            fetch("http", round, FALSE, FALSE, 0);
            fetch("https", round, TRUE, FALSE, 0);
        }
        fetch("http until close", 1, FALSE, TRUE, 0);
        fetch("https until close", 1, TRUE, TRUE, 0);
        upload(1);
        upload(2);
        fetch("paused http", 1, FALSE, FALSE, PAUSE);
        at_once(4);
        at_once(MANY);
    }
    say("done VERDICT=%s failures=%ld\n", failures ? "FAIL" : "PASS", failures);
    return 0;
}
