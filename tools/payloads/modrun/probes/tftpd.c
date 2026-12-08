/*
 * tftpd probe for suites/tftpd.yaml. Staged twice: as tftpd_c_probe.exe it drives the pre-flip
 * C (tftpd_c.exe, from c_oracle.cmake, staged beside it); as tftpd_probe.exe the shipped Rust
 * (%SystemRoot%\system32\tftpd.exe). processRequest, the 1,015-line request loop, only runs
 * when a client talks to the server, which nothing on the livecd does.
 *
 * The livecd is read-only and init() reads `<exe>.ini` beside the exe, so it copies the
 * server to a writable directory (%TEMP%, else C:\) as tftpd.exe -- the same path for both
 * variants -- writes the ini and a fresh home directory there, starts `tftpd.exe -v`, and plays a TFTP client over loopback UDP: reads (small,
 * multi-block, exact multiple of the block size, missing, netascii), option negotiation
 * (blksize/tsize/timeout, an undersized blksize), a write then read-back, an overwrite refusal
 * and malformed requests. Every reply prints as values only (opcode, block or error code,
 * length, an FNV-1a hash of the payload, error text), so both variants' output must match
 * byte for byte.
 */
#include <winsock2.h>
#include <windows.h>
#include <stdio.h>
#include <string.h>

#define PORT 6969

static char base[MAX_PATH], home[MAX_PATH];
static SOCKET sock;
static struct sockaddr_in server;

static unsigned fnv(const unsigned char *p, int n)
{
    unsigned h = 2166136261u;
    while (n-- > 0)
        h = (h ^ *p++) * 16777619u;
    return h;
}

static void put_file(const char *name, const char *data, int len)
{
    char path[MAX_PATH];
    FILE *f;
    sprintf(path, "%s\\%s", home, name);
    f = fopen(path, "wb");
    if (f) {
        fwrite(data, 1, len, f);
        fclose(f);
    }
}

/* Copies `src` to <writable>\\tftp_probe\\tftpd.exe and fills `server` with that path. */
static int setup(const char *src, const char *variant, char *server)
{
    char ini[MAX_PATH], tmp[MAX_PATH];
    char big[1100];
    char exact[512];
    FILE *f = NULL;
    int i, c;
    GetTempPathA(sizeof tmp, tmp);
    for (c = 0; c < 2 && !f; c++) {
        const char *root = c == 0 ? tmp : "C:\\";
        size_t n = strlen(root);
        sprintf(base, "%s%stftp_probe", root, n && root[n - 1] == '\\' ? "" : "\\");
        CreateDirectoryA(base, NULL);
        sprintf(ini, "%s\\%s", base, variant);
        CreateDirectoryA(ini, NULL);
        strcat(ini, "\\tftpd.ini");
        f = fopen(ini, "w");
    }
    if (!f) {
        printf("no writable directory for the server\n");
        return 0;
    }
    sprintf(home, "%s\\home", base);
    fprintf(f, "[LISTEN-ON]\n127.0.0.1:%d\n[HOME]\n%s\n[TFTP-OPTIONS]\n"
               "Read=Y\nWrite=Y\nOverwrite=N\ntimeout=2\n", PORT, home);
    fclose(f);
    /* Each variant its own copy: a terminated server's image can stay mapped a while
     * (ERROR_USER_MAPPED_FILE), so the second variant cannot overwrite the first's. */
    sprintf(tmp, "%s\\%s", base, variant);
    CreateDirectoryA(tmp, NULL);
    sprintf(server, "%s\\tftpd.exe", tmp);
    /* The livecd's files are read-only and CopyFile keeps the attribute: without this the
     * second variant cannot replace the first one's copy (ERROR_ACCESS_DENIED). */
    SetFileAttributesA(server, FILE_ATTRIBUTE_NORMAL);
    if (!CopyFileA(src, server, FALSE)) {
        printf("cannot copy the server: %lu\n", GetLastError());
        return 0;
    }
    CreateDirectoryA(home, NULL);
    sprintf(tmp, "%s\\up.txt", home);
    DeleteFileA(tmp);
    for (i = 0; i < (int)sizeof big; i++)
        big[i] = (char)(i * 7 + 3);
    for (i = 0; i < (int)sizeof exact; i++)
        exact[i] = (char)(255 - i);
    put_file("hello.txt", "hello tftp\n", 11);
    put_file("big.bin", big, sizeof big);
    put_file("exact512.bin", exact, sizeof exact);
    put_file("lines.txt", "a\nb\r\nc", 6);
    return 1;
}

/* A fresh client socket per case: the server keys a transfer on the client's address. */
static void new_client(void)
{
    struct sockaddr_in me;
    DWORD ms = 3000;
    if (sock != INVALID_SOCKET && sock != 0)
        closesocket(sock);
    sock = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    memset(&me, 0, sizeof me);
    me.sin_family = AF_INET;
    me.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    bind(sock, (struct sockaddr *)&me, sizeof me);
    setsockopt(sock, SOL_SOCKET, SO_RCVTIMEO, (const char *)&ms, sizeof ms);
}

/* One reply: printed; returns its length (-1 on timeout) and the sender in *from. */
static int recv_one(unsigned char *buf, int cap, struct sockaddr_in *from)
{
    int fl = sizeof *from;
    int n = recvfrom(sock, (char *)buf, cap, 0, (struct sockaddr *)from, &fl);
    if (n < 0) {
        printf("  timeout\n");
        return -1;
    }
    if (n < 4) {
        printf("  short reply len=%d\n", n);
        return n;
    }
    {
        int op = buf[0] << 8 | buf[1], arg = buf[2] << 8 | buf[3];
        if (op == 5)
            printf("  ERROR code=%d msg=\"%.*s\"\n", arg, n - 5 > 0 ? n - 5 : 0, (char *)buf + 4);
        else if (op == 6) {
            int i;
            printf("  OACK");
            for (i = 2; i < n; i++)
                putchar(buf[i] ? buf[i] : '|');
            putchar('\n');
        } else
            printf("  op=%d arg=%d len=%d hash=%08x\n", op, arg, n - 4, fnv(buf + 4, n - 4));
    }
    return n;
}

static void send_to(const struct sockaddr_in *to, const unsigned char *p, int n)
{
    sendto(sock, (const char *)p, n, 0, (const struct sockaddr *)to, sizeof *to);
}

static void ack(const struct sockaddr_in *to, int block)
{
    unsigned char a[4] = {0, 4, (unsigned char)(block >> 8), (unsigned char)block};
    send_to(to, a, 4);
}

static int request(int op, const char *file, const char *mode, const char *opts, int optslen,
                   unsigned char *out)
{
    int n = 2;
    out[0] = 0;
    out[1] = (unsigned char)op;
    strcpy((char *)out + n, file);
    n += (int)strlen(file) + 1;
    strcpy((char *)out + n, mode);
    n += (int)strlen(mode) + 1;
    memcpy(out + n, opts, optslen);
    return n + optslen;
}

/* Read `file`: ACK every DATA until a short block, at most 8 blocks. */
static void read_case(const char *label, const char *file, const char *mode, const char *opts,
                      int optslen, int blksize)
{
    unsigned char req[256], buf[2048];
    struct sockaddr_in from;
    int n, k;
    printf("%s\n", label);
    new_client();
    send_to(&server, req, request(1, file, mode, opts, optslen, req));
    for (k = 0; k < 8; k++) {
        n = recv_one(buf, sizeof buf, &from);
        if (n < 4)
            return;
        if (buf[1] == 6) { /* OACK: acknowledge block 0 */
            ack(&from, 0);
            continue;
        }
        if (buf[1] != 3)
            return;
        ack(&from, buf[2] << 8 | buf[3]);
        if (n - 4 < blksize)
            return;
    }
}

static void raw_case(const char *label, const unsigned char *p, int n)
{
    unsigned char buf[2048];
    struct sockaddr_in from;
    printf("%s\n", label);
    new_client();
    send_to(&server, p, n);
    recv_one(buf, sizeof buf, &from);
}

static void write_case(const char *label, const char *file, const char *payload)
{
    unsigned char req[256], buf[2048], data[600];
    struct sockaddr_in from;
    int n, len = (int)strlen(payload);
    printf("%s\n", label);
    new_client();
    send_to(&server, req, request(2, file, "octet", "", 0, req));
    n = recv_one(buf, sizeof buf, &from);
    if (n < 4 || buf[1] != 4)
        return;
    data[0] = 0;
    data[1] = 3;
    data[2] = 0;
    data[3] = 1;
    memcpy(data + 4, payload, len);
    send_to(&from, data, len + 4);
    recv_one(buf, sizeof buf, &from);
}

/* Is UDP over loopback delivered at all, and does select() see it arrive (the server waits in
 * select)? One datagram between two local sockets: 0 = lost, 1 = recv only, 2 = select too. */
static SOCKET made;
static HANDLE made_ready, made_release;

/* tftpd creates and binds its listening socket in its init thread, then selects on it from
 * the main thread: do the same. */
static DWORD WINAPI make_socket(void *unused)
{
    struct sockaddr_in addr;
    (void)unused;
    made = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    bind(made, (struct sockaddr *)&addr, sizeof addr);
    if (made_release) { /* stay alive until the datagram has been received */
        SetEvent(made_ready);
        WaitForSingleObject(made_release, INFINITE);
    }
    return 0;
}

/* cross_thread: 0 same thread, 1 another thread that has EXITED, 2 another thread still alive.
 * AFD posts a datagram socket's receive IRP from the binding thread; if that IRP is cancelled
 * when the thread exits, the socket never receives again. */
static int loopback_ok(int cross_thread)
{
    SOCKET a, b = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    struct sockaddr_in addr;
    int len = sizeof addr, n = -1, bound;
    DWORD ms = 3000;
    char buf[8];
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    HANDLE t = NULL;
    if (cross_thread) {
        made_ready = made_release = NULL;
        if (cross_thread == 2) {
            made_ready = CreateEventA(NULL, TRUE, FALSE, NULL);
            made_release = CreateEventA(NULL, TRUE, FALSE, NULL);
        }
        t = CreateThread(NULL, 0, make_socket, NULL, 0, NULL);
        WaitForSingleObject(cross_thread == 2 ? made_ready : t, INFINITE);
        a = made;
        bound = 1;
    } else {
        a = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
        bound = bind(a, (struct sockaddr *)&addr, sizeof addr) == 0;
    }
    if (bound && getsockname(a, (struct sockaddr *)&addr, &len) == 0) {
        setsockopt(a, SOL_SOCKET, SO_RCVTIMEO, (const char *)&ms, sizeof ms);
        fd_set rd;
        struct timeval tv = {3, 0};
        int sel;
        sendto(b, "ping", 4, 0, (struct sockaddr *)&addr, sizeof addr);
        FD_ZERO(&rd);
        FD_SET(a, &rd);
        sel = select(0, &rd, NULL, NULL, &tv);
        n = recv(a, buf, sizeof buf, 0);
        closesocket(a);
        closesocket(b);
        if (t) {
            if (made_release)
                SetEvent(made_release);
            WaitForSingleObject(t, INFINITE);
            CloseHandle(t);
        }
        return n != 4 ? 0 : sel == 1 && FD_ISSET(a, &rd) ? 2 : 1;
    }
    closesocket(a);
    closesocket(b);
    return 0;
}

static int wait_ready(void)
{
    unsigned char req[64], buf[2048];
    struct sockaddr_in from;
    int i, n;
    for (i = 0; i < 40; i++) {
        new_client();
        send_to(&server, req, request(1, "hello.txt", "octet", "", 0, req));
        {
            int fl = sizeof from;
            n = recvfrom(sock, (char *)buf, sizeof buf, 0, (struct sockaddr *)&from, &fl);
        }
        if (n >= 4) {
            if (buf[1] == 3)
                ack(&from, buf[2] << 8 | buf[3]);
            return 1;
        }
        Sleep(500);
    }
    return 0;
}

/* A server that exited at startup took its console with it: run it again with stdout in a
 * file, which exit() flushes, and print that. */
static void rerun_logged(const char *srv, char *cmd)
{
    SECURITY_ATTRIBUTES sa = {sizeof sa, NULL, TRUE};
    STARTUPINFOA si;
    PROCESS_INFORMATION pi;
    char path[MAX_PATH], line[512];
    HANDLE out;
    FILE *f;
    sprintf(path, "%s.log", srv);
    out = CreateFileA(path, GENERIC_WRITE, FILE_SHARE_READ, &sa, CREATE_ALWAYS, 0, NULL);
    memset(&si, 0, sizeof si);
    si.cb = sizeof si;
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdOutput = si.hStdError = out;
    if (!CreateProcessA(srv, cmd, NULL, NULL, TRUE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) {
        printf("  (rerun failed: %lu)\n", GetLastError());
        return;
    }
    CloseHandle(out);
    if (WaitForSingleObject(pi.hProcess, 20000) != WAIT_OBJECT_0) {
        printf("  (rerun did not exit: no flushed log)\n");
        TerminateProcess(pi.hProcess, 1);
        WaitForSingleObject(pi.hProcess, 10000);
    }
    f = fopen(path, "r");
    while (f && fgets(line, sizeof line, f))
        printf("  log: %s", line);
    if (f)
        fclose(f);
}

/* The server console's text, line by line (our stdout is a pipe, not the console). */
static void dump_console(DWORD attach_error)
{
    HANDLE out;
    CONSOLE_SCREEN_BUFFER_INFO info;
    char line[256];
    DWORD got;
    SHORT y;
    if (attach_error) {
        printf("  (cannot attach the server console: %lu)\n", attach_error);
        return;
    }
    out = CreateFileA("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE,
                      NULL, OPEN_EXISTING, 0, NULL);
    if (out != INVALID_HANDLE_VALUE && GetConsoleScreenBufferInfo(out, &info)) {
        for (y = 0; y <= info.dwCursorPosition.Y; y++) {
            COORD at = {0, y};
            DWORD w = info.dwSize.X < (SHORT)sizeof line - 1 ? (DWORD)info.dwSize.X : sizeof line - 1;
            if (!ReadConsoleOutputCharacterA(out, line, w, at, &got))
                break;
            while (got && line[got - 1] == ' ')
                got--;
            line[got] = 0;
            if (got)
                printf("  log: %s\n", line);
        }
    }
    FreeConsole();
}

int main(void)
{
    char me[MAX_PATH], exe[MAX_PATH], srv[MAX_PATH], cmd[MAX_PATH + 8], *slash;
    STARTUPINFOA si;
    PROCESS_INFORMATION pi;
    WSADATA wsa;
    static const char opts[] = "blksize\0" "1024\0" "tsize\0" "0\0" "timeout\0" "2";
    static const char tiny[] = "blksize\0" "8";
    static const unsigned char bad_op[] = {0, 9, 'x', 0};
    static const unsigned char truncated[] = {0, 1, 'h', 'e', 'l', 'l', 'o'};

    setvbuf(stdout, NULL, _IONBF, 0);
    GetModuleFileNameA(NULL, me, sizeof me);
    if (strstr(me, "tftpd_c_probe")) {
        strcpy(exe, me);
        slash = strrchr(exe, '\\');
        strcpy(slash + 1, "tftpd_c.exe");
    } else {
        GetSystemDirectoryA(exe, sizeof exe);
        strcat(exe, "\\tftpd.exe");
    }
    if (!setup(exe, strstr(me, "tftpd_c_probe") ? "c" : "rust", srv))
        return 1;
    WSAStartup(MAKEWORD(2, 2), &wsa);
    memset(&server, 0, sizeof server);
    server.sin_family = AF_INET;
    server.sin_port = htons(PORT);
    server.sin_addr.s_addr = htonl(INADDR_LOOPBACK);

    {
        /* tftpd refuses to start ("Server May already be Running") while its named events
         * exist: a previous server that has not finished dying keeps them. */
        HANDLE ev = OpenEventA(SYNCHRONIZE, FALSE, "AchalTFTServerCountEvent");
        if (ev) {
            printf("a previous server's events still exist\n");
            CloseHandle(ev);
        }
    }
    {
        static const char *const verdict[] = {"FAILED", "recv ok, select MISSED it", "ok"};
        printf("loopback udp %s\n", verdict[loopback_ok(0)]);
        printf("loopback udp, socket from an exited thread %s\n", verdict[loopback_ok(1)]);
        printf("loopback udp, socket from a live thread %s\n", verdict[loopback_ok(2)]);
    }
    /* The server logs with printf, which msvcrt buffers fully into a file or pipe, so a hung
     * server's log never arrives. On a console it is unbuffered: give it its own, and read the
     * screen back only when it never answers. Its log stays out of the compared output. */
    memset(&si, 0, sizeof si);
    si.cb = sizeof si;
    sprintf(cmd, "\"%s\" -v", srv);
    if (!CreateProcessA(srv, cmd, NULL, NULL, TRUE, CREATE_NEW_CONSOLE, NULL, NULL, &si, &pi)) {
        printf("cannot start server: %lu\n", GetLastError());
        return 1;
    }
    if (!wait_ready()) {
        DWORD code = 0;
        GetExitCodeProcess(pi.hProcess, &code);
        printf("server not ready (exit code %lu)\n", code);
        if (code == STILL_ACTIVE) {
            /* Hung: read its console (attaching is refused until the console is up, so only
             * now). Our stdout is a pipe, unaffected. */
            FreeConsole();
            dump_console(AttachConsole(pi.dwProcessId) ? 0 : GetLastError());
        } else {
            rerun_logged(srv, cmd);
        }
        TerminateProcess(pi.hProcess, 1);
        if (WaitForSingleObject(pi.hProcess, 10000) != WAIT_OBJECT_0)
            printf("server did not exit within 10s of TerminateProcess\n");
        return 1;
    }
    printf("server ready\n");

    read_case("rrq_small", "hello.txt", "octet", "", 0, 512);
    read_case("rrq_multi", "big.bin", "octet", "", 0, 512);
    read_case("rrq_exact", "exact512.bin", "octet", "", 0, 512);
    read_case("rrq_missing", "missing.txt", "octet", "", 0, 512);
    read_case("rrq_options", "big.bin", "octet", opts, sizeof opts, 1024);
    read_case("rrq_tiny_blksize", "hello.txt", "octet", tiny, sizeof tiny, 512);
    read_case("rrq_netascii", "lines.txt", "netascii", "", 0, 512);
    read_case("rrq_bad_mode", "hello.txt", "bogus", "", 0, 512);
    read_case("rrq_traversal", "..\\..\\windows\\win.ini", "octet", "", 0, 512);
    write_case("wrq_new", "up.txt", "uploaded!");
    read_case("rrq_uploaded", "up.txt", "octet", "", 0, 512);
    write_case("wrq_overwrite", "hello.txt", "clobber");
    raw_case("bad_opcode", bad_op, sizeof bad_op);
    raw_case("truncated", truncated, sizeof truncated);

    TerminateProcess(pi.hProcess, 0);
    if (WaitForSingleObject(pi.hProcess, 10000) != WAIT_OBJECT_0)
        printf("server did not exit within 10s of TerminateProcess\n");
    printf("probe done\n");
    return 0;
}
