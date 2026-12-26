/* netprobe — the client side of the network, one layer at a time, each step's exact error
 * printed (rapps' "Updating Database" failed on arm64 before any socket reached netstack):
 *   0. RPC to a server that is not there returns an error instead of killing the caller
 *      (the Rust clients' rpc_try, standing in for the C's RpcTryExcept);
 *   0b. wait for the DNS Client service: dnsapi asks it over RPC, and before it runs that RPC
 *      raises RPC_S_SERVER_UNAVAILABLE (fatal on arm64, where the Rust clients dropped the C's
 *      RpcTryExcept) -- a startup-folder program gets there first;
 *   0c. the transport query under iphlpapi and Winsock, with buffers it can and cannot use;
 *   1. gethostbyname and getaddrinfo of the rapps database host (dnsapi -> UDP 53);
 *   2. a raw winsock TCP connect to port 80 of the address that came back;
 *   3. the trust anchor https needs: the ROOT store's size, ISRG Root X1 in it (Let's Encrypt),
 *      and the chain engine's verdict on it (wininet's 12045 ERROR_INTERNET_INVALID_CA);
 *   4. wininet InternetOpenUrlW over http, then over https (schannel), reading the body.
 * Verdict: "[NETPROBE] done VERDICT=PASS|FAIL" — PASS needs every step. */
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <winternl.h>
#include <wininet.h>
#include <string.h>
#include <windns.h>
#include <wincrypt.h>
#include <tlhelp32.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[NETPROBE] " __VA_ARGS__)

static LONG failures;
#define CHECK(cond, ...) do { if (!(cond)) { SAY("FAIL " __VA_ARGS__); failures++; } } while (0)

static const char HOST[] = "rapps.reactos.org";

/* An RPC client stub raises when its server cannot be reached. Each call below must come
 * back with an error code; reaching the next line at all is the test. */
static void step_rpc_raise(void)
{
    SC_HANDLE scm;
    HANDLE log;

    SAY("step rpc-raise\n");
    SetLastError(0);
    scm = OpenSCManagerW(L"\\\\vibeos-no-such-host", NULL, SC_MANAGER_CONNECT);
    SAY("OpenSCManagerW(no host) -> %p err=%lu\n", scm, GetLastError());
    CHECK(scm == NULL && GetLastError() != 0, "OpenSCManagerW(no host) did not fail cleanly\n");
    if (scm) CloseServiceHandle(scm);
    SetLastError(0);
    log = OpenEventLogW(L"\\\\vibeos-no-such-host", L"Application");
    SAY("OpenEventLogW(no host) -> %p err=%lu\n", log, GetLastError());
    CHECK(log == NULL && GetLastError() != 0, "OpenEventLogW(no host) did not fail cleanly\n");
    if (log) CloseEventLog(log);
}

/* rapps holds a named mutex across its database download; appstorm kills it there, and the
 * next rapps (/appwiz) waits on that mutex for up to ten minutes. A dead owner's mutex must
 * come back WAIT_ABANDONED at once. The child is this exe run with "mutex-holder". */
static void step_mutex_abandon(void)
{
    WCHAR exe[MAX_PATH], cmd[MAX_PATH + 32];
    STARTUPINFOW si = { sizeof si };
    PROCESS_INFORMATION pi;
    HANDLE m;
    DWORD w, i;

    SAY("step mutex-abandon\n");
    GetModuleFileNameW(NULL, exe, MAX_PATH);
    wsprintfW(cmd, L"\"%s\" mutex-holder", exe);
    if (!CreateProcessW(exe, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        CHECK(0, "mutex-abandon: CreateProcess err=%lu\n", GetLastError());
        return;
    }
    /* Wait until the child owns it. */
    for (i = 0; i < 100; i++) {
        m = OpenMutexW(SYNCHRONIZE, FALSE, L"vibeos-netprobe-abandon");
        if (m) break;
        Sleep(100);
    }
    CHECK(m != NULL, "mutex-abandon: child never created the mutex\n");
    if (m) {
        Sleep(500);
        TerminateProcess(pi.hProcess, 1);
        w = WaitForSingleObject(pi.hProcess, 10000);
        SAY("mutex-abandon: child exit wait=%lu\n", w);
        w = WaitForSingleObject(m, 5000);
        SAY("mutex-abandon: wait on dead owner's mutex=%#lx (0x80 = abandoned)\n", w);
        CHECK(w == WAIT_ABANDONED, "mutex-abandon: got %#lx, want WAIT_ABANDONED\n", w);
        if (w == WAIT_ABANDONED || w == WAIT_OBJECT_0) ReleaseMutex(m);
        CloseHandle(m);
    }
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
}

static void wait_dnscache(void)
{
    SERVICE_STATUS st;
    DWORD err = 0;
    int i;

    SAY("step wait-dnscache\n");
    for (i = 0; i < 240; i++) {
        SC_HANDLE scm = OpenSCManagerW(NULL, NULL, SC_MANAGER_CONNECT), svc;
        BOOL up = FALSE;
        svc = scm ? OpenServiceW(scm, L"Dnscache", SERVICE_QUERY_STATUS) : NULL;
        if (!svc) err = GetLastError();
        else if (QueryServiceStatus(svc, &st)) up = st.dwCurrentState == SERVICE_RUNNING;
        if (svc) CloseServiceHandle(svc);
        if (scm) CloseServiceHandle(scm);
        if (up) { SAY("Dnscache running after %ds\n", i); return; }
        Sleep(1000);
    }
    SAY("FAIL Dnscache not running after 240s (last OpenService err=%lu)\n", err);
    failures++;
}

/* A DNS query for HOST built by hand and sent over a plain UDP socket: separates
 * "no reply reaches a socket" (netstack/slirp) from dnsapi/dnsrslvr's own logic. */
/* SO_RCVTIMEO: a recvfrom nobody answers must fail with WSAETIMEDOUT near the timeout
 * (upstream msafd waited forever; a 3s timeout once blocked for 9 minutes). */
static void step_rcvtimeo(void)
{
    SOCKET s;
    struct sockaddr_in me;
    DWORD tmo = 2000, t0, dt;
    char buf[16];
    int got, err;

    SAY("step rcvtimeo\n");
    s = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    CHECK(s != INVALID_SOCKET, "rcvtimeo: socket wsa=%d\n", WSAGetLastError());
    if (s == INVALID_SOCKET) return;
    ZeroMemory(&me, sizeof me);
    me.sin_family = AF_INET;
    me.sin_addr.s_addr = htonl(INADDR_ANY);
    CHECK(bind(s, (struct sockaddr *)&me, sizeof me) == 0, "rcvtimeo: bind wsa=%d\n", WSAGetLastError());
    CHECK(setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (const char *)&tmo, sizeof tmo) == 0,
          "rcvtimeo: setsockopt wsa=%d\n", WSAGetLastError());
    t0 = GetTickCount();
    got = recv(s, buf, sizeof buf, 0);
    err = WSAGetLastError();
    dt = GetTickCount() - t0;
    SAY("rcvtimeo: recv=%d wsa=%d after %lums\n", got, err, dt);
    CHECK(got == SOCKET_ERROR && err == WSAETIMEDOUT && dt >= 1500 && dt < 15000,
          "rcvtimeo: recv=%d wsa=%d after %lums (want WSAETIMEDOUT after ~2000ms)\n", got, err, dt);
    closesocket(s);
}

static void step_raw_udp(const char *server)
{
    unsigned char q[64], r[512];
    int n = 0, got, tmo = 3000;
    const char *p = HOST, *dot;
    struct sockaddr_in to, from;
    int fromlen = sizeof from;
    SOCKET s;

    SAY("step raw-udp %s\n", server);
    static const unsigned char hdr[12] = { 0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0 };
    memcpy(q, hdr, 12); n = 12;
    for (;;) {
        dot = strchr(p, '.');
        int len = dot ? (int)(dot - p) : (int)strlen(p);
        q[n++] = (unsigned char)len; memcpy(q + n, p, len); n += len;
        if (!dot) break;
        p = dot + 1;
    }
    q[n++] = 0; q[n++] = 0; q[n++] = 1; q[n++] = 0; q[n++] = 1; /* A, IN */

    s = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    CHECK(s != INVALID_SOCKET, "udp socket wsa=%d\n", WSAGetLastError());
    if (s == INVALID_SOCKET) return;
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (const char *)&tmo, sizeof tmo);
    ZeroMemory(&to, sizeof to);
    to.sin_family = AF_INET;
    to.sin_port = htons(53);
    to.sin_addr.s_addr = inet_addr(server);
    CHECK(sendto(s, (const char *)q, n, 0, (struct sockaddr *)&to, sizeof to) == n,
          "sendto %s wsa=%d\n", server, WSAGetLastError());
    {
        /* select bounds this step on its own; step_rcvtimeo covers SO_RCVTIMEO. */
        fd_set rd;
        struct timeval tv = { 3, 0 };
        FD_ZERO(&rd);
        FD_SET(s, &rd);
        got = select(0, &rd, NULL, NULL, &tv);
        SAY("raw-udp %s: select=%d\n", server, got);
        got = got > 0 ? recvfrom(s, (char *)r, sizeof r, 0, (struct sockaddr *)&from, &fromlen) : -1;
    }
    if (got > 0)
        SAY("raw-udp %s: %d-byte reply from %s, rcode=%d answers=%d\n", server, got,
            inet_ntoa(from.sin_addr), r[3] & 15, (r[6] << 8) | r[7]);
    else
        CHECK(0, "raw-udp %s: recvfrom=%d wsa=%d\n", server, got, WSAGetLastError());
    closesocket(s);
}

/* dnsapi directly: which layer drops the A record gethostbyname never sees? */
static void step_dnsquery(const char *name, DWORD options)
{
    PDNS_RECORD rec = NULL, r;
    DNS_STATUS st;

    SAY("step DnsQuery_A %s opts=%lx\n", name, options);
    st = DnsQuery_A(name, DNS_TYPE_A, options, NULL, &rec, NULL);
    SAY("DnsQuery_A %s -> status=%ld rec=%p\n", name, (long)st, rec);
    for (r = rec; r; r = r->pNext)
        SAY("  record type=%u name=%s len=%u a=%s\n", r->wType, r->pName ? r->pName : "(null)",
            r->wDataLength, r->wType == DNS_TYPE_A ? inet_ntoa(*(struct in_addr *)&r->Data.A.IpAddress) : "-");
    CHECK(st == 0 && rec, "DnsQuery_A %s opts=%lx status=%ld\n", name, options, (long)st);
    if (rec) DnsRecordListFree(rec, DnsFreeRecordList);
}

static ULONG step_dns(void)
{
    struct hostent *he;
    struct addrinfo hints, *ai = NULL;
    ULONG addr = 0;
    int rc;

    SAY("step dns\n");
    he = gethostbyname(HOST);
    CHECK(he != NULL, "gethostbyname %s wsa=%d\n", HOST, WSAGetLastError());
    if (he && he->h_addr_list[0]) {
        addr = *(ULONG *)he->h_addr_list[0];
        SAY("gethostbyname %s -> %s\n", HOST, inet_ntoa(*(struct in_addr *)&addr));
    }

    ZeroMemory(&hints, sizeof hints);
    hints.ai_family = AF_INET;
    hints.ai_socktype = SOCK_STREAM;
    rc = getaddrinfo(HOST, "80", &hints, &ai);
    CHECK(rc == 0 && ai, "getaddrinfo %s rc=%d wsa=%d\n", HOST, rc, WSAGetLastError());
    if (rc == 0 && ai) {
        struct sockaddr_in *sin = (struct sockaddr_in *)ai->ai_addr;
        SAY("getaddrinfo %s -> %s\n", HOST, inet_ntoa(sin->sin_addr));
        if (!addr) addr = sin->sin_addr.s_addr;
        freeaddrinfo(ai);
    }
    return addr;
}

/* The query that iphlpapi and Winsock send to the transport: the list of its entities. It asks
 * for the size with no output, and needs no right to read or write the device. */
static LONG query(HANDLE device, const void *request, void *out, ULONG size, ULONG_PTR *got)
{
    IO_STATUS_BLOCK io = { 0 };
    LONG status = NtDeviceIoControlFile(device, NULL, NULL, NULL, &io, 0x120003, (void *)request, 20, out, size);

    *got = io.Information;
    return status;
}

static void step_query(void)
{
    static const ULONG list[5] = { 0, 0, 0x100, 0x100, 0 }; /* generic entity, class and type */
    BYTE whole[1024], cut[4] = { 0xaa, 0xaa, 0xaa, 0xaa };
    UNICODE_STRING name;
    OBJECT_ATTRIBUTES attributes;
    IO_STATUS_BLOCK io;
    ULONG_PTR need, got;
    HANDLE device;
    BYTE *pages;
    DWORD old;
    LONG status;

    SAY("step transport query\n");
    RtlInitUnicodeString(&name, L"\\Device\\Tcp");
    InitializeObjectAttributes(&attributes, &name, OBJ_CASE_INSENSITIVE, NULL, NULL);
    status = NtOpenFile(&device, SYNCHRONIZE, &attributes, &io, FILE_SHARE_READ | FILE_SHARE_WRITE, 0x20 /* synchronous */);
    CHECK(status >= 0, "open for queries: %08lx\n", status);
    if (status < 0)
        return;
    status = query(device, list, NULL, 0, &need);
    CHECK(status == 0 && need && need <= sizeof whole, "size query: %08lx, %lu bytes\n", status, (ULONG)need);
    status = query(device, list, cut, sizeof cut, &got);
    CHECK(status == 0 && got == need && cut[0] == 0xaa && cut[3] == 0xaa, "short output: %08lx, %lu bytes\n", status, (ULONG)got);
    status = query(device, list, whole, sizeof whole, &got);
    CHECK(status == 0 && got == need, "the list: %08lx, %lu bytes\n", status, (ULONG)got);

    /* Two pages, the second one only for reading, then gone. */
    pages = VirtualAlloc(NULL, 0x2000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    VirtualProtect(pages + 0x1000, 0x1000, PAGE_READONLY, &old);
    status = query(device, list, pages + 0x1000, 0x1000, &got);
    CHECK(status == (LONG)0xc0000005 && !got, "read-only output: %08lx, %lu bytes\n", status, (ULONG)got);
    status = query(device, list, pages + 0x1000 - 4, 0x1004, &got);
    CHECK(status == (LONG)0xc0000005 && !got, "output that ends in a read-only page: %08lx\n", status);
    memcpy(pages + 0x1000 - sizeof list, list, sizeof list);
    status = query(device, pages + 0x1000 - sizeof list, whole, sizeof whole, &got);
    CHECK(status == 0 && got == need, "request at the end of a page: %08lx\n", status);
    VirtualFree(pages + 0x1000, 0x1000, MEM_DECOMMIT);
    status = query(device, pages + 0x1000 - 8, whole, sizeof whole, &got);
    CHECK(status == (LONG)0xc0000005 && !got, "request that runs off its page: %08lx\n", status);
    status = query(device, NULL, whole, sizeof whole, &got);
    CHECK(status < 0 && !got, "no request: %08lx\n", status);
    VirtualFree(pages, 0, MEM_RELEASE);
    CloseHandle(device);
}

static void step_tcp(ULONG addr)
{
    struct sockaddr_in sin;
    SOCKET s;

    SAY("step tcp\n");
    if (!addr) { SAY("FAIL tcp: no address to connect to\n"); failures++; return; }
    s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    CHECK(s != INVALID_SOCKET, "socket wsa=%d\n", WSAGetLastError());
    if (s == INVALID_SOCKET) return;
    ZeroMemory(&sin, sizeof sin);
    sin.sin_family = AF_INET;
    sin.sin_port = htons(80);
    sin.sin_addr.s_addr = addr;
    if (connect(s, (struct sockaddr *)&sin, sizeof sin) == 0)
        SAY("connect %s:80 OK\n", inet_ntoa(sin.sin_addr));
    else
        CHECK(0, "connect %s:80 wsa=%d\n", inet_ntoa(sin.sin_addr), WSAGetLastError());
    closesocket(s);
}

/* The livecd's boot-time `setup -mini` registers rsaenh (the default CSP crypt32 hashes
 * every root with) only after it has started Dnscache, minutes after the desktop on arm64
 * TCG. A crypt32 that opens the ROOT store before then imports nothing, and caches that
 * for the life of the process. Same wait as appstorm's. */
static void wait_setup(void)
{
    int i;
    SAY("step wait-setup\n");
    for (i = 0; i < 900; i++) {
        PROCESSENTRY32W pe = { sizeof pe };
        HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        int found = 0;
        if (snap != INVALID_HANDLE_VALUE) {
            if (Process32FirstW(snap, &pe))
                do found = !lstrcmpiW(pe.szExeFile, L"setup.exe"); while (!found && Process32NextW(snap, &pe));
            CloseHandle(snap);
        }
        if (!found) { SAY("setup finished after %ds\n", i); return; }
        Sleep(1000);
    }
    SAY("FAIL setup still running after 900s\n");
    failures++;
}

static void step_roots(void)
{
    HCERTSTORE root;
    PCCERT_CONTEXT c = NULL, isrg = NULL;
    DWORD n = 0;
    HKEY key;

    SAY("step roots\n");
    {
        /* advapi32 validates a CSP handle by reading its magic under __EXCEPT_PAGE_FAULT;
         * crypt32 passes garbage when no CSP is registered yet. Fail, don't die. */
        HCRYPTHASH h = 0;
        BOOL ok;
        SetLastError(0);
        ok = CryptCreateHash((HCRYPTPROV)(ULONG_PTR)0xDEAD0000, CALG_SHA1, 0, 0, &h);
        SAY("CryptCreateHash(unmapped handle) -> %d err=%lu\n", ok, GetLastError());
        CHECK(!ok && GetLastError() == ERROR_INVALID_PARAMETER, "CryptCreateHash(unmapped handle)\n");
    }
    {
        /* crypt32 hashes every root through the default CSP; with none, CryptCreateHash(0)
         * fails ERROR_INVALID_PARAMETER and the root import writes nothing. */
        HCRYPTPROV prov = 0;
        BOOL ok = CryptAcquireContextW(&prov, NULL, NULL, PROV_RSA_FULL, CRYPT_VERIFYCONTEXT);
        SAY("CryptAcquireContext(PROV_RSA_FULL) -> %d err=%lu\n", ok, ok ? 0 : GetLastError());
        CHECK(ok, "no default RSA CSP\n");
        if (ok) CryptReleaseContext(prov, 0);
        if (!RegOpenKeyExW(HKEY_LOCAL_MACHINE, L"Software\\Microsoft\\Cryptography\\Defaults\\Provider Types\\Type 001",
                           0, KEY_READ, &key)) {
            WCHAR name[128];
            DWORD cb = sizeof name;
            if (RegQueryValueExW(key, L"Name", NULL, NULL, (BYTE *)name, &cb)) name[0] = 0;
            SAY("Provider Types\\Type 001 Name=%ls\n", name);
            RegCloseKey(key);
        } else
            SAY("Provider Types\\Type 001: missing\n");
    }
    if (!RegOpenKeyExW(HKEY_LOCAL_MACHINE, L"Software\\Microsoft\\SystemCertificates\\Root\\Certificates",
                       0, KEY_READ, &key)) {
        DWORD subkeys = 0;
        RegQueryInfoKeyW(key, NULL, NULL, NULL, &subkeys, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
        SAY("registry Root\\Certificates: %lu subkeys\n", subkeys);
        RegCloseKey(key);
    } else
        SAY("registry Root\\Certificates: missing\n");

    root = CertOpenSystemStoreW(0, L"ROOT");
    CHECK(root != NULL, "CertOpenSystemStore ROOT err=%lu\n", GetLastError());
    if (!root) return;
    while ((c = CertEnumCertificatesInStore(root, c))) {
        WCHAR name[128];
        n++;
        if (!isrg && CertGetNameStringW(c, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, NULL, name, 128) &&
            !lstrcmpW(name, L"ISRG Root X1"))
            isrg = CertDuplicateCertificateContext(c);
    }
    SAY("ROOT store: %lu certs, ISRG Root X1 %s\n", n, isrg ? "present" : "MISSING");
    CHECK(isrg != NULL, "ISRG Root X1 not in the ROOT store\n");
    if (isrg) {
        CERT_CHAIN_PARA para = { sizeof para };
        PCCERT_CHAIN_CONTEXT chain = NULL;
        if (CertGetCertificateChain(NULL, isrg, NULL, NULL, &para, 0, NULL, &chain)) {
            SAY("ISRG chain: error=%#lx info=%#lx\n", chain->TrustStatus.dwErrorStatus,
                chain->TrustStatus.dwInfoStatus);
            CHECK(!(chain->TrustStatus.dwErrorStatus & CERT_TRUST_IS_UNTRUSTED_ROOT),
                  "ISRG Root X1 chains to an untrusted root\n");
            CertFreeCertificateChain(chain);
        } else
            CHECK(0, "CertGetCertificateChain ISRG err=%lu\n", GetLastError());
        CertFreeCertificateContext(isrg);
    }
    CertCloseStore(root, 0);
}

static void step_url(HINTERNET hOpen, const WCHAR *url)
{
    HINTERNET h;
    DWORD status = 0, len = sizeof status, got, total = 0;
    char buf[4096];

    SAY("step url %ls\n", url);
    h = InternetOpenUrlW(hOpen, url, NULL, 0,
                         INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE, 0);
    CHECK(h != NULL, "InternetOpenUrlW %ls err=%lu\n", url, GetLastError());
    if (!h) return;
    if (HttpQueryInfoW(h, HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER, &status, &len, NULL))
        SAY("status %lu\n", status);
    else
        SAY("HttpQueryInfoW err=%lu\n", GetLastError());
    while (InternetReadFile(h, buf, sizeof buf, &got) && got)
        total += got;
    SAY("read %lu bytes (last err=%lu)\n", total, GetLastError());
    CHECK(total > 0, "%ls: empty body\n", url);
    InternetCloseHandle(h);
}

int main(int argc, char **argv)
{
    /* An unhandled exception now reaches UnhandledExceptionFilter, whose fault box
     * would leave a crashing child waiting on a dialog nobody answers. This mode is
     * inherited by every process spawned from here, which then exits with its
     * exception code instead -- as an unattended run on Windows does. */
    SetErrorMode(SetErrorMode(0) | SEM_NOGPFAULTERRORBOX);
    WSADATA wsa;
    HINTERNET hOpen;
    ULONG addr;

    if (argc > 1 && !strcmp(argv[1], "mutex-holder")) {
        HANDLE m = CreateMutexW(NULL, TRUE, L"vibeos-netprobe-abandon");
        (void)m;
        Sleep(INFINITE);
        return 0;
    }
    SAY("start\n");
    CHECK(WSAStartup(MAKEWORD(2, 2), &wsa) == 0, "WSAStartup\n");
    step_rpc_raise();
    step_mutex_abandon();
    wait_dnscache();
    step_query();
    step_rcvtimeo();
    step_raw_udp("10.0.2.3");
    step_raw_udp("8.8.8.8");
    SAY("step tcp-by-ip\n");
    step_tcp(inet_addr("78.46.247.105")); /* rapps.reactos.org per the host's resolver */
    step_dnsquery("example.com", DNS_QUERY_STANDARD);
    step_dnsquery(HOST, DNS_QUERY_STANDARD);
    step_dnsquery(HOST, DNS_QUERY_BYPASS_CACHE);
    addr = step_dns();
    step_tcp(addr);

    wait_setup();
    step_roots();

    SAY("step wininet\n");
    hOpen = InternetOpenW(L"netprobe", INTERNET_OPEN_TYPE_PRECONFIG, NULL, NULL, 0);
    CHECK(hOpen != NULL, "InternetOpenW err=%lu\n", GetLastError());
    if (hOpen) {
        step_url(hOpen, L"http://rapps.reactos.org/");
        step_url(hOpen, L"https://rapps.reactos.org/rappmgr2.cab");
        InternetCloseHandle(hOpen);
    }
    WSACleanup();
    SAY("done VERDICT=%s failures=%ld\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
