/* namelookup — do gethostbyname and getaddrinfo find a name through the DNS server, the search
 * domain and the hosts file?
 *
 * A small server in this program answers on 127.0.0.1:53. Like 9.9.9.9 it refuses a query that
 * doesn't ask for recursion. The names are asked for without the DNS Client service, as the live CD
 * runs, and then with it; only the service reads the hosts file. dnsq calls DnsQuery itself; this goes the way programs go. The expected
 * codes are Windows 11's. "namelookup prepared": the caller has set server, domain and hosts file.
 * Verdict: "[NAMELOOKUP] done VERDICT=PASS". */
#define _WIN32_WINNT 0x0601
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <windns.h>

#ifdef TO_STDOUT
#include <stdio.h>
#define SAY(...) do { printf(__VA_ARGS__); fflush(stdout); } while (0)
#else
ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY DbgPrint
#endif
#define DOMAIN "lookup.example"
#define SERVICE_DLL "%SystemRoot%\\system32\\dnsrslvr.dll"
#define PARAMETERS "SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters"

static LONG queries, refused;

/* The question's name in dots and lower case. Returns where its type starts, or 0. */
static int name_of(const BYTE *q, int len, char *out)
{
    int at = 12, n = 0;

    while (at < len && q[at])
    {
        int label = q[at++];
        if (label > 63 || at + label >= len || n + label > 250)
            return 0;
        if (n)
            out[n++] = '.';
        while (label--)
            out[n++] = (char)(q[at] >= 'A' && q[at] <= 'Z' ? q[at] + 32 : q[at]), at++;
    }
    out[n] = 0;
    return at + 5 <= len ? at + 1 : 0;
}

static DWORD WINAPI server(void *arg)
{
    SOCKET s = (SOCKET)arg;
    BYTE q[600];
    char name[256];

    for (;;)
    {
        struct sockaddr_in from;
        int fromlen = sizeof(from), len = recvfrom(s, (char *)q, 512, 0, (struct sockaddr *)&from, &fromlen), type, end;
        BOOL a, found = FALSE;

        if (len == SOCKET_ERROR && WSAGetLastError() == WSAECONNRESET)
            continue;
        if (len < 12)
            return 0;
        if (!(type = name_of(q, len, name)))
            continue;
        end = type + 4;
        a = q[type] == 0 && q[type + 1] == 1;
        InterlockedIncrement(&queries);
        q[7] = q[8] = q[9] = q[10] = q[11] = 0; /* no answer, authority or additional record so far */
        if (!(q[2] & 1))
        {
            InterlockedIncrement(&refused);
            q[3] = 0x80 | 5;
        }
        else
        {
            q[3] = 0x80;
            if (!lstrcmpA(name, "host." DOMAIN) || !lstrcmpA(name, "short." DOMAIN))
            {
                static const BYTE rr[] = {0xC0, 12, 0, 1, 0, 1, 0, 0, 0, 1, 0, 4, 10, 1, 2, 3};
                found = TRUE;
                if (a)
                    CopyMemory(q + end, rr, sizeof(rr)), end += sizeof(rr), q[7] = 1;
            }
            else if (!lstrcmpA(name, "alias." DOMAIN))
            {
                /* An alias for only6.<domain>, which has no IPv4 address. The domain is at 12 + 6. */
                static const BYTE rr[] = {0xC0, 12, 0, 5, 0, 1, 0, 0, 0, 1, 0, 8, 5, 'o', 'n', 'l', 'y', '6', 0xC0, 18};
                found = TRUE;
                CopyMemory(q + end, rr, sizeof(rr)), end += sizeof(rr), q[7] = 1;
            }
            else if (!lstrcmpA(name, "only6." DOMAIN))
                found = TRUE;
            if (!found)
                q[3] |= 3;
        }
        q[2] |= 0x80;
        q[6] = 0;
        sendto(s, (char *)q, end, 0, (struct sockaddr *)&from, fromlen);
    }
}

static int bad;

static void ask(const char *what, const char *name, DWORD host_error, int info_error, const char *address)
{
    struct addrinfo hints = {0}, *res = NULL;
    char got1[20] = "-", got2[20] = "-";
    struct hostent *h;
    DWORD e1 = 0;
    int e2;
    BOOL ok;

    SetLastError(0);
    h = gethostbyname(name);
    if (h && h->h_addr_list[0])
        lstrcpyA(got1, inet_ntoa(*(struct in_addr *)h->h_addr_list[0]));
    else
        e1 = WSAGetLastError();
    hints.ai_family = AF_INET;
    e2 = getaddrinfo(name, NULL, &hints, &res);
    if (!e2)
        lstrcpyA(got2, inet_ntoa(((struct sockaddr_in *)res->ai_addr)->sin_addr));
    ok = !address || (e1 == host_error && e2 == info_error && !lstrcmpA(got1, address) && !lstrcmpA(got2, address));
    bad += !ok;
    SAY("[NAMELOOKUP] %-26s gethostbyname %lu %s, getaddrinfo %d %s%s\n", what, e1, got1, e2, got2,
        !address ? " (for information)" : ok ? "" : " WRONG");
    if (res)
        freeaddrinfo(res);
}

#ifndef TO_STDOUT
static LONG set(HKEY key, const char *value, const char *text)
{
    return RegSetValueExA(key, value, 0, REG_SZ, (const BYTE *)text, lstrlenA(text) + 1);
}

static BOOL use_domain(void)
{
    HKEY key;
    BOOL ok = !RegOpenKeyExA(HKEY_LOCAL_MACHINE, PARAMETERS, 0, KEY_SET_VALUE, &key) && !set(key, "DhcpDomain", DOMAIN);

    RegCloseKey(key);
    return ok;
}

/* Every adapter's DNS server. A static one goes before what DHCP has written. */
static int use_server(const char *address)
{
    HKEY all, one;
    char id[128];
    DWORD i, len, n = 0;

    if (RegOpenKeyExA(HKEY_LOCAL_MACHINE, PARAMETERS "\\Interfaces", 0, KEY_READ, &all))
        return 0;
    for (i = 0; len = sizeof(id), !RegEnumKeyExA(all, i, id, &len, NULL, NULL, NULL, NULL); i++)
        if (!RegOpenKeyExA(all, id, 0, KEY_SET_VALUE, &one))
        {
            n += !set(one, "NameServer", address);
            RegCloseKey(one);
        }
    RegCloseKey(all);
    return n;
}

static BOOL service_is(SC_HANDLE service, DWORD state)
{
    SERVICE_STATUS status;
    int i;

    for (i = 0; i < 100; i++, Sleep(200))
        if (QueryServiceStatus(service, &status) && status.dwCurrentState == state)
            return TRUE;
    return FALSE;
}

/* A hosts file of our own; the DNS Client service reads it when it starts. */
static BOOL use_hosts(void)
{
    static const char text[] = "::1 hosts6\r\n10.4.5.6 hosts4\r\n";
    char dir[MAX_PATH], file[MAX_PATH + 8];
    SC_HANDLE manager, service;
    SERVICE_STATUS status;
    HANDLE h;
    HKEY key;
    DWORD done;
    BOOL ok;

    GetTempPathA(MAX_PATH, dir);
    lstrcatA(dir, "nlhosts");
    if (!CreateDirectoryA(dir, NULL) && GetLastError() != ERROR_ALREADY_EXISTS)
    {
        lstrcpyA(dir, "C:\\nlhosts");
        CreateDirectoryA(dir, NULL);
    }
    wsprintfA(file, "%s\\hosts", dir);
    h = CreateFileA(file, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    ok = h != INVALID_HANDLE_VALUE && WriteFile(h, text, sizeof(text) - 1, &done, NULL);
    if (h != INVALID_HANDLE_VALUE)
        CloseHandle(h);
    if (!ok || RegOpenKeyExA(HKEY_LOCAL_MACHINE, PARAMETERS, 0, KEY_SET_VALUE, &key))
        return FALSE;
    ok = !RegSetValueExA(key, "DataBasePath", 0, REG_EXPAND_SZ, (BYTE *)dir, lstrlenA(dir) + 1);
    RegCloseKey(key);
    manager = OpenSCManagerA(NULL, NULL, SC_MANAGER_CONNECT | SC_MANAGER_CREATE_SERVICE);
    service = OpenServiceA(manager, "Dnscache", SERVICE_STOP | SERVICE_START | SERVICE_QUERY_STATUS);
    if (!service)
    {
        /* As nettcpip.inf registers it on an installed system. */
        service = CreateServiceA(manager, "Dnscache", "DNS Client", SERVICE_ALL_ACCESS, SERVICE_WIN32_SHARE_PROCESS,
                                 SERVICE_DEMAND_START, SERVICE_ERROR_NORMAL, "%SystemRoot%\\system32\\svchost.exe -k NetworkService",
                                 NULL, NULL, NULL, NULL, NULL);
        if (!service || RegCreateKeyA(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Services\\Dnscache\\Parameters", &key))
            return FALSE;
        RegSetValueExA(key, "ServiceDll", 0, REG_EXPAND_SZ, (const BYTE *)SERVICE_DLL, sizeof(SERVICE_DLL));
        RegCloseKey(key);
    }
    ControlService(service, SERVICE_CONTROL_STOP, &status);
    return ok && service_is(service, SERVICE_STOPPED) && StartServiceA(service, 0, NULL) && service_is(service, SERVICE_RUNNING);
}
#endif

static void names(void)
{
    ask("a name", "host." DOMAIN, 0, 0, "10.1.2.3");
    ask("with the search domain", "short", 0, 0, "10.1.2.3");
    ask("no such name", "nothing." DOMAIN, WSAHOST_NOT_FOUND, WSAHOST_NOT_FOUND, "-");
    ask("an alias without IPv4", "alias." DOMAIN, WSANO_DATA, WSAHOST_NOT_FOUND, "-");
    ask("a name without IPv4", "only6." DOMAIN, WSANO_DATA, WSAHOST_NOT_FOUND, "-");
    ask("the same, search domain", "only6", WSANO_DATA, WSAHOST_NOT_FOUND, "-");
}

int __cdecl main(int argc, char **argv)
{
    struct sockaddr_in here = {0};
    WSADATA wsa;
    SOCKET s;

    (void)argv;
    WSAStartup(MAKEWORD(2, 2), &wsa);
    s = socket(AF_INET, SOCK_DGRAM, 0);
    here.sin_family = AF_INET;
    here.sin_port = htons(53);
    here.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(s, (struct sockaddr *)&here, sizeof(here)))
    {
        SAY("[NAMELOOKUP] done VERDICT=FAIL: port 53, error %d\n", WSAGetLastError());
        return 1;
    }
    CreateThread(NULL, 0, server, (void *)s, 0, NULL);
#ifndef TO_STDOUT
    if (argc < 2)
    {
        int i, adapters = 0;
        for (i = 0; i < 60 && !(adapters = use_server("127.0.0.1")); i++)
            Sleep(1000);
        if (!adapters || !use_domain())
        {
            SAY("[NAMELOOKUP] done VERDICT=FAIL: %d adapters, or no domain set, error %lu\n", adapters, GetLastError());
            return 1;
        }
    }
#endif
    names();
#ifndef TO_STDOUT
    if (argc < 2)
    {
        use_server("1.1.1.1");
        ask("www.debian.org at 1.1.1.1", "www.debian.org", 0, 0, NULL);
        use_server("9.9.9.9");
        ask("www.debian.org at 9.9.9.9", "www.debian.org", 0, 0, NULL);
        use_server("127.0.0.1");
        if (!use_hosts())
        {
            SAY("[NAMELOOKUP] done VERDICT=FAIL: no DNS Client service with our hosts file, error %lu\n", GetLastError());
            return 1;
        }
        SAY("[NAMELOOKUP] with the DNS Client service:\n");
        names();
    }
#endif
    ask("hosts file, IPv4", "hosts4", 0, 0, "10.4.5.6");
    ask("hosts file, IPv6 only", "hosts6", WSANO_DATA, WSAHOST_NOT_FOUND, "-");
    SAY("[NAMELOOKUP] %ld queries, %ld without recursion\n", queries, refused);
    bad += refused != 0;
    SAY("[NAMELOOKUP] done VERDICT=%s wrong=%d\n", bad ? "FAIL" : "PASS", bad);
    return bad;
}
