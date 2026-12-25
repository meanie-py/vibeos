/* modrun probe: itss (dll/win32/itss -> itss-rust), shipping Rust against the pre-flip C.
 *
 * Staged twice: as itss_c.exe it loads itss_c.dll (the C oracle) from its directory, as
 * itss_probe.exe the system itss.dll. itss is COM-only, so every object comes from that one
 * module's own DllGetClassObject (GetProcAddress, no registry), and only values are printed,
 * so the two runs diff byte for byte. The CHM is Wine's test fixture (winetests/itss/data.chm),
 * staged beside the probe.
 *
 * Aimed at what the port changed by hand and Wine's suite grades thinly:
 *  - lzx.c's bitstream/Huffman macros, re-expressed as a macro generator over the caller's
 *    locals: every stream of the CHM is read whole and hashed (FNV-1a), so one wrong bit in
 *    the LZX decoder changes a hash;
 *  - storage.rs's STREAM_SEEK_SET/CUR/END match arms (profile_derive flagged the bare enum
 *    names) and short reads after seeks;
 *  - moniker.rs's ITSS_StgOpenStorage call, whose snbExclude/reserved the translation had
 *    swapped: @MSITStore: display-name parsing and BindToStorage;
 *  - protocol.rs's ParseUrl PARSE_CANONICALIZE / PARSE_SECURITY_URL arms, and the 0x80041001
 *    (INET_E_DEFAULT_ACTION-style) return. */
#define COBJMACROS
#include <windows.h>
#include <objbase.h>
#include <urlmon.h>
#include <stdio.h>

static const CLSID CLSID_ITStorage = {0x5d02926a, 0x212e, 0x11d0, {0x9d, 0xf9, 0x00, 0xa0, 0xc9, 0x22, 0xe6, 0xec}};
static const CLSID CLSID_MSITStore = {0x9d148290, 0xb9c8, 0x11d0, {0xa4, 0xcc, 0x00, 0x00, 0xf8, 0x01, 0x49, 0xf6}};
static const CLSID CLSID_ITSProtocol = {0x9d148291, 0xb9c8, 0x11d0, {0xa4, 0xcc, 0x00, 0x00, 0xf8, 0x01, 0x49, 0xf6}};
static const IID IID_IITStorage = {0x88cc31de, 0x27ab, 0x11d0, {0x9d, 0xf9, 0x00, 0xa0, 0xc9, 0x22, 0xe6, 0xec}};

/* IITStorage, as wine/itss.h (generated from itss.idl) lays it out: only the slots used. */
typedef struct IITStorage IITStorage;
typedef struct
{
    HRESULT(STDMETHODCALLTYPE *QueryInterface)(IITStorage *, REFIID, void **);
    ULONG(STDMETHODCALLTYPE *AddRef)(IITStorage *);
    ULONG(STDMETHODCALLTYPE *Release)(IITStorage *);
    void *StgCreateDocfile;
    void *StgCreateDocfileOnILockBytes;
    HRESULT(STDMETHODCALLTYPE *StgIsStorageFile)(IITStorage *, const WCHAR *);
    void *StgIsStorageILockBytes;
    HRESULT(STDMETHODCALLTYPE *StgOpenStorage)(IITStorage *, const WCHAR *, IStorage *, DWORD,
                                               SNB, DWORD, IStorage **);
} IITStorageVtbl;
struct IITStorage
{
    const IITStorageVtbl *lpVtbl;
};

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
static HMODULE dll;
static GETCLASS get_class;
static WCHAR chm[MAX_PATH], chm_dir[MAX_PATH];

static HRESULT create(REFCLSID clsid, REFIID iid, void **out)
{
    IClassFactory *cf = NULL;
    HRESULT hr = get_class(clsid, &IID_IClassFactory, (void **)&cf);
    *out = NULL;
    if (FAILED(hr))
        return hr;
    hr = IClassFactory_CreateInstance(cf, NULL, iid, out);
    IClassFactory_Release(cf);
    return hr;
}

static void put_w(const WCHAR *s)
{
    putchar('\'');
    for (; s && *s; s++)
        if (*s >= 0x20 && *s < 0x7f && *s != '\\' && *s != '\'')
            putchar((char)*s);
        else
            printf("\\u%04x", *s);
    putchar('\'');
}

/* Print a path with the CHM's directory folded to <dir>: the two variants run from one dir,
 * but the live CD and an install disagree on its drive. */
static void put_path(const WCHAR *s)
{
    size_t n = lstrlenW(chm_dir);
    if (s && !wcsncmp(s, chm_dir, n))
    {
        printf("<dir>");
        put_w(s + n);
    }
    else
        put_w(s);
}

/* FNV-1a over a whole stream; returns bytes read. */
static ULONG hash_stream(IStream *s, DWORD *hash)
{
    BYTE buf[777]; /* odd size: reads straddle LZX block/frame boundaries */
    ULONG got, total = 0, i;
    DWORD h = 2166136261u;
    HRESULT hr;
    do
    {
        got = 0;
        hr = IStream_Read(s, buf, sizeof(buf), &got);
        for (i = 0; i < got; i++)
            h = (h ^ buf[i]) * 16777619u;
        total += got;
    } while (SUCCEEDED(hr) && got);
    *hash = h;
    return total;
}

static void seeks(IStream *s, ULONG size)
{
    static const struct { DWORD origin; LONG off; } t[] = {
        {STREAM_SEEK_SET, 0}, {STREAM_SEEK_SET, 5}, {STREAM_SEEK_CUR, 3}, {STREAM_SEEK_CUR, -2},
        {STREAM_SEEK_END, 0}, {STREAM_SEEK_END, -4}, {STREAM_SEEK_SET, -1}, {7, 0},
    };
    unsigned i;
    for (i = 0; i < sizeof(t) / sizeof(t[0]); i++)
    {
        LARGE_INTEGER mv;
        ULARGE_INTEGER pos;
        BYTE b[4] = {0};
        ULONG got = 0;
        HRESULT hr;
        mv.QuadPart = t[i].off;
        pos.QuadPart = 0xdead;
        hr = IStream_Seek(s, mv, t[i].origin, &pos);
        printf("      seek %lu,%ld %08lx pos %lu", t[i].origin, t[i].off, hr, (ULONG)pos.QuadPart);
        if (SUCCEEDED(hr))
        {
            hr = IStream_Read(s, b, sizeof(b), &got);
            printf(" read %08lx %lu %02x%02x%02x%02x", hr, got, b[0], b[1], b[2], b[3]);
        }
        printf("\n");
    }
}

static void walk(IStorage *stg, int depth, int *streams)
{
    IEnumSTATSTG *e = NULL;
    STATSTG st;
    ULONG n;
    HRESULT hr = IStorage_EnumElements(stg, 0, NULL, 0, &e);
    if (FAILED(hr))
    {
        printf("%*senum %08lx\n", depth * 2, "", hr);
        return;
    }
    while (IEnumSTATSTG_Next(e, 1, &st, &n) == S_OK && n == 1)
    {
        printf("%*s%s ", depth * 2 + 2, "", st.type == STGTY_STORAGE ? "dir" : "file");
        put_w(st.pwcsName);
        printf(" size %lu\n", (ULONG)st.cbSize.QuadPart);
        if (st.type == STGTY_STORAGE)
        {
            IStorage *sub = NULL;
            hr = IStorage_OpenStorage(stg, st.pwcsName, NULL, STGM_READ | STGM_SHARE_EXCLUSIVE,
                                      NULL, 0, &sub);
            printf("%*sopen dir %08lx\n", depth * 2 + 4, "", hr);
            if (sub)
            {
                walk(sub, depth + 2, streams);
                IStorage_Release(sub);
            }
        }
        else
        {
            IStream *s = NULL;
            hr = IStorage_OpenStream(stg, st.pwcsName, NULL, STGM_READ | STGM_SHARE_EXCLUSIVE, 0,
                                     &s);
            if (s)
            {
                DWORD h;
                ULONG got = hash_stream(s, &h);
                STATSTG ss;
                printf("%*sread %lu fnv %08lx", depth * 2 + 4, "", got, h);
                if (SUCCEEDED(IStream_Stat(s, &ss, STATFLAG_NONAME)))
                    printf(" stat %lu", (ULONG)ss.cbSize.QuadPart);
                printf("\n");
                if ((*streams)++ < 3)
                    seeks(s, got);
                IStream_Release(s);
            }
            else
                printf("%*sopen %08lx\n", depth * 2 + 4, "", hr);
        }
        CoTaskMemFree(st.pwcsName);
    }
    IEnumSTATSTG_Release(e);
}

static void storage(void)
{
    IITStorage *its = NULL;
    IStorage *stg = NULL;
    IStream *s = NULL;
    WCHAR sys[MAX_PATH];
    int streams = 0;
    HRESULT hr = create(&CLSID_ITStorage, &IID_IITStorage, (void **)&its);
    printf("itstorage %08lx\n", hr);
    if (!its)
        return;
    GetSystemDirectoryW(sys, MAX_PATH);
    lstrcatW(sys, L"\\notepad.exe");
    printf("isstorage chm %08lx\n", its->lpVtbl->StgIsStorageFile(its, chm));
    printf("isstorage exe %08lx\n", its->lpVtbl->StgIsStorageFile(its, sys));
    hr = its->lpVtbl->StgOpenStorage(its, L"no-such.chm", NULL, STGM_READ | STGM_SHARE_DENY_WRITE,
                                     NULL, 0, &stg);
    printf("open missing %08lx %d\n", hr, stg != NULL);
    hr = its->lpVtbl->StgOpenStorage(its, chm, NULL, STGM_READ | STGM_SHARE_DENY_WRITE, NULL, 0,
                                     &stg);
    printf("open chm %08lx\n", hr);
    if (stg)
    {
        walk(stg, 0, &streams);
        hr = IStorage_OpenStream(stg, L"no-such-stream", NULL, STGM_READ | STGM_SHARE_EXCLUSIVE, 0,
                                 &s);
        printf("open missing stream %08lx\n", hr);
        {
            /* A real out-pointer: itss writes *ppstg unconditionally, as Windows does (a NULL
             * here crashed the C and the Rust alike). */
            IStorage *sub = (IStorage *)0xdead;
            hr = IStorage_OpenStorage(stg, L"no-such-dir", NULL,
                                      STGM_READ | STGM_SHARE_EXCLUSIVE, NULL, 0, &sub);
            printf("open missing dir %08lx out %s\n", hr,
                   !sub ? "null" : sub == (IStorage *)0xdead ? "untouched" : "set");
            if (SUCCEEDED(hr) && sub)
                IStorage_Release(sub);
        }
        IStorage_Release(stg);
    }
    its->lpVtbl->Release(its);
}

static void moniker(const WCHAR *url)
{
    IParseDisplayName *pdn = NULL;
    IMoniker *mon = NULL;
    IBindCtx *bc = NULL;
    IStream *s = NULL;
    ULONG eaten = 0;
    HRESULT hr = create(&CLSID_MSITStore, &IID_IParseDisplayName, (void **)&pdn);
    printf("moniker ");
    put_path(url);
    printf(" create %08lx\n", hr);
    if (!pdn)
        return;
    CreateBindCtx(0, &bc);
    hr = IParseDisplayName_ParseDisplayName(pdn, bc, (WCHAR *)url, &eaten, &mon);
    printf("  parse %08lx eaten %lu\n", hr, eaten);
    if (mon)
    {
        WCHAR *name = NULL;
        DWORD sys = 0xdead, h;
        if (SUCCEEDED(IMoniker_GetDisplayName(mon, bc, NULL, &name)))
        {
            printf("  name ");
            put_path(name);
            printf("\n");
            CoTaskMemFree(name);
        }
        IMoniker_IsSystemMoniker(mon, &sys);
        printf("  sysmoniker %lu\n", sys);
        hr = IMoniker_BindToStorage(mon, bc, NULL, &IID_IStream, (void **)&s);
        printf("  bindtostorage %08lx\n", hr);
        if (s)
        {
            ULONG got = hash_stream(s, &h);
            printf("  read %lu fnv %08lx\n", got, h);
            IStream_Release(s);
        }
        IMoniker_Release(mon);
    }
    IBindCtx_Release(bc);
    IParseDisplayName_Release(pdn);
}

static void protocol_info(void)
{
    static const PARSEACTION acts[] = {PARSE_CANONICALIZE, PARSE_SECURITY_URL, PARSE_DOMAIN,
                                       PARSE_ROOTDOCUMENT, PARSE_ENCODE};
    static const WCHAR *urls[] = {L"its:data.chm::/index.html", L"ms-its:x.chm::/a/../b.htm",
                                  L"mk:@MSITStore:x.chm::/c d.htm", L"http://example/"};
    IInternetProtocolInfo *info = NULL;
    HRESULT hr = create(&CLSID_ITSProtocol, &IID_IInternetProtocolInfo, (void **)&info);
    unsigned u, a;
    printf("protocolinfo %08lx\n", hr);
    if (!info)
        return;
    for (u = 0; u < sizeof(urls) / sizeof(urls[0]); u++)
        for (a = 0; a < sizeof(acts) / sizeof(acts[0]); a++)
        {
            WCHAR out[256];
            DWORD len = 0xdead;
            out[0] = 0;
            hr = IInternetProtocolInfo_ParseUrl(info, urls[u], acts[a], 0, out, 256, &len, 0);
            printf("  parse %u ", (unsigned)acts[a]);
            put_w(urls[u]);
            printf(" %08lx len %lu out ", hr, len);
            put_w(SUCCEEDED(hr) ? out : L"");
            printf("\n");
        }
    {
        WCHAR out[256];
        DWORD len = 0xdead;
        out[0] = 0;
        hr = IInternetProtocolInfo_CombineUrl(info, L"its:x.chm::/dir/a.htm", L"b.htm", 0, out,
                                              256, &len, 0);
        printf("  combine %08lx len %lu out ", hr, len);
        put_w(SUCCEEDED(hr) ? out : L"");
        printf("\n");
    }
    IInternetProtocolInfo_Release(info);
}

int main(void)
{
    WCHAR self[MAX_PATH], url[MAX_PATH + 64];
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH);
    WCHAR *slash;

    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        lstrcpyW(self + len - 4, L".dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"itss.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    get_class = (GETCLASS)GetProcAddress(dll, "DllGetClassObject");
    CoInitialize(NULL);
    lstrcpyW(chm_dir, self);
    slash = wcsrchr(chm_dir, L'\\');
    if (slash)
        slash[1] = 0;
    lstrcpyW(chm, chm_dir);
    lstrcatW(chm, L"itss_data.chm");

    storage();
    /* moniker.c's ParseDisplayName takes `@MSITStore:<file>::<path>` only: every other
     * spelling is MK_E_SYNTAX before ITSS_StgOpenStorage is reached (kept as one case). */
    lstrcpyW(url, L"@MSITStore:");
    lstrcatW(url, chm);
    lstrcatW(url, L"::/blank.html");
    moniker(url);
    lstrcpyW(url, L"@msitstore:");
    lstrcatW(url, chm);
    lstrcatW(url, L"::/no-such.html");
    moniker(url);
    moniker(L"@MSITStore:no-such.chm::/x.htm");
    moniker(L"@MSITStore:no-separator.chm");
    lstrcpyW(url, L"ms-its:");
    lstrcatW(url, chm);
    lstrcatW(url, L"::/blank.html");
    moniker(url);
    protocol_info();

    CoUninitialize();
    printf("probe done\n");
    return 0;
}
