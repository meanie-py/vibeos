/* modrun probe: which address getsockname and getpeername give in each state of a socket.
 * `raw` sends afd's own requests with a buffer that isn't the caller's to write. */
#include <winsock2.h>
#include <windows.h>
#include <winternl.h>
#include <stdio.h>

static struct sockaddr_in loopback(unsigned short port)
{
    struct sockaddr_in a = { AF_INET };
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    a.sin_port = htons(port);
    return a;
}

typedef int (WSAAPI *QUERY)(SOCKET, struct sockaddr *, int *);

/* The port for a fixed one, "some" for one the system picked */
static unsigned short show(const char *what, QUERY query, SOCKET s)
{
    struct sockaddr_in a = { 0 };
    int len = sizeof(a);
    unsigned short port;

    if (query(s, (struct sockaddr *)&a, &len)) {
        printf("%s: error %d\n", what, WSAGetLastError());
        return 0;
    }
    port = ntohs(a.sin_port);
    printf("%s: %s ", what, inet_ntoa(a.sin_addr));
    if (port == 0 || (port >= 21070 && port < 21080))
        printf("%u", port);
    else
        printf("some");
    printf(" (%d bytes)\n", len);
    return port;
}

static void states(void)
{
    struct sockaddr_in a;
    SOCKET s, c, d;
    unsigned short port;

    s = socket(AF_INET, SOCK_STREAM, 0);
    show("tcp unbound", getsockname, s);
    show("tcp unbound peer", getpeername, s);
    a = loopback(21071);
    bind(s, (struct sockaddr *)&a, sizeof(a));
    show("tcp bound", getsockname, s);
    listen(s, 1);
    show("tcp listening", getsockname, s);

    c = socket(AF_INET, SOCK_STREAM, 0);
    a = loopback(0);
    a.sin_addr.s_addr = 0;
    bind(c, (struct sockaddr *)&a, sizeof(a));
    port = show("tcp bound to any", getsockname, c);
    a = loopback(21071);
    printf("connect: %d\n", connect(c, (struct sockaddr *)&a, sizeof(a)));
    printf("same port: %d\n", show("tcp connected", getsockname, c) == port);
    show("tcp connected peer", getpeername, c);
    d = accept(s, NULL, NULL);
    show("tcp accepted", getsockname, d);
    printf("same port: %d\n", show("tcp accepted peer", getpeername, d) == port);
    closesocket(d); closesocket(c); closesocket(s);

    s = socket(AF_INET, SOCK_DGRAM, 0);
    show("udp unbound", getsockname, s);
    a = loopback(21072);
    bind(s, (struct sockaddr *)&a, sizeof(a));
    show("udp bound", getsockname, s);
    closesocket(s);
}

/* afd's request codes: FILE_DEVICE_NETWORK, the number, METHOD_NEITHER */
#define AFD(n) ((0x12u << 12) | ((n) << 2) | METHOD_NEITHER)
typedef NTSTATUS (NTAPI *CONTROL)(HANDLE, HANDLE, void *, void *, IO_STATUS_BLOCK *, ULONG, void *, ULONG, void *, ULONG);

static void raw(void)
{
    static const struct { const char *name; ULONG code; } requests[] = {
        { "socket name", AFD(11) }, { "peer name", AFD(12) }, { "context size", AFD(15) }, { "context", AFD(16) },
    };
    CONTROL control = (CONTROL)(void *)GetProcAddress(GetModuleHandleA("ntdll"), "NtDeviceIoControlFile");
    void *readonly = VirtualAlloc(NULL, 4096, MEM_COMMIT, PAGE_READONLY);
    void *gone = VirtualAlloc(NULL, 4096, MEM_RESERVE, PAGE_NOACCESS);
    void *system = (void *)(~(ULONG_PTR)0 << (sizeof(void *) == 8 ? 40 : 28));
    struct sockaddr_in a = loopback(21073);
    SOCKET s = socket(AF_INET, SOCK_STREAM, 0), c = socket(AF_INET, SOCK_STREAM, 0);
    int i;

    bind(s, (struct sockaddr *)&a, sizeof(a));
    listen(s, 1);
    connect(c, (struct sockaddr *)&a, sizeof(a));
    for (i = 0; i < 4; i++) {
        IO_STATUS_BLOCK iosb;
        HANDLE event = CreateEventW(NULL, FALSE, FALSE, NULL);
        printf("%s:", requests[i].name);
        printf(" %08lx", control((HANDLE)c, event, NULL, NULL, &iosb, requests[i].code, NULL, 0, readonly, 64));
        printf(" %08lx", control((HANDLE)c, event, NULL, NULL, &iosb, requests[i].code, NULL, 0, gone, 64));
        printf(" %08lx\n", control((HANDLE)c, event, NULL, NULL, &iosb, requests[i].code, NULL, 0, system, 64));
        CloseHandle(event);
    }
}

int main(int argc, char **argv)
{
    WSADATA data;

    setvbuf(stdout, NULL, _IONBF, 0);
    WSAStartup(MAKEWORD(2, 2), &data);
    if (argc > 1)
        raw();
    else
        states();
    printf("probe done\n");
    return 0;
}
