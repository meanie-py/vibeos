/* dnsq.c: DnsQuery_A's status codes and first A record for the outcomes dnsapi's resolver
 * distinguishes, to diff against winref. Names are chosen to be stable:
 *   nxdomain.invalid      RFC 6761 reserves .invalid, so every resolver must say NXDOMAIN
 *   ipv6.google.com       a CNAME to an AAAA-only name: no A record (NODATA)
 *   one.one.one.one       A records exist (1.1.1.1 / 1.0.0.1)
 *   a..b, empty           invalid names
 * DNS_QUERY_BYPASS_CACHE so Windows' cache does not answer in place of the wire.
 */
#include <windows.h>
#include <windns.h>
#include <stdio.h>

static void q(const char *label, const char *name, DWORD opts) {
    PDNS_RECORD rec = NULL;
    DNS_STATUS st = DnsQuery_A(name, DNS_TYPE_A, opts | DNS_QUERY_BYPASS_CACHE, NULL, &rec, NULL);
    if (st) {
        printf("  %-22s status=%lu\n", label, (unsigned long)st);
    } else {
        PDNS_RECORD r;
        int a = 0;
        for (r = rec; r; r = r->pNext) if (r->wType == DNS_TYPE_A) a++;
        printf("  %-22s ok a_records>0=%d\n", label, a > 0);
    }
    if (rec) DnsRecordListFree(rec, DnsFreeRecordList);
}

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    printf("dnsq\n");
    q("nxdomain", "nxdomain.invalid", 0);
    q("nodata", "ipv6.google.com", 0);
    q("exists", "one.one.one.one", 0);
    q("exists, absolute", "one.one.one.one.", 0);
    q("double dot", "a..b", 0);
    q("empty", "", 0);
    q("label 64", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.com", 0);
    q("nxdomain, no wire", "nxdomain.invalid", DNS_QUERY_NO_WIRE_QUERY);
    printf("dnsq done\n");
    return 0;
}
