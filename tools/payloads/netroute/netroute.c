/* netroute: a route in the table steers the traffic, not only the listing.
 * TARGET and PORT (build.sh) are a listener on the host, at an address outside the guest's network:
 * a connection succeeds if a route leads there, and gets no answer if none does. */
#include <winsock2.h>
#include <iphlpapi.h>
#include <stdarg.h>
#include <stdio.h>

ULONG __cdecl DbgPrint(const char *, ...);

static int failures;

static void say(const char *format, ...)
{
    char line[400];
    va_list args;

    va_start(args, format);
    _vsnprintf(line, sizeof line - 1, format, args);
    va_end(args);
    line[sizeof line - 1] = 0;
    DbgPrint("[NETROUTE] %s\n", line);
}

static void check(const char *what, DWORD got, DWORD want)
{
    failures += got != want;
    say("%s: %lu, want %lu (%s)", what, got, want, got == want ? "PASS" : "FAIL");
}

/* Whether the target accepts a connection within five seconds. */
static BOOL reached(void)
{
    struct sockaddr_in to = { AF_INET, htons(PORT) };
    struct timeval limit = { 5, 0 };
    SOCKET s = socket(AF_INET, SOCK_STREAM, 0);
    fd_set done, failed;
    u_long on = 1;
    DWORD start = GetTickCount();
    int n, error = 0, size = sizeof error;

    to.sin_addr.s_addr = inet_addr(TARGET);
    ioctlsocket(s, FIONBIO, &on);
    FD_ZERO(&done);
    FD_SET(s, &done);
    failed = done;
    if (connect(s, (struct sockaddr *)&to, sizeof to) && WSAGetLastError() != WSAEWOULDBLOCK)
    {
        error = WSAGetLastError();
        n = 1;
    }
    else
    {
        n = select(0, NULL, &done, &failed, &limit);
        getsockopt(s, SOL_SOCKET, SO_ERROR, (char *)&error, &size);
    }
    closesocket(s);
    say("connecting to %s: select %d, error %d after %lu ms", TARGET, n, error, GetTickCount() - start);
    if (n)
        check("sockets that are ready", n, 1);
    return n > 0 && !error;
}

static DWORD run(const char *text)
{
    STARTUPINFOA startup = { sizeof startup };
    PROCESS_INFORMATION process;
    char command[200];
    DWORD code = 0xffffffff;

    lstrcpynA(command, text, sizeof command);
    if (!CreateProcessA(NULL, command, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &startup, &process))
        return GetLastError();
    if (WaitForSingleObject(process.hProcess, 30000) == WAIT_OBJECT_0)
        GetExitCodeProcess(process.hProcess, &code);
    say("\"%s\": exit code %lu", text, code);
    return code;
}

/* The routes to a network, the cheapest first; up to `room` of them are copied. */
static int routes(DWORD dest, DWORD mask, MIB_IPFORWARDROW *copy, int room)
{
    static BYTE buffer[16384];
    MIB_IPFORWARDTABLE *table = (void *)buffer;
    ULONG size = sizeof buffer, i;
    int n = 0, at;

    if (GetIpForwardTable(table, &size, TRUE))
        return 0;
    for (i = 0; i < table->dwNumEntries; i++)
    {
        if (table->table[i].dwForwardDest != dest || table->table[i].dwForwardMask != mask)
            continue;
        if (n < room)
        {
            for (at = n; at && copy[at - 1].dwForwardMetric1 > table->table[i].dwForwardMetric1; at--)
                copy[at] = copy[at - 1];
            copy[at] = table->table[i];
        }
        n++;
    }
    return n;
}

/* How many adapters GetAdaptersInfo lists with an address, and GetIfEntry knows. */
static int adapters(void)
{
    static IP_ADAPTER_INFO list[8];
    IP_ADAPTER_INFO *a;
    ULONG size = sizeof(list);
    DWORD error = GetAdaptersInfo(list, &size);
    int n = 0;

    if (error)
    {
        say("GetAdaptersInfo: error %lu", error);
        return -1;
    }
    for (a = list; a; a = a->Next)
    {
        MIB_IFROW row = {.dwIndex = a->Index};

        error = GetIfEntry(&row);
        say("adapter %lu: %s, address %s, GetIfEntry %lu", a->Index, a->Description, a->IpAddressList.IpAddress.String, error);
        n += !error && inet_addr(a->IpAddressList.IpAddress.String) != 0;
    }
    return n;
}

static int listed(const char *dest, const char *mask)
{
    return routes(inet_addr(dest), inet_addr(mask), NULL, 0);
}

int main(void)
{
    MIB_IPFORWARDROW defaults[4], first, host;
    char command[200];
    struct in_addr gateway;
    WSADATA data;
    DWORD index;
    int i, n;

    WSAStartup(MAKEWORD(2, 2), &data);
    /* One default route for each adapter. The number comes from the build: an adapter that is missing
     * must not make the test easier. A second one's driver is installed late, after the other devices. */
    for (i = 0; i < (ADAPTERS > 1 ? 600 : 120) && routes(0, 0, defaults, 4) < ADAPTERS; i++)
        Sleep(500);
    n = routes(0, 0, defaults, 4);
    check("default routes, one for each adapter", n, ADAPTERS);
    if (n != ADAPTERS)
    {
        say("done VERDICT=FAIL (%d failures)", failures);
        return 1;
    }
    for (i = 0; i < n; i++)
    {
        gateway.s_addr = defaults[i].dwForwardNextHop;
        say("adapter %lu, metric %lu, gateway %s", defaults[i].dwForwardIfIndex, defaults[i].dwForwardMetric1, inet_ntoa(gateway));
        check("the adapter that reaches this gateway, error", GetBestInterface(defaults[i].dwForwardNextHop, &index), 0);
        check("it is the route's own", index, defaults[i].dwForwardIfIndex);
    }
    check("the adapters with an address in the list", adapters(), ADAPTERS);
    first = defaults[0];
    check("with the default route the target answers", reached(), TRUE);

    for (i = 0; i < n; i++)
        check("deleting a default route, error", DeleteIpForwardEntry(&defaults[i]), 0);
    check("default routes left", routes(0, 0, NULL, 0), 0);
    check("without it the target answers", reached(), FALSE);
    check("the best route to the target, error", GetBestRoute(inet_addr(TARGET), 0, &host), ERROR_NETWORK_UNREACHABLE);
    check("the best route to the gateway, error", GetBestRoute(first.dwForwardNextHop, 0, &host), 0);
    check("its gateway", host.dwForwardNextHop, 0);
    check("its adapter", host.dwForwardIfIndex, first.dwForwardIfIndex);
    host = first;
    host.dwForwardDest = inet_addr(TARGET);
    host.dwForwardMask = 0xffffffff;
    check("a route to the target alone, error", CreateIpForwardEntry(&host), 0);
    check("with that route the target answers", reached(), TRUE);
    check("deleting it, error", DeleteIpForwardEntry(&host), 0);
    check("without it the target answers", reached(), FALSE);
    for (i = 0; i < n; i++)
        check("a default route again, error", CreateIpForwardEntry(&defaults[i]), 0);
    check("with the default route the target answers", reached(), TRUE);

    /* The program that people use for it. */
    gateway.s_addr = first.dwForwardNextHop;
    wsprintfA(command, "route.exe add 198.51.100.0 mask 255.255.255.0 %s metric 9", inet_ntoa(gateway));
    check("adding a route with route.exe, exit code", run(command), 0);
    check("the route it added", listed("198.51.100.0", "255.255.255.0"), 1);
    check("deleting it with route.exe, exit code", run("route.exe delete 198.51.100.0"), 0);
    check("the route it deleted", listed("198.51.100.0", "255.255.255.0"), 0);

    say("done VERDICT=%s (%d failures)", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
