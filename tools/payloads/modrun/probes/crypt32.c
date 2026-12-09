/* modrun probe: crypt32's ASN.1 codecs against hostile input, shipping Rust against the pre-flip C.
 *
 * Staged twice, as comctl32's probe: named crypt32_c.exe it loads crypt32_c.dll (the C oracle) from
 * its own directory, under any other name the system crypt32.dll (crypt32-rust).
 *
 * Every decoder and encoder in crypt32 runs under Wine's __TRY/__EXCEPT_PAGE_FAULT, so a buffer that
 * faults returns FALSE with STATUS_ACCESS_VIOLATION instead of killing the caller. The Rust port
 * once dropped all 97 of those handlers (they survived only behind DUMMY_PSEH's dead condition);
 * this drives the cases that need them: input that is unreadable outright, DER whose declared length
 * runs into a PAGE_NOACCESS page, and encoder structs whose pointers are unreadable. Plus valid and
 * merely malformed DER, which must fail the same way on both sides without faulting at all.
 * Prints values only (return, last error, sizes, encoded bytes), so the two runs diff byte for byte.
 *
 * The fault cases run only under the argument `faults`, and only against the Rust: the C oracle
 * is built DUMMY_PSEH (the tree's default for C, docs/engineering/dummy-pseh-verdict.md), so its
 * __TRY catches nothing and it dies on the first unreadable byte. The Rust is graded there against
 * what Wine's handlers return (FALSE, STATUS_ACCESS_VIOLATION); a missing handler is a run that
 * stops before "probe done". */
#include <windows.h>
#include <wincrypt.h>
#include <stdio.h>
#include <string.h>

#ifndef STATUS_ACCESS_VIOLATION
#define STATUS_ACCESS_VIOLATION ((DWORD)0xC0000005)
#endif

typedef BOOL(WINAPI *DECODE)(DWORD, LPCSTR, const BYTE *, DWORD, DWORD, PCRYPT_DECODE_PARA, void *, DWORD *);
typedef BOOL(WINAPI *ENCODE)(DWORD, LPCSTR, const void *, DWORD, PCRYPT_ENCODE_PARA, void *, DWORD *);
static DECODE pDecode;
static ENCODE pEncode;
static BYTE *page;    /* readable page, immediately followed by... */
static BYTE *noaccess; /* ...a PAGE_NOACCESS page */
static int faults;     /* run the cases that need __EXCEPT_PAGE_FAULT */

#define ENC (X509_ASN_ENCODING | PKCS_7_ASN_ENCODING)

static const char *type_name(LPCSTR t)
{
    static char buf[16];
    switch ((ULONG_PTR)t)
    {
    case (ULONG_PTR)X509_CERT: return "CERT";
    case (ULONG_PTR)X509_EXTENSIONS: return "EXTENSIONS";
    case (ULONG_PTR)X509_NAME: return "NAME";
    case (ULONG_PTR)X509_ALTERNATE_NAME: return "ALTERNATE_NAME";
    case (ULONG_PTR)X509_BASIC_CONSTRAINTS2: return "BASIC_CONSTRAINTS2";
    case (ULONG_PTR)PKCS_UTC_TIME: return "UTC_TIME";
    case (ULONG_PTR)X509_UNICODE_NAME_VALUE: return "UNICODE_NAME_VALUE";
    case (ULONG_PTR)X509_OCTET_STRING: return "OCTET_STRING";
    case (ULONG_PTR)X509_BITS: return "BITS";
    case (ULONG_PTR)X509_INTEGER: return "INTEGER";
    case (ULONG_PTR)X509_ENUMERATED: return "ENUMERATED";
    case (ULONG_PTR)X509_CHOICE_OF_TIME: return "CHOICE_OF_TIME";
    case (ULONG_PTR)X509_SEQUENCE_OF_ANY: return "SEQUENCE_OF_ANY";
    case (ULONG_PTR)PKCS_CONTENT_INFO: return "PKCS_CONTENT_INFO";
    case (ULONG_PTR)X509_AUTHORITY_KEY_ID2: return "AUTHORITY_KEY_ID2";
    }
    sprintf(buf, "#%lu", (unsigned long)(ULONG_PTR)t);
    return buf;
}

static void decode(const char *what, LPCSTR type, const BYTE *p, DWORD cb)
{
    DWORD size = 0;
    BOOL ret;
    SetLastError(0xdeadbeef);
    ret = pDecode(ENC, type, p, cb, 0, NULL, NULL, &size);
    printf("decode %-18s %-10s ret=%d err=%08lx", type_name(type), what, ret, GetLastError());
    if (ret)
    {
        /* Size first, then decode for real into a buffer of that size. */
        BYTE *out = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, size ? size : 1);
        DWORD got = size;
        SetLastError(0xdeadbeef);
        ret = pDecode(ENC, type, p, cb, 0, NULL, out, &got);
        printf(" size=%lu full=%d/%08lx", size, ret, ret ? 0 : GetLastError());
        HeapFree(GetProcessHeap(), 0, out);
    }
    printf("\n");
    fflush(stdout);
}

static void encode(const char *what, LPCSTR type, const void *info)
{
    BYTE out[256];
    DWORD size = sizeof(out), i;
    BOOL ret;
    SetLastError(0xdeadbeef);
    ret = pEncode(ENC, type, info, 0, NULL, out, &size);
    printf("encode %-18s %-10s ret=%d err=%08lx", type_name(type), what, ret, ret ? 0 : GetLastError());
    if (ret)
    {
        printf(" bytes=");
        for (i = 0; i < size && i < 48; i++)
            printf("%02x", out[i]);
    }
    printf("\n");
    fflush(stdout);
}

/* Copy `n` bytes to the very end of the readable page, so anything past them faults. */
static const BYTE *at_edge(const BYTE *src, DWORD n)
{
    BYTE *dst = noaccess - n;
    memcpy(dst, src, n);
    return dst;
}

static void decoders(void)
{
    static const LPCSTR types[] = { X509_CERT, X509_EXTENSIONS, X509_NAME, X509_ALTERNATE_NAME,
        X509_BASIC_CONSTRAINTS2, PKCS_UTC_TIME, X509_UNICODE_NAME_VALUE, X509_OCTET_STRING, X509_BITS,
        X509_INTEGER, X509_ENUMERATED, X509_CHOICE_OF_TIME, X509_SEQUENCE_OF_ANY, PKCS_CONTENT_INFO,
        X509_AUTHORITY_KEY_ID2 };
    /* Well-formed DER per type is not the point; a few are, for a baseline. */
    static const BYTE integer[] = { 0x02, 0x02, 0x01, 0x00 };
    static const BYTE enumerated[] = { 0x0a, 0x01, 0x05 };
    static const BYTE octets[] = { 0x04, 0x03, 'a', 'b', 'c' };
    static const BYTE utc[] = { 0x17, 0x0d, '0', '5', '0', '6', '0', '6', '1', '6', '1', '0', '0', '0', 'Z' };
    static const BYTE seq[] = { 0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x02 };
    static const BYTE bc2[] = { 0x30, 0x06, 0x01, 0x01, 0xff, 0x02, 0x01, 0x03 };
    /* Malformed but readable: lengths that exceed the buffer, a bad tag, indefinite length. */
    static const BYTE shortlen[] = { 0x30, 0x10, 0x02, 0x01 };
    static const BYTE badtag[] = { 0xff, 0x01, 0x00 };
    static const BYTE longform[] = { 0x30, 0x84, 0xff, 0xff, 0xff, 0xff };
    static const BYTE indefinite[] = { 0x30, 0x80, 0x00, 0x00 };
    /* Claims 0x1000 bytes of content right at the page edge: only the caller's cbEncoded says the
     * bytes are there, and reading them faults. */
    static const BYTE runaway[] = { 0x30, 0x82, 0x10, 0x00 };
    UINT i;

    decode("valid", X509_INTEGER, integer, sizeof(integer));
    decode("valid", X509_ENUMERATED, enumerated, sizeof(enumerated));
    decode("valid", X509_OCTET_STRING, octets, sizeof(octets));
    decode("valid", PKCS_UTC_TIME, utc, sizeof(utc));
    decode("valid", X509_SEQUENCE_OF_ANY, seq, sizeof(seq));
    decode("valid", X509_BASIC_CONSTRAINTS2, bc2, sizeof(bc2));

    for (i = 0; i < ARRAYSIZE(types); i++)
    {
        decode("shortlen", types[i], shortlen, sizeof(shortlen));
        decode("badtag", types[i], badtag, sizeof(badtag));
        decode("longform", types[i], longform, sizeof(longform));
        decode("indefinite", types[i], indefinite, sizeof(indefinite));
        /* Fault cases: these need the __EXCEPT_PAGE_FAULT handler. */
        if (!faults)
            continue;
        decode("noaccess", types[i], noaccess, 16);
        decode("runaway", types[i], at_edge(runaway, sizeof(runaway)), 0x1004);
    }
}

static void encoders(void)
{
    CRYPT_DATA_BLOB blob;
    CRYPT_INTEGER_BLOB ib;
    CRYPT_BIT_BLOB bits;
    CERT_NAME_VALUE nv;
    CERT_NAME_INFO name;
    FILETIME ft = { 0x3d4e0000, 0x01c56aef };
    static BYTE data[] = { 1, 2, 3, 4 };
    static WCHAR str[] = { 'h', 'i', 0 };

    blob.cbData = sizeof(data); blob.pbData = data;
    encode("valid", X509_OCTET_STRING, &blob);
    ib.cbData = sizeof(data); ib.pbData = data;
    encode("valid", X509_MULTI_BYTE_INTEGER, &ib);
    bits.cbData = sizeof(data); bits.pbData = data; bits.cUnusedBits = 0;
    encode("valid", X509_BITS, &bits);
    encode("valid", X509_CHOICE_OF_TIME, &ft);
    nv.dwValueType = CERT_RDN_UNICODE_STRING; nv.Value.cbData = 0; nv.Value.pbData = (BYTE *)str;
    encode("valid", X509_UNICODE_NAME_VALUE, &nv);
    if (!faults)
        return;

    blob.cbData = 64; blob.pbData = noaccess;
    encode("noaccess", X509_OCTET_STRING, &blob);
    encode("nullinfo", X509_INTEGER, noaccess);
    bits.pbData = noaccess; bits.cbData = 32;
    encode("noaccess", X509_BITS, &bits);
    encode("noaccess", X509_CHOICE_OF_TIME, noaccess);
    /* cbData 0 means NUL-terminated: lstrlenW of an unreadable string is 0 (it catches its own
     * fault, as on Windows), so this one encodes an empty BMPString and succeeds. */
    nv.Value.pbData = noaccess;
    encode("noaccess", X509_UNICODE_NAME_VALUE, &nv);

    name.cRDN = 4; name.rgRDN = (PCERT_RDN)noaccess;
    encode("noaccess", X509_NAME, &name);
    encode("noaccess", X509_EXTENSIONS, noaccess);
    encode("noaccess", X509_ALTERNATE_NAME, noaccess);
    encode("noaccess", X509_BASIC_CONSTRAINTS2, noaccess);
    encode("noaccess", PKCS_CONTENT_INFO, noaccess);
    encode("noaccess", X509_SEQUENCE_OF_ANY, noaccess);
}

int main(int argc, char **argv)
{
    WCHAR self[MAX_PATH], *slash;
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH), old;
    HMODULE dll;

    faults = argc > 1 && !strcmp(argv[1], "faults");

    /* crypt32_c.exe -> its sibling crypt32_c.dll (the C oracle); anything else -> the system
     * crypt32 (what ships). */
    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        slash = wcsrchr(self, L'\\');
        lstrcpyW(slash + 1, L"crypt32_c.dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"crypt32.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    pDecode = (DECODE)GetProcAddress(dll, "CryptDecodeObjectEx");
    pEncode = (ENCODE)GetProcAddress(dll, "CryptEncodeObjectEx");
    if (!pDecode || !pEncode)
    {
        printf("missing export\n");
        return 1;
    }

    page = VirtualAlloc(NULL, 2 * 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    noaccess = page + 4096;
    if (!page || !VirtualProtect(noaccess, 4096, PAGE_NOACCESS, &old))
    {
        printf("guard page setup failed %lu\n", GetLastError());
        return 1;
    }

    decoders();
    encoders();
    printf("probe done\n");
    fflush(stdout);
    return 0;
}
