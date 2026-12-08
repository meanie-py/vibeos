/* dnsq.c: DnsQuery_A's status codes and first A record for the outcomes dnsapi's resolver
 * distinguishes, to diff against winref. Names are chosen to be stable:
 *   nxdomain.invalid      RFC 6761 reserves .invalid, so every resolver must say NXDOMAIN
 *   ipv6.google.com       a CNAME to an AAAA-only name: no A record at the alias's target
 *   ipv6.l.google.com     that target itself: AAAA only, no alias (plain NODATA)
 *   one.one.one.one       A records exist (1.1.1.1 / 1.0.0.1)
 *   www.github.com        a CNAME to github.com, which has A records
 *   a..b, empty           invalid names
 * DNS_QUERY_BYPASS_CACHE so Windows' cache does not answer in place of the wire.
 */
#include <windows.h>
#include <windns.h>
#include <stdio.h>

static void lower_print(const void *s) {
    /* DnsQuery_A returns ANSI names. */
    const char *p = s;
    if (!p) { printf("(null)"); return; }
    for (; *p; p++) putchar(*p >= 'A' && *p <= 'Z' ? *p + 32 : *p);
}

static void q(const char *label, const char *name, DWORD opts) {
    PDNS_RECORD rec = NULL;
    DNS_STATUS st = DnsQuery_A(name, DNS_TYPE_A, opts | DNS_QUERY_BYPASS_CACHE, NULL, &rec, NULL);
    if (st) {
        printf("  %-22s status=%lu\n", label, (unsigned long)st);
    } else {
        PDNS_RECORD r;
        int a = 0;
        for (r = rec; r; r = r->pNext) if (r->wType == DNS_TYPE_A) a++;
        printf("  %-22s ok a_records>0=%d types=", label, a > 0);
        /* Each record's type and owner, and a CNAME's target: Windows answers an alias whose
         * target has no A with success and the CNAME alone, so "ok" by itself does not say
         * what came back. Owners are lowercased; addresses are not printed (they move). */
        for (r = rec; r; r = r->pNext) {
            printf("%s%u:", r == rec ? "" : ",", r->wType);
            lower_print(r->pName);
            if (r->wType == DNS_TYPE_CNAME) {
                printf(">");
                lower_print(r->Data.CNAME.pNameHost);
            }
        }
        printf("\n");
    }
    if (rec) DnsRecordListFree(rec, DnsFreeRecordList);
}

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    printf("dnsq\n");
    q("nxdomain", "nxdomain.invalid", 0);
    q("nodata", "ipv6.google.com", 0);
    q("nodata, no alias", "ipv6.l.google.com", 0);
    q("exists", "one.one.one.one", 0);
    q("exists, absolute", "one.one.one.one.", 0);
    q("alias to A", "www.github.com", 0);
    q("double dot", "a..b", 0);
    q("empty", "", 0);
    q("label 64", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.com", 0);
    q("nxdomain, no wire", "nxdomain.invalid", DNS_QUERY_NO_WIRE_QUERY);
    printf("dnsq done\n");
    return 0;
}
