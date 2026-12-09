/* modrun probe: dmcompos (dll/directx/wine/dmcompos -> dmcompos-rust) against its pre-flip C.
 *
 * Grades every class DllGetClassObject serves -- chordmap, composer, chordmap track, template
 * (always refused) and signpost track: the factories, each object's QueryInterface table and
 * shared refcount, the chordmap's IDirectMusicObject (Get/SetDescriptor, ParseDescriptor) and
 * its hand-rolled IPersistStream::Load over in-memory RIFF streams (a full form, INFO-style
 * names in the UNFO list, unknown chunks and lists, a wrong form, a non-RIFF, a header-only
 * form, a truncated one, an empty UNFO list that swallows the next chunk), the composer's
 * ComposeSegmentFromTemplate against a fake segment that prints what it is asked for, the
 * composer stubs, and both tracks' parameter tables and stubs. The shared stream/descriptor
 * helpers are dmusic's dmobject.c, kept C in both variants. Only values are printed --
 * HRESULTs, flags, counts, GUID Data1-3, stream offsets -- never a pointer, so the outputs
 * diff byte for byte. */
#include "dx_probe.h"
#include <objbase.h>
#include <dmusici.h>
#include <dmusicf.h>

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);

static int invalid;

/* What a call left in an out-pointer that was preset to `sentinel`. */
static const char *state(const void *p, const void *sentinel)
{
    return !p ? "null" : p == sentinel ? "untouched" : "set";
}

static char sentinel_obj[16];
#define SENTINEL ((void *)sentinel_obj)

static void print_guid(const char *tag, const GUID *g)
{
    printf("%s %08lx-%04x-%04x\n", tag, (unsigned long)g->Data1, g->Data2, g->Data3);
}

/* ---- RIFF builder (as dmband.c); every chunk here has an even size, because the chordmap's
 * Load reads chunk data byte-exact and never skips a pad byte ---- */

static BYTE riff[2048];
static DWORD riff_len;

static void put(const void *data, DWORD size)
{
    memcpy(riff + riff_len, data, size);
    riff_len += size;
}

static DWORD open_list(FOURCC id, FOURCC type)
{
    DWORD at = riff_len, zero = 0;
    put(&id, 4);
    put(&zero, 4);
    put(&type, 4);
    return at;
}

static void close_list(DWORD at)
{
    DWORD size = riff_len - at - 8;
    memcpy(riff + at + 4, &size, 4);
}

static void set_size(DWORD at, DWORD size)
{
    memcpy(riff + at + 4, &size, 4);
}

static void chunk(FOURCC id, const void *data, DWORD size)
{
    put(&id, 4);
    put(&size, 4);
    put(data, size);
    if (size & 1)
        riff[riff_len++] = 0;
}

static void wchunk(FOURCC id, const WCHAR *s)
{
    chunk(id, s, (DWORD)(wcslen(s) + 1) * sizeof(WCHAR));
}

static IStream *stream_of(const void *bytes, size_t size)
{
    IStream *s = NULL;
    HGLOBAL h = GlobalAlloc(GMEM_MOVEABLE, size ? size : 1);
    memcpy(GlobalLock(h), bytes, size);
    GlobalUnlock(h);
    CreateStreamOnHGlobal(h, TRUE, &s);
    return s;
}

static unsigned long stream_pos(IStream *s)
{
    LARGE_INTEGER zero = {{0}};
    ULARGE_INTEGER pos;
    pos.QuadPart = 0;
    IStream_Seek(s, zero, STREAM_SEEK_CUR, &pos);
    return (unsigned long)pos.QuadPart;
}

static const GUID guid_a = {0x11223344, 0x5566, 0x7788, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID guid_b = {0xa1b2c3d4, 0xe5f6, 0x0718, {9, 10, 11, 12, 13, 14, 15, 16}};

/* ---- descriptors ---- */

/* A wide string as ASCII ('?' past 0x7e), at most `max` characters. */
static void print_w(const WCHAR *w, int max)
{
    int i;
    for (i = 0; i < max && w[i]; i++)
        putchar(w[i] >= 0x20 && w[i] < 0x7f ? (char)w[i] : '?');
}

static void print_desc(const char *tag, const DMUS_OBJECTDESC *d)
{
    printf("%s size=%lu valid=%lx class=%08lx object=%08lx-%04x-%04x ver=%lx.%lx date=%lx.%lx\n",
           tag, (unsigned long)d->dwSize, (unsigned long)d->dwValidData,
           (unsigned long)d->guidClass.Data1, (unsigned long)d->guidObject.Data1,
           d->guidObject.Data2, d->guidObject.Data3, (unsigned long)d->vVersion.dwVersionMS,
           (unsigned long)d->vVersion.dwVersionLS, (unsigned long)d->ftDate.dwHighDateTime,
           (unsigned long)d->ftDate.dwLowDateTime);
    printf("  name='");
    print_w(d->wszName, DMUS_MAX_NAME);
    printf("' %08lx cat='", dx_hash(d->wszName, sizeof(d->wszName)));
    print_w(d->wszCategory, DMUS_MAX_CATEGORY);
    printf("' %08lx file='", dx_hash(d->wszCategory, sizeof(d->wszCategory)));
    print_w(d->wszFileName, DMUS_MAX_FILENAME);
    printf("' %08lx\n", dx_hash(d->wszFileName, sizeof(d->wszFileName)));
}

/* GetDescriptor copies the object's own dwSize bytes; the slack keeps a larger DLL-side
 * struct from overrunning this one. */
static void get_desc(const char *tag, IDirectMusicObject *obj)
{
    union
    {
        DMUS_OBJECTDESC d;
        BYTE pad[sizeof(DMUS_OBJECTDESC) + 256];
    } u;
    HRESULT hr;
    memset(&u, 0, sizeof(u));
    hr = IDirectMusicObject_GetDescriptor(obj, &u.d);
    printf("%s get hr=%08lx\n", tag, (unsigned long)hr);
    if (SUCCEEDED(hr))
        print_desc(tag, &u.d);
}

/* ---- factories ---- */

static IClassFactory *factory(REFCLSID clsid, const char *tag)
{
    IClassFactory *cf = NULL;
    HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(clsid, &IID_IClassFactory, (void **)&cf);
    printf("%s class object hr=%08lx\n", tag, (unsigned long)hr);
    return SUCCEEDED(hr) ? cf : NULL;
}

static void *create(REFCLSID clsid, REFIID iid, const char *tag)
{
    IClassFactory *cf = factory(clsid, tag);
    void *obj = SENTINEL;
    HRESULT hr;
    if (!cf)
        return NULL;
    hr = IClassFactory_CreateInstance(cf, NULL, iid, &obj);
    printf("%s create hr=%08lx out=%s\n", tag, (unsigned long)hr, state(obj, SENTINEL));
    IClassFactory_Release(cf);
    return SUCCEEDED(hr) ? obj : NULL;
}

static const struct
{
    const CLSID *clsid;
    const char *name;
    int creates;
} classes[] = {
    {&CLSID_DirectMusicChordMap, "chordmap", 1},
    {&CLSID_DirectMusicComposer, "composer", 1},
    {&CLSID_DirectMusicChordMapTrack, "chordmaptrack", 1},
    {&CLSID_DirectMusicTemplate, "template", 0},
    {&CLSID_DirectMusicSignPostTrack, "signposttrack", 1},
};

static void factories(void)
{
    GETCLASS get = (GETCLASS)dx_proc("DllGetClassObject");
    IClassFactory *cf, *cf2;
    IUnknown *unk;
    char tag[64];
    int i;

    for (i = 0; i < (int)(sizeof(classes) / sizeof(classes[0])); i++)
    {
        const char *n = classes[i].name;
        cf = cf2 = SENTINEL;
        sprintf(tag, "%s class object", n);
        HR(tag, get(classes[i].clsid, &IID_IClassFactory, (void **)&cf));
        if (cf == SENTINEL || !cf)
            continue;
        get(classes[i].clsid, &IID_IClassFactory, (void **)&cf2);
        printf("%s factory same=%d\n", n, cf == cf2);
        unk = SENTINEL;
        sprintf(tag, "%s class object IUnknown", n);
        HR(tag, get(classes[i].clsid, &IID_IUnknown, (void **)&unk));
        printf("  out=%s\n", state(unk, SENTINEL));

        unk = SENTINEL;
        sprintf(tag, "%s factory qi IUnknown", n);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IUnknown, (void **)&unk));
        printf("  out=%s same=%d\n", state(unk, SENTINEL), unk == (IUnknown *)cf);
        unk = SENTINEL;
        sprintf(tag, "%s factory qi IClassFactory", n);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IClassFactory, (void **)&unk));
        printf("  out=%s same=%d\n", state(unk, SENTINEL), unk == (IUnknown *)cf);
        unk = SENTINEL;
        sprintf(tag, "%s factory qi Track", n);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IDirectMusicTrack, (void **)&unk));
        printf("  out=%s\n", state(unk, SENTINEL));
        sprintf(tag, "%s factory qi NULL", n);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IUnknown, NULL));
        {
            ULONG a = IClassFactory_AddRef(cf), r = IClassFactory_Release(cf);
            printf("%s factory addref %lu release %lu\n", n, a, r);
        }
        sprintf(tag, "%s lock", n);
        HR(tag, IClassFactory_LockServer(cf, TRUE));
        sprintf(tag, "%s unlock", n);
        HR(tag, IClassFactory_LockServer(cf, FALSE));

        unk = SENTINEL;
        sprintf(tag, "%s aggregated", n);
        HR(tag, IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, (void **)&unk));
        printf("  out=%s\n", state(unk, SENTINEL));
        unk = SENTINEL;
        sprintf(tag, "%s create IUnknown", n);
        HR(tag, IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, (void **)&unk));
        printf("  out=%s\n", state(unk, SENTINEL));
        if (unk && unk != SENTINEL)
            printf("  release %lu\n", IUnknown_Release(unk));
        unk = SENTINEL;
        sprintf(tag, "%s create bad iid", n);
        HR(tag, IClassFactory_CreateInstance(cf, NULL, &IID_IClassFactory, (void **)&unk));
        printf("  out=%s\n", state(unk, SENTINEL));
        if (!classes[i].creates)
        {
            /* The template stub never touches the out-pointer. */
            sprintf(tag, "%s create NULL out", n);
            HR(tag, IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, NULL));
        }
        printf("%s factory release %lu\n", n, IClassFactory_Release(cf));
    }

    cf = SENTINEL;
    HR("class object bogus", get(&IID_IUnknown, &IID_IClassFactory, (void **)&cf));
    printf("  out=%s\n", state(cf, SENTINEL));
    HR("class object bogus NULL out", get(&IID_IUnknown, &IID_IClassFactory, NULL));
    HR("class object bad iid NULL out", get(&CLSID_DirectMusicChordMap, &IID_IUnknown, NULL));
    HR("class object chordmap iid NULL out",
       get(&CLSID_DirectMusicChordMap, &IID_IDirectMusicChordMap, NULL));
}

/* ---- QueryInterface tables ---- */

struct iid_name
{
    const IID *iid;
    const char *name;
};

static const struct iid_name iids[] = {
    {&IID_IUnknown, "IUnknown"},
    {&IID_IDirectMusicChordMap, "ChordMap"},
    {&IID_IDirectMusicComposer, "Composer"},
    {&IID_IDirectMusicTrack, "Track"},
    {&IID_IDirectMusicTrack8, "Track8"},
    {&IID_IDirectMusicObject, "Object"},
    {&IID_IPersistStream, "PersistStream"},
    {&IID_IPersist, "Persist"},
    {&IID_IClassFactory, "ClassFactory"},
    {&IID_IDirectMusicSegment, "Segment"},
};

/* QueryInterface through `unk` (any of the object's interfaces) for every IID: the result,
 * what it left in the out-pointer, and which of the object's known interfaces came back. */
static void qi_table(const char *tag, IUnknown *unk, IUnknown *const *known, int nknown)
{
    int i, k;
    for (i = 0; i < (int)(sizeof(iids) / sizeof(iids[0])); i++)
    {
        IUnknown *out = SENTINEL;
        HRESULT hr = IUnknown_QueryInterface(unk, iids[i].iid, (void **)&out);
        int which = -1;
        for (k = 0; k < nknown; k++)
            if (out == known[k])
                which = k;
        printf("%s qi %s hr=%08lx out=%s iface=%d\n", tag, iids[i].name, (unsigned long)hr,
               state(out, SENTINEL), which);
        if (SUCCEEDED(hr) && out && out != SENTINEL)
            printf("  release %lu\n", IUnknown_Release(out));
    }
}

/* ---- the chordmap ---- */

static IDirectMusicChordMap *new_chordmap(void)
{
    return create(&CLSID_DirectMusicChordMap, &IID_IDirectMusicChordMap, "chordmap");
}

static void persist_basics(const char *tag, IPersistStream *ps)
{
    CLSID cls;
    char t[64];
    memset(&cls, 0, sizeof(cls));
    sprintf(t, "%s GetClassID", tag);
    HR(t, IPersistStream_GetClassID(ps, &cls));
    print_guid("  class", &cls);
    sprintf(t, "%s GetClassID NULL", tag);
    HR(t, IPersistStream_GetClassID(ps, NULL));
    sprintf(t, "%s IsDirty", tag);
    HR(t, IPersistStream_IsDirty(ps));
    sprintf(t, "%s Save NULL", tag);
    HR(t, IPersistStream_Save(ps, NULL, FALSE));
    sprintf(t, "%s GetSizeMax NULL", tag);
    HR(t, IPersistStream_GetSizeMax(ps, NULL));
    {
        ULARGE_INTEGER size;
        IStream *s = stream_of("", 0);
        size.QuadPart = 77;
        sprintf(t, "%s Save stream", tag);
        HR(t, IPersistStream_Save(ps, s, TRUE));
        sprintf(t, "%s GetSizeMax", tag);
        HR(t, IPersistStream_GetSizeMax(ps, &size));
        printf("  size=%lu pos=%lu\n", (unsigned long)size.QuadPart, stream_pos(s));
        IStream_Release(s);
    }
}

static void chordmap_basics(void)
{
    IDirectMusicChordMap *map = new_chordmap();
    IDirectMusicObject *obj = NULL;
    IPersistStream *ps = NULL;
    IUnknown *known[3];
    DWORD scale;

    if (!map)
        return;
    IDirectMusicChordMap_QueryInterface(map, &IID_IDirectMusicObject, (void **)&obj);
    IDirectMusicChordMap_QueryInterface(map, &IID_IPersistStream, (void **)&ps);
    if (!obj || !ps)
    {
        printf("chordmap interfaces missing\n");
        return;
    }
    known[0] = (IUnknown *)map;
    known[1] = (IUnknown *)obj;
    known[2] = (IUnknown *)ps;
    qi_table("chordmap", (IUnknown *)map, known, 3);
    qi_table("chordmap/object", (IUnknown *)obj, known, 3);
    qi_table("chordmap/persist", (IUnknown *)ps, known, 3);
    {
        ULONG a1 = IDirectMusicChordMap_AddRef(map), a2 = IDirectMusicObject_AddRef(obj);
        ULONG a3 = IPersistStream_AddRef(ps), r1 = IPersistStream_Release(ps);
        ULONG r2 = IDirectMusicObject_Release(obj), r3 = IDirectMusicChordMap_Release(map);
        printf("chordmap addref %lu %lu %lu release %lu %lu %lu\n", a1, a2, a3, r1, r2, r3);
    }

    scale = 0x5a5a;
    HR("chordmap GetScale", IDirectMusicChordMap_GetScale(map, &scale));
    printf("  scale=%lx\n", (unsigned long)scale);
    HR("chordmap GetScale NULL", IDirectMusicChordMap_GetScale(map, NULL));

    persist_basics("chordmap", ps);

    /* IDirectMusicObject: the descriptor dmobject_init set up, then SetDescriptor. */
    get_desc("chordmap initial", obj);
    HR("chordmap GetDescriptor NULL", IDirectMusicObject_GetDescriptor(obj, NULL));
    HR("chordmap SetDescriptor NULL", IDirectMusicObject_SetDescriptor(obj, NULL));
    {
        DMUS_OBJECTDESC d;
        memset(&d, 0, sizeof(d));
        d.dwSize = sizeof(d);
        d.dwValidData = DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT | DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY |
                        DMUS_OBJ_FILENAME | DMUS_OBJ_VERSION | DMUS_OBJ_DATE;
        d.guidClass = guid_b;
        d.guidObject = guid_a;
        lstrcpyW(d.wszName, L"set name");
        lstrcpyW(d.wszCategory, L"set cat");
        lstrcpyW(d.wszFileName, L"set.cdm");
        d.vVersion.dwVersionMS = 0x10002;
        d.vVersion.dwVersionLS = 0x30004;
        d.ftDate.dwLowDateTime = 0x1234;
        d.ftDate.dwHighDateTime = 0x5678;
        HR("chordmap SetDescriptor all", IDirectMusicObject_SetDescriptor(obj, &d));
        printf("  caller valid=%lx\n", (unsigned long)d.dwValidData);
        get_desc("chordmap after set", obj);
        memset(&d, 0, sizeof(d));
        d.dwSize = sizeof(d);
        d.dwValidData = DMUS_OBJ_NAME;
        lstrcpyW(d.wszName, L"x");
        HR("chordmap SetDescriptor name", IDirectMusicObject_SetDescriptor(obj, &d));
        printf("  caller valid=%lx\n", (unsigned long)d.dwValidData);
        get_desc("chordmap after name", obj);
    }

    IPersistStream_Release(ps);
    IDirectMusicObject_Release(obj);
    printf("chordmap final release %lu\n", IDirectMusicChordMap_Release(map));
}

/* The full form: guid, vers, catg, an UNFO list with every name/ignored chunk the Load knows
 * (UNAM then an INFO-style INAM that overwrites it, the U* and I* chunks it seeks past, an
 * unknown one), an unknown LIST, a dlid and an unknown chunk. */
static void build_full(void)
{
    DMUS_VERSION ver = {0x00050006, 0x00070008};
    DWORD form, unfo, other;
    DWORD four = 0x64636261;

    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, sizeof(guid_a));
    chunk(DMUS_FOURCC_VERSION_CHUNK, &ver, sizeof(ver));
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"chords");
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wchunk(DMUS_FOURCC_UNAM_CHUNK, L"chordmap name");
    wchunk(DMUS_FOURCC_UART_CHUNK, L"artist");
    wchunk(DMUS_FOURCC_UCOP_CHUNK, L"(c)");
    wchunk(DMUS_FOURCC_USBJ_CHUNK, L"subject");
    wchunk(DMUS_FOURCC_UCMT_CHUNK, L"comment");
    wchunk(mmioFOURCC('I', 'N', 'A', 'M'), L"inam");
    chunk(mmioFOURCC('I', 'A', 'R', 'T'), &four, 4);
    chunk(mmioFOURCC('I', 'C', 'O', 'P'), &four, 4);
    chunk(mmioFOURCC('I', 'S', 'B', 'J'), &four, 4);
    chunk(mmioFOURCC('I', 'C', 'M', 'T'), &four, 4);
    chunk(mmioFOURCC('z', 'z', 'z', 'z'), "zzzzzz", 6);
    close_list(unfo);
    other = open_list(FOURCC_LIST, mmioFOURCC('a', 'b', 'c', 'd'));
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_b, sizeof(guid_b));
    close_list(other);
    chunk(mmioFOURCC('d', 'l', 'i', 'd'), &guid_b, sizeof(guid_b));
    chunk(mmioFOURCC('x', 'x', 'x', 'x'), "12345678", 8);
    close_list(form);
}

/* Load `bytes` into `map` (a fresh chordmap when NULL), then print the descriptor Load left. */
static void chordmap_load_into(IDirectMusicChordMap *map, const char *tag, const void *bytes,
                               DWORD size)
{
    IDirectMusicObject *obj = NULL;
    IPersistStream *ps = NULL;
    IStream *s;
    int own = !map;
    char t[80];

    if (own && !(map = new_chordmap()))
        return;
    IDirectMusicChordMap_QueryInterface(map, &IID_IPersistStream, (void **)&ps);
    IDirectMusicChordMap_QueryInterface(map, &IID_IDirectMusicObject, (void **)&obj);
    s = stream_of(bytes, size);
    sprintf(t, "%s load", tag);
    HR(t, IPersistStream_Load(ps, s));
    printf("%s stream at %lu of %lu\n", tag, stream_pos(s), (unsigned long)size);
    get_desc(tag, obj);
    IStream_Release(s);
    IPersistStream_Release(ps);
    IDirectMusicObject_Release(obj);
    if (own)
        printf("%s release %lu\n", tag, IDirectMusicChordMap_Release(map));
}

static void chordmap_load(const char *tag, const void *bytes, DWORD size)
{
    chordmap_load_into(NULL, tag, bytes, size);
}

static void chordmap_loads(void)
{
    BYTE saved[2048];
    DWORD saved_len, form, unfo;
    IDirectMusicChordMap *map;

    build_full();
    chordmap_load("full", riff, riff_len);
    memcpy(saved, riff, riff_len);
    saved_len = riff_len;

    /* A second Load adds to the first: only vers and a shorter name this time. */
    if ((map = new_chordmap()))
    {
        DMUS_VERSION ver = {0x00090009, 0x000a000a};
        chordmap_load_into(map, "twice first", saved, saved_len);
        riff_len = 0;
        form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
        chunk(DMUS_FOURCC_VERSION_CHUNK, &ver, sizeof(ver));
        unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
        wchunk(DMUS_FOURCC_UNAM_CHUNK, L"ab");
        close_list(unfo);
        close_list(form);
        chordmap_load_into(map, "twice second", riff, riff_len);
        printf("twice release %lu\n", IDirectMusicChordMap_Release(map));
    }

    /* Not a chordmap form: E_FAIL after skipping the rest of the RIFF. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, sizeof(guid_a));
    close_list(form);
    chordmap_load("wrong form", riff, riff_len);

    /* Not a RIFF at all: E_FAIL after skipping the chunk. */
    riff_len = 0;
    form = open_list(FOURCC_LIST, DMUS_FOURCC_CHORDMAP_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, sizeof(guid_a));
    close_list(form);
    chordmap_load("not riff", riff, riff_len);
    riff_len = 0;
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, sizeof(guid_a));
    chordmap_load("bare guid", riff, riff_len);

    /* A form with no chunks: the do-while still runs once, on the stale form id and size. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    close_list(form);
    chordmap_load("header only", riff, riff_len);

    /* The RIFF claims more than the stream holds: the loop keeps going on the last chunk's
     * id and size (reads at the end change nothing) until the counts meet. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, sizeof(guid_a));
    set_size(form, 100);
    chordmap_load("truncated", riff, riff_len);
    /* ... and a GUID chunk cut after 8 of its 16 bytes. */
    chordmap_load("short guid", riff, riff_len - 8);
    /* ... and an UNFO list cut inside its name chunk. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wchunk(DMUS_FOURCC_UNAM_CHUNK, L"cut short name");
    close_list(unfo);
    close_list(form);
    chordmap_load("cut name", riff, riff_len - 10);

    /* An empty UNFO list: its do-while reads the NEXT chunk's header as a list member and
     * skips it, so the guid that follows never loads; the outer loop then re-runs on that
     * stale header (OBJECT flagged, nothing read). */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    close_list(unfo);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_b, sizeof(guid_b));
    close_list(form);
    chordmap_load("empty unfo", riff, riff_len);

    /* An unknown LIST alone, and an UNFO list holding only unknown chunks. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_INFO_LIST);
    chunk(mmioFOURCC('I', 'N', 'A', 'M'), "info", 4);
    close_list(unfo);
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    chunk(mmioFOURCC('q', 'q', 'q', 'q'), "qq", 2);
    chunk(mmioFOURCC('r', 'r', 'r', 'r'), "rrrr", 4);
    close_list(unfo);
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"last");
    close_list(form);
    chordmap_load("lists", riff, riff_len);

    /* Load with the stream positioned mid-buffer: it reads from where the stream is. */
    if ((map = new_chordmap()))
    {
        IPersistStream *ps = NULL;
        IDirectMusicObject *obj = NULL;
        BYTE buf[2048 + 8];
        IStream *s;
        LARGE_INTEGER at;
        memset(buf, 0xee, 8);
        memcpy(buf + 8, saved, saved_len);
        s = stream_of(buf, saved_len + 8);
        at.QuadPart = 8;
        IStream_Seek(s, at, STREAM_SEEK_SET, NULL);
        IDirectMusicChordMap_QueryInterface(map, &IID_IPersistStream, (void **)&ps);
        IDirectMusicChordMap_QueryInterface(map, &IID_IDirectMusicObject, (void **)&obj);
        HR("offset load", IPersistStream_Load(ps, s));
        printf("offset stream at %lu of %lu\n", stream_pos(s), (unsigned long)saved_len + 8);
        get_desc("offset", obj);
        IStream_Release(s);
        IPersistStream_Release(ps);
        IDirectMusicObject_Release(obj);
        printf("offset release %lu\n", IDirectMusicChordMap_Release(map));
    }
}

/* ParseDescriptor: chordmap-only, supports just DMUS_OBJ_OBJECT ('guid', not 'dlid'). */
static void parse(IDirectMusicObject *obj, const char *tag, const void *bytes, DWORD size)
{
    union
    {
        DMUS_OBJECTDESC d;
        BYTE pad[sizeof(DMUS_OBJECTDESC) + 256];
    } u;
    IStream *s = stream_of(bytes, size);
    HRESULT hr;
    char t[64];

    /* Prefilled: ParseDescriptor resets dwSize/dwValidData itself and sets guidClass. */
    memset(&u, 0, sizeof(u));
    u.d.dwSize = 3;
    u.d.dwValidData = 0xffff;
    u.d.guidClass = guid_b;
    u.d.vVersion.dwVersionMS = 0x4242;
    sprintf(t, "%s parse", tag);
    hr = IDirectMusicObject_ParseDescriptor(obj, s, &u.d);
    printf("%s hr=%08lx stream at %lu of %lu\n", t, (unsigned long)hr, stream_pos(s),
           (unsigned long)size);
    print_desc(t, &u.d);
    IStream_Release(s);
}

static void chordmap_parse(void)
{
    IDirectMusicChordMap *map = new_chordmap();
    IDirectMusicObject *obj = NULL;
    DMUS_OBJECTDESC d;
    DWORD form;
    IStream *s;

    if (!map)
        return;
    IDirectMusicChordMap_QueryInterface(map, &IID_IDirectMusicObject, (void **)&obj);

    s = stream_of("", 0);
    memset(&d, 0, sizeof(d));
    HR("parse NULL stream", IDirectMusicObject_ParseDescriptor(obj, NULL, &d));
    HR("parse NULL desc", IDirectMusicObject_ParseDescriptor(obj, s, NULL));
    IStream_Release(s);

    build_full();
    parse(obj, "full", riff, riff_len);
    parse(obj, "empty", riff, 0);
    parse(obj, "header cut", riff, 6);

    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, sizeof(guid_a));
    close_list(form);
    parse(obj, "wrong form", riff, riff_len);

    riff_len = 0;
    form = open_list(FOURCC_LIST, DMUS_FOURCC_CHORDMAP_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, sizeof(guid_a));
    close_list(form);
    parse(obj, "list form", riff, riff_len);

    /* Only a dlid (unsupported here) and a guid chunk of the wrong size. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    chunk(mmioFOURCC('d', 'l', 'i', 'd'), &guid_a, sizeof(guid_a));
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, 8);
    wchunk(DMUS_FOURCC_NAME_CHUNK, L"name");
    close_list(form);
    parse(obj, "no guid", riff, riff_len);

    /* Claims more than the stream has. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_a, sizeof(guid_a));
    set_size(form, 100);
    parse(obj, "truncated", riff, riff_len);

    /* ParseDescriptor leaves the object itself alone. */
    get_desc("after parse", obj);
    IDirectMusicObject_Release(obj);
    printf("parse release %lu\n", IDirectMusicChordMap_Release(map));
}

/* ---- the composer, against a fake segment ---- */

static HRESULT seg_track_hr[2];
static int seg_calls;

static ULONG WINAPI ftrack_AddRef(IDirectMusicTrack *iface) { return 2; }
static ULONG WINAPI ftrack_Release(IDirectMusicTrack *iface)
{
    printf("  fake track release\n");
    return 1;
}
static HRESULT WINAPI ftrack_QueryInterface(IDirectMusicTrack *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static IDirectMusicTrackVtbl ftrack_vtbl = {
    .QueryInterface = ftrack_QueryInterface,
    .AddRef = ftrack_AddRef,
    .Release = ftrack_Release,
};
static IDirectMusicTrack ftrack = {&ftrack_vtbl};

static ULONG WINAPI seg_AddRef(IDirectMusicSegment *iface) { return 2; }
static ULONG WINAPI seg_Release(IDirectMusicSegment *iface) { return 1; }
static HRESULT WINAPI seg_QueryInterface(IDirectMusicSegment *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static HRESULT WINAPI seg_GetTrack(IDirectMusicSegment *iface, REFGUID type, DWORD group,
                                   DWORD index, IDirectMusicTrack **track)
{
    HRESULT hr = seg_track_hr[seg_calls < 2 ? seg_calls : 1];
    seg_calls++;
    printf("  fake GetTrack %08lx-%04x group=%lx index=%lx -> %08lx\n",
           (unsigned long)type->Data1, type->Data2, (unsigned long)group, (unsigned long)index,
           (unsigned long)hr);
    if (SUCCEEDED(hr))
        *track = &ftrack;
    return hr;
}
static HRESULT WINAPI seg_Clone(IDirectMusicSegment *iface, MUSIC_TIME start, MUSIC_TIME end,
                                IDirectMusicSegment **out)
{
    printf("  fake Clone start=%ld end=%ld\n", (long)start, (long)end);
    *out = NULL;
    return S_FALSE;
}
static IDirectMusicSegmentVtbl seg_vtbl = {
    .QueryInterface = seg_QueryInterface,
    .AddRef = seg_AddRef,
    .Release = seg_Release,
    .GetTrack = seg_GetTrack,
    .Clone = seg_Clone,
};
static IDirectMusicSegment seg = {&seg_vtbl};

/* ComposeSegmentFromTemplate only NULL-checks the style, so any non-NULL pointer will do. */
static char fake_style_storage[16];
#define FAKE_STYLE ((IDirectMusicStyle *)fake_style_storage)

static void compose_template(IDirectMusicComposer *comp, const char *tag, IDirectMusicStyle *style,
                             IDirectMusicSegment *tmpl, IDirectMusicChordMap *map, HRESULT hr0,
                             HRESULT hr1)
{
    IDirectMusicSegment *out = SENTINEL;
    HRESULT hr;
    seg_track_hr[0] = hr0;
    seg_track_hr[1] = hr1;
    seg_calls = 0;
    printf("%s\n", tag);
    hr = IDirectMusicComposer_ComposeSegmentFromTemplate(comp, style, tmpl, 3, map, &out);
    printf("  -> hr=%08lx out=%s gettrack calls=%d\n", (unsigned long)hr, state(out, SENTINEL),
           seg_calls);
}

static void composer(void)
{
    IDirectMusicComposer *comp = create(&CLSID_DirectMusicComposer, &IID_IDirectMusicComposer,
                                        "composer");
    IDirectMusicChordMap *map = new_chordmap();
    IUnknown *known[1];
    IDirectMusicSegment *out;

    if (!comp)
        return;
    known[0] = (IUnknown *)comp;
    qi_table("composer", (IUnknown *)comp, known, 1);
    {
        ULONG a = IDirectMusicComposer_AddRef(comp), r = IDirectMusicComposer_Release(comp);
        printf("composer addref %lu release %lu\n", a, r);
    }

    out = SENTINEL;
    HR("template NULL segment",
       IDirectMusicComposer_ComposeSegmentFromTemplate(comp, FAKE_STYLE, &seg, 0, map, NULL));
    HR("template NULL template",
       IDirectMusicComposer_ComposeSegmentFromTemplate(comp, FAKE_STYLE, NULL, 0, map, &out));
    printf("  out=%s\n", state(out, SENTINEL));
    HR("template all NULL",
       IDirectMusicComposer_ComposeSegmentFromTemplate(comp, NULL, NULL, 0, NULL, NULL));
    compose_template(comp, "template style+map", FAKE_STYLE, &seg, map, S_OK, S_OK);
    compose_template(comp, "template no style, style track missing", NULL, &seg, map,
                     E_FAIL, S_OK);
    compose_template(comp, "template no style, style track found", NULL, &seg, map, S_OK, S_OK);
    compose_template(comp, "template no map, map track missing", FAKE_STYLE, &seg, NULL,
                     0x88781161, S_OK);
    compose_template(comp, "template no map, map track found", FAKE_STYLE, &seg, NULL,
                     S_FALSE, S_OK);
    compose_template(comp, "template neither, both found", NULL, &seg, NULL, S_OK, S_FALSE);
    compose_template(comp, "template neither, map track missing", NULL, &seg, NULL, S_OK,
                     E_INVALIDARG);

    out = SENTINEL;
    HR("shape", IDirectMusicComposer_ComposeSegmentFromShape(comp, FAKE_STYLE, 8, 2, 1, TRUE,
                                                             FALSE, map, &out));
    printf("  out=%s\n", state(out, SENTINEL));
    HR("shape NULL", IDirectMusicComposer_ComposeSegmentFromShape(comp, NULL, 0, 0, 0, FALSE,
                                                                  FALSE, NULL, NULL));
    out = SENTINEL;
    HR("transition", IDirectMusicComposer_ComposeTransition(comp, &seg, &seg, 100, 2, 0x10, map,
                                                           &out));
    printf("  out=%s\n", state(out, SENTINEL));
    HR("transition NULL", IDirectMusicComposer_ComposeTransition(comp, NULL, NULL, 0, 0, 0, NULL,
                                                                NULL));
    HR("auto transition", IDirectMusicComposer_AutoTransition(comp, NULL, &seg, 1, 0, map, NULL,
                                                              NULL, NULL));
    out = SENTINEL;
    HR("template from shape",
       IDirectMusicComposer_ComposeTemplateFromShape(comp, 4, 1, TRUE, TRUE, 1, &out));
    printf("  out=%s\n", state(out, SENTINEL));
    HR("template from shape NULL",
       IDirectMusicComposer_ComposeTemplateFromShape(comp, 0, 0, FALSE, FALSE, 0, NULL));
    HR("change chordmap", IDirectMusicComposer_ChangeChordMap(comp, &seg, TRUE, map));
    HR("change chordmap NULL", IDirectMusicComposer_ChangeChordMap(comp, NULL, FALSE, NULL));
    printf("composer release %lu\n", IDirectMusicComposer_Release(comp));
    if (map)
        printf("composer chordmap release %lu\n", IDirectMusicChordMap_Release(map));
}

/* ---- the two tracks ---- */

static void track_tests(REFCLSID clsid, const char *n)
{
    static const struct
    {
        const GUID *guid;
        const char *name;
    } params[] = {
        {&GUID_IDirectMusicChordMap, "IDirectMusicChordMap"},
        {&IID_IDirectMusicChordMap, "IID_ChordMap"},
        {&GUID_ChordParam, "ChordParam"},
        {&GUID_IDirectMusicStyle, "IDirectMusicStyle"},
        {&GUID_BandParam, "BandParam"},
        {&GUID_CommandParam, "CommandParam"},
        {&GUID_RhythmParam, "RhythmParam"},
        {&GUID_TempoParam, "TempoParam"},
        {&GUID_TimeSignature, "TimeSignature"},
        {&GUID_MuteParam, "MuteParam"},
        {&GUID_DisableTimeSig, "DisableTimeSig"},
        {&GUID_NOTIFICATION_SEGMENT, "NOTIFICATION_SEGMENT"},
        {&IID_IUnknown, "IUnknown"},
    };
    IDirectMusicTrack8 *track = create(clsid, &IID_IDirectMusicTrack8, n);
    IDirectMusicTrack *clone;
    IPersistStream *ps = NULL;
    IUnknown *known[2];
    void *state_data;
    MUSIC_TIME next;
    REFERENCE_TIME rnext;
    DWORD param[8];
    char tag[80];
    int i;

    if (!track)
        return;
    IDirectMusicTrack8_QueryInterface(track, &IID_IPersistStream, (void **)&ps);
    if (!ps)
    {
        printf("%s no IPersistStream\n", n);
        return;
    }
    known[0] = (IUnknown *)track;
    known[1] = (IUnknown *)ps;
    sprintf(tag, "%s", n);
    qi_table(tag, (IUnknown *)track, known, 2);
    sprintf(tag, "%s/persist", n);
    qi_table(tag, (IUnknown *)ps, known, 2);
    {
        ULONG a1 = IDirectMusicTrack8_AddRef(track), a2 = IPersistStream_AddRef(ps);
        ULONG r1 = IPersistStream_Release(ps), r2 = IDirectMusicTrack8_Release(track);
        printf("%s addref %lu %lu release %lu %lu\n", n, a1, a2, r1, r2);
    }

    persist_basics(n, ps);
    build_full();
    {
        IStream *s = stream_of(riff, riff_len);
        sprintf(tag, "%s Load", n);
        HR(tag, IPersistStream_Load(ps, s));
        printf("  stream at %lu\n", stream_pos(s));
        IStream_Release(s);
        sprintf(tag, "%s Load NULL", n);
        HR(tag, IPersistStream_Load(ps, NULL));
    }

    for (i = 0; i < (int)(sizeof(params) / sizeof(params[0])); i++)
    {
        sprintf(tag, "%s supported %s", n, params[i].name);
        HR(tag, IDirectMusicTrack8_IsParamSupported(track, params[i].guid));
    }
    sprintf(tag, "%s supported NULL", n);
    HR(tag, IDirectMusicTrack8_IsParamSupported(track, NULL));

    for (i = 0; i < (int)(sizeof(params) / sizeof(params[0])); i++)
    {
        memset(param, 0x5a, sizeof(param));
        next = -7;
        sprintf(tag, "%s get %s", n, params[i].name);
        HR(tag, IDirectMusicTrack8_GetParam(track, params[i].guid, 10, &next, param));
        printf("  next=%ld param=%lx\n", (long)next, (unsigned long)param[0]);
        sprintf(tag, "%s set %s", n, params[i].name);
        HR(tag, IDirectMusicTrack8_SetParam(track, params[i].guid, 10, param));
    }
    sprintf(tag, "%s get NULL type", n);
    HR(tag, IDirectMusicTrack8_GetParam(track, NULL, 0, &next, param));
    sprintf(tag, "%s set NULL type", n);
    HR(tag, IDirectMusicTrack8_SetParam(track, NULL, 0, param));
    sprintf(tag, "%s get chordmap NULLs", n);
    HR(tag, IDirectMusicTrack8_GetParam(track, &GUID_IDirectMusicChordMap, 0, NULL, NULL));
    sprintf(tag, "%s set chordmap NULL", n);
    HR(tag, IDirectMusicTrack8_SetParam(track, &GUID_IDirectMusicChordMap, 0, NULL));

    sprintf(tag, "%s init NULL", n);
    HR(tag, IDirectMusicTrack8_Init(track, NULL));
    sprintf(tag, "%s init segment", n);
    HR(tag, IDirectMusicTrack8_Init(track, &seg));
    state_data = SENTINEL;
    sprintf(tag, "%s initplay", n);
    HR(tag, IDirectMusicTrack8_InitPlay(track, NULL, NULL, &state_data, 3, 0));
    printf("  state=%s\n", state(state_data, SENTINEL));
    sprintf(tag, "%s initplay NULL", n);
    HR(tag, IDirectMusicTrack8_InitPlay(track, NULL, NULL, NULL, 0, 0));
    sprintf(tag, "%s play", n);
    HR(tag, IDirectMusicTrack8_Play(track, NULL, 0, 100, 0, DMUS_TRACKF_START, NULL, NULL, 0));
    sprintf(tag, "%s endplay", n);
    HR(tag, IDirectMusicTrack8_EndPlay(track, NULL));
    sprintf(tag, "%s add notification", n);
    HR(tag, IDirectMusicTrack8_AddNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    sprintf(tag, "%s remove notification", n);
    HR(tag, IDirectMusicTrack8_RemoveNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    sprintf(tag, "%s add notification NULL", n);
    HR(tag, IDirectMusicTrack8_AddNotificationType(track, NULL));
    clone = SENTINEL;
    sprintf(tag, "%s clone", n);
    HR(tag, IDirectMusicTrack8_Clone(track, 0, 100, &clone));
    printf("  out=%s\n", state(clone, SENTINEL));
    sprintf(tag, "%s clone NULL", n);
    HR(tag, IDirectMusicTrack8_Clone(track, 0, 0, NULL));
    sprintf(tag, "%s playex", n);
    HR(tag, IDirectMusicTrack8_PlayEx(track, NULL, 0, 1000, 0, 0, NULL, NULL, 0));
    rnext = -7;
    memset(param, 0x5a, sizeof(param));
    sprintf(tag, "%s getparamex", n);
    HR(tag, IDirectMusicTrack8_GetParamEx(track, &GUID_IDirectMusicChordMap, 0, &rnext, param,
                                          NULL, 0));
    printf("  next=%ld param=%lx\n", (long)rnext, (unsigned long)param[0]);
    sprintf(tag, "%s getparamex NULL", n);
    HR(tag, IDirectMusicTrack8_GetParamEx(track, NULL, 0, NULL, NULL, NULL, 0));
    sprintf(tag, "%s setparamex", n);
    HR(tag, IDirectMusicTrack8_SetParamEx(track, &GUID_IDirectMusicChordMap, 0, param, NULL, 0));
    sprintf(tag, "%s setparamex NULL", n);
    HR(tag, IDirectMusicTrack8_SetParamEx(track, NULL, 0, NULL, NULL, 0));
    clone = SENTINEL;
    sprintf(tag, "%s compose", n);
    HR(tag, IDirectMusicTrack8_Compose(track, NULL, 1, &clone));
    printf("  out=%s\n", state(clone, SENTINEL));
    clone = SENTINEL;
    sprintf(tag, "%s join", n);
    HR(tag, IDirectMusicTrack8_Join(track, (IDirectMusicTrack *)track, 50, NULL, 1, &clone));
    printf("  out=%s\n", state(clone, SENTINEL));

    IPersistStream_Release(ps);
    printf("%s release %lu\n", n, IDirectMusicTrack8_Release(track));
}

/* ---- the calls the C cannot survive (and two it survives only by luck) ---- */

static void invalid_calls(void)
{
    GETCLASS get = (GETCLASS)dx_proc("DllGetClassObject");
    IDirectMusicChordMap *map;
    IClassFactory *cf;
    DWORD form, id;

    /* Uninitialized reads, no crash: a Load from an empty stream switches on a chunk id it
     * never read (chordmap.c:161), and one from a 4-byte stream seeks by a size it never read
     * (chordmap.c:288). The Rust zero-initializes both. */
    chordmap_load("empty", "", 0);
    id = mmioFOURCC('L', 'I', 'S', 'T');
    chordmap_load("id only", &id, 4);

    /* In-object overflows, no crash: a 32-byte guid chunk runs guidObject into guidClass
     * (chordmap.c:179), a 136-byte name runs wszName into wszCategory (chordmap.c:214). */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDMAP_FORM);
    {
        GUID two[2] = {guid_a, guid_b};
        DWORD unfo;
        WCHAR name[68];
        int i;
        chunk(DMUS_FOURCC_GUID_CHUNK, two, sizeof(two));
        unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
        for (i = 0; i < 67; i++)
            name[i] = 'A' + i % 26;
        name[67] = 0;
        chunk(DMUS_FOURCC_UNAM_CHUNK, name, sizeof(name));
        close_list(unfo);
    }
    close_list(form);
    chordmap_load("overflow", riff, riff_len);

    /* NULL out-pointers: every one is written unconditionally. */
    if ((map = new_chordmap()))
    {
        HR("chordmap qi NULL out", IDirectMusicChordMap_QueryInterface(map, &IID_IUnknown, NULL));
        IDirectMusicChordMap_Release(map);
    }
    if ((cf = factory(&CLSID_DirectMusicChordMap, "chordmap")))
        HR("create aggregated NULL out",
           IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, NULL));
    if (cf)
        HR("create NULL out", IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, NULL));
    HR("class object NULL out", get(&CLSID_DirectMusicChordMap, &IID_IClassFactory, NULL));
    if ((map = new_chordmap()))
    {
        IPersistStream *ps = NULL;
        IDirectMusicChordMap_QueryInterface(map, &IID_IPersistStream, (void **)&ps);
        HR("chordmap load NULL stream", IPersistStream_Load(ps, NULL));
        IPersistStream_Release(ps);
        IDirectMusicChordMap_Release(map);
    }
}

int main(int argc, char **argv)
{
    IClassFactory *cf;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dmcompos");
    CoInitialize(NULL);

    cf = factory(&CLSID_DirectMusicChordMap, "dmcompos");
    if (!cf)
        return 1;
    IClassFactory_Release(cf);
    printf("dmcompos create hr=00000000\n");

    factories();
    chordmap_basics();
    chordmap_loads();
    chordmap_parse();
    composer();
    track_tests(&CLSID_DirectMusicChordMapTrack, "chordmaptrack");
    track_tests(&CLSID_DirectMusicSignPostTrack, "signposttrack");
    if (invalid)
        invalid_calls();
    HR("can unload", ((CANUNLOAD)dx_proc("DllCanUnloadNow"))());
    CoUninitialize();
    printf("probe done\n");
    return 0;
}
