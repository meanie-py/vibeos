/* httpsget: wininet downloads from the host (server.py), so no result depends on the internet.
 * Each round fetches SIZE bytes over http and over https and checks every byte.
 * Verdict: "[HTTPSGET] done VERDICT=PASS|FAIL". */
#include <windows.h>
#include <wininet.h>
#include <stdio.h>
#include <stdarg.h>

#define SIZE 2400000
#define ROUNDS 5

static LONG failures;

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

static void fetch(HINTERNET session, int round, BOOL tls)
{
    const char *kind = tls ? "https" : "http";
    static BYTE buf[4096];
    HINTERNET conn, req = NULL;
    DWORD flags = 0, len = sizeof flags, got = 0, total = 0, start = GetTickCount(), last = start, gap = 0, i;
    BOOL ok = FALSE;
    char path[32];

    sprintf(path, "/%d", SIZE);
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
            DWORD at = (total + i) & 0xffff; /* the server repeats a 64 KB block */
            if (buf[i] != (BYTE)(at * 31 + (at >> 8))) {
                say("FAIL %s round %d: wrong byte at %lu\n", kind, round, total + i);
                goto out;
            }
        }
        total += got;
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
    failures++;
    if (req) InternetCloseHandle(req);
    if (conn) InternetCloseHandle(conn);
}

int WINAPI WinMain(HINSTANCE inst, HINSTANCE prev, LPSTR cmd, int show)
{
    HINTERNET session = InternetOpenA("httpsget", INTERNET_OPEN_TYPE_DIRECT, NULL, NULL, 0);
    int round;

    say("start\n");
    if (!session) { say("FAIL InternetOpen err=%lu\n", GetLastError()); failures++; }
    for (round = 1; session && round <= ROUNDS; round++) {
        fetch(session, round, FALSE);
        fetch(session, round, TRUE);
    }
    say("done VERDICT=%s failures=%ld\n", failures ? "FAIL" : "PASS", failures);
    return 0;
}
