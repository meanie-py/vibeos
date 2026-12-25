/* modrun probe: dmloader (dll/directx/wine/dmloader -> dmloader-rust) against its pre-flip C.
 *
 * Grades both class factories, the loader (GetObject from memory, a stream and a file, by
 * GUID, name, category and file name; SetObject, the alias/cache list and every lookup order
 * find_cache_object walks; CacheObject, ReleaseObject[ByUnknown], ClearCache, EnableCache,
 * EnumObject, SetSearchDirectory, ScanDirectory, LoadObjectFromFile), the three internal
 * streams (the loader's wrapper with IDirectMusicGetLoader, the memory stream, the file
 * stream: Read, Seek on every origin and out of range, Clone, the stubs), and the container
 * (header, GUID, version, category, UNFO name, embedded objects, references, unknown chunks,
 * NOLOADS, a long alias, the wrong form, a second Load, EnumObject, its descriptor).
 *
 * Most objects the loader creates are the probe's own ("fakes"), registered process-locally
 * with CoRegisterClassObject under CLSIDs the loader knows: their ParseDescriptor and Load
 * receive the loader's streams, so the probe can exercise those streams directly and see every
 * call the loader makes on an object. A fake is never freed -- it prints when its last
 * reference goes and answers later calls as a zombie -- so a C that calls a released object
 * stays defined behaviour and shows in the output. The variant's own container and loader
 * factories are registered too: the loader creates containers with CoCreateInstance, which
 * would otherwise reach the system dmloader.dll (the Rust) from the C variant.
 *
 * Only values are printed -- HRESULTs, counts, positions, flags, GUID Data1, names the probe
 * set -- never a pointer, path or time, so the outputs diff byte for byte. */
#include "dx_probe.h"
#include <objbase.h>
#include <dmusici.h>
#include <dmusicf.h>
#include <dmerror.h>

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);

static int invalid;

#define FOURCC_MODE mmioFOURCC('m', 'o', 'd', 'e')
#define FOURCC_JUNK mmioFOURCC('j', 'u', 'n', 'k')

/* What a fake does, from the 'mode' chunk of the RIFF it loads. */
#define M_LOADED 0x001    /* its descriptor says DMUS_OBJ_LOADED after Load */
#define M_LOADFALSE 0x002 /* Load answers S_FALSE */
#define M_LOADFAIL 0x004  /* Load answers E_FAIL */
#define M_TORTURE 0x008   /* Load exercises the stream it was given */
#define M_DESCFAIL 0x010  /* GetDescriptor fails once loaded */
#define M_PARSEFAIL 0x020 /* ParseDescriptor fails */
#define M_FILE 0x040      /* the torture adds the seeks only a file stream survives */
#define M_GETLOADER 0x080 /* Load asks the stream for its loader */
#define M_EVIL 0x100      /* invalid: seek before the start of a memory stream and read */

static const GUID G_A = {0x1a000001, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_X = {0x1a000002, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_S = {0x1a000003, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_E1 = {0x1a0000e1, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_E2 = {0x1a0000e2, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_N = {0x1a0000ee, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_B = {0x1a0000bb, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_C1 = {0x1a0000c1, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_C2 = {0x1a0000c2, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_FB = {0x1a0000fb, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_FC = {0x1a0000fc, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID G_BOGUS = {0x1a0000ff, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};

/* ---- printing ---- */

static const char *an(const WCHAR *w, int max)
{
    static char buf[4][80];
    static int k;
    char *b = buf[k++ & 3];
    int i;
    for (i = 0; i < max && i < 79 && w[i]; i++)
        b[i] = w[i] >= 0x20 && w[i] < 0x7f ? (char)w[i] : '?';
    b[i] = 0;
    return b;
}

static void pdesc(const char *tag, const DMUS_OBJECTDESC *d)
{
    DWORD v = d->dwValidData;
    printf("%s valid=%03lx", tag, (unsigned long)v);
    if (v & DMUS_OBJ_CLASS)
        printf(" class=%08lx", d->guidClass.Data1);
    if (v & DMUS_OBJ_OBJECT)
        printf(" object=%08lx", d->guidObject.Data1);
    if (v & DMUS_OBJ_NAME)
        printf(" name='%s'", an(d->wszName, DMUS_MAX_NAME));
    if (v & DMUS_OBJ_CATEGORY)
        printf(" cat='%s'", an(d->wszCategory, DMUS_MAX_CATEGORY));
    if (v & DMUS_OBJ_VERSION)
        printf(" ver=%lx.%lx", (unsigned long)d->vVersion.dwVersionMS,
               (unsigned long)d->vVersion.dwVersionLS);
    /* A full path holds the temp directory: only the relative names the probe chose. */
    if ((v & DMUS_OBJ_FILENAME) && !(v & DMUS_OBJ_FULLPATH))
        printf(" file='%s'", an(d->wszFileName, 64));
    if (v & DMUS_OBJ_MEMORY)
        printf(" memlen=%lu", (unsigned long)d->llMemLength);
    printf("\n");
}

static void desc_init(DMUS_OBJECTDESC *d, DWORD valid, const GUID *cls)
{
    memset(d, 0, sizeof(*d));
    d->dwSize = sizeof(*d);
    d->dwValidData = valid;
    if (cls)
        d->guidClass = *cls;
}

/* ---- the loaders the probe creates; GetLoader answers are printed as an index ---- */

static IDirectMusicLoader8 *loaders[8];
static int nloaders;

static int loader_index(IDirectMusicLoader *l)
{
    int i;
    for (i = 0; i < nloaders; i++)
        if ((void *)l == (void *)loaders[i])
            return i;
    return l ? 99 : -1;
}

/* ---- RIFF builder: every blob is kept alive for the whole run (the loader keeps the
 * pointers of memory descriptors and compares them later) ---- */

static BYTE rbuf[8192];
static DWORD rn;

struct blob
{
    BYTE *p;
    DWORD n;
};

static void put(const void *data, DWORD size)
{
    if (rn + size > sizeof(rbuf))
    {
        printf("riff overflow\n");
        ExitProcess(3);
    }
    memcpy(rbuf + rn, data, size);
    rn += size;
}

static DWORD open_list(FOURCC id, FOURCC type)
{
    DWORD at = rn, zero = 0;
    put(&id, 4);
    put(&zero, 4);
    put(&type, 4);
    return at;
}

static void close_list(DWORD at)
{
    DWORD size = rn - at - 8;
    memcpy(rbuf + at + 4, &size, 4);
}

static void chunk(FOURCC id, const void *data, DWORD size)
{
    static const BYTE pad;
    put(&id, 4);
    put(&size, 4);
    put(data, size);
    if (size & 1)
        put(&pad, 1);
}

static void wchunk(FOURCC id, const WCHAR *s)
{
    chunk(id, s, (lstrlenW(s) + 1) * sizeof(WCHAR));
}

static struct blob take(void)
{
    struct blob b = {malloc(rn), rn};
    memcpy(b.p, rbuf, rn);
    rn = 0;
    return b;
}

/* A fake's RIFF: a DirectMusic form (the container only embeds those) with the chunks the
 * fake parses -- guid, UNAM, catg, vers, mode -- and one odd-sized unknown chunk. */
static void fake_body(const GUID *g, const WCHAR *name, const WCHAR *cat, DWORD mode)
{
    DWORD at = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
    DMUS_VERSION v = {0x00010002, 0x00030004};
    if (g)
        chunk(DMUS_FOURCC_GUID_CHUNK, g, sizeof(GUID));
    if (name)
        wchunk(DMUS_FOURCC_UNAM_CHUNK, name);
    if (cat)
        wchunk(DMUS_FOURCC_CATEGORY_CHUNK, cat);
    chunk(DMUS_FOURCC_VERSION_CHUNK, &v, sizeof(v));
    chunk(FOURCC_MODE, &mode, sizeof(mode));
    chunk(FOURCC_JUNK, "odd", 3);
    close_list(at);
}

static struct blob fake_blob(const GUID *g, const WCHAR *name, const WCHAR *cat, DWORD mode)
{
    rn = 0;
    fake_body(g, name, cat, mode);
    return take();
}

/* ---- a stream of the probe's own: memory, optionally answering IDirectMusicGetLoader ---- */

struct ustream
{
    IStream IStream_iface;
    IDirectMusicGetLoader IDirectMusicGetLoader_iface;
    LONG ref;
    int id, trace;
    const BYTE *data;
    ULONG len, pos;
    IDirectMusicLoader *loader;
};

static int ustream_count;
static IStreamVtbl ustream_vtbl;
static IDirectMusicGetLoaderVtbl ugetter_vtbl;

static struct ustream *us_from(IStream *iface)
{
    return CONTAINING_RECORD(iface, struct ustream, IStream_iface);
}

static IStream *ustream_new(const BYTE *data, ULONG len, IDirectMusicLoader *loader, int trace)
{
    struct ustream *s = calloc(1, sizeof(*s));
    s->IStream_iface.lpVtbl = &ustream_vtbl;
    s->IDirectMusicGetLoader_iface.lpVtbl = &ugetter_vtbl;
    s->ref = 1;
    s->id = ++ustream_count;
    s->trace = trace;
    s->data = data;
    s->len = len;
    s->loader = loader;
    return &s->IStream_iface;
}

static HRESULT WINAPI us_QueryInterface(IStream *iface, REFIID riid, void **out)
{
    struct ustream *s = us_from(iface);
    if (IsEqualGUID(riid, &IID_IUnknown) || IsEqualGUID(riid, &IID_IStream))
        *out = &s->IStream_iface;
    else if (s->loader && IsEqualGUID(riid, &IID_IDirectMusicGetLoader))
        *out = &s->IDirectMusicGetLoader_iface;
    else
    {
        *out = NULL;
        return E_NOINTERFACE;
    }
    InterlockedIncrement(&s->ref);
    return S_OK;
}

static ULONG WINAPI us_AddRef(IStream *iface)
{
    return InterlockedIncrement(&us_from(iface)->ref);
}

static ULONG WINAPI us_Release(IStream *iface)
{
    struct ustream *s = us_from(iface);
    LONG ref = InterlockedDecrement(&s->ref);
    if (!ref)
    {
        printf("  us%d freed\n", s->id);
        free(s);
    }
    return ref;
}

static HRESULT WINAPI us_Read(IStream *iface, void *data, ULONG size, ULONG *got)
{
    struct ustream *s = us_from(iface);
    ULONG n = s->pos < s->len ? s->len - s->pos : 0;
    if (n > size)
        n = size;
    memcpy(data, s->data + s->pos, n);
    s->pos += n;
    if (got)
        *got = n;
    if (s->trace)
        printf("  us%d read %lu -> %lu\n", s->id, size, n);
    return S_OK;
}

static HRESULT WINAPI us_Write(IStream *iface, const void *data, ULONG size, ULONG *done)
{
    return E_NOTIMPL;
}

static HRESULT WINAPI us_Seek(IStream *iface, LARGE_INTEGER move, DWORD origin, ULARGE_INTEGER *pos)
{
    struct ustream *s = us_from(iface);
    LONGLONG base = origin == STREAM_SEEK_SET ? 0 : origin == STREAM_SEEK_CUR ? s->pos : s->len;
    if (s->trace)
        printf("  us%d seek %ld/%lu\n", s->id, (long)move.QuadPart, origin);
    if (origin > STREAM_SEEK_END || base + move.QuadPart < 0 || base + move.QuadPart > 0x7fffffff)
        return STG_E_INVALIDFUNCTION;
    s->pos = (ULONG)(base + move.QuadPart);
    if (pos)
        pos->QuadPart = s->pos;
    return S_OK;
}

static HRESULT WINAPI us_SetSize(IStream *iface, ULARGE_INTEGER size)
{
    return E_NOTIMPL;
}

static HRESULT WINAPI us_CopyTo(IStream *iface, IStream *dest, ULARGE_INTEGER size,
                                ULARGE_INTEGER *read, ULARGE_INTEGER *written)
{
    return E_NOTIMPL;
}

static HRESULT WINAPI us_Commit(IStream *iface, DWORD flags)
{
    return E_NOTIMPL;
}

static HRESULT WINAPI us_Revert(IStream *iface)
{
    return E_NOTIMPL;
}

static HRESULT WINAPI us_LockRegion(IStream *iface, ULARGE_INTEGER off, ULARGE_INTEGER size, DWORD type)
{
    return E_NOTIMPL;
}

static HRESULT WINAPI us_Stat(IStream *iface, STATSTG *st, DWORD flags)
{
    memset(st, 0, sizeof(*st));
    st->type = STGTY_STREAM;
    st->cbSize.QuadPart = us_from(iface)->len;
    return S_OK;
}

static HRESULT WINAPI us_Clone(IStream *iface, IStream **out)
{
    struct ustream *s = us_from(iface);
    IStream *c = ustream_new(s->data, s->len, s->loader, s->trace);
    us_from(c)->pos = s->pos;
    printf("  us%d clone -> us%d at %lu\n", s->id, us_from(c)->id, s->pos);
    *out = c;
    return S_OK;
}

static IStreamVtbl ustream_vtbl = {
    us_QueryInterface, us_AddRef, us_Release, us_Read, us_Write, us_Seek, us_SetSize,
    us_CopyTo, us_Commit, us_Revert, us_LockRegion, us_LockRegion, us_Stat, us_Clone,
};

static struct ustream *us_from_getter(IDirectMusicGetLoader *iface)
{
    return CONTAINING_RECORD(iface, struct ustream, IDirectMusicGetLoader_iface);
}

static HRESULT WINAPI ug_QueryInterface(IDirectMusicGetLoader *iface, REFIID riid, void **out)
{
    return us_QueryInterface(&us_from_getter(iface)->IStream_iface, riid, out);
}

static ULONG WINAPI ug_AddRef(IDirectMusicGetLoader *iface)
{
    return us_AddRef(&us_from_getter(iface)->IStream_iface);
}

static ULONG WINAPI ug_Release(IDirectMusicGetLoader *iface)
{
    return us_Release(&us_from_getter(iface)->IStream_iface);
}

static HRESULT WINAPI ug_GetLoader(IDirectMusicGetLoader *iface, IDirectMusicLoader **out)
{
    struct ustream *s = us_from_getter(iface);
    IDirectMusicLoader_AddRef(s->loader);
    *out = s->loader;
    return S_OK;
}

static IDirectMusicGetLoaderVtbl ugetter_vtbl = {ug_QueryInterface, ug_AddRef, ug_Release, ug_GetLoader};

/* ---- the stream checks a fake runs inside Load ---- */

static void seek(IStream *s, const char *tag, LONGLONG move, DWORD origin)
{
    LARGE_INTEGER m;
    ULARGE_INTEGER p;
    HRESULT hr;
    m.QuadPart = move;
    p.QuadPart = 0xdead;
    hr = IStream_Seek(s, m, origin, &p);
    printf("    seek %s hr=%08lx pos=%lu\n", tag, (unsigned long)hr, (unsigned long)p.QuadPart);
}

static void rd(IStream *s, const char *tag, ULONG n, int null_count)
{
    BYTE b[16] = {0};
    ULONG got = 77;
    HRESULT hr = IStream_Read(s, b, n, null_count ? NULL : &got);
    printf("    read %s hr=%08lx got=%lu bytes=%02x%02x%02x%02x\n", tag, (unsigned long)hr, got,
           b[0], b[1], b[2], b[3]);
}

static void check_getloader(IStream *s, const char *tag)
{
    IDirectMusicGetLoader *g = NULL, *g2 = NULL;
    IDirectMusicLoader *l = NULL;
    IStream *back = NULL;
    HRESULT hr = IStream_QueryInterface(s, &IID_IDirectMusicGetLoader, (void **)&g);
    printf("    %s qi getloader hr=%08lx\n", tag, (unsigned long)hr);
    if (!g)
        return;
    hr = IDirectMusicGetLoader_GetLoader(g, &l);
    printf("    %s getloader hr=%08lx loader#%d\n", tag, (unsigned long)hr, loader_index(l));
    if (l)
        printf("    %s loader release %lu\n", tag, IDirectMusicLoader_Release(l));
    hr = IDirectMusicGetLoader_QueryInterface(g, &IID_IStream, (void **)&back);
    printf("    %s getter qi stream hr=%08lx same=%d\n", tag, (unsigned long)hr, back == s);
    if (back)
        IStream_Release(back);
    hr = IDirectMusicGetLoader_QueryInterface(g, &IID_IDirectMusicGetLoader, (void **)&g2);
    printf("    %s getter qi getter hr=%08lx same=%d\n", tag, (unsigned long)hr, g2 == g);
    if (g2)
        IDirectMusicGetLoader_Release(g2);
    printf("    %s getter addref %lu release %lu\n", tag, IDirectMusicGetLoader_AddRef(g),
           IDirectMusicGetLoader_Release(g));
    IDirectMusicGetLoader_Release(g);
}

static void torture(IStream *s, int file, ULONGLONG start)
{
    ULARGE_INTEGER zero64 = {{0}};
    STATSTG st;
    IUnknown *unk = NULL;
    IStream *c = NULL;
    void *out = &out;
    HRESULT hr;

    seek(s, "cur", 0, STREAM_SEEK_CUR);
    memset(&st, 0, sizeof(st));
    HR("    stat", IStream_Stat(s, &st, STATFLAG_NONAME));
    HR("    write", IStream_Write(s, "x", 1, NULL));
    HR("    setsize", IStream_SetSize(s, zero64));
    HR("    copyto", IStream_CopyTo(s, NULL, zero64, NULL, NULL));
    HR("    commit", IStream_Commit(s, 0));
    HR("    revert", IStream_Revert(s));
    HR("    lockregion", IStream_LockRegion(s, zero64, zero64, 0));
    HR("    unlockregion", IStream_UnlockRegion(s, zero64, zero64, 0));
    hr = IStream_QueryInterface(s, &IID_IUnknown, (void **)&unk);
    printf("    qi unknown hr=%08lx same=%d\n", (unsigned long)hr, (void *)unk == (void *)s);
    if (unk)
        IUnknown_Release(unk);
    hr = IStream_QueryInterface(s, &IID_IDirectMusicObject, &out);
    printf("    qi object hr=%08lx out=%s\n", (unsigned long)hr, out ? "set" : "NULL");
    check_getloader(s, "torture");

    seek(s, "set 2", 2, STREAM_SEEK_SET);
    seek(s, "cur 3", 3, STREAM_SEEK_CUR);
    rd(s, "4 at 5", 4, 0);
    seek(s, "end 0", 0, STREAM_SEEK_END);
    seek(s, "end -4", -4, STREAM_SEEK_END);
    rd(s, "8 at end-4", 8, 0);
    seek(s, "end -4", -4, STREAM_SEEK_END);
    rd(s, "4 at end-4", 4, 0);
    seek(s, "end +1", 1, STREAM_SEEK_END);
    seek(s, "set huge", 0x100000, STREAM_SEEK_SET);
    seek(s, "end 0", 0, STREAM_SEEK_END);
    rd(s, "0 at end", 0, 0);
    rd(s, "1 at end", 1, 0);
    seek(s, "cur +1", 1, STREAM_SEEK_CUR);
    seek(s, "origin 3", 0, 3);
    seek(s, "cur -2", -2, STREAM_SEEK_CUR);
    seek(s, "set start", (LONGLONG)start, STREAM_SEEK_SET);
    rd(s, "4 null count", 4, 1);
    if (file)
    {
        /* SetFilePointer: a negative absolute position fails; only the low part is used. */
        seek(s, "set -1", -1, STREAM_SEEK_SET);
        seek(s, "set 4+4G", 0x100000004LL, STREAM_SEEK_SET);
        seek(s, "cur -2", -2, STREAM_SEEK_CUR);
    }

    seek(s, "set start", (LONGLONG)start, STREAM_SEEK_SET);
    hr = IStream_Clone(s, &c);
    printf("    clone hr=%08lx\n", (unsigned long)hr);
    if (c)
    {
        seek(c, "clone cur", 0, STREAM_SEEK_CUR);
        rd(c, "clone 4", 4, 0);
        seek(s, "orig cur", 0, STREAM_SEEK_CUR);
        check_getloader(c, "clone");
        printf("    clone release %lu\n", IStream_Release(c));
    }
    seek(s, "set start", (LONGLONG)start, STREAM_SEEK_SET);
}

/* ---- the fake DirectMusic object ---- */

#define F_NOPERSIST 1

struct fake
{
    IDirectMusicObject IDirectMusicObject_iface;
    IPersistStream IPersistStream_iface;
    LONG ref;
    int id, dead;
    DWORD flags, mode;
    DMUS_OBJECTDESC desc;
};

static int fake_count, quiet, quiet_parses;
static IDirectMusicObjectVtbl fake_obj_vtbl;
static IPersistStreamVtbl fake_ps_vtbl;

static struct fake *fake_from_obj(IDirectMusicObject *iface)
{
    return CONTAINING_RECORD(iface, struct fake, IDirectMusicObject_iface);
}

static struct fake *fake_from_ps(IPersistStream *iface)
{
    return CONTAINING_RECORD(iface, struct fake, IPersistStream_iface);
}

/* Which object a pointer is: a fake's number, -1 for a real (system) object. */
static int obj_id(void *p)
{
    IUnknown *u = p;
    if (!u)
        return 0;
    if (u->lpVtbl == (void *)&fake_obj_vtbl)
        return fake_from_obj(p)->id;
    if (u->lpVtbl == (void *)&fake_ps_vtbl)
        return fake_from_ps(p)->id;
    return -1;
}

static void zombie(struct fake *f, const char *what)
{
    if (f->dead)
        printf("  fake%d ZOMBIE %s\n", f->id, what);
}

static HRESULT WINAPI fake_QueryInterface(IDirectMusicObject *iface, REFIID riid, void **out)
{
    struct fake *f = fake_from_obj(iface);
    zombie(f, "QueryInterface");
    if (IsEqualGUID(riid, &IID_IUnknown) || IsEqualGUID(riid, &IID_IDirectMusicObject))
        *out = &f->IDirectMusicObject_iface;
    else if (!(f->flags & F_NOPERSIST) && IsEqualGUID(riid, &IID_IPersistStream))
        *out = &f->IPersistStream_iface;
    else
    {
        *out = NULL;
        return E_NOINTERFACE;
    }
    InterlockedIncrement(&f->ref);
    return S_OK;
}

static ULONG WINAPI fake_AddRef(IDirectMusicObject *iface)
{
    struct fake *f = fake_from_obj(iface);
    zombie(f, "AddRef");
    return InterlockedIncrement(&f->ref);
}

/* Never freed: a call after the last Release must stay defined, and print. */
static ULONG WINAPI fake_Release(IDirectMusicObject *iface)
{
    struct fake *f = fake_from_obj(iface);
    LONG ref;
    zombie(f, "Release");
    ref = InterlockedDecrement(&f->ref);
    if (!ref)
    {
        if (!quiet)
            printf("  fake%d freed\n", f->id);
        f->dead = 1;
    }
    return ref;
}

static HRESULT WINAPI fake_GetDescriptor(IDirectMusicObject *iface, DMUS_OBJECTDESC *desc)
{
    struct fake *f = fake_from_obj(iface);
    zombie(f, "GetDescriptor");
    if (!quiet)
        printf("  fake%d GetDescriptor\n", f->id);
    if (!desc)
        return E_POINTER;
    if (f->mode & M_DESCFAIL)
        return E_FAIL;
    *desc = f->desc;
    return S_OK;
}

static HRESULT WINAPI fake_SetDescriptor(IDirectMusicObject *iface, DMUS_OBJECTDESC *desc)
{
    return E_NOTIMPL;
}

static void wcopy(WCHAR *dst, const BYTE *src, DWORD bytes, DWORD max)
{
    DWORD n = bytes / sizeof(WCHAR);
    if (n > max - 1)
        n = max - 1;
    memcpy(dst, src, n * sizeof(WCHAR));
    dst[n] = 0;
}

/* The fake's own format: RIFF <form> { guid | UNAM | catg | vers | mode | anything }, read
 * chunk by chunk with Read and Seek -- the calls the loader's streams must answer. */
static HRESULT fake_parse(IStream *s, DMUS_OBJECTDESC *d, DWORD *mode)
{
    DWORD h[3], ck[2], done = 4, want, skip;
    BYTE b[512];
    ULONG got = 0;
    LARGE_INTEGER mv;
    HRESULT hr = IStream_Read(s, h, 12, &got);

    if (hr != S_OK || got != 12)
        return E_FAIL;
    if (h[0] != FOURCC_RIFF)
        return DMUS_E_UNSUPPORTED_STREAM;
    while (done < h[1])
    {
        got = 0;
        hr = IStream_Read(s, ck, 8, &got);
        if (hr != S_OK || got != 8)
            return E_FAIL;
        want = ck[1] < sizeof(b) ? ck[1] : sizeof(b);
        got = 0;
        hr = IStream_Read(s, b, want, &got);
        if (hr != S_OK || got != want)
            return E_FAIL;
        skip = ((ck[1] + 1) & ~1u) - want;
        if (skip)
        {
            mv.QuadPart = skip;
            if (FAILED(hr = IStream_Seek(s, mv, STREAM_SEEK_CUR, NULL)))
                return hr;
        }
        done += 8 + ((ck[1] + 1) & ~1u);
        switch (ck[0])
        {
        case DMUS_FOURCC_GUID_CHUNK:
            if (want == sizeof(GUID))
            {
                memcpy(&d->guidObject, b, sizeof(GUID));
                d->dwValidData |= DMUS_OBJ_OBJECT;
            }
            break;
        case DMUS_FOURCC_UNAM_CHUNK:
            wcopy(d->wszName, b, want, DMUS_MAX_NAME);
            d->dwValidData |= DMUS_OBJ_NAME;
            break;
        case DMUS_FOURCC_CATEGORY_CHUNK:
            wcopy(d->wszCategory, b, want, DMUS_MAX_CATEGORY);
            d->dwValidData |= DMUS_OBJ_CATEGORY;
            break;
        case DMUS_FOURCC_VERSION_CHUNK:
            if (want == sizeof(DMUS_VERSION))
            {
                memcpy(&d->vVersion, b, sizeof(DMUS_VERSION));
                d->dwValidData |= DMUS_OBJ_VERSION;
            }
            break;
        case FOURCC_MODE:
            if (want == sizeof(DWORD))
                memcpy(mode, b, sizeof(DWORD));
            break;
        }
    }
    return S_OK;
}

/* Leaves the stream where it found it, so a clone the loader takes afterwards starts at the
 * object (the container embeds objects through such a clone). */
static HRESULT WINAPI fake_ParseDescriptor(IDirectMusicObject *iface, IStream *s, DMUS_OBJECTDESC *desc)
{
    struct fake *f = fake_from_obj(iface);
    static const LARGE_INTEGER zero;
    ULARGE_INTEGER at = {{0}};
    LARGE_INTEGER back;
    DMUS_OBJECTDESC d;
    DWORD mode = 0;
    HRESULT hr;

    zombie(f, "ParseDescriptor");
    if (!s || !desc)
        return E_POINTER;
    IStream_Seek(s, zero, STREAM_SEEK_CUR, &at);
    memset(&d, 0, sizeof(d));
    hr = fake_parse(s, &d, &mode);
    back.QuadPart = at.QuadPart;
    IStream_Seek(s, back, STREAM_SEEK_SET, NULL);
    if (quiet)
        quiet_parses++;
    else
        printf("  fake%d ParseDescriptor at=%lu hr=%08lx dwSize=%s\n", f->id,
               (unsigned long)at.QuadPart, (unsigned long)hr,
               desc->dwSize == sizeof(*desc) ? "ok" : "other");
    if (!quiet && (mode & M_GETLOADER))
        check_getloader(s, "parse");
    if (FAILED(hr))
        return hr;
    if (mode & M_PARSEFAIL)
        return E_FAIL;
    desc->dwValidData = d.dwValidData | DMUS_OBJ_CLASS;
    desc->guidClass = f->desc.guidClass;
    desc->guidObject = d.guidObject;
    desc->vVersion = d.vVersion;
    memcpy(desc->wszName, d.wszName, sizeof(d.wszName));
    memcpy(desc->wszCategory, d.wszCategory, sizeof(d.wszCategory));
    return S_OK;
}

static IDirectMusicObjectVtbl fake_obj_vtbl = {
    fake_QueryInterface, fake_AddRef, fake_Release, fake_GetDescriptor, fake_SetDescriptor,
    fake_ParseDescriptor,
};

static HRESULT WINAPI fps_QueryInterface(IPersistStream *iface, REFIID riid, void **out)
{
    return fake_QueryInterface(&fake_from_ps(iface)->IDirectMusicObject_iface, riid, out);
}

static ULONG WINAPI fps_AddRef(IPersistStream *iface)
{
    return fake_AddRef(&fake_from_ps(iface)->IDirectMusicObject_iface);
}

static ULONG WINAPI fps_Release(IPersistStream *iface)
{
    return fake_Release(&fake_from_ps(iface)->IDirectMusicObject_iface);
}

static HRESULT WINAPI fps_GetClassID(IPersistStream *iface, CLSID *cls)
{
    *cls = fake_from_ps(iface)->desc.guidClass;
    return S_OK;
}

static HRESULT WINAPI fps_IsDirty(IPersistStream *iface)
{
    return S_FALSE;
}

static HRESULT WINAPI fps_Load(IPersistStream *iface, IStream *s)
{
    struct fake *f = fake_from_ps(iface);
    static const LARGE_INTEGER zero;
    ULARGE_INTEGER at = {{0}};
    DMUS_OBJECTDESC d;
    DWORD mode = 0;
    HRESULT hr;

    zombie(f, "Load");
    IStream_Seek(s, zero, STREAM_SEEK_CUR, &at);
    memset(&d, 0, sizeof(d));
    hr = fake_parse(s, &d, &mode);
    if (!quiet)
    {
        printf("  fake%d Load at=%lu parse hr=%08lx mode=%03lx\n", f->id,
               (unsigned long)at.QuadPart, (unsigned long)hr, (unsigned long)mode);
    }
    f->mode = mode;
    if (mode & M_GETLOADER)
        check_getloader(s, "load");
    if (mode & M_TORTURE)
        torture(s, !!(mode & M_FILE), at.QuadPart);
    if (mode & M_EVIL)
    {
        seek(s, "evil set -16", -16, STREAM_SEEK_SET);
        rd(s, "evil 4", 4, 0);
    }
    f->desc.dwValidData = DMUS_OBJ_CLASS | d.dwValidData | (mode & M_LOADED ? DMUS_OBJ_LOADED : 0);
    f->desc.guidObject = d.guidObject;
    f->desc.vVersion = d.vVersion;
    memcpy(f->desc.wszName, d.wszName, sizeof(d.wszName));
    memcpy(f->desc.wszCategory, d.wszCategory, sizeof(d.wszCategory));
    if (FAILED(hr))
        return hr;
    return mode & M_LOADFAIL ? E_FAIL : mode & M_LOADFALSE ? S_FALSE : S_OK;
}

static HRESULT WINAPI fps_Save(IPersistStream *iface, IStream *s, BOOL clear)
{
    return E_NOTIMPL;
}

static HRESULT WINAPI fps_GetSizeMax(IPersistStream *iface, ULARGE_INTEGER *size)
{
    return E_NOTIMPL;
}

static IPersistStreamVtbl fake_ps_vtbl = {
    fps_QueryInterface, fps_AddRef, fps_Release, fps_GetClassID, fps_IsDirty, fps_Load,
    fps_Save, fps_GetSizeMax,
};

static struct fake *fake_new(const GUID *cls, DWORD flags)
{
    struct fake *f = calloc(1, sizeof(*f));
    f->IDirectMusicObject_iface.lpVtbl = &fake_obj_vtbl;
    f->IPersistStream_iface.lpVtbl = &fake_ps_vtbl;
    f->ref = 1;
    f->id = ++fake_count;
    f->flags = flags;
    f->desc.dwSize = sizeof(f->desc);
    f->desc.dwValidData = DMUS_OBJ_CLASS;
    f->desc.guidClass = *cls;
    return f;
}

/* ---- class factories for the fakes ---- */

struct ffactory
{
    IClassFactory IClassFactory_iface;
    const GUID *clsid;
    const char *name;
    DWORD flags;
    DWORD cookie;
};

static struct ffactory *ff_from(IClassFactory *iface)
{
    return CONTAINING_RECORD(iface, struct ffactory, IClassFactory_iface);
}

static HRESULT WINAPI ff_QueryInterface(IClassFactory *iface, REFIID riid, void **out)
{
    if (IsEqualGUID(riid, &IID_IUnknown) || IsEqualGUID(riid, &IID_IClassFactory))
    {
        *out = iface;
        return S_OK;
    }
    *out = NULL;
    return E_NOINTERFACE;
}

static ULONG WINAPI ff_AddRef(IClassFactory *iface)
{
    return 2;
}

static ULONG WINAPI ff_Release(IClassFactory *iface)
{
    return 1;
}

static HRESULT WINAPI ff_CreateInstance(IClassFactory *iface, IUnknown *outer, REFIID riid, void **out)
{
    struct ffactory *ff = ff_from(iface);
    struct fake *f;
    HRESULT hr;
    *out = NULL;
    if (outer)
        return CLASS_E_NOAGGREGATION;
    f = fake_new(ff->clsid, ff->flags);
    if (!quiet)
        printf("  create fake%d (%s)\n", f->id, ff->name);
    hr = fake_QueryInterface(&f->IDirectMusicObject_iface, riid, out);
    fake_Release(&f->IDirectMusicObject_iface);
    return hr;
}

static HRESULT WINAPI ff_LockServer(IClassFactory *iface, BOOL lock)
{
    return S_OK;
}

static IClassFactoryVtbl ff_vtbl = {ff_QueryInterface, ff_AddRef, ff_Release, ff_CreateInstance, ff_LockServer};

/* All in dmloader's class table, so caching decisions never index outside it. ChordMap
 * objects have no IPersistStream. */
static struct ffactory ff_seg = {{&ff_vtbl}, &CLSID_DirectMusicSegment, "segment", 0, 0};
static struct ffactory ff_apc = {{&ff_vtbl}, &CLSID_DirectMusicAudioPathConfig, "audiopath", 0, 0};
static struct ffactory ff_chm = {{&ff_vtbl}, &CLSID_DirectMusicChordMap, "chordmap", F_NOPERSIST, 0};
/* invalid only: a class outside dmloader's table. */
static struct ffactory ff_trk = {{&ff_vtbl}, &CLSID_DirectMusicBandTrack, "bandtrack", 0, 0};

/* ---- helpers over the loader ---- */

static IUnknown *const SENTINEL = (IUnknown *)&SENTINEL;

static void *get(IDirectMusicLoader8 *l, const char *tag, DMUS_OBJECTDESC *d, REFIID iid)
{
    void *o = SENTINEL;
    HRESULT hr = IDirectMusicLoader8_GetObject(l, d, iid, &o);
    printf("%s hr=%08lx", tag, (unsigned long)hr);
    if (o == SENTINEL)
        printf(" out=untouched\n");
    else if (!o)
        printf(" out=NULL\n");
    else if (obj_id(o) > 0)
        printf(" out=fake%d\n", obj_id(o));
    else
        printf(" out=object\n");
    return o == SENTINEL ? NULL : o;
}

static void *get_mem(IDirectMusicLoader8 *l, const char *tag, const GUID *cls, struct blob b, REFIID iid)
{
    DMUS_OBJECTDESC d;
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY, cls);
    d.pbMemData = b.p;
    d.llMemLength = b.n;
    return get(l, tag, &d, iid);
}

static void *get_by(IDirectMusicLoader8 *l, const char *tag, const GUID *cls, DWORD valid,
                    const GUID *obj, const WCHAR *name, const WCHAR *cat, const WCHAR *file, REFIID iid)
{
    DMUS_OBJECTDESC d;
    desc_init(&d, valid, cls);
    if (obj)
        d.guidObject = *obj;
    if (name)
        lstrcpyW(d.wszName, name);
    if (cat)
        lstrcpyW(d.wszCategory, cat);
    if (file)
        lstrcpyW(d.wszFileName, file);
    return get(l, tag, &d, iid);
}

static void release(const char *tag, void *o)
{
    if (o)
        printf("%s release %lu\n", tag, IUnknown_Release((IUnknown *)o));
}

static HRESULT set_mem(IDirectMusicLoader8 *l, const char *tag, const GUID *cls, struct blob b,
                       DWORD extra, const GUID *obj)
{
    DMUS_OBJECTDESC d;
    HRESULT hr;
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY | extra, cls);
    d.pbMemData = b.p;
    d.llMemLength = b.n;
    if (obj)
        d.guidObject = *obj;
    hr = IDirectMusicLoader8_SetObject(l, &d);
    printf("%s hr=%08lx", tag, (unsigned long)hr);
    pdesc(" ->", &d);
    return hr;
}

static int entry_cmp(const void *a, const void *b)
{
    const DMUS_OBJECTDESC *x = a, *y = b;
    int c = lstrcmpW(x->wszFileName, y->wszFileName);
    if (!c)
        c = lstrcmpW(x->wszName, y->wszName);
    if (!c)
        c = x->dwValidData < y->dwValidData ? -1 : x->dwValidData > y->dwValidData;
    return c;
}

/* The loader's list, in its order -- or sorted, once a directory scan (in file-system order)
 * has added to it. */
static void enum_loader(IDirectMusicLoader8 *l, const char *tag, const GUID *cls, int sorted)
{
    static DMUS_OBJECTDESC all[64];
    DMUS_OBJECTDESC d;
    char t[64];
    DWORD i, n = 0;
    HRESULT hr;

    for (i = 0;; i++)
    {
        memset(&d, 0xcc, sizeof(d));
        hr = IDirectMusicLoader8_EnumObject(l, cls, i, &d);
        if (hr != S_OK)
        {
            printf("%s: %lu entries, then hr=%08lx dwSize=%s valid=%lx\n", tag, i, (unsigned long)hr,
                   d.dwSize == sizeof(d) ? "ok" : "other", (unsigned long)d.dwValidData);
            break;
        }
        if (d.pbMemData || d.llMemLength || d.pStream)
            printf("%s %lu reveals memory/stream\n", tag, i);
        if (n < 64)
            all[n++] = d;
        if (i > 200)
            break;
    }
    if (sorted)
        qsort(all, n, sizeof(all[0]), entry_cmp);
    for (i = 0; i < n; i++)
    {
        sprintf(t, "  %s %lu", tag, i);
        pdesc(t, &all[i]);
    }
}

static IClassFactory *factory(REFCLSID clsid, const char *tag)
{
    IClassFactory *cf = NULL;
    HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(clsid, &IID_IClassFactory, (void **)&cf);
    printf("%s class object hr=%08lx\n", tag, (unsigned long)hr);
    return SUCCEEDED(hr) ? cf : NULL;
}

static IClassFactory *cf_loader, *cf_container;

static IDirectMusicLoader8 *new_loader(const char *tag)
{
    IDirectMusicLoader8 *l = NULL;
    HRESULT hr = IClassFactory_CreateInstance(cf_loader, NULL, &IID_IDirectMusicLoader8, (void **)&l);
    printf("%s create hr=%08lx loader#%d\n", tag, (unsigned long)hr, nloaders);
    if (l)
        loaders[nloaders++] = l;
    return l;
}

/* ---- factories ---- */

static void factory_checks(IClassFactory *cf, const char *tag)
{
    IUnknown *unk = NULL;
    void *out = &out;
    char t[64];
    HRESULT hr;

    hr = IClassFactory_QueryInterface(cf, &IID_IUnknown, (void **)&unk);
    printf("%s qi unknown hr=%08lx same=%d\n", tag, (unsigned long)hr, (void *)unk == (void *)cf);
    hr = IClassFactory_QueryInterface(cf, &IID_IClassFactory, (void **)&unk);
    printf("%s qi factory hr=%08lx same=%d\n", tag, (unsigned long)hr, (void *)unk == (void *)cf);
    hr = IClassFactory_QueryInterface(cf, &IID_IDirectMusicLoader, &out);
    printf("%s qi loader hr=%08lx out=%s\n", tag, (unsigned long)hr, out ? "set" : "NULL");
    sprintf(t, "%s qi NULL out", tag);
    HR(t, IClassFactory_QueryInterface(cf, &IID_IUnknown, NULL));
    printf("%s addref %lu release %lu\n", tag, IClassFactory_AddRef(cf), IClassFactory_Release(cf));
    out = &out;
    hr = IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, &out);
    printf("%s aggregated hr=%08lx out=%s\n", tag, (unsigned long)hr, out ? "set" : "NULL");
    sprintf(t, "%s lock", tag);
    HR(t, IClassFactory_LockServer(cf, TRUE));
    sprintf(t, "%s unlock", tag);
    HR(t, IClassFactory_LockServer(cf, FALSE));
}

/* ---- the loader object ---- */

static void loader_basics(IDirectMusicLoader8 *l)
{
    void *out;
    HRESULT hr;
    static const IID *iids[] = {&IID_IUnknown, &IID_IDirectMusicLoader, &IID_IDirectMusicLoader8};
    int i;

    for (i = 0; i < 3; i++)
    {
        out = NULL;
        hr = IDirectMusicLoader8_QueryInterface(l, iids[i], &out);
        printf("loader qi %d hr=%08lx same=%d\n", i, (unsigned long)hr, out == (void *)l);
        if (out)
            IUnknown_Release((IUnknown *)out);
    }
    out = SENTINEL;
    hr = IDirectMusicLoader8_QueryInterface(l, &IID_IDirectMusicObject, &out);
    printf("loader qi object hr=%08lx out=%s\n", (unsigned long)hr,
           out == SENTINEL ? "untouched" : out ? "set" : "NULL");
    printf("loader addref %lu\n", IDirectMusicLoader8_AddRef(l));
    printf("loader release %lu\n", IDirectMusicLoader8_Release(l));
    IDirectMusicLoader8_CollectGarbage(l);
    printf("loader collect garbage done\n");
    /* The default GM collection alias exists only when the guest has a gm.dls; either way it
     * is the same in both variants. */
    enum_loader(l, "initial", &GUID_DirectMusicAllTypes, 0);
}

static void getobject_errors(IDirectMusicLoader8 *l, struct blob fb)
{
    DMUS_OBJECTDESC d;
    void *o;

    /* No class: *ppv is cleared first. */
    desc_init(&d, DMUS_OBJ_MEMORY, NULL);
    d.pbMemData = fb.p;
    d.llMemLength = fb.n;
    get(l, "get no class", &d, &IID_IDirectMusicObject);
    get_by(l, "get url", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_URL, NULL, NULL,
           NULL, NULL, &IID_IDirectMusicObject);
    get_by(l, "get no source", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS, NULL, NULL, NULL, NULL,
           &IID_IDirectMusicObject);
    get_by(l, "get unknown guid", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT,
           &G_BOGUS, NULL, NULL, NULL, &IID_IDirectMusicObject);
    get_by(l, "get unknown name", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_NAME, NULL,
           L"nobody", NULL, NULL, &IID_IDirectMusicObject);
    /* A memory descriptor the resource stream refuses: no data, no length. */
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY, &CLSID_DirectMusicSegment);
    d.llMemLength = 3;
    get(l, "get memory NULL data", &d, &IID_IDirectMusicObject);
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY, &CLSID_DirectMusicSegment);
    d.pbMemData = fb.p;
    get(l, "get memory 0 length", &d, &IID_IDirectMusicObject);
    /* Unregistered class (GUID_DirectMusicAllTypes): CoCreateInstance fails. */
    get_mem(l, "get unregistered class", &GUID_DirectMusicAllTypes, fb, &IID_IDirectMusicObject);
    /* A class without IPersistStream. */
    get_mem(l, "get no persist", &CLSID_DirectMusicChordMap, fb, &IID_IDirectMusicObject);
    /* Load returns S_FALSE / E_FAIL; GetDescriptor fails; the interface is missing. */
    o = get_mem(l, "get load s_false", &CLSID_DirectMusicSegment,
                fake_blob(NULL, L"sfalse", NULL, M_LOADFALSE), &IID_IDirectMusicObject);
    release("  ", o);
    o = get_mem(l, "get load fail", &CLSID_DirectMusicSegment,
                fake_blob(NULL, L"fail", NULL, M_LOADFAIL), &IID_IDirectMusicObject);
    release("  ", o);
    o = get_mem(l, "get desc fail", &CLSID_DirectMusicSegment,
                fake_blob(NULL, L"descfail", NULL, M_DESCFAIL), &IID_IDirectMusicObject);
    release("  ", o);
    o = get_mem(l, "get wrong iid", &CLSID_DirectMusicSegment,
                fake_blob(&G_S, L"wrongiid", NULL, M_LOADED), &IID_IDirectMusicSegment);
    release("  ", o);
    /* Not RIFF at all: the fake's own parse refuses it. */
    {
        static BYTE junk[] = "this is not a riff file";
        struct blob j = {junk, sizeof(junk)};
        o = get_mem(l, "get not riff", &CLSID_DirectMusicSegment, j, &IID_IDirectMusicObject);
        release("  ", o);
    }
    enum_loader(l, "after errors", &GUID_DirectMusicAllTypes, 0);
}

static struct blob blob_a;

static void memory_objects(IDirectMusicLoader8 *l)
{
    void *a1, *a2, *o;
    struct blob nl = fake_blob(&G_X, L"notloaded", L"cat x", 0);

    blob_a = fake_blob(&G_A, L"alpha", L"greek", M_LOADED | M_TORTURE | M_GETLOADER);
    a1 = get_mem(l, "get alpha", &CLSID_DirectMusicSegment, blob_a, &IID_IDirectMusicObject);
    /* The cached descriptor is the object's, without DMUS_OBJ_MEMORY: the same memory loads
     * again into a second object. By GUID, name, name+category it is the cache. */
    a2 = get_mem(l, "get alpha again", &CLSID_DirectMusicSegment, blob_a, &IID_IDirectMusicObject);
    o = get_by(l, "get alpha by guid", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT,
               &G_A, NULL, NULL, NULL, &IID_IDirectMusicObject);
    release("  ", o);
    o = get_by(l, "get alpha by name", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_NAME,
               NULL, L"alpha", NULL, NULL, &IID_IDirectMusicObject);
    release("  ", o);
    o = get_by(l, "get alpha by name+cat", &CLSID_DirectMusicSegment,
               DMUS_OBJ_CLASS | DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY, NULL, L"alpha", L"greek", NULL,
               &IID_IPersistStream);
    release("  ", o);
    o = get_by(l, "get alpha by name+wrong cat", &CLSID_DirectMusicSegment,
               DMUS_OBJ_CLASS | DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY, NULL, L"alpha", L"latin", NULL,
               &IID_IDirectMusicObject);
    release("  ", o);
    /* The class does not take part in the lookup. */
    o = get_by(l, "get alpha by guid other class", &CLSID_DirectMusicAudioPathConfig,
               DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT, &G_A, NULL, NULL, NULL, &IID_IDirectMusicObject);
    release("  ", o);
    release("alpha 1", a1);
    release("alpha 2", a2);

    /* An object whose descriptor never says LOADED: every lookup loads it again. */
    o = get_mem(l, "get notloaded", &CLSID_DirectMusicAudioPathConfig, nl, &IID_IDirectMusicObject);
    release("  ", o);
    o = get_by(l, "get notloaded by guid", &CLSID_DirectMusicAudioPathConfig,
               DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT, &G_X, NULL, NULL, NULL, &IID_IDirectMusicObject);
    release("  ", o);
    enum_loader(l, "after memory", &GUID_DirectMusicAllTypes, 0);
    enum_loader(l, "audiopath only", &CLSID_DirectMusicAudioPathConfig, 0);
    enum_loader(l, "band only", &CLSID_DirectMusicBand, 0);
}

static void setobject_cache(IDirectMusicLoader8 *l)
{
    struct blob bx = fake_blob(&G_X, L"xray", NULL, M_LOADED);
    struct blob pf = fake_blob(NULL, L"parsefail", NULL, M_PARSEFAIL);
    struct fake *f;
    IDirectMusicObject *obj;
    DMUS_OBJECTDESC d;
    void *o;
    HRESULT hr;

    desc_init(&d, DMUS_OBJ_CLASS, &CLSID_DirectMusicSegment);
    HR("set no source", IDirectMusicLoader8_SetObject(l, &d));
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY, &CLSID_DirectMusicSegment);
    HR("set memory NULL", IDirectMusicLoader8_SetObject(l, &d));
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH, &CLSID_DirectMusicSegment);
    lstrcpyW(d.wszFileName, L"Z:\\no\\such\\dmlprobe.seg");
    HR("set missing file", IDirectMusicLoader8_SetObject(l, &d));
    /* The GM path the loader special-cases, absent in the guest: the unix fallbacks fail. */
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH, &CLSID_DirectMusicCollection);
    lstrcpyW(d.wszFileName, L"C:\\WINDOWS\\system32\\drivers\\GM.DLS");
    HR("set gm.dls", IDirectMusicLoader8_SetObject(l, &d));
    set_mem(l, "set unregistered", &GUID_DirectMusicAllTypes, bx, 0, NULL);
    set_mem(l, "set parse fail", &CLSID_DirectMusicSegment, pf, 0, NULL);
    /* The descriptor gains what ParseDescriptor found; what the caller set stays. */
    set_mem(l, "set xray", &CLSID_DirectMusicSegment, bx, DMUS_OBJ_NAME, NULL);
    /* dwSize 0: the descriptor, once parsed, matches the xray entry byte for byte (an entry's
     * dwSize is never set), so SetObject adds nothing. */
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY, &CLSID_DirectMusicSegment);
    d.dwSize = 0;
    d.pbMemData = bx.p;
    d.llMemLength = bx.n;
    HR("set dwSize 0", IDirectMusicLoader8_SetObject(l, &d));
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY, &CLSID_DirectMusicSegment);
    d.dwSize = 0;
    d.pbMemData = bx.p;
    d.llMemLength = bx.n;
    HR("set dwSize 0 again", IDirectMusicLoader8_SetObject(l, &d));
    enum_loader(l, "after set", &CLSID_DirectMusicSegment, 0);

    /* CacheObject: an object of the probe's own, found through the xray alias. */
    f = fake_new(&CLSID_DirectMusicSegment, 0);
    obj = &f->IDirectMusicObject_iface;
    printf("own object is fake%d\n", f->id);
    HR("cache unknown", IDirectMusicLoader8_CacheObject(l, obj));
    f->desc.dwValidData |= DMUS_OBJ_OBJECT;
    f->desc.guidObject = G_BOGUS;
    HR("cache bogus guid", IDirectMusicLoader8_CacheObject(l, obj));
    f->desc.guidObject = G_X;
    HR("cache xray", IDirectMusicLoader8_CacheObject(l, obj));
    HR("cache xray again", IDirectMusicLoader8_CacheObject(l, obj));
    printf("own object addref %lu\n", IDirectMusicObject_AddRef(obj));
    IDirectMusicObject_Release(obj);
    o = get_by(l, "get xray by guid", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT,
               &G_X, NULL, NULL, NULL, &IID_IDirectMusicObject);
    release("  ", o);
    o = get_mem(l, "get xray by memory", &CLSID_DirectMusicSegment, bx, &IID_IDirectMusicObject);
    release("  ", o);
    HR("release xray", IDirectMusicLoader8_ReleaseObject(l, obj));
    HR("release xray again", IDirectMusicLoader8_ReleaseObject(l, obj));
    HR("release NULL", IDirectMusicLoader8_ReleaseObject(l, NULL));
    o = get_mem(l, "get xray reload", &CLSID_DirectMusicSegment, bx, &IID_IDirectMusicObject);
    release("  ", o);
    HR("cache xray after reload", IDirectMusicLoader8_CacheObject(l, obj));
    HR("release by unknown", IDirectMusicLoader8_ReleaseObjectByUnknown(l, (IUnknown *)obj));
    HR("release by unknown again", IDirectMusicLoader8_ReleaseObjectByUnknown(l, (IUnknown *)obj));
    HR("release by unknown NULL", IDirectMusicLoader8_ReleaseObjectByUnknown(l, NULL));
    {
        IStream *s = ustream_new(bx.p, bx.n, NULL, 0);
        HR("release by unknown non-object", IDirectMusicLoader8_ReleaseObjectByUnknown(l, (IUnknown *)s));
        IStream_Release(s);
    }
    printf("own object release %lu\n", IDirectMusicObject_Release(obj));
    enum_loader(l, "after cache", &GUID_DirectMusicAllTypes, 0);

    /* EnableCache / ClearCache. */
    hr = IDirectMusicLoader8_EnableCache(l, &CLSID_DirectMusicSegment, FALSE);
    printf("disable segment hr=%08lx\n", (unsigned long)hr);
    enum_loader(l, "segment disabled", &GUID_DirectMusicAllTypes, 0);
    HR("disable segment again", IDirectMusicLoader8_EnableCache(l, &CLSID_DirectMusicSegment, FALSE));
    o = get_mem(l, "get alpha uncached", &CLSID_DirectMusicSegment,
                fake_blob(&G_A, L"alpha", NULL, M_LOADED), &IID_IDirectMusicObject);
    release("  ", o);
    HR("enable segment", IDirectMusicLoader8_EnableCache(l, &CLSID_DirectMusicSegment, TRUE));
    HR("enable segment again", IDirectMusicLoader8_EnableCache(l, &CLSID_DirectMusicSegment, TRUE));
    o = get_mem(l, "get alpha cached", &CLSID_DirectMusicSegment, blob_a, &IID_IDirectMusicObject);
    release("  ", o);
    HR("clear band", IDirectMusicLoader8_ClearCache(l, &CLSID_DirectMusicBand));
    HR("clear segment", IDirectMusicLoader8_ClearCache(l, &CLSID_DirectMusicSegment));
    enum_loader(l, "segment cleared", &GUID_DirectMusicAllTypes, 0);
    HR("disable all", IDirectMusicLoader8_EnableCache(l, &GUID_DirectMusicAllTypes, FALSE));
    HR("enable audiopath", IDirectMusicLoader8_EnableCache(l, &CLSID_DirectMusicAudioPathConfig, TRUE));
    HR("enable all", IDirectMusicLoader8_EnableCache(l, &GUID_DirectMusicAllTypes, TRUE));
    HR("enable all again", IDirectMusicLoader8_EnableCache(l, &GUID_DirectMusicAllTypes, TRUE));
    HR("clear all", IDirectMusicLoader8_ClearCache(l, &GUID_DirectMusicAllTypes));
    enum_loader(l, "all cleared", &GUID_DirectMusicAllTypes, 0);
}

/* A stream of the probe's own as the source: the loader wraps it, clones it into an alias,
 * and never caches what it loads from a stream alone. */
static void stream_source(IDirectMusicLoader8 *l)
{
    struct blob b = fake_blob(&G_S, L"streamed", NULL, M_LOADED | M_GETLOADER);
    DMUS_OBJECTDESC d;
    IStream *s = ustream_new(b.p, b.n, NULL, 1);
    void *o;

    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_STREAM, &CLSID_DirectMusicSegment);
    d.pStream = s;
    o = get(l, "get stream", &d, &IID_IDirectMusicObject);
    release("  ", o);
    HR("rewind", IStream_Seek(s, (LARGE_INTEGER){{0}}, STREAM_SEEK_SET, NULL));
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_STREAM, &CLSID_DirectMusicSegment);
    d.pStream = s;
    HR("set stream", IDirectMusicLoader8_SetObject(l, &d));
    pdesc("  ->", &d);
    o = get_by(l, "get streamed by name", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_NAME,
               NULL, L"streamed", NULL, NULL, &IID_IDirectMusicObject);
    release("  ", o);
    enum_loader(l, "after stream", &CLSID_DirectMusicSegment, 0);
    printf("stream release %lu\n", IStream_Release(s));
}

/* A DLS collection with no instruments and no waves (as probes/dmusic.c). */
static BYTE dls_empty[] = {
    'R', 'I', 'F', 'F', 44, 0, 0, 0, 'D', 'L', 'S', ' ',
    'c', 'o', 'l', 'h', 4, 0, 0, 0, 0, 0, 0, 0,
    'p', 't', 'b', 'l', 8, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0,
    'L', 'I', 'S', 'T', 4, 0, 0, 0, 'l', 'i', 'n', 's',
    'L', 'I', 'S', 'T', 4, 0, 0, 0, 'w', 'v', 'p', 'l',
};

static struct blob band_blob(void)
{
    DWORD dmbd, lbil, lbin;
    DMUS_IO_INSTRUMENT ins;
    rn = 0;
    dmbd = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
    lbil = open_list(FOURCC_LIST, DMUS_FOURCC_INSTRUMENTS_LIST);
    lbin = open_list(FOURCC_LIST, DMUS_FOURCC_INSTRUMENT_LIST);
    memset(&ins, 0, sizeof(ins));
    ins.dwPatch = 0x00000010;
    ins.dwPChannel = 1;
    ins.bVolume = 100;
    ins.bPan = 64;
    chunk(DMUS_FOURCC_INSTRUMENT_CHUNK, &ins, sizeof(ins));
    close_list(lbin);
    close_list(lbil);
    close_list(dmbd);
    return take();
}

/* Real (system) classes, the same code in both variants: what is graded is the loader. The
 * band asks the loader for the default GM collection while it loads -- a GetObject from
 * inside a GetObject -- which the alias set here answers from memory. */
static void real_objects(IDirectMusicLoader8 *l)
{
    struct blob dls = {dls_empty, sizeof(dls_empty)}, band = band_blob();
    DMUS_OBJECTDESC d;
    IDirectMusicObject *obj = NULL;
    void *o;

    o = get_mem(l, "get collection", &CLSID_DirectMusicCollection, dls, &IID_IDirectMusicCollection);
    if (o && SUCCEEDED(IUnknown_QueryInterface((IUnknown *)o, &IID_IDirectMusicObject, (void **)&obj)))
    {
        desc_init(&d, 0, NULL);
        HR("  collection descriptor", IDirectMusicObject_GetDescriptor(obj, &d));
        pdesc("  ->", &d);
        IDirectMusicObject_Release(obj);
    }
    release("  collection", o);
    set_mem(l, "set default gm", &CLSID_DirectMusicCollection, dls, DMUS_OBJ_OBJECT, &GUID_DefaultGMCollection);
    o = get_mem(l, "get band", &CLSID_DirectMusicBand, band, &IID_IDirectMusicBand);
    release("  band", o);
    o = get_mem(l, "get band again", &CLSID_DirectMusicBand, band, &IID_IDirectMusicObject);
    release("  band", o);
    o = get_by(l, "get default gm", &CLSID_DirectMusicCollection, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT,
               &GUID_DefaultGMCollection, NULL, NULL, NULL, &IID_IDirectMusicCollection);
    release("  collection", o);
    enum_loader(l, "collections", &CLSID_DirectMusicCollection, 0);
    enum_loader(l, "bands", &CLSID_DirectMusicBand, 0);
}

/* ---- containers ---- */

static void cont_head(DWORD flags, const GUID *g, const WCHAR *cat, const WCHAR *name)
{
    DMUS_IO_CONTAINER_HEADER h = {flags};
    DMUS_VERSION v = {0x00050006, 0x00070008};
    DWORD unfo;
    chunk(DMUS_FOURCC_CONTAINER_CHUNK, &h, sizeof(h));
    if (g)
        chunk(DMUS_FOURCC_GUID_CHUNK, g, sizeof(GUID));
    chunk(DMUS_FOURCC_VERSION_CHUNK, &v, sizeof(v));
    if (cat)
        wchunk(DMUS_FOURCC_CATEGORY_CHUNK, cat);
    if (name)
    {
        unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
        wchunk(DMUS_FOURCC_UNAM_CHUNK, name);
        chunk(mmioFOURCC('I', 'A', 'R', 'T'), "art", 4);
        close_list(unfo);
    }
}

static DWORD cobl(const WCHAR *alias, const GUID *cls, DWORD flags)
{
    DWORD at = open_list(FOURCC_LIST, DMUS_FOURCC_CONTAINED_OBJECT_LIST);
    DMUS_IO_CONTAINED_OBJECT_HEADER h;
    memset(&h, 0, sizeof(h));
    if (alias)
        wchunk(DMUS_FOURCC_CONTAINED_ALIAS_CHUNK, alias);
    h.guidClassID = *cls;
    h.dwFlags = flags;
    chunk(DMUS_FOURCC_CONTAINED_OBJECT_CHUNK, &h, sizeof(h));
    return at;
}

static void dmrf(const GUID *cls, DWORD valid, const GUID *g, const WCHAR *name, const WCHAR *file)
{
    DWORD at = open_list(FOURCC_LIST, DMUS_FOURCC_REF_LIST);
    DMUS_IO_REFERENCE r = {*cls, valid};
    DMUS_VERSION v = {9, 10};
    FILETIME ft = {1, 2};
    chunk(DMUS_FOURCC_REF_CHUNK, &r, sizeof(r));
    if (g)
        chunk(DMUS_FOURCC_GUID_CHUNK, g, sizeof(GUID));
    if (name)
        wchunk(DMUS_FOURCC_NAME_CHUNK, name);
    if (file)
        wchunk(DMUS_FOURCC_FILE_CHUNK, file);
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"refcat");
    chunk(DMUS_FOURCC_VERSION_CHUNK, &v, sizeof(v));
    chunk(DMUS_FOURCC_DATE_CHUNK, &ft, sizeof(ft));
    chunk(FOURCC_JUNK, "jj", 2);
    close_list(at);
}

/* Even sizes only at container level: the container skips a chunk by its size without the
 * RIFF pad byte (container.c:366, 483, 528, 561, 581), so an odd one misaligns its parse. */
static void unknowns(void)
{
    DWORD at = open_list(FOURCC_LIST, mmioFOURCC('z', 'z', 'z', 'z'));
    chunk(FOURCC_JUNK, "ab", 2);
    close_list(at);
    chunk(FOURCC_JUNK, "abcd", 4);
}

/* Fully loadable: an embedded object kept (KEEP) and a reference to an object the loader has
 * cached by GUID. */
static struct blob container_two(void)
{
    DWORD riff, cosl, o;
    rn = 0;
    riff = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
    cont_head(0, &G_C2, L"boxes", L"container two");
    cosl = open_list(FOURCC_LIST, DMUS_FOURCC_CONTAINED_OBJECTS_LIST);
    o = cobl(L"embedded", &CLSID_DirectMusicSegment, DMUS_CONTAINED_OBJF_KEEP);
    fake_body(&G_E2, L"emb two", NULL, M_LOADED);
    close_list(o);
    o = cobl(L"byref", &CLSID_DirectMusicSegment, 0);
    dmrf(&CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT, &G_A, NULL, NULL);
    close_list(o);
    close_list(cosl);
    close_list(riff);
    return take();
}

/* Partly loadable: an embedded object with nothing to find it by, a form the container
 * skips, a memory reference with no memory, an embedded object, a nested container the
 * loader then loads from where the parse left the stream, unknown lists. The embedded
 * objects are KEEP: the loader never caches an object loaded from a stream alone, so the C
 * container would release an unkept one through a dangling pointer (container.c:82-84) --
 * the invalid case does that with a band. */
static struct blob container_one(void)
{
    DWORD riff, cosl, o, n;
    rn = 0;
    riff = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
    cont_head(0, &G_C1, NULL, L"container one");
    cosl = open_list(FOURCC_LIST, DMUS_FOURCC_CONTAINED_OBJECTS_LIST);
    o = cobl(L"noid", &CLSID_DirectMusicSegment, 0);
    fake_body(NULL, NULL, NULL, M_LOADED);
    close_list(o);
    o = cobl(L"badform", &CLSID_DirectMusicSegment, 0);
    n = open_list(FOURCC_RIFF, mmioFOURCC('X', 'X', 'X', 'X'));
    chunk(FOURCC_JUNK, "xx", 2);
    close_list(n);
    chunk(FOURCC_JUNK, "yy", 2);
    close_list(o);
    o = cobl(L"memref", &CLSID_DirectMusicSegment, 0);
    dmrf(&CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY, NULL, NULL, NULL);
    close_list(o);
    o = cobl(L"emb", &CLSID_DirectMusicAudioPathConfig, DMUS_CONTAINED_OBJF_KEEP);
    fake_body(&G_E1, L"emb one", L"embcat", M_LOADED | M_GETLOADER);
    close_list(o);
    o = cobl(L"nested", &CLSID_DirectMusicContainer, DMUS_CONTAINED_OBJF_KEEP);
    n = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
    cont_head(DMUS_CONTAINER_NOLOADS, &G_N, NULL, L"nested");
    close_list(n);
    close_list(o);
    unknowns();
    close_list(cosl);
    unknowns();
    close_list(riff);
    return take();
}

/* NOLOADS: nothing is loaded; an alias longer than DMUS_MAX_FILENAME; a reference by name and
 * file and one by GUID to classes nothing registers objects for. */
static struct blob container_three(void)
{
    DWORD riff, cosl, o;
    WCHAR alias[271];
    int i;
    for (i = 0; i < 270; i++)
        alias[i] = 'a' + i % 26;
    alias[270] = 0;
    rn = 0;
    riff = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
    cont_head(DMUS_CONTAINER_NOLOADS, NULL, L"three", NULL);
    cosl = open_list(FOURCC_LIST, DMUS_FOURCC_CONTAINED_OBJECTS_LIST);
    o = cobl(alias, &CLSID_DirectMusicSegment, 0);
    dmrf(&CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_NAME | DMUS_OBJ_FILENAME, NULL,
         L"refname", L"dmlp_nowhere.seg");
    close_list(o);
    o = cobl(L"band", &CLSID_DirectMusicBand, 0);
    dmrf(&CLSID_DirectMusicBand, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT, &G_B, NULL, NULL);
    close_list(o);
    close_list(cosl);
    close_list(riff);
    return take();
}

static void container_enum(IDirectMusicContainer *c, const char *tag)
{
    static const GUID *classes[] = {&GUID_DirectMusicAllTypes, &CLSID_DirectMusicSegment,
                                    &CLSID_DirectMusicBand, &CLSID_DirectMusicContainer};
    DMUS_OBJECTDESC d;
    WCHAR alias[DMUS_MAX_FILENAME];
    char t[80];
    DWORD i;
    int k;
    HRESULT hr;

    HR("  enum NULL desc", IDirectMusicContainer_EnumObject(c, &GUID_DirectMusicAllTypes, 0, NULL, NULL));
    memset(&d, 0, sizeof(d));
    d.dwSize = sizeof(d) - 1;
    HR("  enum bad dwSize", IDirectMusicContainer_EnumObject(c, &GUID_DirectMusicAllTypes, 0, &d, NULL));
    for (k = 0; k < 4; k++)
        for (i = 0; i < 8; i++)
        {
            memset(&d, 0, sizeof(d));
            d.dwSize = sizeof(d);
            memset(alias, 0, sizeof(alias));
            alias[0] = '#';
            hr = IDirectMusicContainer_EnumObject(c, classes[k], i, &d, k == 3 ? NULL : alias);
            sprintf(t, "  %s class%d %lu hr=%08lx alias='%s' len=%d", tag, k, i, (unsigned long)hr,
                    an(alias, 12), lstrlenW(alias));
            if (hr == S_FALSE)
            {
                printf("%s\n", t);
                break;
            }
            pdesc(t, &d);
        }
}

static void container_object(IDirectMusicContainer *c, struct blob b)
{
    IDirectMusicObject *obj = NULL;
    IPersistStream *ps = NULL;
    IUnknown *unk = NULL;
    void *out = &out;
    DMUS_OBJECTDESC d;
    CLSID cls;
    IStream *s;
    HRESULT hr;

    hr = IDirectMusicContainer_QueryInterface(c, &IID_IUnknown, (void **)&unk);
    printf("  qi unknown hr=%08lx same=%d\n", (unsigned long)hr, (void *)unk == (void *)c);
    if (unk)
        IUnknown_Release(unk);
    hr = IDirectMusicContainer_QueryInterface(c, &IID_IDirectMusicLoader, &out);
    printf("  qi loader hr=%08lx out=%s\n", (unsigned long)hr, out ? "set" : "NULL");
    HR("  qi object", IDirectMusicContainer_QueryInterface(c, &IID_IDirectMusicObject, (void **)&obj));
    HR("  qi persist", IDirectMusicContainer_QueryInterface(c, &IID_IPersistStream, (void **)&ps));
    if (obj)
    {
        desc_init(&d, 0, NULL);
        HR("  descriptor", IDirectMusicObject_GetDescriptor(obj, &d));
        pdesc("  ->", &d);
        HR("  parse NULL stream", IDirectMusicObject_ParseDescriptor(obj, NULL, &d));
        s = ustream_new(b.p, b.n, NULL, 0);
        HR("  parse NULL desc", IDirectMusicObject_ParseDescriptor(obj, s, NULL));
        d.dwSize = 0;
        HR("  parse dwSize 0", IDirectMusicObject_ParseDescriptor(obj, s, &d));
        desc_init(&d, 0, NULL);
        HR("  parse", IDirectMusicObject_ParseDescriptor(obj, s, &d));
        pdesc("  ->", &d);
        IStream_Release(s);
        s = ustream_new(dls_empty, sizeof(dls_empty), NULL, 0);
        desc_init(&d, 0, NULL);
        HR("  parse a dls", IDirectMusicObject_ParseDescriptor(obj, s, &d));
        IStream_Release(s);
        IDirectMusicObject_Release(obj);
    }
    if (ps)
    {
        memset(&cls, 0, sizeof(cls));
        HR("  classid", IPersistStream_GetClassID(ps, &cls));
        printf("  clsid %08lx\n", cls.Data1);
        HR("  isdirty", IPersistStream_IsDirty(ps));
        HR("  save", IPersistStream_Save(ps, NULL, FALSE));
        HR("  sizemax", IPersistStream_GetSizeMax(ps, NULL));
        s = ustream_new(b.p, b.n, NULL, 0);
        HR("  load again", IPersistStream_Load(ps, s));
        IStream_Release(s);
        IPersistStream_Release(ps);
    }
}

static void containers(IDirectMusicLoader8 *l)
{
    struct blob two = container_two(), one = container_one(), three = container_three();
    IDirectMusicContainer *c;
    IPersistStream *ps = NULL;
    void *o;
    IStream *s;

    /* The reference in container two finds alpha cached by GUID. */
    o = get_mem(l, "get alpha for container", &CLSID_DirectMusicSegment, blob_a, &IID_IDirectMusicObject);
    release("  ", o);

    c = get_mem(l, "get container two", &CLSID_DirectMusicContainer, two, &IID_IDirectMusicContainer);
    if (c)
    {
        container_enum(c, "two");
        container_object(c, two);
        enum_loader(l, "with container two", &GUID_DirectMusicAllTypes, 0);
        o = get_by(l, "get container two by guid", &CLSID_DirectMusicContainer,
                   DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT, &G_C2, NULL, NULL, NULL, &IID_IDirectMusicContainer);
        printf("  same=%d\n", o == (void *)c);
        release("  ", o);
        /* Out of the cache, then the last reference: the container releases what it loaded. */
        HR("container two release from cache", IDirectMusicLoader8_ReleaseObjectByUnknown(l, (IUnknown *)c));
        release("container two", c);
    }
    enum_loader(l, "after container two", &GUID_DirectMusicAllTypes, 0);

    /* S_PARTIALLOAD is not S_OK: the loader drops the container and returns no object. */
    c = get_mem(l, "get container one", &CLSID_DirectMusicContainer, one, &IID_IDirectMusicContainer);
    release("container one", c);
    enum_loader(l, "after container one", &GUID_DirectMusicAllTypes, 0);

    c = get_mem(l, "get container three", &CLSID_DirectMusicContainer, three, &IID_IDirectMusicContainer);
    if (c)
    {
        container_enum(c, "three");
        release("container three", c);
    }

    {
        DWORD riff;
        static BYTE not_riff[] = {'L', 'I', 'S', 'T', 4, 0, 0, 0, 'D', 'M', 'C', 'N'};
        struct blob nr = {not_riff, sizeof(not_riff)}, wf;
        rn = 0;
        riff = open_list(FOURCC_RIFF, mmioFOURCC('X', 'X', 'X', 'X'));
        chunk(FOURCC_JUNK, "ab", 2);
        close_list(riff);
        wf = take();
        o = get_mem(l, "get container wrong form", &CLSID_DirectMusicContainer, wf, &IID_IDirectMusicContainer);
        release("  ", o);
        o = get_mem(l, "get container not riff", &CLSID_DirectMusicContainer, nr, &IID_IDirectMusicContainer);
        release("  ", o);
    }

    /* A container loaded directly, through a stream of the probe's own that answers
     * IDirectMusicGetLoader: the partial load leaves an object to enumerate. */
    if (SUCCEEDED(IClassFactory_CreateInstance(cf_container, NULL, &IID_IPersistStream, (void **)&ps)))
    {
        HR("direct load NULL", IPersistStream_Load(ps, NULL));
        s = ustream_new(one.p, one.n, NULL, 0);
        HR("direct load no getloader", IPersistStream_Load(ps, s));
        IStream_Release(s);
        s = ustream_new(one.p, one.n, (IDirectMusicLoader *)l, 0);
        HR("direct load one", IPersistStream_Load(ps, s));
        printf("  own stream release %lu\n", IStream_Release(s));
        if (SUCCEEDED(IPersistStream_QueryInterface(ps, &IID_IDirectMusicContainer, (void **)&c)))
        {
            container_enum(c, "direct");
            IDirectMusicContainer_Release(c);
        }
        printf("direct container release %lu\n", IPersistStream_Release(ps));
    }
    {
        IUnknown *unk = (IUnknown *)SENTINEL;
        HRESULT hr = IClassFactory_CreateInstance(cf_container, NULL, &IID_IDirectMusicLoader, (void **)&unk);
        printf("container bad iid hr=%08lx out=%s\n", (unsigned long)hr,
               unk == SENTINEL ? "untouched" : unk ? "set" : "NULL");
    }
    enum_loader(l, "after containers", &GUID_DirectMusicAllTypes, 0);
}

/* ---- files: a scratch directory under %TEMP% ---- */

static WCHAR dir[MAX_PATH];
static const WCHAR *files[] = {L"dmlp_b.seg", L"dmlp_c.seg", L"dmlp_d.txt", L"dmlp_cont.dmc"};

static void path_of(WCHAR *out, const WCHAR *name)
{
    lstrcpyW(out, dir);
    lstrcatW(out, L"\\");
    lstrcatW(out, name);
}

static void scratch_clean(void)
{
    WCHAR p[MAX_PATH];
    unsigned i;
    for (i = 0; i < sizeof(files) / sizeof(files[0]); i++)
    {
        path_of(p, files[i]);
        DeleteFileW(p);
    }
    RemoveDirectoryW(dir);
}

static int write_file(const WCHAR *name, struct blob b)
{
    WCHAR p[MAX_PATH];
    DWORD done = 0;
    HANDLE h;
    path_of(p, name);
    h = CreateFileW(p, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (h == INVALID_HANDLE_VALUE)
        return 0;
    WriteFile(h, b.p, b.n, &done, NULL);
    CloseHandle(h);
    return done == b.n;
}

static void file_tests(void)
{
    static BYTE text[] = "hello, not a riff";
    struct blob txt = {text, sizeof(text) - 1}, cont;
    IDirectMusicLoader8 *l;
    WCHAR p[MAX_PATH], tmp[MAX_PATH];
    DMUS_OBJECTDESC d;
    DWORD riff, cosl, o;
    void *obj;
    int ok;

    GetTempPathW(MAX_PATH, tmp);
    lstrcpyW(dir, tmp);
    lstrcatW(dir, L"dmlprobe");
    /* The C stores a search path in malloc(MAX_PATH) BYTES: stay well inside it. */
    if (lstrlenW(dir) > 100)
    {
        printf("temp path too long, file tests skipped\n");
        return;
    }
    scratch_clean();
    ok = CreateDirectoryW(dir, NULL);
    rn = 0;
    riff = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
    cont_head(0, NULL, NULL, L"file container");
    cosl = open_list(FOURCC_LIST, DMUS_FOURCC_CONTAINED_OBJECTS_LIST);
    o = cobl(L"rc", &CLSID_DirectMusicSegment, 0);
    dmrf(&CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME, NULL, NULL, L"dmlp_c.seg");
    close_list(o);
    o = cobl(L"rb", &CLSID_DirectMusicSegment, DMUS_CONTAINED_OBJF_KEEP);
    dmrf(&CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT, &G_FB, NULL, NULL);
    close_list(o);
    close_list(cosl);
    close_list(riff);
    cont = take();
    ok = ok && write_file(files[0], fake_blob(&G_FB, L"file b", NULL, M_LOADED | M_TORTURE | M_FILE | M_GETLOADER));
    ok = ok && write_file(files[1], fake_blob(&G_FC, L"file c", L"files", M_LOADED));
    ok = ok && write_file(files[2], txt);
    ok = ok && write_file(files[3], cont);
    printf("scratch files ok=%d\n", ok);
    if (!ok)
        return;

    if (!(l = new_loader("file loader")))
        return;
    HR("search NULL", IDirectMusicLoader8_SetSearchDirectory(l, &CLSID_DirectMusicSegment, NULL, FALSE));
    HR("search empty", IDirectMusicLoader8_SetSearchDirectory(l, &CLSID_DirectMusicSegment, (WCHAR *)L"", FALSE));
    HR("search empty again", IDirectMusicLoader8_SetSearchDirectory(l, &CLSID_DirectMusicSegment, (WCHAR *)L"", FALSE));
    obj = get_by(l, "get relative, empty search path", &CLSID_DirectMusicSegment,
                 DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME, NULL, NULL, NULL, files[1], &IID_IDirectMusicObject);
    release("  ", obj);
    lstrcpyW(p, dir);
    lstrcatW(p, L"\\nosuchdir");
    HR("search missing dir", IDirectMusicLoader8_SetSearchDirectory(l, &CLSID_DirectMusicSegment, p, FALSE));
    path_of(p, files[1]);
    HR("search a file", IDirectMusicLoader8_SetSearchDirectory(l, &CLSID_DirectMusicSegment, p, FALSE));
    HR("search dir", IDirectMusicLoader8_SetSearchDirectory(l, &CLSID_DirectMusicSegment, dir, FALSE));
    HR("search dir again", IDirectMusicLoader8_SetSearchDirectory(l, &CLSID_DirectMusicSegment, dir, TRUE));
    HR("search bogus class", IDirectMusicLoader8_SetSearchDirectory(l, &G_BOGUS, dir, FALSE));
    lstrcpyW(p, dir);
    lstrcatW(p, L"\\");
    HR("search all types", IDirectMusicLoader8_SetSearchDirectory(l, &GUID_DirectMusicAllTypes, p, FALSE));

    obj = get_by(l, "get relative c", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME,
                 NULL, NULL, NULL, files[1], &IID_IDirectMusicObject);
    release("  ", obj);
    obj = get_by(l, "get relative c again", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME,
                 NULL, NULL, NULL, files[1], &IID_IDirectMusicObject);
    release("  ", obj);
    /* AudioPathConfig has no path of its own: the all-types one (with its trailing '\'). */
    obj = get_by(l, "get relative c as audiopath", &CLSID_DirectMusicAudioPathConfig,
                 DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME | DMUS_OBJ_NAME, NULL, L"other", NULL, files[1],
                 &IID_IDirectMusicObject);
    release("  ", obj);
    path_of(p, files[0]);
    obj = get_by(l, "get full b", &CLSID_DirectMusicSegment,
                 DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH, NULL, NULL, NULL, p,
                 &IID_IDirectMusicObject);
    release("  ", obj);
    obj = get_by(l, "get full b again", &CLSID_DirectMusicSegment,
                 DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH, NULL, NULL, NULL, p,
                 &IID_IDirectMusicObject);
    release("  ", obj);
    obj = get_by(l, "get missing file", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME,
                 NULL, NULL, NULL, L"dmlp_missing.seg", &IID_IDirectMusicObject);
    release("  ", obj);
    obj = get_by(l, "get text file", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME,
                 NULL, NULL, NULL, files[2], &IID_IDirectMusicObject);
    release("  ", obj);

    /* SetObject by file. */
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME, &CLSID_DirectMusicAudioPathConfig);
    lstrcpyW(d.wszFileName, files[1]);
    HR("set relative c", IDirectMusicLoader8_SetObject(l, &d));
    pdesc("  ->", &d);
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME, &CLSID_DirectMusicSegment);
    lstrcpyW(d.wszFileName, files[2]);
    HR("set text file", IDirectMusicLoader8_SetObject(l, &d));

    /* ScanDirectory: in file-system order, so the parses are only counted. */
    quiet = 1;
    quiet_parses = 0;
    HR("scan seg", IDirectMusicLoader8_ScanDirectory(l, &CLSID_DirectMusicSegment, (WCHAR *)L"seg", NULL));
    printf("  parses %d\n", quiet_parses);
    quiet_parses = 0;
    HR("scan *", IDirectMusicLoader8_ScanDirectory(l, &CLSID_DirectMusicAudioPathConfig, (WCHAR *)L"*", NULL));
    printf("  parses %d\n", quiet_parses);
    quiet = 0;
    HR("scan nomatch", IDirectMusicLoader8_ScanDirectory(l, &CLSID_DirectMusicSegment, (WCHAR *)L"nomatch", NULL));
    HR("scan NULL ext", IDirectMusicLoader8_ScanDirectory(l, &CLSID_DirectMusicSegment, NULL, NULL));
    HR("scan all types", IDirectMusicLoader8_ScanDirectory(l, &GUID_DirectMusicAllTypes, (WCHAR *)L"seg", NULL));
    HR("scan bogus class", IDirectMusicLoader8_ScanDirectory(l, &G_BOGUS, (WCHAR *)L"seg", NULL));
    enum_loader(l, "scanned segments", &CLSID_DirectMusicSegment, 1);
    enum_loader(l, "scanned audiopaths", &CLSID_DirectMusicAudioPathConfig, 1);
    obj = get_by(l, "get scanned by name", &CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_NAME,
                 NULL, L"file c", NULL, NULL, &IID_IDirectMusicObject);
    release("  ", obj);

    /* LoadObjectFromFile: a full path, a name only the loader's path finds, a missing one. */
    path_of(p, files[0]);
    obj = NULL;
    HR("loadfromfile full b", IDirectMusicLoader8_LoadObjectFromFile(l, &CLSID_DirectMusicSegment,
                                                                     &IID_IDirectMusicObject, p, &obj));
    printf("  fake%d\n", obj_id(obj));
    release("  ", obj);
    obj = NULL;
    HR("loadfromfile c", IDirectMusicLoader8_LoadObjectFromFile(l, &CLSID_DirectMusicSegment,
                                                                &IID_IDirectMusicObject, (WCHAR *)files[1], &obj));
    printf("  fake%d\n", obj_id(obj));
    release("  ", obj);
    obj = SENTINEL;
    HR("loadfromfile missing", IDirectMusicLoader8_LoadObjectFromFile(l, &CLSID_DirectMusicSegment,
                                                                      &IID_IDirectMusicObject, (WCHAR *)L"dmlp_missing.seg", &obj));
    printf("  out=%s\n", obj == SENTINEL ? "untouched" : obj ? "set" : "NULL");

    /* A container from a file, references only (an embedded object would keep the file open
     * in a clone the loader never releases). */
    obj = get_by(l, "get file container", &CLSID_DirectMusicContainer, DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME,
                 NULL, NULL, NULL, files[3], &IID_IDirectMusicContainer);
    if (obj)
    {
        container_enum(obj, "file");
        HR("file container release from cache", IDirectMusicLoader8_ReleaseObjectByUnknown(l, obj));
        release("file container", obj);
    }
    enum_loader(l, "files", &GUID_DirectMusicAllTypes, 1);
    HR("clear all", IDirectMusicLoader8_ClearCache(l, &GUID_DirectMusicAllTypes));
    enum_loader(l, "files cleared", &GUID_DirectMusicAllTypes, 1);
    scratch_clean();
}

/* ---- the calls the C cannot survive (or that are undefined in it) ---- */

static void invalid_calls(IDirectMusicLoader8 *l)
{
    DMUS_OBJECTDESC d;
    IUnknown *unk;
    void *o;
    DWORD riff, cosl, ob, unfo;
    struct blob b;
    WCHAR alias[DMUS_MAX_FILENAME], longname[80];
    int i;

    printf("invalid calls\n");
    /* A seek before the start of a memory stream, then a read: the C reads before the data
     * (loaderstream.c:556-562, 534). */
    o = get_mem(l, "inv get evil", &CLSID_DirectMusicSegment, fake_blob(NULL, L"evil", NULL, M_EVIL),
                &IID_IDirectMusicObject);
    release("  ", o);
    /* A memory descriptor without data whose length matches a cached memory alias: memcmp on
     * NULL (loader.c:216). */
    desc_init(&d, DMUS_OBJ_CLASS | DMUS_OBJ_MEMORY, &CLSID_DirectMusicSegment);
    d.llMemLength = blob_a.n;
    set_mem(l, "inv set alpha alias", &CLSID_DirectMusicSegment, blob_a, 0, NULL);
    get(l, "inv get memory NULL data same length", &d, &IID_IDirectMusicObject);
    /* A class outside the table: 1 << -1 (loader.c:98, from 428 and 762). */
    HR("inv enable cache bogus class", IDirectMusicLoader8_EnableCache(l, &G_BOGUS, TRUE));
    {
        DWORD cookie = 0;
        if (SUCCEEDED(CoRegisterClassObject(&CLSID_DirectMusicBandTrack, (IUnknown *)&ff_trk.IClassFactory_iface,
                                            CLSCTX_INPROC_SERVER, REGCLS_MULTIPLEUSE, &cookie)))
        {
            o = get_mem(l, "inv get class outside the table", &CLSID_DirectMusicBandTrack,
                        fake_blob(NULL, L"track", NULL, M_LOADED), &IID_IDirectMusicObject);
            release("  ", o);
            CoRevokeClassObject(cookie);
        }
    }
    /* A container name and category without a terminator: 128 bytes read into 64 WCHARs
     * (container.c:329, 359), copied on with lstrcpyW (loader.c:124-125). */
    for (i = 0; i < 70; i++)
        longname[i] = 'A' + i % 26;
    longname[70] = 0;
    rn = 0;
    riff = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
    {
        DMUS_IO_CONTAINER_HEADER h = {DMUS_CONTAINER_NOLOADS};
        chunk(DMUS_FOURCC_CONTAINER_CHUNK, &h, sizeof(h));
    }
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, longname);
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wchunk(DMUS_FOURCC_UNAM_CHUNK, longname);
    close_list(unfo);
    /* An entry with no alias: EnumObject with an alias buffer copies from NULL
     * (container.c:171-172). */
    cosl = open_list(FOURCC_LIST, DMUS_FOURCC_CONTAINED_OBJECTS_LIST);
    ob = cobl(NULL, &CLSID_DirectMusicSegment, 0);
    dmrf(&CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT, &G_B, NULL, NULL);
    close_list(ob);
    close_list(cosl);
    close_list(riff);
    b = take();
    o = get_mem(l, "inv get long names", &CLSID_DirectMusicContainer, b, &IID_IDirectMusicContainer);
    if (o)
    {
        HR("inv enum no alias", IDirectMusicContainer_EnumObject((IDirectMusicContainer *)o,
                                                                 &GUID_DirectMusicAllTypes, 0, &d, alias));
        release("  ", o);
    }
    enum_loader(l, "inv long names", &CLSID_DirectMusicContainer, 0);
    /* Four bytes: the first Read fails and the C switches on an uninitialized chunk
     * (container.c:246, 279-281). */
    {
        static BYTE four[] = {'R', 'I', 'F', 'F'};
        struct blob f4 = {four, sizeof(four)};
        o = get_mem(l, "inv get container 4 bytes", &CLSID_DirectMusicContainer, f4, &IID_IDirectMusicContainer);
        release("  ", o);
    }
    /* A 16-byte container header read into the 4-byte one: the C overwrites the fields after
     * it, pContainedObjects among them (container.c:298). */
    rn = 0;
    riff = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
    {
        static const BYTE zeros[16];
        chunk(DMUS_FOURCC_CONTAINER_CHUNK, zeros, sizeof(zeros));
    }
    cosl = open_list(FOURCC_LIST, DMUS_FOURCC_CONTAINED_OBJECTS_LIST);
    ob = cobl(L"x", &CLSID_DirectMusicSegment, 0);
    dmrf(&CLSID_DirectMusicSegment, DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT, &G_B, NULL, NULL);
    close_list(ob);
    close_list(cosl);
    close_list(riff);
    o = get_mem(l, "inv get container big header", &CLSID_DirectMusicContainer, take(), &IID_IDirectMusicContainer);
    release("  ", o);
    /* An embedded real object (a band) the container does not keep: the loader never caches a
     * stream-only object, so the container's pointer dangles, and its release calls
     * GetDescriptor on the freed band (container.c:82-84, loader.c:716). */
    rn = 0;
    riff = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
    {
        DMUS_IO_CONTAINER_HEADER h = {0};
        DWORD dmbd;
        chunk(DMUS_FOURCC_CONTAINER_CHUNK, &h, sizeof(h));
        cosl = open_list(FOURCC_LIST, DMUS_FOURCC_CONTAINED_OBJECTS_LIST);
        ob = cobl(L"band", &CLSID_DirectMusicBand, 0);
        dmbd = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
        chunk(DMUS_FOURCC_GUID_CHUNK, &G_B, sizeof(GUID));
        close_list(dmbd);
        close_list(ob);
        close_list(cosl);
    }
    close_list(riff);
    o = get_mem(l, "inv get container with band", &CLSID_DirectMusicContainer, take(), &IID_IDirectMusicContainer);
    release("  container", o);

    /* NULL pointers the C dereferences. */
    HR("inv cache NULL", IDirectMusicLoader8_CacheObject(l, NULL));                  /* loader.c:683 */
    HR("inv enum NULL", IDirectMusicLoader8_EnumObject(l, &GUID_DirectMusicAllTypes, 0, NULL)); /* loader.c:791 */
    HR("inv qi NULL out", IDirectMusicLoader8_QueryInterface(l, &IID_IUnknown, NULL)); /* loader.c:146 */
    desc_init(&d, 0, NULL);
    HR("inv get no class NULL out", IDirectMusicLoader8_GetObject(l, &d, &IID_IDirectMusicObject, NULL)); /* loader.c:296 */
    HR("inv get NULL desc", IDirectMusicLoader8_GetObject(l, NULL, &IID_IDirectMusicObject, (void **)&unk)); /* loader.c:294 */
    HR("inv set NULL desc", IDirectMusicLoader8_SetObject(l, NULL));                  /* loader.c:477 */
    HR("inv scan NULL class", IDirectMusicLoader8_ScanDirectory(l, NULL, (WCHAR *)L"seg", NULL)); /* loader.c:90, from 625 */
    HR("inv create NULL out", IClassFactory_CreateInstance(cf_loader, NULL, &IID_IDirectMusicLoader8, NULL)); /* loader.c:918 */
    HR("inv aggregated NULL out", IClassFactory_CreateInstance(cf_container, (IUnknown *)cf_container, &IID_IUnknown, NULL)); /* dmloader_main.c:90 */
    HR("inv class object NULL out", ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectMusicLoader, &IID_IClassFactory, NULL)); /* dmloader_main.c:123 */
}

/* ---- main ---- */

static void reg(const char *tag, REFCLSID clsid, IClassFactory *cf, DWORD *cookie)
{
    HRESULT hr = CoRegisterClassObject(clsid, (IUnknown *)cf, CLSCTX_INPROC_SERVER, REGCLS_MULTIPLEUSE, cookie);
    printf("register %s hr=%08lx\n", tag, (unsigned long)hr);
}

int main(int argc, char **argv)
{
    IDirectMusicLoader8 *l, *l2;
    IUnknown *unk;
    DWORD ck_loader = 0, ck_container = 0;
    WCHAR tmp[MAX_PATH];
    HRESULT hr;
    int i;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dmloader");
    CoInitialize(NULL);

    HR("class object bogus", ((GETCLASS)dx_proc("DllGetClassObject"))(&IID_IUnknown, &IID_IClassFactory, (void **)&unk));
    HR("class object loader bad iid", ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectMusicLoader, &IID_IUnknown, (void **)&unk));
    HR("class object container bad iid", ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectMusicContainer, &IID_IUnknown, (void **)&unk));
    cf_loader = factory(&CLSID_DirectMusicLoader, "loader");
    cf_container = factory(&CLSID_DirectMusicContainer, "container");
    if (!cf_loader || !cf_container)
        return 1;
    factory_checks(cf_loader, "loader factory");
    factory_checks(cf_container, "container factory");
    printf("factories distinct=%d\n", cf_loader != cf_container);

    /* The loader CoCreates containers: route that to this variant's own container. */
    reg("container", &CLSID_DirectMusicContainer, cf_container, &ck_container);
    reg("loader", &CLSID_DirectMusicLoader, cf_loader, &ck_loader);
    reg("segment fake", ff_seg.clsid, &ff_seg.IClassFactory_iface, &ff_seg.cookie);
    reg("audiopath fake", ff_apc.clsid, &ff_apc.IClassFactory_iface, &ff_apc.cookie);
    reg("chordmap fake", ff_chm.clsid, &ff_chm.IClassFactory_iface, &ff_chm.cookie);
    {
        IDirectMusicContainer *c = NULL;
        hr = CoCreateInstance(&CLSID_DirectMusicContainer, NULL, CLSCTX_INPROC_SERVER,
                              &IID_IDirectMusicContainer, (void **)&c);
        printf("cocreate container hr=%08lx\n", (unsigned long)hr);
        if (c)
            printf("cocreated container release %lu\n", IDirectMusicContainer_Release(c));
    }

    l = NULL;
    hr = IClassFactory_CreateInstance(cf_loader, NULL, &IID_IDirectMusicLoader8, (void **)&l);
    printf("dmloader create hr=%08lx\n", (unsigned long)hr);
    if (!l)
        return 1;
    loaders[nloaders++] = l;
    {
        IDirectMusicLoader *l1 = NULL;
        hr = IClassFactory_CreateInstance(cf_loader, NULL, &IID_IDirectMusicLoader, (void **)&l1);
        printf("loader v1 create hr=%08lx\n", (unsigned long)hr);
        if (l1)
            loaders[nloaders++] = (IDirectMusicLoader8 *)l1;
    }

    loader_basics(l);
    getobject_errors(l, fake_blob(NULL, L"plain", NULL, M_LOADED));
    memory_objects(l);
    setobject_cache(l);
    stream_source(l);
    real_objects(l);
    containers(l);
    file_tests();

    if (invalid && (l2 = new_loader("invalid loader")))
        invalid_calls(l2);

    /* The search path of a class past the first seven of the loader's table. */
    GetTempPathW(MAX_PATH, tmp);
    if (lstrlenW(tmp) < 100 && (l2 = new_loader("late loader")))
    {
        HR("search script", IDirectMusicLoader8_SetSearchDirectory(l2, &CLSID_DirectMusicScript, tmp, FALSE));
        HR("search script again", IDirectMusicLoader8_SetSearchDirectory(l2, &CLSID_DirectMusicScript, tmp, FALSE));
        HR("search wave", IDirectMusicLoader8_SetSearchDirectory(l2, &CLSID_DirectSoundWave, tmp, FALSE));
    }

    /* Last: everything that destroys a loader. A loader that cached a container holds itself
     * (container -> stream -> loader) and never reaches 0. */
    unk = (IUnknown *)SENTINEL;
    hr = IClassFactory_CreateInstance(cf_loader, NULL, &IID_IClassFactory, (void **)&unk);
    printf("loader bad iid hr=%08lx out=%s\n", (unsigned long)hr,
           unk == SENTINEL ? "untouched" : unk ? "set" : "NULL");
    for (i = 0; i < nloaders; i++)
        printf("loader#%d release %lu\n", i, IDirectMusicLoader8_Release(loaders[i]));
    CoRevokeClassObject(ff_seg.cookie);
    CoRevokeClassObject(ff_apc.cookie);
    CoRevokeClassObject(ff_chm.cookie);
    CoRevokeClassObject(ck_loader);
    CoRevokeClassObject(ck_container);
    HR("can unload", ((CANUNLOAD)dx_proc("DllCanUnloadNow"))());
    CoUninitialize();
    printf("probe done\n");
    return 0;
}
