/* Memory comes back after large transfers: a raw read of a disk, a read of a file without buffering,
 * and a socket's send and receive, each of 30 MB in one piece, and the file with 17 MB too. Every round uses a new buffer and
 * frees it. Three rounds in a row have to leave free memory as it was. Something else may still be
 * starting and take memory in the first ones, so there are up to eight; a piece that isn't given
 * back is missing after every round. arm64 may refuse the file's 30 MB for now: cdfs maps the whole
 * buffer, and there are too few system PTEs for that. Then the read has to fail and lose nothing. */
#include <winsock2.h>
#include <windows.h>
#include <stdio.h>
#define PIECE (30u << 20)
#define SMALL (17u << 20)
#define ROUNDS 3
#define MOST 8
static DWORD piece = PIECE; static BOOL may_refuse;
static int bad; static BOOL check; /* the contents are known: every ULONG holds its own number */
static void say(const char *f, ...)
{
    char b[400]; va_list v; va_start(v, f); _vsnprintf(b, sizeof b - 1, f, v); va_end(v); b[sizeof b - 1] = 0; OutputDebugStringA(b);
}
static LONGLONG avail(void)
{
    MEMORYSTATUSEX m = { sizeof m }; GlobalMemoryStatusEx(&m); return m.ullAvailPhys;
}
static char *fresh(void)
{
    char *b = VirtualAlloc(NULL, piece, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE); if (b) memset(b, 1, piece); return b;
}
/* One read of a whole piece. */
static DWORD from_file(HANDLE h, char *b, DWORD *got)
{
    SetFilePointer(h, 0, NULL, FILE_BEGIN); return ReadFile(h, b, piece, got, NULL) ? 0 : GetLastError();
}
static SOCKET ends[2];
static DWORD WINAPI receiver(void *arg)
{
    char *b = arg; DWORD got = 0; int n;
    while (got < piece && (n = recv(ends[1], b + got, piece - got, 0)) > 0) got += n;
    return got;
}
/* One send of a whole piece; the other end offers all of its buffer too. */
static DWORD through_socket(char *b, DWORD *got)
{
    char *in = fresh(); HANDLE t; DWORD sent = 0; int n;
    if (!in) return ERROR_NOT_ENOUGH_MEMORY;
    t = CreateThread(NULL, 0, receiver, in, 0, NULL); n = 0;
    while (sent < piece && (n = send(ends[0], b + sent, piece - sent, 0)) > 0) sent += n;
    if (n <= 0) shutdown(ends[0], SD_SEND);
    WaitForSingleObject(t, 120000); GetExitCodeThread(t, got); CloseHandle(t); VirtualFree(in, 0, MEM_RELEASE);
    return n > 0 ? 0 : WSAGetLastError();
}
static void way(const char *what, HANDLE h)
{
    LONGLONG now[MOST + 1], lost = 0; int i;
    for (i = 0; i <= MOST; i++) { /* the first round doesn't count: it loads what the way needs */
        char *b = fresh(); DWORD got = 0, e;
        if (!b) { say("[BIGTRANSFER] %s, round %d: no buffer, error %lu\n", what, i, GetLastError()); bad++; return; }
        e = h ? from_file(h, b, &got) : through_socket(b, &got);
        if (may_refuse && e == ERROR_NO_SYSTEM_RESOURCES && !got) say("[BIGTRANSFER] %s, round %d: refused\n", what, i);
        else if (check) { ULONG k = 0; while (k < piece / 4 && ((ULONG *)b)[k] == k) k++; if (k < piece / 4) { say("[BIGTRANSFER] %s, round %d: wrong contents at %lu\n", what, i, k * 4); bad++; } }
        VirtualFree(b, 0, MEM_RELEASE); Sleep(1000); now[i] = avail();
        say("[BIGTRANSFER] %s, round %d: error %lu, %lu MB, free %ld MB\n", what, i, e, got >> 20, (long)(now[i] >> 20));
        if ((e || got != piece) && !(may_refuse && e == ERROR_NO_SYSTEM_RESOURCES && !got)) bad++;
        if (i >= ROUNDS && (lost = (now[i - ROUNDS] - now[i]) / (1 << 20)) < 15) break;
    }
    if (lost >= 15) bad++;
    say("[BIGTRANSFER] %s: %ld MB less after the last %d rounds%s\n", what, (long)lost, ROUNDS, lost >= 15 ? " WRONG" : "");
}
static BOOL connected(void)
{
    WSADATA w; struct sockaddr_in a = { AF_INET }; int n = sizeof a; SOCKET l;
    if (WSAStartup(MAKEWORD(2, 2), &w)) return FALSE;
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK); l = socket(AF_INET, SOCK_STREAM, 0); ends[0] = socket(AF_INET, SOCK_STREAM, 0);
    if (bind(l, (void *)&a, sizeof a) || listen(l, 1) || getsockname(l, (void *)&a, &n) || connect(ends[0], (void *)&a, sizeof a)) return FALSE;
    ends[1] = accept(l, NULL, NULL); closesocket(l); return ends[1] != INVALID_SOCKET;
}
int main(void)
{
    char file[MAX_PATH]; HANDLE h;
    Sleep(20000); /* the desktop is still starting */
    say("[BIGTRANSFER] start: free %ld MB\n", (long)(avail() >> 20));
    h = CreateFileA("\\\\.\\PhysicalDrive0", GENERIC_READ, 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    if (h == INVALID_HANDLE_VALUE) h = CreateFileA("\\\\.\\CdRom0", GENERIC_READ, 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    if (h == INVALID_HANDLE_VALUE) { say("[BIGTRANSFER] no disk, error %lu\n", GetLastError()); bad++; }
    else { way("raw disk", h); CloseHandle(h); }
    GetWindowsDirectoryA(file, sizeof file); strcpy(file + 2, "\\bigtransfer\\big.bin"); check = TRUE;
    h = CreateFileA(file, GENERIC_READ, 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    if (h == INVALID_HANDLE_VALUE) { say("[BIGTRANSFER] %s doesn't open, error %lu\n", file, GetLastError()); bad++; }
    else {
        piece = SMALL; way("file without buffering, 17 MB", h); piece = PIECE;
#ifdef __aarch64__
        may_refuse = TRUE;
#endif
        way("file without buffering", h); may_refuse = FALSE; CloseHandle(h);
    }
    check = FALSE;
    if (!connected()) { say("[BIGTRANSFER] no connection, error %d\n", WSAGetLastError()); bad++; }
    else way("socket", NULL);
    say("[BIGTRANSFER] done %s\n", bad ? "FAIL" : "PASS");
    return bad != 0;
}
