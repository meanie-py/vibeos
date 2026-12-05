/* cancelstorm — hammers the netstack TDI cancel path that bugchecked with 0xA in
 * tditrans.rs's receive bridge (registry: "netstack: BUGCHECK 0xA writing a TCP receive into
 * an unmapped buffer").
 *
 * The race: AFD keeps a TDI receive IRP pended on every connected socket. closesocket cancels
 * it; netstack's cancel routine completed the IRP and only THEN told its worker to forget the
 * IRP's (irp, buffer) entry. An IRP allocated in between (same lookaside slot, so the same
 * address) and pended for another socket made the worker think the old address was still
 * live, so it kept the dead entry and later copied arriving data through the freed buffer's
 * MDL mapping.
 *
 * So: a loopback server streams data at every connection until it breaks, and client threads
 * connect, take one read (which re-arms AFD's receive IRP), and close while data is still
 * arriving. Extra threads churn UDP sends so IRPs are recycled constantly. A pass is the
 * guest surviving DURATION_MS of it; the failure is a bugcheck, which the harness reports.
 * Run it against a build WITHOUT the fix first (negative control): if it cannot crash the old
 * code it is not exercising the race.
 */
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[CANCELSTORM] " __VA_ARGS__)

#define PORT 9123
#define CLIENTS 12
#define NOISE 4
#define DURATION_MS (6 * 60 * 1000)

static volatile LONG stop, cycles, connect_fail, served;
static DWORD start_tick;

static DWORD WINAPI streamer(LPVOID p)
{
    SOCKET s = (SOCKET)(ULONG_PTR)p;
    char buf[1460];
    memset(buf, 'x', sizeof buf);
    InterlockedIncrement(&served);
    while (!stop && send(s, buf, sizeof buf, 0) > 0)
        ;
    closesocket(s);
    return 0;
}

static DWORD WINAPI server(LPVOID unused)
{
    SOCKET l = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP), c;
    struct sockaddr_in a = { 0 };
    HANDLE t;
    (void)unused;
    a.sin_family = AF_INET;
    a.sin_port = htons(PORT);
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(l, (struct sockaddr *)&a, sizeof a) || listen(l, 64)) {
        SAY("FAIL listen err=%d\n", WSAGetLastError());
        return 1;
    }
    while (!stop) {
        c = accept(l, NULL, NULL);
        if (c == INVALID_SOCKET)
            continue;
        t = CreateThread(NULL, 0, streamer, (LPVOID)(ULONG_PTR)c, 0, NULL);
        if (t)
            CloseHandle(t);
        else
            closesocket(c);
    }
    return 0;
}

static DWORD WINAPI client(LPVOID p)
{
    ULONG seed = (ULONG)(ULONG_PTR)p * 2654435761u + GetTickCount();
    struct sockaddr_in a = { 0 };
    char buf[512];
    a.sin_family = AF_INET;
    a.sin_port = htons(PORT);
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    while (!stop) {
        SOCKET s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
        if (s == INVALID_SOCKET) {
            Sleep(10);
            continue;
        }
        if (connect(s, (struct sockaddr *)&a, sizeof a)) {
            InterlockedIncrement(&connect_fail);
            closesocket(s);
            Sleep(10);
            continue;
        }
        seed = seed * 1103515245u + 12345u;
        /* 0-3 reads: each drains AFD's window and makes it pend a fresh receive IRP. */
        for (int i = (seed >> 16) & 3; i > 0; i--)
            if (recv(s, buf, sizeof buf, 0) <= 0)
                break;
        if ((seed >> 20) & 1)
            Sleep(0);
        closesocket(s); /* cancels the pended receive while data keeps arriving */
        InterlockedIncrement(&cycles);
    }
    return 0;
}

/* Every datagram send is a TDI IRP: keeps the lookaside recycling between cancels. */
static DWORD WINAPI noise(LPVOID unused)
{
    SOCKET u = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    struct sockaddr_in a = { 0 };
    char b = 0;
    (void)unused;
    a.sin_family = AF_INET;
    a.sin_port = htons(9); /* discard */
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    while (!stop)
        sendto(u, &b, 1, 0, (struct sockaddr *)&a, sizeof a);
    closesocket(u);
    return 0;
}

int main(void)
{
    WSADATA wsa;
    HANDLE th[1 + CLIENTS + NOISE];
    int n = 0;
    DWORD next = 30000;

    if (WSAStartup(MAKEWORD(2, 2), &wsa)) {
        SAY("done VERDICT=FAIL (WSAStartup)\n");
        return 1;
    }
    start_tick = GetTickCount();
    SAY("start: %d clients, %d noise threads, %d s\n", CLIENTS, NOISE, DURATION_MS / 1000);
    th[n++] = CreateThread(NULL, 0, server, NULL, 0, NULL);
    Sleep(500);
    for (int i = 0; i < CLIENTS; i++)
        th[n++] = CreateThread(NULL, 0, client, (LPVOID)(ULONG_PTR)(i + 1), 0, NULL);
    for (int i = 0; i < NOISE; i++)
        th[n++] = CreateThread(NULL, 0, noise, NULL, 0, NULL);
    while (GetTickCount() - start_tick < DURATION_MS) {
        Sleep(1000);
        if (GetTickCount() - start_tick >= next) {
            SAY("t=%lus cycles=%ld served=%ld connect_fail=%ld\n",
                (GetTickCount() - start_tick) / 1000, cycles, served, connect_fail);
            next += 30000;
        }
    }
    stop = 1;
    SAY("cycles=%ld served=%ld connect_fail=%ld\n", cycles, served, connect_fail);
    /* The listener thread may sit in accept(); the verdict does not wait for it. */
    if (cycles < 100) {
        SAY("done VERDICT=FAIL (only %ld cycles: the storm never ran)\n", cycles);
        return 1;
    }
    SAY("done VERDICT=PASS (0 failure(s))\n");
    return 0;
}
