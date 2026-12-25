/* modrun probe: dmstyle (dll/directx/wine/dmstyle -> dmstyle-rust) against its pre-flip C.
 *
 * Grades every class DllGetClassObject serves (the factories, the section stub), the style
 * object (QueryInterface, the IDirectMusicStyle8 methods, its IDirectMusicObject descriptor and
 * ParseDescriptor, and IPersistStream::Load from in-memory 'DMST' forms: the style header, the
 * descriptor chunks, the UNFO list, parts with every array chunk, patterns with names, bands,
 * part references, unknown and malformed chunks, truncated and over-long forms, and the
 * stale-chunk replay the manual StreamCount bookkeeping falls into), and the six tracks
 * (QueryInterface, IsParamSupported/GetParam/SetParam over the whole GUID table, the play
 * stubs, and Load for the chord, command, style, mute, audition and motif tracks). The style
 * track resolves its references through a fake loader reached from the stream's
 * IDirectMusicGetLoader, which prints the descriptor dmobj_parsereference built.
 * Band forms load through dmband (CoCreateInstance), the same code in both variants, and the
 * stream/chunk helpers are dmusic's dmobject.c, kept C in both. Only values are printed --
 * HRESULTs, flags, GUID words, names this probe wrote, stream positions, reference counts --
 * never a pointer, so the outputs diff byte for byte. */
#include "dx_probe.h"
#include <objbase.h>
#include <dmusici.h>
#include <dmusicf.h>
#include <dmplugin.h>

#ifndef ARRAY_SIZE
#define ARRAY_SIZE(a) (sizeof(a) / sizeof((a)[0]))
#endif

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);

/* The on-disk layouts the module reads, as ReactOS's dmusicf.h packs them (pack(2) for the
 * style structures). A mismatch here would make every chunk below the wrong size. */
_Static_assert(sizeof(DMUS_IO_STYLE) == 12, "DMUS_IO_STYLE");
_Static_assert(sizeof(DMUS_IO_STYLEPART) == 160, "DMUS_IO_STYLEPART");
_Static_assert(sizeof(DMUS_IO_PATTERN) == 16, "DMUS_IO_PATTERN");
_Static_assert(sizeof(DMUS_IO_PARTREF) == 28, "DMUS_IO_PARTREF");
_Static_assert(sizeof(DMUS_IO_STYLENOTE) == 24, "DMUS_IO_STYLENOTE");
_Static_assert(sizeof(DMUS_IO_STYLECURVE) == 32, "DMUS_IO_STYLECURVE");
_Static_assert(sizeof(DMUS_IO_STYLEMARKER) == 10, "DMUS_IO_STYLEMARKER");
_Static_assert(sizeof(DMUS_IO_STYLERESOLUTION) == 8, "DMUS_IO_STYLERESOLUTION");
_Static_assert(sizeof(DMUS_IO_STYLE_ANTICIPATION) == 12, "DMUS_IO_STYLE_ANTICIPATION");
_Static_assert(sizeof(DMUS_IO_MOTIFSETTINGS) == 20, "DMUS_IO_MOTIFSETTINGS");
_Static_assert(sizeof(DMUS_IO_CHORD) == 40, "DMUS_IO_CHORD");
_Static_assert(sizeof(DMUS_IO_SUBCHORD) == 20, "DMUS_IO_SUBCHORD");
_Static_assert(sizeof(DMUS_IO_COMMAND) == 12, "DMUS_IO_COMMAND");
_Static_assert(sizeof(DMUS_IO_REFERENCE) == 20, "DMUS_IO_REFERENCE");

static int invalid;

static const GUID guid_obj = {0x11223344, 0x5566, 0x7788, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID guid_ref = {0x99aabbcc, 0xddee, 0xff00, {8, 7, 6, 5, 4, 3, 2, 1}};

/* WCHAR -> ASCII for names this probe wrote itself. */
static const char *w2a(const WCHAR *w)
{
    static char buf[4][80];
    static int n;
    char *b = buf[n++ & 3];
    int i;
    for (i = 0; i < 79 && w[i]; i++)
        b[i] = w[i] < 128 ? (char)w[i] : '?';
    b[i] = 0;
    return b;
}

/* ---- a performance the stub tracks must never call ---- */

static ULONG WINAPI perf_AddRef(IDirectMusicPerformance *iface)
{
    printf("  perf AddRef\n");
    return 2;
}
static ULONG WINAPI perf_Release(IDirectMusicPerformance *iface)
{
    printf("  perf Release\n");
    return 1;
}
static HRESULT WINAPI perf_QueryInterface(IDirectMusicPerformance *iface, REFIID riid, void **out)
{
    printf("  perf QueryInterface %08lx\n", riid->Data1);
    *out = NULL;
    return E_NOINTERFACE;
}
static IDirectMusicPerformanceVtbl perf_vtbl = {
    .QueryInterface = perf_QueryInterface,
    .AddRef = perf_AddRef,
    .Release = perf_Release,
};
static IDirectMusicPerformance perf = {&perf_vtbl};

/* ---- RIFF builder ---- */

static BYTE riff[8192];
static DWORD riff_len;

static void put(const void *data, DWORD size)
{
    memcpy(riff + riff_len, data, size);
    riff_len += size;
}

static void put_dword(DWORD v)
{
    put(&v, 4);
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

/* A chunk header whose size is patched by close_chunk, for chunks built piecewise. */
static DWORD open_chunk(FOURCC id)
{
    DWORD at = riff_len, zero = 0;
    put(&id, 4);
    put(&zero, 4);
    return at;
}

static void close_chunk(DWORD at)
{
    close_list(at);
}

static void chunk(FOURCC id, const void *data, DWORD size)
{
    put(&id, 4);
    put(&size, 4);
    put(data, size);
    if (size & 1)
        riff[riff_len++] = 0;
}

/* A chunk whose header claims `size` while `real` bytes follow. */
static void chunk_claim(FOURCC id, DWORD size, const void *data, DWORD real)
{
    put(&id, 4);
    put(&size, 4);
    put(data, real);
}

static void wstr_chunk(FOURCC id, const WCHAR *s)
{
    chunk(id, s, (lstrlenW(s) + 1) * sizeof(WCHAR));
}

static void unfo(const WCHAR *name)
{
    DWORD l = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wstr_chunk(DMUS_FOURCC_UNAM_CHUNK, name);
    close_list(l);
}

static void band_form(const WCHAR *name)
{
    DWORD r = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
    if (name)
        unfo(name);
    close_list(r);
}

static void pattern_list(const WCHAR *name)
{
    DWORD l = open_list(FOURCC_LIST, DMUS_FOURCC_PATTERN_LIST);
    DMUS_IO_PATTERN p;
    memset(&p, 0, sizeof(p));
    p.timeSig.bBeatsPerMeasure = 4;
    p.wNbrMeasures = 2;
    if (name)
        unfo(name);
    chunk(DMUS_FOURCC_PATTERN_CHUNK, &p, sizeof(p));
    close_list(l);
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

/* ---- a stream that hands out a loader, for the style track's references ---- */

struct lstream
{
    IStream IStream_iface;
    IDirectMusicGetLoader IDirectMusicGetLoader_iface;
    IStream *inner;
    LONG ref;
};

static struct lstream *impl_from_IStream(IStream *iface)
{
    return CONTAINING_RECORD(iface, struct lstream, IStream_iface);
}

static int loader_mode;           /* 0: a style, 1: a band, 2: fail */
static IDirectMusicObject *loaded[4];
static int nloaded;

static HRESULT WINAPI loader_QueryInterface(IDirectMusicLoader *iface, REFIID riid, void **out)
{
    printf("  loader QueryInterface %08lx\n", riid->Data1);
    *out = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI loader_AddRef(IDirectMusicLoader *iface) { return 2; }
static ULONG WINAPI loader_Release(IDirectMusicLoader *iface) { return 1; }

static HRESULT WINAPI loader_GetObject(IDirectMusicLoader *iface, DMUS_OBJECTDESC *desc,
                                       REFIID riid, void **out)
{
    IClassFactory *cf = NULL;
    HRESULT hr;

    printf("  loader GetObject riid=%08lx size=%lu valid=%lx", riid->Data1,
           (unsigned long)desc->dwSize, (unsigned long)desc->dwValidData);
    if (desc->dwValidData & DMUS_OBJ_CLASS)
        printf(" class=%08lx", desc->guidClass.Data1);
    if (desc->dwValidData & DMUS_OBJ_OBJECT)
        printf(" object=%08lx-%04x", desc->guidObject.Data1, desc->guidObject.Data2);
    if (desc->dwValidData & DMUS_OBJ_NAME)
        printf(" name=%s", w2a(desc->wszName));
    printf(" mode=%d\n", loader_mode);
    *out = NULL;
    if (loader_mode == 2)
        return DMUS_E_LOADER_FAILEDCREATE;
    if (loader_mode == 1)
        return CoCreateInstance(&CLSID_DirectMusicBand, NULL, CLSCTX_INPROC_SERVER, riid, out);
    hr = ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectMusicStyle, &IID_IClassFactory,
                                                  (void **)&cf);
    if (FAILED(hr))
        return hr;
    hr = IClassFactory_CreateInstance(cf, NULL, riid, out);
    IClassFactory_Release(cf);
    if (SUCCEEDED(hr) && nloaded < 4)
    {
        loaded[nloaded] = *out;
        IDirectMusicObject_AddRef(loaded[nloaded]);
        nloaded++;
    }
    return hr;
}

static IDirectMusicLoaderVtbl loader_vtbl = {
    .QueryInterface = loader_QueryInterface,
    .AddRef = loader_AddRef,
    .Release = loader_Release,
    .GetObject = loader_GetObject,
};
static IDirectMusicLoader loader = {&loader_vtbl};

static HRESULT WINAPI getter_QueryInterface(IDirectMusicGetLoader *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI getter_AddRef(IDirectMusicGetLoader *iface) { return 2; }
static ULONG WINAPI getter_Release(IDirectMusicGetLoader *iface) { return 1; }
static HRESULT WINAPI getter_GetLoader(IDirectMusicGetLoader *iface, IDirectMusicLoader **out)
{
    *out = &loader;
    return S_OK;
}
static IDirectMusicGetLoaderVtbl getter_vtbl = {
    getter_QueryInterface, getter_AddRef, getter_Release, getter_GetLoader,
};

static HRESULT WINAPI ls_QueryInterface(IStream *iface, REFIID riid, void **out)
{
    struct lstream *This = impl_from_IStream(iface);
    if (IsEqualIID(riid, &IID_IUnknown) || IsEqualIID(riid, &IID_IStream))
        *out = iface;
    else if (IsEqualIID(riid, &IID_IDirectMusicGetLoader))
        *out = &This->IDirectMusicGetLoader_iface;
    else
    {
        printf("  stream QueryInterface %08lx\n", riid->Data1);
        *out = NULL;
        return E_NOINTERFACE;
    }
    IUnknown_AddRef((IUnknown *)*out);
    return S_OK;
}
static ULONG WINAPI ls_AddRef(IStream *iface)
{
    return InterlockedIncrement(&impl_from_IStream(iface)->ref);
}
static ULONG WINAPI ls_Release(IStream *iface)
{
    struct lstream *This = impl_from_IStream(iface);
    LONG ref = InterlockedDecrement(&This->ref);
    if (!ref)
    {
        IStream_Release(This->inner);
        free(This);
    }
    return ref;
}
static HRESULT WINAPI ls_Read(IStream *iface, void *pv, ULONG cb, ULONG *read)
{
    return IStream_Read(impl_from_IStream(iface)->inner, pv, cb, read);
}
static HRESULT WINAPI ls_Write(IStream *iface, const void *pv, ULONG cb, ULONG *written)
{
    return IStream_Write(impl_from_IStream(iface)->inner, pv, cb, written);
}
static HRESULT WINAPI ls_Seek(IStream *iface, LARGE_INTEGER move, DWORD origin, ULARGE_INTEGER *pos)
{
    return IStream_Seek(impl_from_IStream(iface)->inner, move, origin, pos);
}
static HRESULT WINAPI ls_SetSize(IStream *iface, ULARGE_INTEGER size)
{
    return IStream_SetSize(impl_from_IStream(iface)->inner, size);
}
static HRESULT WINAPI ls_CopyTo(IStream *iface, IStream *dst, ULARGE_INTEGER cb, ULARGE_INTEGER *read,
                                ULARGE_INTEGER *written)
{
    return IStream_CopyTo(impl_from_IStream(iface)->inner, dst, cb, read, written);
}
static HRESULT WINAPI ls_Commit(IStream *iface, DWORD flags)
{
    return IStream_Commit(impl_from_IStream(iface)->inner, flags);
}
static HRESULT WINAPI ls_Revert(IStream *iface)
{
    return IStream_Revert(impl_from_IStream(iface)->inner);
}
static HRESULT WINAPI ls_LockRegion(IStream *iface, ULARGE_INTEGER off, ULARGE_INTEGER cb, DWORD type)
{
    return IStream_LockRegion(impl_from_IStream(iface)->inner, off, cb, type);
}
static HRESULT WINAPI ls_UnlockRegion(IStream *iface, ULARGE_INTEGER off, ULARGE_INTEGER cb, DWORD type)
{
    return IStream_UnlockRegion(impl_from_IStream(iface)->inner, off, cb, type);
}
static HRESULT WINAPI ls_Stat(IStream *iface, STATSTG *stat, DWORD flag)
{
    return IStream_Stat(impl_from_IStream(iface)->inner, stat, flag);
}
static HRESULT WINAPI ls_Clone(IStream *iface, IStream **out)
{
    return IStream_Clone(impl_from_IStream(iface)->inner, out);
}
static IStreamVtbl ls_vtbl = {
    ls_QueryInterface, ls_AddRef, ls_Release, ls_Read, ls_Write, ls_Seek, ls_SetSize,
    ls_CopyTo, ls_Commit, ls_Revert, ls_LockRegion, ls_UnlockRegion, ls_Stat, ls_Clone,
};

static IStream *loader_stream_of(const void *bytes, size_t size)
{
    struct lstream *s = calloc(1, sizeof(*s));
    s->IStream_iface.lpVtbl = &ls_vtbl;
    s->IDirectMusicGetLoader_iface.lpVtbl = &getter_vtbl;
    s->inner = stream_of(bytes, size);
    s->ref = 1;
    return &s->IStream_iface;
}

/* ---- class objects ---- */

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
    void *obj = NULL;
    HRESULT hr;
    if (!cf)
        return NULL;
    hr = IClassFactory_CreateInstance(cf, NULL, iid, &obj);
    printf("%s create hr=%08lx\n", tag, (unsigned long)hr);
    IClassFactory_Release(cf);
    return SUCCEEDED(hr) ? obj : NULL;
}

static const struct
{
    const CLSID *clsid;
    const char *name;
} classes[] = {
    {&CLSID_DirectMusicSection, "Section"},
    {&CLSID_DirectMusicStyle, "Style"},
    {&CLSID_DirectMusicChordTrack, "ChordTrack"},
    {&CLSID_DirectMusicCommandTrack, "CommandTrack"},
    {&CLSID_DirectMusicStyleTrack, "StyleTrack"},
    {&CLSID_DirectMusicMotifTrack, "MotifTrack"},
    {&CLSID_DirectMusicAuditionTrack, "AuditionTrack"},
    {&CLSID_DirectMusicMuteTrack, "MuteTrack"},
};

static void factories(void)
{
    GETCLASS get = (GETCLASS)dx_proc("DllGetClassObject");
    IClassFactory *cf;
    IUnknown *unk;
    char tag[80];
    int i;

    cf = (IClassFactory *)1;
    HR("class object bogus", get(&IID_IUnknown, &IID_IClassFactory, (void **)&cf));
    printf("  out untouched=%d\n", cf == (IClassFactory *)1);
    HR("class object CLSID_DirectMusicBand", get(&CLSID_DirectMusicBand, &IID_IClassFactory, (void **)&cf));
    for (i = 0; i < (int)ARRAY_SIZE(classes); i++)
    {
        cf = NULL;
        sprintf(tag, "%s class object IUnknown", classes[i].name);
        HR(tag, get(classes[i].clsid, &IID_IUnknown, (void **)&cf));
        sprintf(tag, "%s class object", classes[i].name);
        if (!(cf = factory(classes[i].clsid, tag)))
            continue;
        unk = NULL;
        sprintf(tag, "%s factory qi IUnknown", classes[i].name);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IUnknown, (void **)&unk));
        printf("  same=%d\n", unk == (IUnknown *)cf);
        sprintf(tag, "%s factory qi IClassFactory", classes[i].name);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IClassFactory, (void **)&unk));
        unk = (IUnknown *)1;
        sprintf(tag, "%s factory qi IPersistStream", classes[i].name);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IPersistStream, (void **)&unk));
        printf("  out null=%d\n", unk == NULL);
        sprintf(tag, "%s factory qi NULL out", classes[i].name);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IUnknown, NULL));
        printf("%s factory addref %lu", classes[i].name, IClassFactory_AddRef(cf));
        printf(" release %lu\n", IClassFactory_Release(cf));
        unk = (IUnknown *)1;
        sprintf(tag, "%s aggregated", classes[i].name);
        HR(tag, IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, (void **)&unk));
        printf("  out null=%d\n", unk == NULL);
        unk = (IUnknown *)1;
        sprintf(tag, "%s bad iid", classes[i].name);
        HR(tag, IClassFactory_CreateInstance(cf, NULL, &IID_IClassFactory, (void **)&unk));
        printf("  out null=%d untouched=%d\n", unk == NULL, unk == (IUnknown *)1);
        unk = NULL;
        sprintf(tag, "%s create IUnknown", classes[i].name);
        HR(tag, IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, (void **)&unk));
        if (unk)
            printf("  release %lu\n", IUnknown_Release(unk));
        sprintf(tag, "%s lock", classes[i].name);
        HR(tag, IClassFactory_LockServer(cf, TRUE));
        sprintf(tag, "%s unlock", classes[i].name);
        HR(tag, IClassFactory_LockServer(cf, FALSE));
        IClassFactory_Release(cf);
    }
}

/* ---- the tracks ---- */

static const struct
{
    const GUID *guid;
    const char *name;
} params[] = {
    {&GUID_ChordParam, "ChordParam"},
    {&GUID_RhythmParam, "RhythmParam"},
    {&GUID_CommandParam, "CommandParam"},
    {&GUID_CommandParam2, "CommandParam2"},
    {&GUID_CommandParamNext, "CommandParamNext"},
    {&GUID_DisableTimeSig, "DisableTimeSig"},
    {&GUID_EnableTimeSig, "EnableTimeSig"},
    {&GUID_IDirectMusicStyle, "IDirectMusicStyle"},
    {&GUID_SeedVariations, "SeedVariations"},
    {&GUID_TimeSignature, "TimeSignature"},
    {&GUID_Valid_Start_Time, "Valid_Start_Time"},
    {&GUID_Variations, "Variations"},
    {&GUID_MuteParam, "MuteParam"},
    {&GUID_BandParam, "BandParam"},
    {&GUID_TempoParam, "TempoParam"},
    {&IID_IUnknown, "IUnknown"},
};

static int touched(const BYTE *b, size_t n)
{
    while (n--)
        if (*b++)
            return 1;
    return 0;
}

static void track_params(IDirectMusicTrack8 *track, const char *name)
{
    BYTE param[64];
    MUSIC_TIME next;
    char tag[96];
    HRESULT hr;
    int i;

    for (i = 0; i < (int)ARRAY_SIZE(params); i++)
    {
        sprintf(tag, "%s supported %s", name, params[i].name);
        HR(tag, IDirectMusicTrack8_IsParamSupported(track, params[i].guid));
    }
    sprintf(tag, "%s supported NULL", name);
    HR(tag, IDirectMusicTrack8_IsParamSupported(track, NULL));
    for (i = 0; i < (int)ARRAY_SIZE(params); i++)
    {
        memset(param, 0, sizeof(param));
        next = -7;
        hr = IDirectMusicTrack8_GetParam(track, params[i].guid, 10, &next, param);
        printf("%s get %s hr=%08lx next=%ld touched=%d\n", name, params[i].name,
               (unsigned long)hr, (long)next, touched(param, sizeof(param)));
        if (hr == S_OK && params[i].guid == &GUID_IDirectMusicStyle)
            IDirectMusicStyle8_Release(*(IDirectMusicStyle8 **)param);
    }
    sprintf(tag, "%s get NULL type", name);
    HR(tag, IDirectMusicTrack8_GetParam(track, NULL, 0, &next, param));
    for (i = 0; i < (int)ARRAY_SIZE(params); i++)
    {
        memset(param, 0, sizeof(param));
        sprintf(tag, "%s set %s", name, params[i].name);
        HR(tag, IDirectMusicTrack8_SetParam(track, params[i].guid, 10, param));
        if (touched(param, sizeof(param)))
            printf("  param touched\n");
    }
    sprintf(tag, "%s set NULL type", name);
    HR(tag, IDirectMusicTrack8_SetParam(track, NULL, 0, param));
}

static void track_basics(const CLSID *clsid, const char *name)
{
    IDirectMusicTrack8 *track = create(clsid, &IID_IDirectMusicTrack8, name);
    IDirectMusicTrack *track1 = NULL, *clone;
    IPersistStream *ps = NULL;
    IUnknown *unk = NULL;
    IStream *s;
    void *state;
    CLSID cls;
    char tag[96];

    if (!track)
        return;
    sprintf(tag, "%s qi IUnknown", name);
    HR(tag, IDirectMusicTrack8_QueryInterface(track, &IID_IUnknown, (void **)&unk));
    printf("  same=%d\n", unk == (IUnknown *)track);
    if (unk)
        IUnknown_Release(unk);
    sprintf(tag, "%s qi Track", name);
    HR(tag, IDirectMusicTrack8_QueryInterface(track, &IID_IDirectMusicTrack, (void **)&track1));
    if (track1)
        IDirectMusicTrack_Release(track1);
    unk = (IUnknown *)1;
    sprintf(tag, "%s qi Object", name);
    HR(tag, IDirectMusicTrack8_QueryInterface(track, &IID_IDirectMusicObject, (void **)&unk));
    printf("  out null=%d\n", unk == NULL);
    sprintf(tag, "%s qi Style8", name);
    HR(tag, IDirectMusicTrack8_QueryInterface(track, &IID_IDirectMusicStyle8, (void **)&unk));
    sprintf(tag, "%s qi PersistStream", name);
    HR(tag, IDirectMusicTrack8_QueryInterface(track, &IID_IPersistStream, (void **)&ps));
    if (ps)
    {
        memset(&cls, 0, sizeof(cls));
        sprintf(tag, "%s GetClassID", name);
        HR(tag, IPersistStream_GetClassID(ps, &cls));
        printf("  class %08lx-%04x-%04x\n", cls.Data1, cls.Data2, cls.Data3);
        sprintf(tag, "%s GetClassID NULL", name);
        HR(tag, IPersistStream_GetClassID(ps, NULL));
        sprintf(tag, "%s IsDirty", name);
        HR(tag, IPersistStream_IsDirty(ps));
        sprintf(tag, "%s Save NULL", name);
        HR(tag, IPersistStream_Save(ps, NULL, FALSE));
        s = stream_of("", 0);
        sprintf(tag, "%s Save", name);
        HR(tag, IPersistStream_Save(ps, s, TRUE));
        IStream_Release(s);
        sprintf(tag, "%s GetSizeMax", name);
        HR(tag, IPersistStream_GetSizeMax(ps, NULL));
        unk = NULL;
        sprintf(tag, "%s persist qi Track8", name);
        HR(tag, IPersistStream_QueryInterface(ps, &IID_IDirectMusicTrack8, (void **)&unk));
        printf("  same=%d\n", unk == (IUnknown *)track);
        if (unk)
            IUnknown_Release(unk);
        printf("%s persist addref %lu", name, IPersistStream_AddRef(ps));
        printf(" release %lu\n", IPersistStream_Release(ps));
        IPersistStream_Release(ps);
    }

    track_params(track, name);

    state = NULL;
    sprintf(tag, "%s init NULL", name);
    HR(tag, IDirectMusicTrack8_Init(track, NULL));
    sprintf(tag, "%s initplay", name);
    HR(tag, IDirectMusicTrack8_InitPlay(track, NULL, &perf, &state, 3, 0));
    printf("  state null=%d\n", state == NULL);
    sprintf(tag, "%s initplay NULL", name);
    HR(tag, IDirectMusicTrack8_InitPlay(track, NULL, NULL, NULL, 0, 0));
    sprintf(tag, "%s play", name);
    HR(tag, IDirectMusicTrack8_Play(track, NULL, 0, 100, 5, DMUS_TRACKF_START, &perf, NULL, 3));
    sprintf(tag, "%s play NULL", name);
    HR(tag, IDirectMusicTrack8_Play(track, NULL, 0, 100, 0, 0, NULL, NULL, 0));
    sprintf(tag, "%s endplay", name);
    HR(tag, IDirectMusicTrack8_EndPlay(track, NULL));
    sprintf(tag, "%s add notification", name);
    HR(tag, IDirectMusicTrack8_AddNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    sprintf(tag, "%s remove notification", name);
    HR(tag, IDirectMusicTrack8_RemoveNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    clone = NULL;
    sprintf(tag, "%s clone", name);
    HR(tag, IDirectMusicTrack8_Clone(track, 0, 100, &clone));
    printf("  clone null=%d\n", clone == NULL);
    sprintf(tag, "%s playex", name);
    HR(tag, IDirectMusicTrack8_PlayEx(track, NULL, 0, 100, 0, 0, &perf, NULL, 0));
    sprintf(tag, "%s getparamex", name);
    HR(tag, IDirectMusicTrack8_GetParamEx(track, &GUID_ChordParam, 0, NULL, NULL, NULL, 0));
    sprintf(tag, "%s setparamex", name);
    HR(tag, IDirectMusicTrack8_SetParamEx(track, &GUID_ChordParam, 0, NULL, NULL, 0));
    clone = NULL;
    sprintf(tag, "%s compose", name);
    HR(tag, IDirectMusicTrack8_Compose(track, NULL, 0, &clone));
    sprintf(tag, "%s join", name);
    HR(tag, IDirectMusicTrack8_Join(track, NULL, 0, NULL, 0, &clone));
    printf("  out null=%d\n", clone == NULL);
    printf("%s addref %lu\n", name, IDirectMusicTrack8_AddRef(track));
    printf("%s release %lu\n", name, IDirectMusicTrack8_Release(track));
    printf("%s release %lu\n", name, IDirectMusicTrack8_Release(track));
}

/* Load `riff[0..size)` (from a loader stream when `with_loader`) into a fresh track. */
static IDirectMusicTrack8 *load_track(const CLSID *clsid, const char *tag, DWORD size, int with_loader)
{
    IDirectMusicTrack8 *track = create(clsid, &IID_IDirectMusicTrack8, tag);
    IPersistStream *ps = NULL;
    IStream *s;
    char t[96];

    if (!track)
        return NULL;
    s = with_loader ? loader_stream_of(riff, size) : stream_of(riff, size);
    IDirectMusicTrack8_QueryInterface(track, &IID_IPersistStream, (void **)&ps);
    sprintf(t, "%s load", tag);
    HR(t, IPersistStream_Load(ps, s));
    printf("%s stream at %lu of %lu\n", tag, stream_pos(s), (unsigned long)size);
    IPersistStream_Release(ps);
    IStream_Release(s);
    return track;
}

static void release_track(IDirectMusicTrack8 *track, const char *tag)
{
    if (track)
        printf("%s release %lu\n", tag, IDirectMusicTrack8_Release(track));
}

static void chord_body(DWORD num, DWORD chord_size, DWORD sub_size)
{
    DWORD at = open_chunk(DMUS_FOURCC_CHORDTRACKBODY_CHUNK), i;
    DMUS_IO_CHORD c;
    DMUS_IO_SUBCHORD sc;

    memset(&c, 0, sizeof(c));
    lstrcpyW(c.wszName, L"Cmaj7");
    c.mtTime = 768 * (LONG)num;
    c.wMeasure = 2;
    c.bBeat = 1;
    put_dword(chord_size);
    if (chord_size != sizeof(c))
    {
        close_chunk(at);
        return;
    }
    put(&c, sizeof(c));
    put_dword(num);
    put_dword(sub_size);
    if (sub_size == sizeof(sc))
        for (i = 0; i < num; i++)
        {
            memset(&sc, 0, sizeof(sc));
            sc.dwChordPattern = 0x91 + i;
            sc.dwScalePattern = 0xab5ab5;
            sc.bChordRoot = (BYTE)i;
            put(&sc, sizeof(sc));
        }
    close_chunk(at);
}

static void chord_track(void)
{
    const CLSID *c = &CLSID_DirectMusicChordTrack;
    IDirectMusicTrack8 *track;
    DWORD l, scale = 0x12345678, junk[2] = {1, 2};
    BYTE param[64];
    MUSIC_TIME next;

    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_CHORDTRACK_LIST);
    chunk(DMUS_FOURCC_CHORDTRACKHEADER_CHUNK, &scale, 4);
    chord_body(2, sizeof(DMUS_IO_CHORD), sizeof(DMUS_IO_SUBCHORD));
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), junk, 6);
    chord_body(0, sizeof(DMUS_IO_CHORD), sizeof(DMUS_IO_SUBCHORD));
    chord_body(3, sizeof(DMUS_IO_CHORD), sizeof(DMUS_IO_SUBCHORD));
    close_list(l);
    if ((track = load_track(c, "chord", riff_len, 0)))
    {
        memset(param, 0, sizeof(param));
        HR("chord get ChordParam", IDirectMusicTrack8_GetParam(track, &GUID_ChordParam, 0, &next, param));
        printf("  touched=%d\n", touched(param, sizeof(param)));
        HR("chord set ChordParam", IDirectMusicTrack8_SetParam(track, &GUID_ChordParam, 0, param));
        release_track(track, "chord");
    }

    /* Not a LIST; a LIST of another type. Both skip by the header's size, then fail. */
    riff_len = 0;
    l = open_list(FOURCC_RIFF, DMUS_FOURCC_CHORDTRACK_LIST);
    chunk(DMUS_FOURCC_CHORDTRACKHEADER_CHUNK, &scale, 4);
    close_list(l);
    release_track(load_track(c, "chord riff", riff_len, 0), "chord riff");
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_COMMANDTRACK_CHUNK);
    chunk(DMUS_FOURCC_CHORDTRACKHEADER_CHUNK, &scale, 4);
    close_list(l);
    release_track(load_track(c, "chord wrong list", riff_len, 0), "chord wrong list");

    /* The body's DMUS_IO_CHORD size and DMUS_IO_SUBCHORD size are checked. */
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_CHORDTRACK_LIST);
    chord_body(1, sizeof(DMUS_IO_CHORD) - 1, sizeof(DMUS_IO_SUBCHORD));
    chunk(DMUS_FOURCC_CHORDTRACKHEADER_CHUNK, &scale, 4);
    close_list(l);
    release_track(load_track(c, "chord bad chord size", riff_len, 0), "chord bad chord size");
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_CHORDTRACK_LIST);
    chord_body(1, sizeof(DMUS_IO_CHORD), sizeof(DMUS_IO_SUBCHORD) - 2);
    chunk(DMUS_FOURCC_CHORDTRACKHEADER_CHUNK, &scale, 4);
    close_list(l);
    release_track(load_track(c, "chord bad subchord size", riff_len, 0), "chord bad subchord size");

    /* An empty list still reads one chunk: the header after it, outside the list. */
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_CHORDTRACK_LIST);
    close_list(l);
    chunk(DMUS_FOURCC_CHORDTRACKHEADER_CHUNK, &scale, 4);
    chunk(mmioFOURCC('a', 'f', 't', 'r'), &scale, 4);
    release_track(load_track(c, "chord empty list", riff_len, 0), "chord empty list");

    /* A body that claims 8 bytes more than it holds: the list count runs on the claimed
     * sizes, the stream on what was read, so the stream stops 8 short of the end. */
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_CHORDTRACK_LIST);
    {
        DWORD at = riff_len;
        chord_body(1, sizeof(DMUS_IO_CHORD), sizeof(DMUS_IO_SUBCHORD));
        put_dword(mmioFOURCC('z', 'z', 'z', 'z'));
        put_dword(0);
        close_chunk(at);
    }
    close_list(l);
    release_track(load_track(c, "chord long body", riff_len, 0), "chord long body");

    /* A body cut after its DMUS_IO_CHORD size: the reads of the chord, the subchord count and
     * the subchord size all hit the end of the stream, so the size check (still the chord's
     * 40) fails before the subchord loop. */
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_CHORDTRACK_LIST);
    {
        DWORD sz = sizeof(DMUS_IO_CHORD);
        chunk(DMUS_FOURCC_CHORDTRACKBODY_CHUNK, &sz, 4);
    }
    close_list(l);
    release_track(load_track(c, "chord cut body", riff_len, 0), "chord cut body");
}

static void command_chunk(DWORD struct_size, DWORD data_bytes)
{
    DWORD at = open_chunk(DMUS_FOURCC_COMMANDTRACK_CHUNK), i;
    put_dword(struct_size);
    for (i = 0; i < data_bytes; i++)
        riff[riff_len++] = (BYTE)(i * 7 + 1);
    close_chunk(at);
}

static void command_track(void)
{
    const CLSID *c = &CLSID_DirectMusicCommandTrack;
    DWORD l;

    riff_len = 0;
    command_chunk(sizeof(DMUS_IO_COMMAND), 3 * sizeof(DMUS_IO_COMMAND));
    release_track(load_track(c, "command", riff_len, 0), "command");
    riff_len = 0;
    command_chunk(8, 16);
    release_track(load_track(c, "command old struct", riff_len, 0), "command old struct");
    /* Larger than DMUS_IO_COMMAND, still inside the private command entry. */
    riff_len = 0;
    command_chunk(16, 32);
    release_track(load_track(c, "command 16-byte struct", riff_len, 0), "command 16-byte struct");
    /* 30 bytes hold two 12-byte commands; the last 6 stay unread. */
    riff_len = 0;
    command_chunk(sizeof(DMUS_IO_COMMAND), 30);
    release_track(load_track(c, "command ragged", riff_len, 0), "command ragged");
    riff_len = 0;
    command_chunk(sizeof(DMUS_IO_COMMAND), 0);
    release_track(load_track(c, "command none", riff_len, 0), "command none");
    riff_len = 0;
    chunk(mmioFOURCC('c', 'm', 'n', 'x'), "abcdefgh", 8);
    chunk(mmioFOURCC('a', 'f', 't', 'r'), "abcd", 4);
    release_track(load_track(c, "command wrong chunk", riff_len, 0), "command wrong chunk");
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_COMMANDTRACK_CHUNK);
    command_chunk(sizeof(DMUS_IO_COMMAND), sizeof(DMUS_IO_COMMAND));
    close_list(l);
    release_track(load_track(c, "command list", riff_len, 0), "command list");
}

/* The tracks whose Load is a stub: it reads nothing. */
static void stub_loads(void)
{
    static const struct
    {
        const CLSID *clsid;
        const char *name;
    } stubs[] = {
        {&CLSID_DirectMusicMuteTrack, "mute"},
        {&CLSID_DirectMusicAuditionTrack, "audition"},
        {&CLSID_DirectMusicMotifTrack, "motif"},
    };
    DWORD l;
    int i;

    riff_len = 0;
    l = open_list(FOURCC_LIST, mmioFOURCC('m', 'u', 't', 'e'));
    chunk(mmioFOURCC('m', 'u', 't', 'e'), "abcdefgh", 8);
    close_list(l);
    for (i = 0; i < (int)ARRAY_SIZE(stubs); i++)
        release_track(load_track(stubs[i].clsid, stubs[i].name, riff_len, 0), stubs[i].name);
}

/* One style reference: a time stamp and a DMRF list (refh, guid, name), each optional. */
static void style_ref(DWORD stamp, DWORD stamp_size, int with_dmrf, int with_refh)
{
    DWORD strf = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_REF_LIST), dmrf;
    if (stamp_size)
        chunk(DMUS_FOURCC_TIME_STAMP_CHUNK, &stamp, stamp_size);
    else
        chunk(mmioFOURCC('x', 't', 'm', 'p'), &stamp, 4);
    if (with_dmrf)
    {
        DMUS_IO_REFERENCE ref = {CLSID_DirectMusicStyle,
                                 DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT | DMUS_OBJ_NAME};
        dmrf = open_list(FOURCC_LIST, DMUS_FOURCC_REF_LIST);
        if (with_refh)
            chunk(DMUS_FOURCC_REF_CHUNK, &ref, sizeof(ref));
        chunk(DMUS_FOURCC_GUID_CHUNK, &guid_ref, sizeof(guid_ref));
        wstr_chunk(DMUS_FOURCC_NAME_CHUNK, stamp == 100 ? L"First style" : L"Other style");
        close_list(dmrf);
    }
    else
        chunk(mmioFOURCC('n', 'o', 'p', 'e'), "abcd", 4);
    close_list(strf);
}

static int loaded_index(IDirectMusicStyle8 *style)
{
    IDirectMusicStyle8 *s;
    int i, found = -1;
    for (i = 0; i < nloaded; i++)
        if (SUCCEEDED(IDirectMusicObject_QueryInterface(loaded[i], &IID_IDirectMusicStyle8, (void **)&s)))
        {
            if (s == style)
                found = i;
            IDirectMusicStyle8_Release(s);
        }
    return found;
}

static void drop_loaded(void)
{
    int i;
    for (i = 0; i < nloaded; i++)
        printf("  loaded %d release %lu\n", i, IDirectMusicObject_Release(loaded[i]));
    nloaded = 0;
}

static void style_track_get(IDirectMusicTrack8 *track, const char *tag)
{
    IDirectMusicStyle8 *style = NULL;
    MUSIC_TIME next = -7;
    HRESULT hr = IDirectMusicTrack8_GetParam(track, &GUID_IDirectMusicStyle, 0, &next, &style);
    printf("%s get style hr=%08lx next=%ld", tag, (unsigned long)hr, (long)next);
    if (SUCCEEDED(hr) && style)
    {
        printf(" loaded#%d", loaded_index(style));
        IDirectMusicStyle8_Release(style);
    }
    printf("\n");
}

static void style_track_case(const char *tag, int mode, int with_loader)
{
    IDirectMusicTrack8 *track;
    loader_mode = mode;
    if ((track = load_track(&CLSID_DirectMusicStyleTrack, tag, riff_len, with_loader)))
    {
        style_track_get(track, tag);
        release_track(track, tag);
    }
    drop_loaded();
}

static void style_track(void)
{
    DWORD l;

    /* Two references and an unknown chunk; the first reference is the one GetParam returns. */
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_TRACK_LIST);
    chunk(mmioFOURCC('x', 'x', 'x', 'x'), "abcd", 4);
    style_ref(100, 4, 1, 1);
    style_ref(200, 4, 1, 1);
    close_list(l);
    style_track_case("sttr", 0, 1);
    style_track_case("sttr no loader", 0, 0);
    style_track_case("sttr band object", 1, 1);
    style_track_case("sttr loader fails", 2, 1);

    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_TRACK_LIST);
    style_ref(100, 4, 1, 1);
    style_ref(300, 0, 1, 1);
    close_list(l);
    style_track_case("sttr no stamp", 0, 1);

    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_TRACK_LIST);
    style_ref(300, 2, 1, 1);
    close_list(l);
    style_track_case("sttr short stamp", 0, 1);

    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_TRACK_LIST);
    style_ref(300, 4, 0, 1);
    close_list(l);
    style_track_case("sttr no DMRF", 0, 1);

    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_TRACK_LIST);
    {
        DWORD strf = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_REF_LIST), stamp = 5;
        chunk(DMUS_FOURCC_TIME_STAMP_CHUNK, &stamp, 4);
        close_list(strf);
    }
    close_list(l);
    style_track_case("sttr stamp only", 0, 1);

    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_TRACK_LIST);
    style_ref(300, 4, 1, 0);
    close_list(l);
    style_track_case("sttr no refh", 0, 1);

    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_TRACK_LIST);
    close_list(l);
    style_track_case("sttr empty", 0, 1);

    riff_len = 0;
    l = open_list(FOURCC_RIFF, DMUS_FOURCC_STYLE_TRACK_LIST);
    close_list(l);
    style_track_case("sttr riff", 0, 1);
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_REF_LIST);
    close_list(l);
    style_track_case("sttr wrong list", 0, 1);
    riff_len = 0;
    style_track_case("sttr empty stream", 0, 1);

    {
        IDirectMusicTrack8 *track = create(&CLSID_DirectMusicStyleTrack, &IID_IDirectMusicTrack8, "sttr");
        IPersistStream *ps = NULL;
        if (track)
        {
            IDirectMusicTrack8_QueryInterface(track, &IID_IPersistStream, (void **)&ps);
            HR("sttr load NULL", IPersistStream_Load(ps, NULL));
            IPersistStream_Release(ps);
            release_track(track, "sttr");
        }
    }
}

/* ---- the style object ---- */

static IDirectMusicStyle8 *new_style(const char *tag)
{
    return create(&CLSID_DirectMusicStyle, &IID_IDirectMusicStyle8, tag);
}

static void print_desc(const char *tag, const DMUS_OBJECTDESC *d)
{
    printf("%s desc size=%lu valid=%lx", tag, (unsigned long)d->dwSize, (unsigned long)d->dwValidData);
    if (d->dwValidData & DMUS_OBJ_CLASS)
        printf(" class=%08lx", d->guidClass.Data1);
    if (d->dwValidData & DMUS_OBJ_OBJECT)
        printf(" object=%08lx-%04x-%04x", d->guidObject.Data1, d->guidObject.Data2, d->guidObject.Data3);
    if (d->dwValidData & DMUS_OBJ_NAME)
        printf(" name=%s", w2a(d->wszName));
    if (d->dwValidData & DMUS_OBJ_CATEGORY)
        printf(" category=%s", w2a(d->wszCategory));
    if (d->dwValidData & DMUS_OBJ_FILENAME)
        printf(" file=%s", w2a(d->wszFileName));
    if (d->dwValidData & DMUS_OBJ_VERSION)
        printf(" version=%lx.%lx", (unsigned long)d->vVersion.dwVersionMS,
               (unsigned long)d->vVersion.dwVersionLS);
    if (d->dwValidData & DMUS_OBJ_DATE)
        printf(" date=%lx.%lx", (unsigned long)d->ftDate.dwHighDateTime,
               (unsigned long)d->ftDate.dwLowDateTime);
    printf("\n");
}

static void style_desc(IDirectMusicStyle8 *style, const char *tag)
{
    IDirectMusicObject *obj = NULL;
    DMUS_OBJECTDESC desc;
    char t[96];
    if (FAILED(IDirectMusicStyle8_QueryInterface(style, &IID_IDirectMusicObject, (void **)&obj)))
        return;
    memset(&desc, 0, sizeof(desc));
    sprintf(t, "%s GetDescriptor", tag);
    HR(t, IDirectMusicObject_GetDescriptor(obj, &desc));
    print_desc(tag, &desc);
    IDirectMusicObject_Release(obj);
}

static void motifs(IDirectMusicStyle8 *style, const char *tag)
{
    WCHAR name[DMUS_MAX_NAME];
    HRESULT hr;
    DWORD i;
    for (i = 0; i < 8; i++)
    {
        lstrcpyW(name, L"untouched");
        hr = IDirectMusicStyle8_EnumMotif(style, i, name);
        printf("%s motif %lu hr=%08lx name=%s\n", tag, (unsigned long)i, (unsigned long)hr, w2a(name));
        if (hr != S_OK)
            break;
    }
}

static void get_band(IDirectMusicStyle8 *style, const char *tag, const WCHAR *name)
{
    IDirectMusicBand *band = NULL;
    IDirectMusicObject *obj = NULL;
    DMUS_OBJECTDESC desc;
    HRESULT hr = IDirectMusicStyle8_GetBand(style, (WCHAR *)name, &band);
    printf("%s band %s hr=%08lx", tag, w2a(name), (unsigned long)hr);
    if (hr == S_OK && band)
    {
        memset(&desc, 0, sizeof(desc));
        if (SUCCEEDED(IDirectMusicBand_QueryInterface(band, &IID_IDirectMusicObject, (void **)&obj)))
        {
            IDirectMusicObject_GetDescriptor(obj, &desc);
            if (desc.dwValidData & DMUS_OBJ_NAME)
                printf(" got=%s", w2a(desc.wszName));
            IDirectMusicObject_Release(obj);
        }
        printf(" release=%lu", IDirectMusicBand_Release(band));
    }
    printf("\n");
}

static HRESULT style_load(IDirectMusicStyle8 *style, const char *tag, DWORD size)
{
    IPersistStream *ps = NULL;
    IStream *s = stream_of(riff, size);
    char t[96];
    HRESULT hr;

    IDirectMusicStyle8_QueryInterface(style, &IID_IPersistStream, (void **)&ps);
    hr = IPersistStream_Load(ps, s);
    sprintf(t, "%s load", tag);
    HR(t, hr);
    printf("%s stream at %lu of %lu\n", tag, stream_pos(s), (unsigned long)size);
    IPersistStream_Release(ps);
    IStream_Release(s);
    return hr;
}

static void part_list(const WCHAR *name, DWORD prth_size, DWORD note_elem, DWORD note_chunk_extra)
{
    DWORD l = open_list(FOURCC_LIST, DMUS_FOURCC_PART_LIST), at, i;
    DMUS_IO_STYLEPART part;
    DMUS_IO_STYLENOTE note;
    DMUS_IO_STYLECURVE curve;
    DMUS_IO_STYLEMARKER marker;
    DMUS_IO_STYLERESOLUTION res;
    DMUS_IO_STYLE_ANTICIPATION anti;

    if (name)
        unfo(name);
    memset(&part, 0, sizeof(part));
    part.timeSig.bBeatsPerMeasure = 4;
    part.wNbrMeasures = 1;
    part.guidPartID = guid_obj;
    chunk(DMUS_FOURCC_PART_CHUNK, &part, prth_size);

    at = open_chunk(DMUS_FOURCC_NOTE_CHUNK);
    if (note_elem != ~0u)
    {
        put_dword(note_elem);
        for (i = 0; i < 2; i++)
        {
            memset(&note, 0, sizeof(note));
            note.mtGridStart = i;
            note.wMusicValue = 60 + i;
            note.bVelocity = 100;
            put(&note, sizeof(note));
        }
        for (i = 0; i < note_chunk_extra; i++)
            riff[riff_len++] = 0xee;
    }
    else
        riff[riff_len++] = 1, riff[riff_len++] = 2; /* too short for the element size */
    close_chunk(at);

    memset(&curve, 0, sizeof(curve));
    at = open_chunk(DMUS_FOURCC_CURVE_CHUNK);
    put_dword(sizeof(curve));
    put(&curve, sizeof(curve));
    close_chunk(at);
    memset(&marker, 0, sizeof(marker));
    at = open_chunk(DMUS_FOURCC_MARKER_CHUNK);
    put_dword(sizeof(marker));
    put(&marker, sizeof(marker));
    put(&marker, sizeof(marker));
    close_chunk(at);
    memset(&res, 0, sizeof(res));
    at = open_chunk(DMUS_FOURCC_RESOLUTION_CHUNK);
    put_dword(sizeof(res));
    put(&res, sizeof(res));
    put(&res, sizeof(res));
    close_chunk(at);
    memset(&anti, 0, sizeof(anti));
    at = open_chunk(DMUS_FOURCC_ANTICIPATION_CHUNK);
    put_dword(sizeof(anti));
    put(&anti, sizeof(anti));
    close_chunk(at);
    chunk(mmioFOURCC('z', 'z', 'z', 'z'), "zz", 2);
    close_list(l);
}

/* A pattern with every chunk parse_pttn_list knows, plus two part references (the second
 * with a short prfc, which drops only that reference). */
static void full_pattern(const WCHAR *name, const WCHAR *band, DWORD ptnh_size)
{
    DWORD l = open_list(FOURCC_LIST, DMUS_FOURCC_PATTERN_LIST), pref, rhythm = 0x55;
    DMUS_IO_PATTERN p;
    DMUS_IO_MOTIFSETTINGS ms;
    DMUS_IO_PARTREF ref;

    if (name)
        unfo(name);
    memset(&p, 0, sizeof(p));
    p.timeSig.bBeatsPerMeasure = 3;
    p.wNbrMeasures = 4;
    chunk(DMUS_FOURCC_PATTERN_CHUNK, &p, ptnh_size);
    chunk(DMUS_FOURCC_RHYTHM_CHUNK, &rhythm, 4);
    memset(&ms, 0, sizeof(ms));
    ms.dwRepeats = 2;
    chunk(DMUS_FOURCC_MOTIFSETTINGS_CHUNK, &ms, sizeof(ms));
    if (band)
        band_form(band);
    memset(&ref, 0, sizeof(ref));
    ref.guidPartID = guid_obj;
    ref.dwPChannel = 9;
    pref = open_list(FOURCC_LIST, DMUS_FOURCC_PARTREF_LIST);
    unfo(L"Ref one");
    chunk(DMUS_FOURCC_PARTREF_CHUNK, &ref, sizeof(ref));
    close_list(pref);
    pref = open_list(FOURCC_LIST, DMUS_FOURCC_PARTREF_LIST);
    chunk(DMUS_FOURCC_PARTREF_CHUNK, &ref, 10);
    close_list(pref);
    pref = open_list(FOURCC_RIFF, mmioFOURCC('X', 'X', 'X', 'X'));
    put_dword(0);
    close_list(pref);
    chunk(mmioFOURCC('q', 'q', 'q', 'q'), "qqqq", 4);
    close_list(l);
}

static DWORD style_header(void)
{
    DWORD dmst = open_list(FOURCC_RIFF, DMUS_FOURCC_STYLE_FORM);
    DMUS_IO_STYLE s;
    memset(&s, 0, sizeof(s));
    s.timeSig.bBeatsPerMeasure = 4;
    s.timeSig.bBeat = 4;
    s.timeSig.wGridsPerBeat = 4;
    s.dblTempo = 120.0;
    chunk(DMUS_FOURCC_STYLE_CHUNK, &s, sizeof(s));
    return dmst;
}

static void build_full_style(void)
{
    DMUS_IO_VERSION v = {0x00010002, 0x00030004};
    FILETIME ft = {0x11111111, 0x22222222};
    DWORD dmst, l;

    riff_len = 0;
    dmst = style_header();
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_obj, sizeof(guid_obj));
    chunk(DMUS_FOURCC_VERSION_CHUNK, &v, sizeof(v));
    wstr_chunk(DMUS_FOURCC_CATEGORY_CHUNK, L"Category");
    chunk(DMUS_FOURCC_DATE_CHUNK, &ft, sizeof(ft));
    wstr_chunk(DMUS_FOURCC_FILE_CHUNK, L"groove.sty");
    wstr_chunk(DMUS_FOURCC_NAME_CHUNK, L"Name chunk");
    l = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wstr_chunk(DMUS_FOURCC_UNAM_CHUNK, L"Groove");
    wstr_chunk(DMUS_FOURCC_UART_CHUNK, L"Artist");
    wstr_chunk(mmioFOURCC('I', 'C', 'O', 'P'), L"C");
    wstr_chunk(DMUS_FOURCC_USBJ_CHUNK, L"Subject");
    wstr_chunk(mmioFOURCC('I', 'C', 'M', 'T'), L"Comment");
    chunk(mmioFOURCC('X', 'X', 'X', 'X'), "abcd", 4);
    close_list(l);
    part_list(L"Bass", sizeof(DMUS_IO_STYLEPART), sizeof(DMUS_IO_STYLENOTE), 2);
    full_pattern(L"Intro", L"Pattern band", sizeof(DMUS_IO_PATTERN));
    pattern_list(L"Fill");
    pattern_list(NULL);
    band_form(L"Band A");
    band_form(L"Band B");
    l = open_list(FOURCC_RIFF, mmioFOURCC('X', 'X', 'X', 'X'));
    put_dword(7);
    close_list(l);
    l = open_list(FOURCC_LIST, mmioFOURCC('Y', 'Y', 'Y', 'Y'));
    put_dword(7);
    close_list(l);
    chunk(mmioFOURCC('a', 'b', 'c', 'd'), "abcdef", 6);
    close_list(dmst);
}

static void style_methods(void)
{
    IDirectMusicStyle8 *style = new_style("style");
    IDirectMusicStyle *style1 = NULL;
    IDirectMusicChordMap *map;
    IDirectMusicSegment *seg;
    IDirectMusicBand *band;
    IPersistStream *ps = NULL;
    IUnknown *unk = NULL;
    DMUS_TIMESIGNATURE ts;
    WCHAR name[DMUS_MAX_NAME];
    DWORD lo, hi;
    double tempo;
    CLSID cls;

    if (!style)
        return;
    HR("style qi IUnknown", IDirectMusicStyle8_QueryInterface(style, &IID_IUnknown, (void **)&unk));
    printf("  same=%d\n", unk == (IUnknown *)style);
    if (unk)
        IUnknown_Release(unk);
    HR("style qi Style", IDirectMusicStyle8_QueryInterface(style, &IID_IDirectMusicStyle, (void **)&style1));
    if (style1)
        IDirectMusicStyle_Release(style1);
    HR("style qi Object", IDirectMusicStyle8_QueryInterface(style, &IID_IDirectMusicObject, (void **)&unk));
    if (unk)
    {
        IUnknown *back = NULL;
        HR("style object qi Style8", IUnknown_QueryInterface(unk, &IID_IDirectMusicStyle8, (void **)&back));
        printf("  same=%d\n", back == (IUnknown *)style);
        if (back)
            IUnknown_Release(back);
        IUnknown_Release(unk);
    }
    unk = (IUnknown *)1;
    HR("style qi Track", IDirectMusicStyle8_QueryInterface(style, &IID_IDirectMusicTrack, (void **)&unk));
    printf("  out null=%d\n", unk == NULL);
    HR("style qi Band", IDirectMusicStyle8_QueryInterface(style, &IID_IDirectMusicBand, (void **)&unk));
    HR("style qi PersistStream", IDirectMusicStyle8_QueryInterface(style, &IID_IPersistStream, (void **)&ps));
    if (ps)
    {
        IStream *s = stream_of("", 0);
        memset(&cls, 0, sizeof(cls));
        HR("style GetClassID", IPersistStream_GetClassID(ps, &cls));
        printf("  class %08lx-%04x-%04x\n", cls.Data1, cls.Data2, cls.Data3);
        HR("style IsDirty", IPersistStream_IsDirty(ps));
        HR("style Save", IPersistStream_Save(ps, s, TRUE));
        HR("style GetSizeMax", IPersistStream_GetSizeMax(ps, NULL));
        IStream_Release(s);
        IPersistStream_Release(ps);
    }

    HR("style GetBand NULL name", IDirectMusicStyle8_GetBand(style, NULL, &band));
    get_band(style, "empty style", L"Band A");
    lstrcpyW(name, L"untouched");
    HR("style EnumBand", IDirectMusicStyle8_EnumBand(style, 0, name));
    printf("  name=%s\n", w2a(name));
    band = (IDirectMusicBand *)1;
    HR("style GetDefaultBand", IDirectMusicStyle8_GetDefaultBand(style, &band));
    printf("  out null=%d\n", band == NULL);
    HR("style GetDefaultBand NULL", IDirectMusicStyle8_GetDefaultBand(style, NULL));
    motifs(style, "empty style");
    HR("style EnumMotif NULL", IDirectMusicStyle8_EnumMotif(style, 0, NULL));
    seg = NULL;
    HR("style GetMotif", IDirectMusicStyle8_GetMotif(style, (WCHAR *)L"Intro", &seg));
    printf("  out null=%d\n", seg == NULL);
    map = NULL;
    HR("style GetDefaultChordMap", IDirectMusicStyle8_GetDefaultChordMap(style, &map));
    printf("  out null=%d\n", map == NULL);
    HR("style EnumChordMap", IDirectMusicStyle8_EnumChordMap(style, 0, name));
    HR("style GetChordMap", IDirectMusicStyle8_GetChordMap(style, name, &map));
    printf("  out null=%d\n", map == NULL);
    memset(&ts, 0, sizeof(ts));
    HR("style GetTimeSignature", IDirectMusicStyle8_GetTimeSignature(style, &ts));
    printf("  touched=%d\n", touched((BYTE *)&ts, sizeof(ts)));
    lo = hi = 77;
    HR("style GetEmbellishmentLength", IDirectMusicStyle8_GetEmbellishmentLength(style, 1, 2, &lo, &hi));
    printf("  min=%lu max=%lu\n", (unsigned long)lo, (unsigned long)hi);
    tempo = 1.0;
    HR("style GetTempo", IDirectMusicStyle8_GetTempo(style, &tempo));
    printf("  untouched=%d\n", tempo == 1.0);
    lstrcpyW(name, L"untouched");
    HR("style EnumPattern", IDirectMusicStyle8_EnumPattern(style, 0, DMUS_STYLET_PATTERN, name));
    printf("  name=%s\n", w2a(name));
    style_desc(style, "empty style");
    printf("style addref %lu\n", IDirectMusicStyle8_AddRef(style));
    printf("style release %lu\n", IDirectMusicStyle8_Release(style));
    printf("style release %lu\n", IDirectMusicStyle8_Release(style));
}

static void style_object(void)
{
    IDirectMusicStyle8 *style = new_style("style");
    IDirectMusicObject *obj = NULL;
    DMUS_OBJECTDESC desc;
    IStream *s;
    DWORD dmst, l;

    if (!style)
        return;
    IDirectMusicStyle8_QueryInterface(style, &IID_IDirectMusicObject, (void **)&obj);
    HR("object GetDescriptor NULL", IDirectMusicObject_GetDescriptor(obj, NULL));
    HR("object SetDescriptor NULL", IDirectMusicObject_SetDescriptor(obj, NULL));
    memset(&desc, 0, sizeof(desc));
    desc.dwSize = sizeof(desc);
    desc.dwValidData = DMUS_OBJ_CLASS | DMUS_OBJ_OBJECT | DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY |
                       DMUS_OBJ_FILENAME | DMUS_OBJ_VERSION | DMUS_OBJ_DATE;
    desc.guidClass = CLSID_DirectMusicBand;
    desc.guidObject = guid_obj;
    lstrcpyW(desc.wszName, L"Set name");
    lstrcpyW(desc.wszCategory, L"Set category");
    lstrcpyW(desc.wszFileName, L"set.sty");
    desc.vVersion.dwVersionMS = 5;
    desc.vVersion.dwVersionLS = 6;
    desc.ftDate.dwLowDateTime = 7;
    desc.ftDate.dwHighDateTime = 8;
    HR("object SetDescriptor", IDirectMusicObject_SetDescriptor(obj, &desc));
    printf("  valid now=%lx\n", (unsigned long)desc.dwValidData);
    style_desc(style, "set");

    /* ParseDescriptor: the supported chunks (guid, version, name, UNFO UNAM), the unsupported
     * category, then the wrong form and the argument checks. */
    riff_len = 0;
    dmst = style_header();
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_ref, sizeof(guid_ref));
    wstr_chunk(DMUS_FOURCC_CATEGORY_CHUNK, L"Not parsed");
    {
        DMUS_IO_VERSION v = {0x10, 0x20};
        chunk(DMUS_FOURCC_VERSION_CHUNK, &v, sizeof(v));
    }
    wstr_chunk(DMUS_FOURCC_NAME_CHUNK, L"Name first");
    unfo(L"Unfo second");
    pattern_list(L"Ignored");
    close_list(dmst);
    chunk(mmioFOURCC('a', 'f', 't', 'r'), "abcd", 4);
    s = stream_of(riff, riff_len);
    memset(&desc, 0, sizeof(desc));
    HR("parse", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
    print_desc("parse", &desc);
    printf("parse stream at %lu of %lu\n", stream_pos(s), (unsigned long)riff_len);
    IStream_Release(s);

    riff_len = 0;
    dmst = style_header();
    l = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wstr_chunk(mmioFOURCC('I', 'N', 'A', 'M'), L"Inam name");
    close_list(l);
    close_list(dmst);
    s = stream_of(riff, riff_len);
    memset(&desc, 0, sizeof(desc));
    HR("parse inam", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
    print_desc("parse inam", &desc);
    IStream_Release(s);

    riff_len = 0;
    dmst = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
    unfo(L"A band");
    close_list(dmst);
    chunk(mmioFOURCC('a', 'f', 't', 'r'), "abcd", 4);
    s = stream_of(riff, riff_len);
    memset(&desc, 0, sizeof(desc));
    HR("parse wrong form", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
    printf("parse wrong form stream at %lu of %lu\n", stream_pos(s), (unsigned long)riff_len);
    HR("parse NULL desc", IDirectMusicObject_ParseDescriptor(obj, s, NULL));
    HR("parse NULL stream", IDirectMusicObject_ParseDescriptor(obj, NULL, &desc));
    IStream_Release(s);
    s = stream_of("", 0);
    HR("parse empty", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
    IStream_Release(s);
    /* A sub-chunk running past its form. */
    riff_len = 0;
    dmst = style_header();
    chunk_claim(DMUS_FOURCC_GUID_CHUNK, 64, &guid_ref, sizeof(guid_ref));
    close_list(dmst);
    s = stream_of(riff, riff_len);
    HR("parse overrun", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
    IStream_Release(s);
    style_desc(style, "after parse");

    IDirectMusicObject_Release(obj);
    printf("style release %lu\n", IDirectMusicStyle8_Release(style));
}

static void style_loads(void)
{
    IDirectMusicStyle8 *style;
    DWORD dmst, l, full;

    build_full_style();
    full = riff_len;
    if ((style = new_style("full")))
    {
        style_load(style, "full", full);
        style_desc(style, "full");
        motifs(style, "full");
        get_band(style, "full", L"Band A");
        get_band(style, "full", L"Band B");
        get_band(style, "full", L"Pattern band");
        get_band(style, "full", L"Groove");
        /* A second Load appends to the same lists. */
        riff_len = 0;
        dmst = style_header();
        pattern_list(L"Again");
        band_form(L"Band A");
        close_list(dmst);
        style_load(style, "again", riff_len);
        motifs(style, "again");
        get_band(style, "again", L"Band A");
        style_desc(style, "again");
        printf("full release %lu\n", IDirectMusicStyle8_Release(style));
    }

    /* Over-long: the form claims 16 more bytes than the stream holds, so the loop replays
     * the last chunk header it read (an unknown 'abcd') against the end of the stream. */
    build_full_style();
    {
        DWORD size;
        memcpy(&size, riff + 4, 4);
        size += 16;
        memcpy(riff + 4, &size, 4);
    }
    if ((style = new_style("over-long")))
    {
        style_load(style, "over-long", riff_len);
        motifs(style, "over-long");
        printf("over-long release %lu\n", IDirectMusicStyle8_Release(style));
    }

    /* An empty top-level UNFO list still reads one chunk -- the guid after it, outside the
     * list -- so the form loop then replays that guid header at the end of the stream:
     * DMUS_OBJ_OBJECT gets set with nothing read. */
    riff_len = 0;
    dmst = style_header();
    l = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    close_list(l);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_ref, sizeof(guid_ref));
    close_list(dmst);
    if ((style = new_style("empty unfo")))
    {
        style_load(style, "empty unfo", riff_len);
        style_desc(style, "empty unfo");
        printf("empty unfo release %lu\n", IDirectMusicStyle8_Release(style));
    }

#define FAIL_CASE(tag, ...)                                                 \
    do                                                                      \
    {                                                                       \
        riff_len = 0;                                                       \
        dmst = style_header();                                              \
        pattern_list(L"Before");                                            \
        __VA_ARGS__;                                                        \
        pattern_list(L"After");                                             \
        close_list(dmst);                                                   \
        if ((style = new_style(tag)))                                       \
        {                                                                   \
            style_load(style, tag, riff_len);                               \
            motifs(style, tag);                                             \
            printf("%s release %lu\n", tag, IDirectMusicStyle8_Release(style)); \
        }                                                                   \
    } while (0)

    FAIL_CASE("bad prth", part_list(L"P", 8, sizeof(DMUS_IO_STYLENOTE), 0));
    FAIL_CASE("bad note size", part_list(L"P", sizeof(DMUS_IO_STYLEPART), 99, 0));
    FAIL_CASE("short note chunk", part_list(L"P", sizeof(DMUS_IO_STYLEPART), ~0u, 0));
    FAIL_CASE("unnamed part", part_list(NULL, sizeof(DMUS_IO_STYLEPART), sizeof(DMUS_IO_STYLENOTE), 0));
    FAIL_CASE("bad ptnh", full_pattern(L"Bad", NULL, 10));
    FAIL_CASE("pattern no band", full_pattern(L"No band", NULL, sizeof(DMUS_IO_PATTERN)));
    FAIL_CASE("part overrun", {
        DWORD pl = open_list(FOURCC_LIST, DMUS_FOURCC_PART_LIST);
        chunk_claim(DMUS_FOURCC_PART_CHUNK, 400, "abcd", 4);
        close_list(pl);
    });
    FAIL_CASE("pattern overrun", {
        DWORD pl = open_list(FOURCC_LIST, DMUS_FOURCC_PATTERN_LIST);
        unfo(L"Overrun");
        chunk_claim(DMUS_FOURCC_RHYTHM_CHUNK, 400, "abcd", 4);
        close_list(pl);
    });
    /* A band form whose only chunk runs past it: dmband's Load fails. */
    FAIL_CASE("pattern bad band", {
        DWORD pl = open_list(FOURCC_LIST, DMUS_FOURCC_PATTERN_LIST), bf;
        unfo(L"Bad band");
        bf = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
        chunk_claim(DMUS_FOURCC_GUID_CHUNK, 400, "abcd", 4);
        close_list(bf);
        close_list(pl);
    });
    FAIL_CASE("style bad band", {
        DWORD bf = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
        chunk_claim(DMUS_FOURCC_GUID_CHUNK, 400, "abcd", 4);
        close_list(bf);
    });
#undef FAIL_CASE

    /* Cut at a sub-chunk boundary inside a pattern list. */
    riff_len = 0;
    dmst = style_header();
    pattern_list(L"Whole");
    l = open_list(FOURCC_LIST, DMUS_FOURCC_PATTERN_LIST);
    unfo(L"Cut");
    {
        DMUS_IO_PATTERN p;
        memset(&p, 0, sizeof(p));
        chunk(DMUS_FOURCC_PATTERN_CHUNK, &p, sizeof(p));
        full = riff_len;
        chunk(DMUS_FOURCC_PATTERN_CHUNK, &p, sizeof(p));
    }
    close_list(l);
    close_list(dmst);
    if ((style = new_style("cut")))
    {
        style_load(style, "cut", full);
        motifs(style, "cut");
        printf("cut release %lu\n", IDirectMusicStyle8_Release(style));
    }

    /* Not a style: another RIFF form (skipped by its size, from after the form type) and a
     * LIST. */
    riff_len = 0;
    dmst = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
    put_dword(0);
    close_list(dmst);
    chunk(mmioFOURCC('a', 'f', 't', 'r'), "abcdabcdabcd", 12);
    if ((style = new_style("wrong form")))
    {
        style_load(style, "wrong form", riff_len);
        printf("wrong form release %lu\n", IDirectMusicStyle8_Release(style));
    }
    riff_len = 0;
    dmst = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_FORM);
    put_dword(0);
    close_list(dmst);
    chunk(mmioFOURCC('a', 'f', 't', 'r'), "abcdabcdabcd", 12);
    if ((style = new_style("list form")))
    {
        style_load(style, "list form", riff_len);
        printf("list form release %lu\n", IDirectMusicStyle8_Release(style));
    }
}

/* The C reads uninitialized memory or dereferences NULL on every one of these; the Rust
 * handles the first group (zeroed chunk headers and counts) and crashes on the second just as
 * the C does, so the order puts the survivable calls first. */
static void invalid_calls(void)
{
    IDirectMusicStyle8 *style;
    IDirectMusicTrack8 *track;
    DWORD dmst, l;

    /* An empty stream: style.c:769, chordtrack.c:356 and commandtrack.c:288-289 switch on a
     * chunk header IStream_Read never filled. */
    riff_len = 0;
    if ((style = new_style("empty")))
    {
        style_load(style, "empty", 0);
        printf("empty release %lu\n", IDirectMusicStyle8_Release(style));
    }
    release_track(load_track(&CLSID_DirectMusicChordTrack, "chord empty", 0, 0), "chord empty");
    release_track(load_track(&CLSID_DirectMusicCommandTrack, "command empty", 0, 0), "command empty");
    /* A style form with no chunks: parse_style_form (style.c:623) reads its first header
     * past the end of the stream into an uninitialized Chunk. */
    riff_len = 0;
    dmst = open_list(FOURCC_RIFF, DMUS_FOURCC_STYLE_FORM);
    close_list(dmst);
    if ((style = new_style("bare form")))
    {
        style_load(style, "bare form", riff_len);
        style_desc(style, "bare form");
        printf("bare form release %lu\n", IDirectMusicStyle8_Release(style));
    }

    /* NULL out-pointers: chordtrack.c:50 (every track's QueryInterface), style.c:113. */
    if ((track = create(&CLSID_DirectMusicChordTrack, &IID_IDirectMusicTrack8, "chord")))
    {
        HR("chord qi NULL out", IDirectMusicTrack8_QueryInterface(track, &IID_IUnknown, NULL));
        release_track(track, "chord");
    }
    if ((style = new_style("style")))
    {
        HR("style qi NULL out", IDirectMusicStyle8_QueryInterface(style, &IID_IUnknown, NULL));
        printf("style release %lu\n", IDirectMusicStyle8_Release(style));
    }
    /* A loaded style track asked for its style with a NULL param: styletrack.c:148. */
    riff_len = 0;
    l = open_list(FOURCC_LIST, DMUS_FOURCC_STYLE_TRACK_LIST);
    style_ref(100, 4, 1, 1);
    close_list(l);
    loader_mode = 0;
    if ((track = load_track(&CLSID_DirectMusicStyleTrack, "sttr", riff_len, 1)))
    {
        HR("sttr get style NULL", IDirectMusicTrack8_GetParam(track, &GUID_IDirectMusicStyle, 0, NULL, NULL));
        release_track(track, "sttr");
    }
    drop_loaded();
    /* A command chunk declaring a 0-byte struct: commandtrack.c:300 divides by it. */
    riff_len = 0;
    command_chunk(0, 12);
    release_track(load_track(&CLSID_DirectMusicCommandTrack, "command zero struct", riff_len, 0),
                  "command zero struct");
}

int main(int argc, char **argv)
{
    static const struct
    {
        const CLSID *clsid;
        const char *name;
    } tracks[] = {
        {&CLSID_DirectMusicAuditionTrack, "audition"},
        {&CLSID_DirectMusicChordTrack, "chord"},
        {&CLSID_DirectMusicCommandTrack, "command"},
        {&CLSID_DirectMusicMotifTrack, "motif"},
        {&CLSID_DirectMusicMuteTrack, "mute"},
        {&CLSID_DirectMusicStyleTrack, "styletrack"},
    };
    IClassFactory *cf;
    int i;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dmstyle");
    CoInitialize(NULL);

    if (!(cf = factory(&CLSID_DirectMusicStyle, "dmstyle")))
        return 1;
    IClassFactory_Release(cf);
    printf("dmstyle create hr=00000000\n");

    factories();
    for (i = 0; i < (int)ARRAY_SIZE(tracks); i++)
        track_basics(tracks[i].clsid, tracks[i].name);
    chord_track();
    command_track();
    stub_loads();
    style_track();
    style_methods();
    style_object();
    style_loads();
    if (invalid)
        invalid_calls();
    HR("can unload", ((CANUNLOAD)dx_proc("DllCanUnloadNow"))());
    CoUninitialize();
    printf("probe done\n");
    return 0;
}
