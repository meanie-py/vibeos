/* modrun probe: rpcrt4's NDR engine and string/UUID helpers, shipping Rust against the
 * pre-flip C.
 *
 * Staged twice: as rpcrt4_c.exe it loads rpcrt4_c.dll (the C oracle) from its directory, as
 * rpcrt4_probe.exe the system rpcrt4.dll. Every entry point is resolved with GetProcAddress
 * from that one module, so neither run touches the other's code. Values only (wire bytes,
 * lengths, return codes, raised exception codes), so the runs diff byte for byte.
 *
 * Why this exists: the port's first boot found NDR_RANGE / NDR_SMFARRAY_FORMAT /
 * NDR_LGFARRAY_FORMAT / NDR_CSTRUCT_FORMAT laid out without their pshpack1 (range checks read
 * garbage bounds), and C `case FC_PAD: break;` turned into an exit from the whole format walk
 * in ComplexStruct(Memory)Size. Smoke reaches those only through whatever IDL the boot happens
 * to use; this drives each format type directly with hand-built stub messages (format strings
 * from Wine's ndr_marshall test), including the out-of-range raise.
 *
 * Each case runs on its own thread under a vectored handler, so an NDR raise prints its code
 * and ends the case instead of the probe. */
#include <windows.h>
#include <rpc.h>
#include <rpcndr.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static HMODULE dll;
#define FN(n) static __typeof__(&n) p_##n
FN(NdrClientInitializeNew);
FN(NdrSimpleTypeMarshall);
FN(NdrSimpleTypeUnmarshall);
FN(NdrConformantArrayBufferSize);
FN(NdrConformantArrayMarshall);
FN(NdrConformantArrayMemorySize);
FN(NdrConformantArrayUnmarshall);
FN(NdrConformantStringBufferSize);
FN(NdrConformantStringMarshall);
FN(NdrConformantStringMemorySize);
FN(NdrConformantStringUnmarshall);
FN(NdrComplexStructBufferSize);
FN(NdrComplexStructMarshall);
FN(NdrComplexStructMemorySize);
FN(NdrComplexStructUnmarshall);
FN(NdrConformantStructBufferSize);
FN(NdrConformantStructMarshall);
FN(NdrConformantStructMemorySize);
FN(NdrConformantStructUnmarshall);
FN(NdrFixedArrayBufferSize);
FN(NdrFixedArrayMarshall);
FN(NdrFixedArrayMemorySize);
FN(NdrFixedArrayUnmarshall);
FN(NdrRangeUnmarshall);
FN(NdrMapCommAndFaultStatus);
FN(UuidFromStringA);
FN(UuidToStringA);
FN(UuidCompare);
FN(UuidHash);
FN(UuidIsNil);
FN(RpcStringFreeA);
FN(RpcStringBindingComposeA);
FN(RpcStringBindingParseA);
FN(DceErrorInqTextA);

static void *__RPC_USER my_alloc(size_t n) { return malloc(n); }
static void __RPC_USER my_free(void *p) { free(p); }

static MIDL_STUB_DESC stub_desc = {
    NULL, my_alloc, my_free, {0}, 0, 0, 0, 0,
    NULL,      /* format types, per case */
    1,         /* -error bounds_check */
    0x20000,   /* NDR version */
    0, 0x50100a4, 0, NULL, 0, 1, 0, 0, 0,
};

static RPC_MESSAGE rpc_msg;
static MIDL_STUB_MESSAGE stub_msg;

static void init(const unsigned char *fmt)
{
    memset(&rpc_msg, 0, sizeof(rpc_msg));
    memset(&stub_msg, 0, sizeof(stub_msg));
    stub_desc.pFormatTypes = fmt;
    p_NdrClientInitializeNew(&rpc_msg, &stub_msg, &stub_desc, 0);
}

/* Size, allocate, and point every buffer field at the start. */
static void alloc_buffer(void)
{
    printf("  buflen %lu\n", (unsigned long)stub_msg.BufferLength);
    rpc_msg.BufferLength = stub_msg.BufferLength;
    stub_msg.RpcMsg->Buffer = stub_msg.BufferStart = stub_msg.Buffer = calloc(1, stub_msg.BufferLength + 16);
    stub_msg.BufferEnd = stub_msg.BufferStart + stub_msg.BufferLength;
}

static void dump_wire(void)
{
    unsigned long n = (unsigned long)(stub_msg.Buffer - stub_msg.BufferStart);
    printf("  wire %lu:", n);
    for (unsigned long i = 0; i < n; i++)
        printf("%s%02x", i % 32 ? "" : "\n   ", stub_msg.BufferStart[i]);
    printf("\n");
}

/* Back to the start of the buffer as the server side. */
static void rewind_server(void)
{
    stub_msg.IsClient = 0;
    stub_msg.Buffer = stub_msg.BufferStart;
}

static void finish(void)
{
    free(stub_msg.BufferStart);
}

/* ---- cases ---- */

static void case_simple(void)
{
    static const struct { const char *name; unsigned char fc; unsigned size; } t[] = {
        {"char", 0x02, 1}, {"short", 0x06, 2}, {"long", 0x08, 4}, {"hyper", 0x0b, 8},
        {"double", 0x0c, 8}, {"enum16", 0x0d, 4}, {"enum32", 0x0e, 4},
    };
    for (unsigned i = 0; i < sizeof(t) / sizeof(t[0]); i++)
    {
        unsigned char src[8] = {0x81, 0x42, 0x33, 0x14, 0x05, 0x76, 0x67, 0x48}, dst[8] = {0};
        if (t[i].fc == 0x0d) memcpy(src, "\x07\x00\x00\x00", 4);
        init(NULL);
        stub_msg.BufferLength = 16;
        alloc_buffer();
        stub_msg.Buffer = stub_msg.BufferStart + 1; /* misaligned on purpose: alignment is part of the contract */
        p_NdrSimpleTypeMarshall(&stub_msg, src, t[i].fc);
        printf(" %s", t[i].name);
        dump_wire();
        stub_msg.Buffer = stub_msg.BufferStart + 1;
        p_NdrSimpleTypeUnmarshall(&stub_msg, dst, t[i].fc);
        printf("  roundtrip %s consumed %d\n", memcmp(src, dst, t[i].size) ? "DIFF" : "same",
               (int)(stub_msg.Buffer - stub_msg.BufferStart));
        finish();
    }
}

static void case_carray(void)
{
    static const unsigned char fmt[] = {
        0x1b, 0x0, NdrFcShort(0x1), 0x40, 0x0, NdrFcShort(0x10), 0x1, 0x5b,
    };
    unsigned char src[20], *mem = NULL;
    for (unsigned i = 0; i < sizeof(src); i++) src[i] = i * i;
    init(fmt);
    stub_msg.BufferLength = 0;
    p_NdrConformantArrayBufferSize(&stub_msg, src, fmt);
    alloc_buffer();
    printf(" marshall ret %p\n", (void *)p_NdrConformantArrayMarshall(&stub_msg, src, fmt));
    dump_wire();
    rewind_server();
    printf(" memsize %lu\n", (unsigned long)p_NdrConformantArrayMemorySize(&stub_msg, fmt));
    rewind_server();
    p_NdrConformantArrayUnmarshall(&stub_msg, &mem, fmt, 1);
    printf(" roundtrip %s\n", mem && !memcmp(mem, src, 16) ? "same" : "DIFF");
    if (mem && mem != stub_msg.BufferStart + 4) my_free(mem);
    finish();
}

static void case_cstring(void)
{
    static const unsigned char fmt_a[] = {0x22, 0x5c};
    static const unsigned char fmt_w[] = {0x25, 0x5c};
    const unsigned char *a = (const unsigned char *)"hello, ndr";
    const WCHAR w[] = L"wide \x263a string";
    unsigned char *mem;

    init(fmt_a);
    stub_msg.BufferLength = 0;
    p_NdrConformantStringBufferSize(&stub_msg, (unsigned char *)a, fmt_a);
    alloc_buffer();
    p_NdrConformantStringMarshall(&stub_msg, (unsigned char *)a, fmt_a);
    printf(" ansi");
    dump_wire();
    rewind_server();
    printf("  memsize %lu\n", (unsigned long)p_NdrConformantStringMemorySize(&stub_msg, fmt_a));
    rewind_server();
    mem = NULL;
    p_NdrConformantStringUnmarshall(&stub_msg, &mem, fmt_a, 1);
    printf("  roundtrip %s\n", mem && !strcmp((char *)mem, (const char *)a) ? "same" : "DIFF");
    finish();

    init(fmt_w);
    stub_msg.BufferLength = 0;
    p_NdrConformantStringBufferSize(&stub_msg, (unsigned char *)w, fmt_w);
    alloc_buffer();
    p_NdrConformantStringMarshall(&stub_msg, (unsigned char *)w, fmt_w);
    printf(" wide");
    dump_wire();
    rewind_server();
    printf("  memsize %lu\n", (unsigned long)p_NdrConformantStringMemorySize(&stub_msg, fmt_w));
    rewind_server();
    mem = NULL;
    p_NdrConformantStringUnmarshall(&stub_msg, &mem, fmt_w, 1);
    printf("  roundtrip %s\n", mem && !lstrcmpW((WCHAR *)mem, w) ? "same" : "DIFF");
    finish();
}

struct conf_complex { int enum16; unsigned int size; unsigned int array[1]; };

/* FC_BOGUS_STRUCT with an FC_PAD in its layout: the walk ComplexStruct(Memory)Size used to
 * leave at the pad. */
static void case_bogus_struct(void)
{
    static const unsigned char fmt[] = {
        NdrFcShort(0x0),
        0x1b, 0x3, NdrFcShort(0x4), 0x8, 0x0, NdrFcShort(0xfffc), 0x08, 0x5b,
        0x1a, 0x3, NdrFcShort(0x8), NdrFcShort(0xfff2), NdrFcShort(0x0), 0x0d, 0x08, 0x5c, 0x5b,
    };
    struct conf_complex *src = calloc(1, FIELD_OFFSET(struct conf_complex, array[20])), *mem = NULL;
    src->enum16 = 3;
    src->size = 20;
    for (unsigned i = 0; i < 20; i++) src->array[i] = 0x100 + i;
    init(fmt);
    stub_msg.BufferLength = 0;
    p_NdrComplexStructBufferSize(&stub_msg, (unsigned char *)src, &fmt[12]);
    alloc_buffer();
    printf(" marshall ret %p\n", (void *)p_NdrComplexStructMarshall(&stub_msg, (unsigned char *)src, &fmt[12]));
    dump_wire();
    rewind_server();
    printf(" memsize %lu\n", (unsigned long)p_NdrComplexStructMemorySize(&stub_msg, &fmt[12]));
    rewind_server();
    p_NdrComplexStructUnmarshall(&stub_msg, (unsigned char **)&mem, &fmt[12], 0);
    if (mem)
    {
        printf(" unmarshalled enum16 %d size %u array[0] %x array[19] %x\n", mem->enum16, mem->size,
               mem->array[0], mem->array[19]);
        my_free(mem);
    }
    free(src);
    finish();
}

/* FC_CSTRUCT (NDR_CSTRUCT_FORMAT, pshpack1) carrying a conformant array sized by its first
 * field. */
static void case_cstruct(void)
{
    static const unsigned char fmt[] = {
        0x17, 0x3, NdrFcShort(0x4), NdrFcShort(0x4), 0x08, 0x5b,
        0x1b, 0x3, NdrFcShort(0x4), 0x08, 0x0, NdrFcShort(0xfffc), 0x08, 0x5b,
    };
    struct { unsigned int n; unsigned int a[6]; } src = {6, {1, 1, 2, 3, 5, 8}};
    unsigned char *mem = NULL;
    init(fmt);
    stub_msg.BufferLength = 0;
    p_NdrConformantStructBufferSize(&stub_msg, (unsigned char *)&src, fmt);
    alloc_buffer();
    p_NdrConformantStructMarshall(&stub_msg, (unsigned char *)&src, fmt);
    dump_wire();
    rewind_server();
    printf(" memsize %lu\n", (unsigned long)p_NdrConformantStructMemorySize(&stub_msg, fmt));
    rewind_server();
    p_NdrConformantStructUnmarshall(&stub_msg, &mem, fmt, 1);
    printf(" roundtrip %s\n", mem && !memcmp(mem, &src, sizeof(src)) ? "same" : "DIFF");
    if (mem) my_free(mem);
    finish();
}

/* FC_SMFARRAY (16-bit size) and FC_LGFARRAY (32-bit size): both pshpack1 headers. */
static void fixed_array(const char *name, const unsigned char *fmt, unsigned size)
{
    unsigned char *src = malloc(size), *mem = NULL;
    for (unsigned i = 0; i < size; i++) src[i] = (unsigned char)(i * 7 + 1);
    init(fmt);
    stub_msg.BufferLength = 0;
    p_NdrFixedArrayBufferSize(&stub_msg, src, fmt);
    printf(" %s", name);
    alloc_buffer();
    p_NdrFixedArrayMarshall(&stub_msg, src, fmt);
    printf("  marshalled %d\n", (int)(stub_msg.Buffer - stub_msg.BufferStart));
    rewind_server();
    printf("  memsize %lu\n", (unsigned long)p_NdrFixedArrayMemorySize(&stub_msg, fmt));
    rewind_server();
    p_NdrFixedArrayUnmarshall(&stub_msg, &mem, fmt, 1);
    printf("  roundtrip %s\n", mem && !memcmp(mem, src, size) ? "same" : "DIFF");
    if (mem && (mem < stub_msg.BufferStart || mem >= stub_msg.BufferEnd)) my_free(mem);
    free(src);
    finish();
}

static void case_fixed_arrays(void)
{
    static const unsigned char sm[] = {0x1d, 0x0, NdrFcShort(24), 0x01, 0x5b};
    static const unsigned char lg[] = {0x1e, 0x0, NdrFcLong(70000), 0x01, 0x5b};
    fixed_array("smfarray", sm, 24);
    fixed_array("lgfarray", lg, 70000);
}

/* FC_RANGE (NDR_RANGE, pshpack1): long in [10, 100]. Out of range must raise
 * RPC_X_INVALID_BOUND; with the unpacked layout the bounds were garbage. */
static void range_one(LONG v)
{
    static const unsigned char fmt[] = {0xb7, 0x08, NdrFcLong(10), NdrFcLong(100)};
    LONG out = 0, *pout = &out;
    init(fmt);
    stub_msg.BufferLength = 8;
    alloc_buffer();
    memcpy(stub_msg.BufferStart, &v, 4);
    rewind_server();
    printf(" range %ld:", (long)v);
    fflush(stdout);
    p_NdrRangeUnmarshall(&stub_msg, (unsigned char **)&pout, fmt, 0);
    printf(" ok %ld\n", (long)out);
    finish();
}
static void case_range_in(void) { range_one(10); range_one(55); range_one(100); }
static void case_range_low(void) { range_one(9); }
static void case_range_high(void) { range_one(101); }
static void case_range_neg(void) { range_one(-1); }

static void case_uuid(void)
{
    UUID u, v;
    RPC_STATUS st;
    unsigned char *s = NULL;
    st = p_UuidFromStringA((unsigned char *)"6ba7b810-9dad-11d1-80b4-00c04fd430c8", &u);
    printf(" from %ld\n", st);
    st = p_UuidToStringA(&u, &s);
    printf(" to %ld %s\n", st, s ? (char *)s : "(null)");
    p_RpcStringFreeA(&s);
    printf(" bad %ld\n", p_UuidFromStringA((unsigned char *)"6ba7b810-9dad-11d1-80b4-00c04fd430cZ", &v));
    printf(" null-string %ld nil %d\n", p_UuidFromStringA(NULL, &v), p_UuidIsNil(&v, &st));
    st = p_UuidFromStringA((unsigned char *)"6ba7b811-9dad-11d1-80b4-00c04fd430c8", &v);
    printf(" compare %d %d %d\n", p_UuidCompare(&u, &v, &st), p_UuidCompare(&v, &u, &st), p_UuidCompare(&u, &u, &st));
    printf(" hash %u nilhash %u\n", p_UuidHash(&u, &st), p_UuidHash(NULL, &st));
}

static void case_binding(void)
{
    unsigned char *b = NULL, *obj, *prot, *addr, *ep, *opt;
    RPC_STATUS st = p_RpcStringBindingComposeA((unsigned char *)"12345678-1234-1234-1234-123456789abc",
                                               (unsigned char *)"ncacn_np", (unsigned char *)"server",
                                               (unsigned char *)"\\pipe\\x", (unsigned char *)"security=impersonation", &b);
    printf(" compose %ld %s\n", st, b ? (char *)b : "(null)");
    st = p_RpcStringBindingParseA(b, &obj, &prot, &addr, &ep, &opt);
    printf(" parse %ld [%s] [%s] [%s] [%s] [%s]\n", st, obj, prot, addr, ep, opt);
    p_RpcStringFreeA(&obj); p_RpcStringFreeA(&prot); p_RpcStringFreeA(&addr); p_RpcStringFreeA(&ep);
    p_RpcStringFreeA(&opt); p_RpcStringFreeA(&b);
    st = p_RpcStringBindingParseA((unsigned char *)"ncalrpc:[endpoint,opt=1]", &obj, &prot, &addr, &ep, &opt);
    printf(" parse2 %ld [%s] [%s] [%s] [%s] [%s]\n", st, obj, prot, addr, ep, opt);
    st = p_RpcStringBindingParseA((unsigned char *)"ncalrpc:[unterminated", &obj, &prot, &addr, &ep, &opt);
    printf(" parse-bad %ld\n", st);
}

static void case_status(void)
{
    static const RPC_STATUS codes[] = {
        RPC_S_OK, RPC_S_INVALID_BOUND, RPC_X_SS_HANDLES_MISMATCH, ERROR_INVALID_HANDLE,
        RPC_S_UNKNOWN_IF, RPC_S_CALL_FAILED_DNE, RPC_S_PROCNUM_OUT_OF_RANGE, STATUS_ACCESS_VIOLATION,
        0x1c00001a, 0x1c010003,
    };
    for (unsigned i = 0; i < sizeof(codes) / sizeof(codes[0]); i++)
    {
        ULONG comm = 0xdead, fault = 0xbeef;
        RPC_STATUS r = p_NdrMapCommAndFaultStatus(&stub_msg, &comm, &fault, codes[i]);
        unsigned char text[256] = {0};
        RPC_STATUS t = p_DceErrorInqTextA(codes[i], text);
        printf(" %08lx -> %ld comm %08lx fault %08lx text %ld '%s'\n", (unsigned long)codes[i], r,
               comm, fault, t, text);
    }
}

/* ---- harness ---- */

static volatile DWORD case_tid;

static LONG CALLBACK veh(EXCEPTION_POINTERS *e)
{
    if (GetCurrentThreadId() != case_tid)
        return EXCEPTION_CONTINUE_SEARCH;
    printf(" raised %08lx\n", (unsigned long)e->ExceptionRecord->ExceptionCode);
    fflush(stdout);
    ExitThread(1);
}

static DWORD WINAPI run_case(void *arg)
{
    case_tid = GetCurrentThreadId();
    ((void (*)(void))arg)();
    fflush(stdout);
    return 0;
}

static void run(const char *name, void (*fn)(void))
{
    printf("== %s\n", name);
    fflush(stdout);
    HANDLE h = CreateThread(NULL, 1 << 20, run_case, (void *)fn, 0, NULL);
    if (WaitForSingleObject(h, 60000) != WAIT_OBJECT_0)
        printf(" HANG\n");
    CloseHandle(h);
    fflush(stdout);
}

int main(void)
{
    WCHAR self[MAX_PATH];
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH);
    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        lstrcpyW(self + len - 4, L".dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"rpcrt4.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
#define LOAD(n) if (!(p_##n = (__typeof__(p_##n))GetProcAddress(dll, #n))) { printf("no %s\n", #n); return 1; }
    LOAD(NdrClientInitializeNew) LOAD(NdrSimpleTypeMarshall) LOAD(NdrSimpleTypeUnmarshall)
    LOAD(NdrConformantArrayBufferSize) LOAD(NdrConformantArrayMarshall)
    LOAD(NdrConformantArrayMemorySize) LOAD(NdrConformantArrayUnmarshall)
    LOAD(NdrConformantStringBufferSize) LOAD(NdrConformantStringMarshall)
    LOAD(NdrConformantStringMemorySize) LOAD(NdrConformantStringUnmarshall)
    LOAD(NdrComplexStructBufferSize) LOAD(NdrComplexStructMarshall)
    LOAD(NdrComplexStructMemorySize) LOAD(NdrComplexStructUnmarshall)
    LOAD(NdrConformantStructBufferSize) LOAD(NdrConformantStructMarshall)
    LOAD(NdrConformantStructMemorySize) LOAD(NdrConformantStructUnmarshall)
    LOAD(NdrFixedArrayBufferSize) LOAD(NdrFixedArrayMarshall)
    LOAD(NdrFixedArrayMemorySize) LOAD(NdrFixedArrayUnmarshall)
    LOAD(NdrRangeUnmarshall) LOAD(NdrMapCommAndFaultStatus)
    LOAD(UuidFromStringA) LOAD(UuidToStringA) LOAD(UuidCompare) LOAD(UuidHash) LOAD(UuidIsNil)
    LOAD(RpcStringFreeA) LOAD(RpcStringBindingComposeA) LOAD(RpcStringBindingParseA)
    LOAD(DceErrorInqTextA)
    AddVectoredExceptionHandler(1, veh);

    run("simple", case_simple);
    run("carray", case_carray);
    run("cstring", case_cstring);
    run("bogus_struct", case_bogus_struct);
    run("cstruct", case_cstruct);
    run("fixed_arrays", case_fixed_arrays);
    run("range_in", case_range_in);
    run("range_low", case_range_low);
    run("range_high", case_range_high);
    run("range_neg", case_range_neg);
    run("uuid", case_uuid);
    run("binding", case_binding);
    run("status", case_status);
    printf("probe done\n");
    return 0;
}
