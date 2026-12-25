/* pingprobe -- IcmpSendEcho from a WoW64 (32-bit) process, against a native control.
 *
 * iphlpapi's IcmpSendEcho is IOCTL_ICMP_ECHO_REQUEST on \Device\Ip, whose output is an
 * ICMP_ECHO_REPLY with two pointers in it (Data, Options.OptionsData): 28 bytes from a 32-bit
 * caller, 40 natively. netstack writes the caller's layout (IoIs32bitProcess); written 64-bit,
 * a 32-bit ping reads its IP_OPTION_INFORMATION (TTL, TOS, flags, options) from the upper half
 * of the 64-bit Data pointer: ping printed TTL=0.
 *
 * The boot has QEMU's user-mode network (payload.yaml net: true), whose gateway 10.0.2.2 answers
 * echo requests. Each build pings it with a known payload and checks the reply: status,
 * responder, DataSize, that Data points at the echoed bytes inside the reply buffer, and the
 * bytes themselves. Explorer runs the two StartUp builds one after another; each records its
 * failure count under HKCU\Software\vibeos-pingprobe and the second to finish judges both.
 * Verdict: "[PINGPROBE] done VERDICT=PASS|FAIL". */
#include <winsock2.h>
#include <windows.h>
#include <iphlpapi.h>
#include <icmpapi.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

#ifdef _WIN64
#define TAG "[PINGPROBE:64] "
#define MINE L"native"
#define THEIRS L"wow64"
#else
#define TAG "[PINGPROBE:32] "
#define MINE L"wow64"
#define THEIRS L"native"
#endif
#define SAY(...) DbgPrint(TAG __VA_ARGS__)
#define KEY L"Software\\vibeos-pingprobe"
#define GATEWAY 0x0202000a /* 10.0.2.2, network byte order */

static LONG failures;

static void ping(void)
{
    static const char payload[] = "vibeos-pingprobe-0123456789abcdef";
    BYTE reply[sizeof(ICMP_ECHO_REPLY) + sizeof(payload) + 8 + 64];
    PICMP_ECHO_REPLY r = (PICMP_ECHO_REPLY)reply;
    HANDLE h = IcmpCreateFile();
    DWORD n = 0, attempt;

    if (h == INVALID_HANDLE_VALUE) {
        SAY("FAIL IcmpCreateFile: %lu\n", GetLastError());
        failures++;
        return;
    }
    /* The NIC can still be coming up when StartUp runs; retry for a while. */
    for (attempt = 0; attempt < 30 && n == 0; attempt++) {
        ZeroMemory(reply, sizeof(reply));
        n = IcmpSendEcho(h, GATEWAY, (LPVOID)payload, sizeof(payload), NULL, reply,
                         sizeof(reply), 2000);
        if (n == 0) {
            SAY("attempt %lu: no reply, error %lu\n", attempt, GetLastError());
            Sleep(1000);
        }
    }
    IcmpCloseHandle(h);
    if (n == 0) {
        SAY("FAIL no echo reply from 10.0.2.2\n");
        failures++;
        return;
    }
    SAY("replies=%lu status=%lu addr=%08lx rtt=%lu size=%u data=%p ttl=%u\n", n, r->Status,
        r->Address, r->RoundTripTime, r->DataSize, r->Data, r->Options.Ttl);
    if (r->Status != IP_SUCCESS || r->Address != GATEWAY) {
        SAY("FAIL status or responder\n");
        failures++;
    }
    /* netstack reports TTL 128 (smoltcp does not surface the reply's). Read through the 64-bit
     * layout, a 32-bit caller's Options land on the high half of Data, so the TTL reads 0. Data
     * itself survives that misreading: its low half is the whole of a WoW64 address. */
    if (r->Options.Ttl != 128) {
        SAY("FAIL Options.Ttl %u, expected 128\n", r->Options.Ttl);
        failures++;
    }
    if (r->DataSize != sizeof(payload)) {
        SAY("FAIL DataSize %u, sent %u\n", r->DataSize, (unsigned)sizeof(payload));
        failures++;
    } else if ((BYTE *)r->Data < reply + sizeof(ICMP_ECHO_REPLY) ||
               (BYTE *)r->Data + r->DataSize > reply + sizeof(reply)) {
        SAY("FAIL Data %p is outside the reply buffer %p..%p\n", r->Data, reply,
            reply + sizeof(reply));
        failures++;
    } else if (memcmp(r->Data, payload, sizeof(payload)) != 0) {
        SAY("FAIL the echoed bytes differ\n");
        failures++;
    }
}

static void rendezvous(void)
{
    HKEY k;
    DWORD mine = (DWORD)failures, theirs = 0, sz = sizeof(theirs), type = 0;
    LONG r = RegCreateKeyExW(HKEY_CURRENT_USER, KEY, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &k, NULL);
    if (r != ERROR_SUCCESS) {
        SAY("FAIL opening the rendezvous key: %ld\n", r);
        DbgPrint("[PINGPROBE] done VERDICT=FAIL (no rendezvous)\n");
        return;
    }
    RegSetValueExW(k, MINE, 0, REG_DWORD, (const BYTE *)&mine, sizeof(mine));
    r = RegQueryValueExW(k, THEIRS, NULL, &type, (BYTE *)&theirs, &sz);
    RegCloseKey(k);
    if (r != ERROR_SUCCESS) {
        SAY("recorded %lu failures; the other build has not finished, it judges\n", mine);
        return;
    }
    DbgPrint("[PINGPROBE] done VERDICT=%s wow64=%lu native=%lu\n", mine || theirs ? "FAIL" : "PASS",
#ifdef _WIN64
             theirs, mine
#else
             mine, theirs
#endif
    );
}

int main(void)
{
    SAY("start\n");
    ping();
    rendezvous();
    return 0;
}
