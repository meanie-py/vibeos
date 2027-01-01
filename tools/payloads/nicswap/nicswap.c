/* nicswap: see payload.yaml. nicswap.exe [address of a host that takes TCP on port 9]
 *
 * What programs with open connections get is measured against an echo server on the host's port 18999
 * (tools/payloads/nicswap/echo.py); without one that part is left out. "nicswap.exe open" does only that part. */
#include <winsock2.h>
#include <windows.h>
#include <setupapi.h>
#include <cfgmgr32.h>
#include <iphlpapi.h>
#include <icmpapi.h>
#include <stdarg.h>
#include <stdio.h>

#define ROUNDS 10
ULONG NTAPI DbgPrint(const char *format, ...);
static const GUID net_class = {0x4d36e972, 0xe325, 0x11ce, {0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18}};

static const char *peer = "10.0.2.100";
static volatile LONG stop, tcp_bytes_kb, tcp_connects, tcp_error, udp_sent, udp_errors;
static int failures;

static void say(const char *format, ...)
{
    char line[400];
    va_list args;
    va_start(args, format);
    vsnprintf(line, sizeof line, format, args);
    va_end(args);
    DbgPrint("[NICSWAP] %s\n", line);
    printf("[NICSWAP] %s\n", line);
    fflush(stdout);
}

static void check(int ok, const char *what)
{
    if (!ok) { say("%s: WRONG", what); failures++; }
}

static SOCKET connect_to(const char *host, int port);
static SOCKET connect_peer(void) { return connect_to(peer, 9); }

static SOCKET connect_to(const char *host, int port)
{
    struct sockaddr_in to = {0};
    SOCKET s = socket(AF_INET, SOCK_STREAM, 0);
    to.sin_family = AF_INET;
    to.sin_port = htons(port);
    to.sin_addr.s_addr = inet_addr(host);
    if (s != INVALID_SOCKET && connect(s, (struct sockaddr *)&to, sizeof to)) {
        int error = WSAGetLastError();
        closesocket(s);
        WSASetLastError(error);
        s = INVALID_SOCKET;
    }
    return s;
}

/* Sends all the time, over a new connection whenever the last one has ended. */
static DWORD WINAPI tcp_thread(void *unused)
{
    static char data[32768];
    (void)unused;
    while (!stop) {
        SOCKET s = connect_peer();
        int n;
        if (s == INVALID_SOCKET) { Sleep(200); continue; }
        InterlockedIncrement(&tcp_connects);
        while (!stop && (n = send(s, data, sizeof data, 0)) > 0) InterlockedExchangeAdd(&tcp_bytes_kb, n / 1024);
        if (!stop) tcp_error = WSAGetLastError();
        closesocket(s);
    }
    return 0;
}

static DWORD WINAPI udp_thread(void *unused)
{
    static char data[1400];
    struct sockaddr_in to = {0};
    SOCKET s = socket(AF_INET, SOCK_DGRAM, 0);
    (void)unused;
    to.sin_family = AF_INET;
    to.sin_port = htons(9);
    to.sin_addr.s_addr = inet_addr(peer);
    while (!stop) {
        if (sendto(s, data, sizeof data, 0, (struct sockaddr *)&to, sizeof to) > 0) InterlockedIncrement(&udp_sent);
        else { InterlockedIncrement(&udp_errors); Sleep(10); }
        if (udp_sent % 64 == 0) Sleep(1);
    }
    closesocket(s);
    return 0;
}

/* The first network adapter on the PCI bus. */
static DEVINST find_adapter(char *id, DWORD size)
{
    SP_DEVINFO_DATA device = {sizeof device};
    HDEVINFO set = SetupDiGetClassDevsA(&net_class, NULL, NULL, DIGCF_PRESENT);
    DEVINST found = 0;
    DWORD i;
    for (i = 0; !found && SetupDiEnumDeviceInfo(set, i, &device); i++)
        if (SetupDiGetDeviceInstanceIdA(set, &device, id, size, NULL) && !strncmp(id, "PCI\\", 4)) found = device.DevInst;
    SetupDiDestroyDeviceInfoList(set);
    return found;
}

/* The first address that isn't the loopback one, or 0. */
static DWORD address(void)
{
    static char buffer[4096];
    MIB_IPADDRTABLE *table = (MIB_IPADDRTABLE *)buffer;
    ULONG size = sizeof buffer;
    DWORD i;
    if (GetIpAddrTable(table, &size, FALSE)) return 0;
    for (i = 0; i < table->dwNumEntries; i++)
        if (table->table[i].dwAddr && (table->table[i].dwAddr & 0xff) != 127) return table->table[i].dwAddr;
    return 0;
}

static int wait_for_address(int wanted, DWORD limit)
{
    DWORD start = GetTickCount();
    while (!!address() != wanted)
        if (GetTickCount() - start > limit) return -1;
        else Sleep(50);
    return GetTickCount() - start;
}

static int ping(const char *to)
{
    char reply[256];
    HANDLE icmp = IcmpCreateFile();
    DWORD n = IcmpSendEcho(icmp, inet_addr(to), "nicswap", 7, NULL, reply, sizeof reply, 3000);
    IcmpCloseHandle(icmp);
    return n > 0 && ((ICMP_ECHO_REPLY *)reply)->Status == IP_SUCCESS;
}

/* One call that waits, in a thread of its own: what it returned, and when. */
struct waiting {
    const char *what;
    SOCKET s;
    int kind; /* 0 recv, 1 recvfrom, 2 accept, 3 select for reading */
    HANDLE thread;
    volatile LONG done;
    int result, error;
    DWORD when;
};

static DWORD WINAPI wait_thread(void *arg)
{
    struct waiting *w = arg;
    char buffer[64];
    fd_set set;
    FD_ZERO(&set);
    FD_SET(w->s, &set);
    if (w->kind == 0) w->result = recv(w->s, buffer, sizeof buffer, 0);
    else if (w->kind == 1) w->result = recvfrom(w->s, buffer, sizeof buffer, 0, NULL, NULL);
    else if (w->kind == 2) w->result = accept(w->s, NULL, NULL) == INVALID_SOCKET ? -1 : 0;
    else w->result = select(0, &set, NULL, NULL, NULL);
    w->error = w->result < 0 ? WSAGetLastError() : 0;
    w->when = GetTickCount();
    w->done = 1;
    return 0;
}

static void show(struct waiting *w, int n, DWORD since, const char *when)
{
    int i;
    for (i = 0; i < n; i++)
        if (w[i].done) say("open: %s, %s: returned %d, error %d, after %ld ms", when, w[i].what, w[i].result, w[i].error, (long)(w[i].when - since));
        else say("open: %s, %s: still waiting", when, w[i].what);
}

static void echo(SOCKET s, const char *what, int expected)
{
    char buffer[8] = "";
    DWORD limit = 5000;
    int sent, got = 0, error = 0;
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&limit, sizeof limit);
    sent = send(s, "hello", 5, 0);
    if (sent < 0) error = WSAGetLastError();
    else if ((got = recv(s, buffer, sizeof buffer, 0)) < 0) error = WSAGetLastError();
    say("open: %s: send %d, answer %d, error %d", what, sent, got, error);
    check(error == expected && (error || got == 5), what);
}

static SOCKET udp_socket(DWORD bound_to)
{
    struct sockaddr_in at = {0};
    SOCKET s = socket(AF_INET, SOCK_DGRAM, 0);
    at.sin_family = AF_INET;
    at.sin_addr.s_addr = bound_to;
    bind(s, (struct sockaddr *)&at, sizeof at);
    return s;
}

/* `expected`: the error Windows 11 gives, or 0. */
static void send_datagram(SOCKET s, const char *what, int expected)
{
    struct sockaddr_in to = {0};
    int n, error;
    to.sin_family = AF_INET;
    to.sin_port = htons(9);
    to.sin_addr.s_addr = inet_addr("10.0.2.2");
    n = sendto(s, "x", 1, 0, (struct sockaddr *)&to, sizeof to);
    error = n < 0 ? WSAGetLastError() : 0;
    say("open: %s: %d, error %d", what, n, error);
    check(error == expected, what);
}

/* What programs with open connections get while the adapter is away, and after it is back. */
static void open_connections(DEVINST adapter)
{
    struct sockaddr_in at = {0};
    DWORD start, own = address();
    SOCKET idle, used, fresh, any, bound;
    struct waiting w[5] = {{"recv", connect_to("10.0.2.2", 18999), 0}, {"select", connect_to("10.0.2.2", 18999), 3},
        {"recvfrom on any address", udp_socket(0), 1}, {"recvfrom on the address", udp_socket(own), 1},
        {"accept on the address", socket(AF_INET, SOCK_STREAM, 0), 2}};
    int i;

    if (w[0].s == INVALID_SOCKET) { say("open: no echo server, left out"); return; }
    at.sin_family = AF_INET;
    at.sin_addr.s_addr = own;
    bind(w[4].s, (struct sockaddr *)&at, sizeof at);
    listen(w[4].s, 5);
    idle = connect_to("10.0.2.2", 18999);
    used = connect_to("10.0.2.2", 18999);
    any = udp_socket(0);
    bound = udp_socket(own);
    echo(idle, "idle connection, before", 0);
    echo(used, "used connection, before", 0);
    send_datagram(any, "datagram from any address, before", 0);
    send_datagram(bound, "datagram from the address, before", 0);
    for (i = 0; i < 5; i++) w[i].thread = CreateThread(NULL, 0, wait_thread, &w[i], 0, NULL);
    Sleep(1000);

    start = GetTickCount();
    say("open: disable %#lx", CM_Disable_DevNode(adapter, 0));
    wait_for_address(0, 20000);
    Sleep(2000);
    show(w, 5, start, "away");
    check(w[0].done && w[0].error == 10053, "a waiting recv ends with WSAECONNABORTED");
    check(w[1].done && w[1].result == 1, "select reports the ended connection");
    check(!w[2].done && !w[3].done && !w[4].done, "recvfrom and accept go on waiting");
    echo(used, "used connection, away", 10054);
    send_datagram(any, "datagram from any address, away", 10051);
    send_datagram(bound, "datagram from the address, away", 10049);
    start = GetTickCount();
    fresh = connect_to("10.0.2.2", 18999);
    say("open: new connection, away: %s, error %d, after %lu ms", fresh == INVALID_SOCKET ? "no" : "yes", fresh == INVALID_SOCKET ? WSAGetLastError() : 0, GetTickCount() - start);
    check(fresh == INVALID_SOCKET && GetTickCount() - start < 1000, "a new connection is refused at once");
    if (fresh != INVALID_SOCKET) closesocket(fresh);

    start = GetTickCount();
    say("open: enable %#lx", CM_Enable_DevNode(adapter, 0));
    say("open: address back after %d ms", wait_for_address(1, 60000));
    Sleep(3000);
    show(w, 5, start, "back");
    echo(idle, "idle connection, back", 10054);
    echo(used, "used connection, back", 10054);
    send_datagram(any, "datagram from any address, back", 0);
    send_datagram(bound, "datagram from the address, back", 0);
    fresh = connect_to("10.0.2.2", 18999);
    if (fresh != INVALID_SOCKET) echo(fresh, "new connection, back", 0);
    else say("open: new connection, back: no, error %d", WSAGetLastError());
    closesocket(fresh);
    closesocket(idle);
    closesocket(used);
    closesocket(any);
    closesocket(bound);
    for (i = 0; i < 5; i++) closesocket(w[i].s);
    for (i = 0; i < 5; i++) if (WaitForSingleObject(w[i].thread, 10000)) say("open: %s: doesn't end when its socket is closed", w[i].what);
}

int main(int argc, char **argv)
{
    WSADATA wsa;
    HANDLE threads[3];
    DEVINST adapter;
    char id[MAX_DEVICE_ID_LEN];
    int round, ms;

    if (argc > 1) peer = argv[1];
    WSAStartup(MAKEWORD(2, 2), &wsa);
    ms = wait_for_address(1, 120000);
    adapter = find_adapter(id, sizeof id);
    if (ms < 0 || !adapter) {
        say("no address (%d) or no adapter on the PCI bus (%lu)", ms, adapter);
        say("done VERDICT=FAIL");
        return 1;
    }
    say("adapter %s, address %s", id, inet_ntoa(*(struct in_addr *)&(DWORD){address()}));
    open_connections(adapter);
    if (!strcmp(peer, "open")) return 0;
    threads[0] = CreateThread(NULL, 0, tcp_thread, NULL, 0, NULL);
    threads[1] = CreateThread(NULL, 0, tcp_thread, NULL, 0, NULL);
    threads[2] = CreateThread(NULL, 0, udp_thread, NULL, 0, NULL);
    Sleep(3000);
    check(tcp_connects >= 2 && tcp_bytes_kb > 0, "sending before the first round");

    for (round = 1; round <= ROUNDS; round++) {
        LONG kb = tcp_bytes_kb, connects = tcp_connects;
        SOCKET s;
        CONFIGRET cr;
        DWORD start = GetTickCount(), took;
        tcp_error = 0;
        cr = CM_Disable_DevNode(adapter, 0);
        took = GetTickCount() - start;
        ms = wait_for_address(0, 20000);
        say("round %d: disabled %#lx in %lu ms, address gone after %d ms, a send ended with %ld", round, cr, took, ms, tcp_error);
        check(cr == CR_SUCCESS, "disable");
        check(ms >= 0, "address gone");
        Sleep(round % 3 * 500);
        start = GetTickCount();
        cr = CM_Enable_DevNode(adapter, 0);
        took = GetTickCount() - start;
        ms = wait_for_address(1, 60000);
        say("round %d: enabled %#lx in %lu ms, address back after %d ms; %ld KB and %ld connections since", round, cr, took, ms,
            tcp_bytes_kb - kb, tcp_connects - connects);
        check(cr == CR_SUCCESS, "enable");
        check(ms >= 0, "address back");
        check(ping("10.0.2.2") || ping("10.0.2.2"), "ping");
        s = connect_peer();
        check(s != INVALID_SOCKET && send(s, "x", 1, 0) == 1, "a new connection");
        if (s != INVALID_SOCKET) closesocket(s);
        Sleep(1500);
    }
    stop = 1;
    check(WaitForMultipleObjects(3, threads, TRUE, 60000) != WAIT_TIMEOUT, "the senders end");
    say("%ld KB over %ld connections, %ld datagrams, %ld refused", tcp_bytes_kb, tcp_connects, udp_sent, udp_errors);
    say("done VERDICT=%s", failures ? "FAIL" : "PASS");
    return failures;
}
