/* One NDR round trip through either engine, reported as text the harness diffs.
 *
 * The type is LSAPR_REFERENCED_DOMAIN_LIST's shape: an FC_PSTRUCT whose unique pointer leads to
 * an FC_CARRAY of structs carrying TWO embedded pointers each, described (as widl does on i386)
 * by an FC_PP pointer layout with FC_VARIABLE_REPEAT. That is the path where rpcrt4-rust's
 * EmbeddedPointerUnmarshall stepped its per-element pointer counter by 8 instead of 1, so only
 * the first pointer of each element was unmarshalled and LsaLookupNames died with 1783.
 *
 * The format is built from sizeof/offsetof, so it describes this process's memory: on x86_64
 * the elements are 24 bytes with pointers at 8 and 16. MIDL would describe that layout as an
 * FC_BOGUS_STRUCT instead; both engines still execute the FC_PP walk it spells, which is what
 * is being graded. Compiled with the tree's headers under the host profile (build.rs). */
#include <stddef.h>
#include <string.h>
#include "windef.h"
#include "winbase.h"
#include "rpc.h"
#include "rpcndr.h"
#include "ndrtypes.h"

extern void *malloc(size_t);
extern void free(void *);
extern unsigned long ndr_try(void (*fn)(void *), void *arg);

typedef struct { ULONG tag; ULONG *p1; ULONG *p2; } ELEM;
typedef struct { ULONG Entries; ELEM *Elems; } WRAP;

/* Both engines' entry points, by address (the Rust ones are passed in from the test). */
struct ndr_impl {
    void (*BufferSize)(PMIDL_STUB_MESSAGE, unsigned char *, PFORMAT_STRING);
    unsigned char *(*Marshall)(PMIDL_STUB_MESSAGE, unsigned char *, PFORMAT_STRING);
    unsigned char *(*Unmarshall)(PMIDL_STUB_MESSAGE, unsigned char **, PFORMAT_STRING, unsigned char);
    ULONG (*MemorySize)(PMIDL_STUB_MESSAGE, PFORMAT_STRING);
    void (*Free)(PMIDL_STUB_MESSAGE, unsigned char *, PFORMAT_STRING);
};

/* The genuine C, its globals renamed c_* by build.rs. */
void c_NdrSimpleStructBufferSize(PMIDL_STUB_MESSAGE, unsigned char *, PFORMAT_STRING);
unsigned char *c_NdrSimpleStructMarshall(PMIDL_STUB_MESSAGE, unsigned char *, PFORMAT_STRING);
unsigned char *c_NdrSimpleStructUnmarshall(PMIDL_STUB_MESSAGE, unsigned char **, PFORMAT_STRING, unsigned char);
ULONG c_NdrSimpleStructMemorySize(PMIDL_STUB_MESSAGE, PFORMAT_STRING);
void c_NdrSimpleStructFree(PMIDL_STUB_MESSAGE, unsigned char *, PFORMAT_STRING);
const struct ndr_impl c_impl = {
    c_NdrSimpleStructBufferSize, c_NdrSimpleStructMarshall, c_NdrSimpleStructUnmarshall,
    c_NdrSimpleStructMemorySize, c_NdrSimpleStructFree,
};

/* ---- format string ---- */
static unsigned char fmt[64];

static void put16(unsigned char *p, int v) { p[0] = (unsigned char)v; p[1] = (unsigned char)(v >> 8); }

static void build_format(void)
{
    unsigned char *f = fmt;
    const int align = sizeof(void *) - 1;
    const int A = 20; /* where the array description starts */
    /* 0: FC_PSTRUCT WRAP, one FC_NO_REPEAT unique pointer (Elems) */
    f[0] = FC_PSTRUCT; f[1] = align; put16(f + 2, sizeof(WRAP));
    f[4] = FC_PP; f[5] = FC_PAD; f[6] = FC_NO_REPEAT; f[7] = FC_PAD;
    put16(f + 8, offsetof(WRAP, Elems)); put16(f + 10, offsetof(WRAP, Elems));
    f[12] = FC_UP; f[13] = 0; put16(f + 14, A - 14);
    f[16] = FC_END; f[17] = FC_LONG; f[18] = FC_LONG; f[19] = FC_END;
    /* 20: FC_CARRAY of ELEM, sized by WRAP.Entries (field pointer conformance, robust) */
    f[A] = FC_CARRAY; f[A + 1] = align; put16(f + A + 2, sizeof(ELEM));
    f[A + 4] = 0x10 | FC_ULONG; f[A + 5] = 0; put16(f + A + 6, offsetof(WRAP, Entries)); put16(f + A + 8, 1);
    f[A + 10] = FC_PP; f[A + 11] = FC_PAD;
    f[A + 12] = FC_VARIABLE_REPEAT; f[A + 13] = FC_FIXED_OFFSET;
    put16(f + A + 14, sizeof(ELEM)); put16(f + A + 16, 0); put16(f + A + 18, 2);
    put16(f + A + 20, offsetof(ELEM, p1)); put16(f + A + 22, offsetof(ELEM, p1));
    f[A + 24] = FC_UP; f[A + 25] = FC_SIMPLE_POINTER; f[A + 26] = FC_LONG; f[A + 27] = FC_PAD;
    put16(f + A + 28, offsetof(ELEM, p2)); put16(f + A + 30, offsetof(ELEM, p2));
    f[A + 32] = FC_UP; f[A + 33] = FC_SIMPLE_POINTER; f[A + 34] = FC_LONG; f[A + 35] = FC_PAD;
    f[A + 36] = FC_END; f[A + 37] = FC_LONG; f[A + 38] = FC_LONG; f[A + 39] = FC_LONG; f[A + 40] = FC_END;
}

/* ---- input: static, so both engines marshal the very same addresses ---- */
#define MAXN 8
static ELEM elems[MAXN];
static ULONG vals[2 * MAXN];
static WRAP wrap;

static void build_input(int n, unsigned nullmask, int elems_null)
{
    int i;
    memset(elems, 0xcc, sizeof elems);
    for (i = 0; i < n; i++) {
        vals[2 * i] = 0xA000 + 2 * i;
        vals[2 * i + 1] = 0xB000 + 2 * i + 1;
        elems[i].tag = 0x100 + i;
        elems[i].p1 = (nullmask >> (2 * i) & 1) ? NULL : &vals[2 * i];
        elems[i].p2 = (nullmask >> (2 * i + 1) & 1) ? NULL : &vals[2 * i + 1];
    }
    wrap.Entries = n;
    wrap.Elems = elems_null ? NULL : elems;
}

/* ---- allocator: every block is tracked, so a pointer can be classified without deref ---- */
#define MAXBLK 64
static struct { unsigned char *p; size_t n; int freed; } blk[MAXBLK];
static int nblk, nfree, nbadfree;

static void *__RPC_USER ndr_alloc(SIZE_T n)
{
    unsigned char *p = malloc(n ? n : 1);
    if (nblk < MAXBLK) { blk[nblk].p = p; blk[nblk].n = n; blk[nblk].freed = 0; nblk++; }
    return p;
}

static void __RPC_USER ndr_free(void *p)
{
    int i;
    for (i = 0; i < nblk; i++)
        if (blk[i].p == p && !blk[i].freed) { blk[i].freed = 1; nfree++; return; }
    nbadfree++;
}

/* ---- report ---- */
static char *rep; static int replen, repcap;
static void say(const char *s) { while (*s && replen < repcap - 1) rep[replen++] = *s++; rep[replen] = 0; }
static void sayx(unsigned long v) { char b[20]; int i = 19; b[i] = 0; do { b[--i] = "0123456789abcdef"[v & 15]; v >>= 4; } while (v); say(b + i); }

static unsigned char *wire; static size_t wirelen;

/* What does p point at: the wire buffer, a live block, or neither (never dereferenced then). */
static void saywhere(const void *p, size_t need)
{
    const unsigned char *q = p;
    int i;
    if (!p) { say("null"); return; }
    if (q >= wire && q + need <= wire + wirelen) { say("buf+"); sayx(q - wire); return; }
    for (i = 0; i < nblk; i++)
        if (!blk[i].freed && q >= blk[i].p && q + need <= blk[i].p + blk[i].n) { say("blk"); sayx(i); say("+"); sayx(q - blk[i].p); return; }
    say("WILD");
}
static int readable(const void *p, size_t need)
{
    const unsigned char *q = p;
    int i;
    if (!p) return 0;
    if (q >= wire && q + need <= wire + wirelen) return 1;
    for (i = 0; i < nblk; i++)
        if (!blk[i].freed && q >= blk[i].p && q + need <= blk[i].p + blk[i].n) return 1;
    return 0;
}

static const struct ndr_impl *cur;
static MIDL_STUB_MESSAGE msg;
static RPC_MESSAGE rpcmsg;
static MIDL_STUB_DESC desc;
static unsigned char *mem;
static unsigned char must_alloc;
static ULONG memsize;

static void reset_msg(int is_client)
{
    memset(&msg, 0, sizeof msg);
    memset(&rpcmsg, 0, sizeof rpcmsg);
    memset(&desc, 0, sizeof desc);
    desc.pfnAllocate = ndr_alloc;
    desc.pfnFree = ndr_free;
    msg.StubDesc = &desc;
    msg.pfnAllocate = ndr_alloc;
    msg.pfnFree = ndr_free;
    msg.IsClient = is_client;
    msg.RpcMsg = &rpcmsg;
    /* widl's robust stubs: 6-byte correlation descriptors */
    msg.fHasNewCorrDesc = 1;
    msg.CorrDespIncrement = 2;
}
static void rewind_msg(void)
{
    msg.Buffer = msg.BufferStart = wire;
    msg.BufferEnd = wire + wirelen;
    msg.BufferLength = wirelen;
    rpcmsg.Buffer = wire;
    rpcmsg.BufferLength = wirelen;
    msg.MemorySize = 0;
}

static void st_size(void *a) { (void)a; cur->BufferSize(&msg, (unsigned char *)&wrap, fmt); }
static void st_marshall(void *a) { (void)a; cur->Marshall(&msg, (unsigned char *)&wrap, fmt); }
static void st_memsize(void *a) { (void)a; memsize = cur->MemorySize(&msg, fmt); }
static void st_unmarshall(void *a) { (void)a; cur->Unmarshall(&msg, &mem, fmt, must_alloc); }
static void st_free(void *a) { (void)a; cur->Free(&msg, mem, fmt); }

static int stage(const char *name, void (*fn)(void *))
{
    unsigned long st = ndr_try(fn, NULL);
    if (!st) return 1;
    say(name); say(": raised "); sayx(st); say("\n");
    return 0;
}

/* One round trip; returns the report length. */
int ndr_run(const struct ndr_impl *impl, int is_client, int fmust_alloc, int n, unsigned nullmask,
            int elems_null, char *out, int cap)
{
    int i;
    rep = out; repcap = cap; replen = 0; out[0] = 0;
    cur = impl; must_alloc = (unsigned char)fmust_alloc;
    nblk = nfree = nbadfree = 0; mem = NULL; wire = NULL; wirelen = 0;
    build_format();
    build_input(n, nullmask, elems_null);

    reset_msg(is_client);
    if (!stage("BufferSize", st_size)) goto out;
    wirelen = msg.BufferLength;
    say("size "); sayx(wirelen); say("\n");
    wire = malloc(wirelen + 64);
    memset(wire, 0xee, wirelen + 64);
    rewind_msg();
    if (!stage("Marshall", st_marshall)) goto out;
    say("marshalled "); sayx(msg.Buffer - wire); say(":");
    for (i = 0; i < (int)(msg.Buffer - wire) && i < (int)wirelen + 64; i++) { say(i % 4 ? "" : " "); sayx(wire[i] >> 4); sayx(wire[i] & 15); }
    say("\n");

    rewind_msg();
    if (!stage("MemorySize", st_memsize)) goto out;
    say("memsize "); sayx(memsize); say(" consumed "); sayx(msg.Buffer - wire); say("\n");

    rewind_msg();
    /* A client stub passes fMustAlloc=0 only for [out] memory it already has. */
    if (is_client && !must_alloc) { mem = ndr_alloc(sizeof(WRAP)); memset(mem, 0, sizeof(WRAP)); }
    if (!stage("Unmarshall", st_unmarshall)) goto out;
    say("unmarshalled consumed "); sayx(msg.Buffer - wire); say(" mem "); saywhere(mem, sizeof(WRAP)); say("\n");
    if (readable(mem, sizeof(WRAP))) {
        WRAP *w = (WRAP *)mem;
        say(" Entries "); sayx(w->Entries); say(" Elems "); saywhere(w->Elems, sizeof(ELEM) * w->Entries); say("\n");
        if (w->Entries <= MAXN && readable(w->Elems, sizeof(ELEM) * w->Entries)) {
            for (i = 0; i < (int)w->Entries; i++) {
                ELEM *e = &w->Elems[i];
                say(" ["); sayx(i); say("] tag "); sayx(e->tag);
                say(" p1 "); saywhere(e->p1, 4); if (readable(e->p1, 4)) { say("="); sayx(*e->p1); }
                say(" p2 "); saywhere(e->p2, 4); if (readable(e->p2, 4)) { say("="); sayx(*e->p2); }
                say("\n");
            }
        }
    }
    if (!stage("Free", st_free)) goto out;
    say("freed "); sayx(nfree); say(" bad "); sayx(nbadfree); say(" of "); sayx(nblk); say("\n");
out:
    for (i = 0; i < nblk; i++) if (!blk[i].freed) free(blk[i].p);
    free(wire);
    return replen;
}
