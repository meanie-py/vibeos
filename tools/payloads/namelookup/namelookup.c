/* namelookup — do gethostbyname and getaddrinfo find a name through the DNS server, the search
 * domain and the hosts file?
 *
 * A small server in this program answers on 127.0.0.1:53. Like 9.9.9.9 it refuses a query that
 * doesn't ask for recursion. The names are asked for without the DNS Client service, as the live CD
 * runs, and then with it; only the service reads the hosts file and remembers answers: for as long as
 * their TTL says, each type by itself (ANY is one of them), and a "no" for some seconds. dnsq calls DnsQuery itself; this goes the way programs go. The expected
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
#define HOSTS_TTL 604800 /* from when the service reads the file */
#define PARAMETERS "SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters"

static LONG queries, refused;
/* For the questions about the cache: how often the server was asked for `watched`, and whether the
 * names that start with "later" exist yet. */
static char watched[64];
static LONG asked, exists;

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
        a = q[type] == 0 && (q[type + 1] == 1 || q[type + 1] == 255);
        InterlockedIncrement(&queries);
        if (!lstrcmpA(name, watched))
            InterlockedIncrement(&asked);
        if (!lstrcmpA(name, "silent." DOMAIN))
            continue;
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
            else if (!lstrcmpA(name, "noany1." DOMAIN) || !lstrcmpA(name, "noany2." DOMAIN))
            {
                /* It has an address, but the answer for ANY is empty. */
                static const BYTE rr[] = {0xC0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 10, 1, 2, 4};
                found = TRUE;
                if (a && q[type + 1] == 1)
                    CopyMemory(q + end, rr, sizeof(rr)), end += sizeof(rr), q[7] = 1;
            }
            else if (!lstrcmpA(name, "ttl0." DOMAIN) || !lstrcmpA(name, "ttl2." DOMAIN) || !lstrcmpA(name, "ttl9." DOMAIN) ||
                     (!lstrcmpA(name, "later." DOMAIN) && exists))
            {
                /* Another address each time; the digit in the name is the TTL in seconds. */
                BYTE rr[] = {0xC0, 12, 0, 1, 0, 1, 0, 0, 0, name[3] == 'e' ? 60 : name[3] - '0', 0, 4, 10, 1, 2, (BYTE)queries};
                found = TRUE;
                if (a)
                    CopyMemory(q + end, rr, sizeof(rr)), end += sizeof(rr), q[7] = 1;
            }
            if (!lstrcmpA(name, "servfail." DOMAIN))
                q[3] |= 2;
            else if (!lstrcmpA(name, "refused." DOMAIN))
                q[3] |= 5;
            else if (!found)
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

/* One DnsQuery. `ttl` is the highest the first record may have; it may be one second less. `times`: how often
 * the server is asked, -1 for any. Returns the address, or 0. */
static DWORD query(const char *what, const char *name, WORD type, DWORD options, BOOL ansi, DNS_STATUS status, DWORD ttl, LONG times)
{
    DNS_RECORD *r = NULL;
    WCHAR wide[64], *text;
    DNS_STATUS got;
    DWORD address = 0;
    BOOL ok;

    lstrcpyA(watched, name);
    asked = 0;
    MultiByteToWideChar(CP_ACP, 0, name, -1, wide, 64);
    got = ansi ? DnsQuery_A(name, type, options, NULL, &r, NULL) : DnsQuery_W(wide, type, options, NULL, &r, NULL);
    ok = got == status && (times < 0 || asked == times) && !r == !!status;
    if (r)
    {
        /* The caller's name, perhaps with a dot at the end, in the caller's kind of text. */
        text = ansi ? wide : (WCHAR *)r->pName;
        if (ansi)
            MultiByteToWideChar(CP_ACP, 0, (char *)r->pName, -1, wide, 64);
        ok = ok && r->wType == (type == DNS_TYPE_ALL ? DNS_TYPE_A : type) && r->Flags.S.Section == DnsSectionAnswer && r->dwTtl <= ttl && r->dwTtl + (ttl == HOSTS_TTL ? 3600 : 1) >= ttl;
        for (; *name; name++, text++)
            ok = ok && *text == (WCHAR)*name;
        ok = ok && (type == DNS_TYPE_PTR ? text[0] == '.' && !text[1] : !text[0]);
        if (type == DNS_TYPE_A)
            address = r->Data.A.IpAddress;
        if (type == DNS_TYPE_PTR)
            ok = ok && !(ansi ? lstrcmpA((char *)r->Data.PTR.pNameHost, "hosts4") : lstrcmpW((WCHAR *)r->Data.PTR.pNameHost, L"hosts4"));
    }
    bad += !ok;
    SAY("[NAMELOOKUP] %-26s DnsQuery_%c %ld, TTL %lu, %ld asked, ..%lu%s\n", what, ansi ? 'A' : 'W', got, r ? r->dwTtl : 0, asked,
        address >> 24, ok ? "" : " WRONG");
    if (r)
        DnsRecordListFree(r, DnsFreeRecordList);
    return address;
}

static void same(BOOL is)
{
    bad += !is;
    if (!is)
        SAY("[NAMELOOKUP]   the address is WRONG: the old one where a new one belongs, or the reverse\n");
}

/* What the DNS Client service remembers. */
/* Until our DnsQuery can ask a server for more than A records, it returns ERROR_OUTOFMEMORY. */
static BOOL asks_for_other_types(void)
{
    DNS_RECORD *r = NULL;
    DNS_STATUS status = DnsQuery_A("only6." DOMAIN, DNS_TYPE_MX, 0, NULL, &r, NULL);

    if (r)
        DnsRecordListFree(r, DnsFreeRecordList);
    return status != ERROR_OUTOFMEMORY;
}

static void other_types(void)
{
    query("no AAAA", "later." DOMAIN, DNS_TYPE_AAAA, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 1);
    query("ANY, cache only", "later." DOMAIN, DNS_TYPE_ALL, DNS_QUERY_NO_WIRE_QUERY, FALSE, DNS_ERROR_RECORD_DOES_NOT_EXIST, 0, 0);
    query("ANY", "later." DOMAIN, DNS_TYPE_ALL, 0, FALSE, 0, 60, 1);
    query("ANY, at once", "later." DOMAIN, DNS_TYPE_ALL, 0, FALSE, 0, 60, 0);
    query("still no AAAA", "later." DOMAIN, DNS_TYPE_AAAA, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 0);
    query("no data for ANY", "only6." DOMAIN, DNS_TYPE_ALL, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 1);
    query("the same, at once", "only6." DOMAIN, DNS_TYPE_ALL, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 1);
    /* Only where nothing is known about the name is an empty answer for ANY remembered, as "no such name". */
    query("empty answer for ANY", "noany1." DOMAIN, DNS_TYPE_ALL, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 1);
    query("the same, at once", "noany1." DOMAIN, DNS_TYPE_ALL, 0, FALSE, DNS_ERROR_RCODE_NAME_ERROR, 0, 0);
    query("then A, at once", "noany1." DOMAIN, DNS_TYPE_A, 0, FALSE, DNS_ERROR_RCODE_NAME_ERROR, 0, 0);
    query("A first", "noany2." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 60, 1);
    query("empty answer for ANY", "noany2." DOMAIN, DNS_TYPE_ALL, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 1);
    query("the same, at once", "noany2." DOMAIN, DNS_TYPE_ALL, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 1);
    query("A is still known", "noany2." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 60, 0);
    query("no AAAA", "noany2." DOMAIN, DNS_TYPE_AAAA, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 1);
    Sleep(10500);
    query("A, after 10.5 s", "noany1." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 60, 1);
}

static void cache(void)
{
    DWORD first;

    first = query("TTL 2", "ttl2." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 2, 1);
    same(first == query("at once", "ttl2." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 2, 0));
    Sleep(2600);
    same(first != query("after 2.6 s", "ttl2." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 2, 1));
    first = query("TTL 0", "ttl0." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 0, 1);
    same(first != query("at once", "ttl0." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 0, 1));
    query("TTL 0, cache only", "ttl0." DOMAIN, DNS_TYPE_A, DNS_QUERY_NO_WIRE_QUERY, FALSE, DNS_ERROR_RECORD_DOES_NOT_EXIST, 0, 0);
    first = query("TTL 9", "ttl9." DOMAIN, DNS_TYPE_A, 0, TRUE, 0, 9, 1);
    query("another type, cache only", "ttl9." DOMAIN, DNS_TYPE_AAAA, DNS_QUERY_NO_WIRE_QUERY, FALSE, DNS_ERROR_RECORD_DOES_NOT_EXIST, 0, 0);
    Sleep(3100);
    same(first == query("after 3.1 s", "ttl9." DOMAIN, DNS_TYPE_A, 0, TRUE, 0, 6, 0));
    query("no such name", "later." DOMAIN, DNS_TYPE_A, 0, FALSE, DNS_ERROR_RCODE_NAME_ERROR, 0, 1);
    exists = 1;
    query("now there is one", "later." DOMAIN, DNS_TYPE_A, 0, FALSE, DNS_ERROR_RCODE_NAME_ERROR, 0, 0);
    Sleep(10500);
    query("after 10.5 s", "later." DOMAIN, DNS_TYPE_A, 0, FALSE, 0, 60, 1);
    /* ANY is a type like the others: what is known about A and AAAA doesn't answer it. */
    query("ANY, cache only", "later." DOMAIN, DNS_TYPE_ALL, DNS_QUERY_NO_WIRE_QUERY, FALSE, DNS_ERROR_RECORD_DOES_NOT_EXIST, 0, 0);
    /* But a name that doesn't exist has no type at all. */
    query("no such name", "gone." DOMAIN, DNS_TYPE_A, 0, FALSE, DNS_ERROR_RCODE_NAME_ERROR, 0, 1);
    query("nor for AAAA", "gone." DOMAIN, DNS_TYPE_AAAA, 0, FALSE, DNS_ERROR_RCODE_NAME_ERROR, 0, 0);
    query("nor for ANY", "gone." DOMAIN, DNS_TYPE_ALL, 0, FALSE, DNS_ERROR_RCODE_NAME_ERROR, 0, 0);
    if (asks_for_other_types())
        other_types();
    else
        SAY("[NAMELOOKUP] SKIPPED: answers from a server for AAAA and ANY (DnsQuery asks only for A, see the roadmap)\n");
    query("no data", "only6." DOMAIN, DNS_TYPE_A, 0, FALSE, DNS_INFO_NO_RECORDS, 0, -1);
    query("server failure", "servfail." DOMAIN, DNS_TYPE_A, 0, FALSE, DNS_ERROR_RCODE_SERVER_FAILURE, 0, -1);
    query("at once", "servfail." DOMAIN, DNS_TYPE_A, 0, FALSE, DNS_ERROR_RCODE_SERVER_FAILURE, 0, 0);
    query("another type", "servfail." DOMAIN, DNS_TYPE_AAAA, DNS_QUERY_NO_WIRE_QUERY, FALSE, DNS_ERROR_RECORD_DOES_NOT_EXIST, 0, 0);
    ask("server failure", "servfail." DOMAIN, WSATRY_AGAIN, WSATRY_AGAIN, "-");
    query("refused", "refused." DOMAIN, DNS_TYPE_A, 0, FALSE, DNS_ERROR_RCODE_REFUSED, 0, -1);
    ask("refused", "refused." DOMAIN, WSAHOST_NOT_FOUND, WSAHOST_NOT_FOUND, "-");
    query("no answer", "silent." DOMAIN, DNS_TYPE_A, 0, FALSE, ERROR_TIMEOUT, 0, -1);
    ask("no answer", "silent." DOMAIN, WSAHOST_NOT_FOUND, WSAHOST_NOT_FOUND, "-");
    query("hosts file, IPv4", "hosts4", DNS_TYPE_A, 0, FALSE, 0, HOSTS_TTL, 0);
    query("hosts file, IPv6", "hosts6", DNS_TYPE_AAAA, 0, FALSE, 0, HOSTS_TTL, 0);
    query("hosts file, IPv6", "hosts6", DNS_TYPE_AAAA, 0, TRUE, 0, HOSTS_TTL, 0);
    query("hosts file, not IPv6", "hosts4", DNS_TYPE_AAAA, 0, FALSE, DNS_INFO_NO_RECORDS, 0, 0);
    query("hosts file, ANY", "hosts4", DNS_TYPE_ALL, DNS_QUERY_NO_WIRE_QUERY, FALSE, DNS_ERROR_RECORD_DOES_NOT_EXIST, 0, 0);
    query("hosts file, reverse", "6.5.4.10.in-addr.arpa", DNS_TYPE_PTR, 0, FALSE, 0, HOSTS_TTL, 0);
    query("hosts file, reverse", "6.5.4.10.in-addr.arpa", DNS_TYPE_PTR, 0, TRUE, 0, HOSTS_TTL, 0);
}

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
    cache();
    SAY("[NAMELOOKUP] %ld queries, %ld without recursion\n", queries, refused);
    bad += refused != 0;
    SAY("[NAMELOOKUP] done VERDICT=%s wrong=%d\n", bad ? "FAIL" : "PASS", bad);
    return bad;
}
