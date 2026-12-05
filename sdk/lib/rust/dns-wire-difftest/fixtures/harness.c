/* harness.c: the oracle side of dns-wire-difftest.
 *
 * Feeds one reply datagram to the genuine adns 1.0 we ship (vendor/adns/src, built on its
 * POSIX path, i.e. without ADNS_JGAA_WIN32) exactly as its event loop would, and
 * prints what 1.0 concluded in the normalized form the Rust side also prints.
 *
 * There is no network traffic. The state is configured with one nameserver, the query is
 * submitted (which sends one datagram to 127.0.0.1:53, harmlessly), and the reply goes
 * straight into adns__procdgram with its ID patched to the one 1.0 chose. Then adns_check
 * says whether the query finished and how.
 */
#include <stdio.h>
#include <string.h>
#include <errno.h>
#include <sys/time.h>
#include <arpa/inet.h>
#include "internal.h"

static void put(char **o, char *end, const char *fmt, const char *a) {
    int n = snprintf(*o, (size_t)(end - *o), fmt, a);
    if (n > 0) *o += (n < end - *o) ? n : (end - *o) - 1;
}

/* Lower-cased copy, so the outcome text compares without case on both sides. */
static void lower(char *s) { for (; *s; s++) if (*s >= 'A' && *s <= 'Z') *s += 32; }

/* Returns 0 and writes the outcome into out; -1 if the harness itself failed. */
int ref_adns10_a_outcome(const char *qname, const unsigned char *reply, int len,
                         char *out, int outlen) {
    adns_state ads;
    adns_query qu, qcheck;
    adns_answer *ans = 0;
    struct timeval now;
    unsigned char *dg;
    char *o = out, *end = out + outlen;
    int r, i;

    out[0] = 0;
    r = adns_init_strcfg(&ads, adns_if_noenv | adns_if_noerrprint | adns_if_noserverwarn,
                         0, "nameserver 127.0.0.1\n");
    if (r) return -1;
    r = adns_submit(ads, qname, adns_r_addr, 0, 0, &qu);
    if (r) { adns_finish(ads); return -1; }

    dg = malloc(len > 0 ? (size_t)len : 1);
    if (!dg) { adns_finish(ads); return -1; }
    memcpy(dg, reply, (size_t)len);
    if (len >= 2) { dg[0] = (unsigned char)(qu->id >> 8); dg[1] = (unsigned char)qu->id; }
    gettimeofday(&now, 0);
    adns__procdgram(ads, dg, len, 0, 0, now);
    free(dg);

    qcheck = qu;
    r = adns_check(ads, &qcheck, &ans, 0);
    if (r == EAGAIN || r == EWOULDBLOCK) {
        /* 1.0 did not finish: it ignored the datagram, or moved to TCP (TC) or to a
         * follow-up query for a CNAME target. */
        put(&o, end, "%s", qu->state == query_tcpw ? "TC" :
            qu->state == query_childw ? "CHILD" : "PENDING");
        adns_finish(ads);
        return 0;
    }
    if (r) { adns_finish(ads); return -1; }

    switch (ans->status) {
    case adns_s_ok:
        put(&o, end, "%s", "A ");
        for (i = 0; i < ans->nrrs; i++) {
            char ip[INET_ADDRSTRLEN];
            inet_ntop(AF_INET, &ans->rrs.addr[i].addr.inet.sin_addr, ip, sizeof ip);
            put(&o, end, i ? ",%s" : "%s", ip);
        }
        break;
    case adns_s_nxdomain: put(&o, end, "%s", "NX"); break;
    case adns_s_nodata: put(&o, end, "%s", "NODATA"); break;
    case adns_s_prohibitedcname: put(&o, end, "%s", "PROHIBITEDCNAME"); break;
    default:
        /* The server's own RCODEs (adns.h: after max_remotefail up to max_tempfail), and
         * a server that will not recurse, are "try elsewhere"; everything else 1.0
         * concluded about the reply is a rejection of it. */
        if ((ans->status > adns_s_max_remotefail && ans->status <= adns_s_max_tempfail) ||
            ans->status == adns_s_norecurse || ans->status == adns_s_allservfail)
            put(&o, end, "%s", "SERVFAIL");
        else
            put(&o, end, "%s", "REJECT");
        break;
    }
    if (ans->cname) {
        char cn[1024];
        snprintf(cn, sizeof cn, "%s", ans->cname);
        lower(cn);
        put(&o, end, " CN=%s", cn);
    }
    free(ans);
    adns_finish(ads);
    return 0;
}
