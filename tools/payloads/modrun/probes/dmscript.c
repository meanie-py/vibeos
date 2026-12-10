/* modrun probe: dmscript (dll/directx/wine/dmscript -> dmscript-rust) against its pre-flip C.
 *
 * Grades every class DllGetClassObject serves (the script, the script track, and the eight
 * create_unimpl_instance stubs), the script object (QueryInterface table, the
 * IDirectMusicScript stubs, the descriptor methods, ParseDescriptor, and the hand-rolled RIFF
 * walker in IPersistStream::Load) and the script track (QueryInterface, parameter table,
 * the play stubs, IPersistStream). Load and ParseDescriptor read from a stream of our own that
 * logs every Seek and Clone and, when asked, answers IDirectMusicGetLoader with a fake loader
 * whose GetObject prints the descriptor it was handed -- which is how the nested-RIFF branch of
 * Load is graded without a real loader. The descriptor helpers are dmusic's dmobject.c, kept C
 * in both variants. Only values are printed -- HRESULTs, counts, offsets, flags, GUID Data1,
 * strings we put in ourselves -- never a pointer, so the outputs diff byte for byte. */
#include "dx_probe.h"
#include <objbase.h>
#include <dmusici.h>
#include <dmusicf.h>

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);

/* mingw-w64's dmusici.h defines only the IUnknown macros of IDirectMusicScript. */
#ifndef IDirectMusicScript_Init
#define IDirectMusicScript_Init(p, a, b) (p)->lpVtbl->Init(p, a, b)
#define IDirectMusicScript_CallRoutine(p, a, b) (p)->lpVtbl->CallRoutine(p, a, b)
#define IDirectMusicScript_SetVariableVariant(p, a, b, c, d) (p)->lpVtbl->SetVariableVariant(p, a, b, c, d)
#define IDirectMusicScript_GetVariableVariant(p, a, b, c) (p)->lpVtbl->GetVariableVariant(p, a, b, c)
#define IDirectMusicScript_SetVariableNumber(p, a, b, c) (p)->lpVtbl->SetVariableNumber(p, a, b, c)
#define IDirectMusicScript_GetVariableNumber(p, a, b, c) (p)->lpVtbl->GetVariableNumber(p, a, b, c)
#define IDirectMusicScript_SetVariableObject(p, a, b, c) (p)->lpVtbl->SetVariableObject(p, a, b, c)
#define IDirectMusicScript_GetVariableObject(p, a, b, c, d) (p)->lpVtbl->GetVariableObject(p, a, b, c, d)
#define IDirectMusicScript_EnumRoutine(p, a, b) (p)->lpVtbl->EnumRoutine(p, a, b)
#define IDirectMusicScript_EnumVariable(p, a, b) (p)->lpVtbl->EnumVariable(p, a, b)
#endif

#ifndef DMUS_E_SCRIPT_INVALID_FILE
#define DMUS_E_SCRIPT_INVALID_FILE MAKE_DMHRESULTERROR(0x0218)
#endif

/* An out-pointer a call should leave alone (or overwrite): only ever compared, never printed. */
#define SENTINEL ((void *)(ULONG_PTR)0x5a5a5a50)

static int invalid;

/* ---- a stream over a byte buffer that logs Seek/Clone and can carry a loader ---- */

struct mstream
{
    IStream IStream_iface;
    IDirectMusicGetLoader IDirectMusicGetLoader_iface;
    LONG ref;
    const BYTE *data;
    ULONG size;
    LONGLONG pos;
    int id, has_loader;
};

static int stream_ids, streams_live, stream_reads;

static struct mstream *impl_from_IStream(IStream *iface)
{
    return CONTAINING_RECORD(iface, struct mstream, IStream_iface);
}

static struct mstream *impl_from_IDirectMusicGetLoader(IDirectMusicGetLoader *iface)
{
    return CONTAINING_RECORD(iface, struct mstream, IDirectMusicGetLoader_iface);
}

static HRESULT WINAPI ms_QueryInterface(IStream *iface, REFIID riid, void **out)
{
    struct mstream *s = impl_from_IStream(iface);
    if (IsEqualIID(riid, &IID_IUnknown) || IsEqualIID(riid, &IID_IStream) ||
        IsEqualIID(riid, &IID_ISequentialStream))
        *out = &s->IStream_iface;
    else if (IsEqualIID(riid, &IID_IDirectMusicGetLoader))
    {
        printf("  s%d qi getloader -> %s\n", s->id, s->has_loader ? "yes" : "no");
        if (!s->has_loader)
        {
            *out = NULL;
            return E_NOINTERFACE;
        }
        *out = &s->IDirectMusicGetLoader_iface;
    }
    else
    {
        *out = NULL;
        return E_NOINTERFACE;
    }
    IUnknown_AddRef((IUnknown *)*out);
    return S_OK;
}

static ULONG WINAPI ms_AddRef(IStream *iface)
{
    return InterlockedIncrement(&impl_from_IStream(iface)->ref);
}

static ULONG WINAPI ms_Release(IStream *iface)
{
    struct mstream *s = impl_from_IStream(iface);
    LONG ref = InterlockedDecrement(&s->ref);
    if (!ref)
    {
        streams_live--;
        free(s);
    }
    return ref;
}

static HRESULT WINAPI ms_Read(IStream *iface, void *buf, ULONG cb, ULONG *read)
{
    struct mstream *s = impl_from_IStream(iface);
    ULONG n = 0;
    stream_reads++;
    if (s->pos >= 0 && s->pos < (LONGLONG)s->size)
    {
        n = s->size - (ULONG)s->pos;
        if (n > cb)
            n = cb;
        memcpy(buf, s->data + s->pos, n);
        s->pos += n;
    }
    if (read)
        *read = n;
    return n == cb ? S_OK : S_FALSE;
}

static HRESULT WINAPI ms_Write(IStream *iface, const void *buf, ULONG cb, ULONG *written)
{
    printf("  s%d write %lu\n", impl_from_IStream(iface)->id, (unsigned long)cb);
    return STG_E_ACCESSDENIED;
}

static HRESULT WINAPI ms_Seek(IStream *iface, LARGE_INTEGER move, DWORD origin, ULARGE_INTEGER *newpos)
{
    struct mstream *s = impl_from_IStream(iface);
    LONGLONG base = origin == STREAM_SEEK_SET ? 0 : origin == STREAM_SEEK_CUR ? s->pos : (LONGLONG)s->size;
    LONGLONG to = base + move.QuadPart;
    printf("  s%d seek %s %lld -> %lld\n", s->id,
           origin == STREAM_SEEK_SET ? "set" : origin == STREAM_SEEK_CUR ? "cur" : "end",
           (long long)move.QuadPart, (long long)to);
    if (to < 0)
        return STG_E_INVALIDFUNCTION;
    s->pos = to;
    if (newpos)
        newpos->QuadPart = (ULONGLONG)to;
    return S_OK;
}

static HRESULT WINAPI ms_SetSize(IStream *iface, ULARGE_INTEGER size) { return E_NOTIMPL; }
static HRESULT WINAPI ms_CopyTo(IStream *iface, IStream *to, ULARGE_INTEGER cb, ULARGE_INTEGER *read,
                                ULARGE_INTEGER *written)
{
    return E_NOTIMPL;
}
static HRESULT WINAPI ms_Commit(IStream *iface, DWORD flags) { return E_NOTIMPL; }
static HRESULT WINAPI ms_Revert(IStream *iface) { return E_NOTIMPL; }
static HRESULT WINAPI ms_LockRegion(IStream *iface, ULARGE_INTEGER off, ULARGE_INTEGER cb, DWORD type)
{
    return E_NOTIMPL;
}
static HRESULT WINAPI ms_UnlockRegion(IStream *iface, ULARGE_INTEGER off, ULARGE_INTEGER cb, DWORD type)
{
    return E_NOTIMPL;
}
static HRESULT WINAPI ms_Stat(IStream *iface, STATSTG *stat, DWORD flag) { return E_NOTIMPL; }
static HRESULT WINAPI ms_Clone(IStream *iface, IStream **out);

static IStreamVtbl ms_vtbl = {
    .QueryInterface = ms_QueryInterface,
    .AddRef = ms_AddRef,
    .Release = ms_Release,
    .Read = ms_Read,
    .Write = ms_Write,
    .Seek = ms_Seek,
    .SetSize = ms_SetSize,
    .CopyTo = ms_CopyTo,
    .Commit = ms_Commit,
    .Revert = ms_Revert,
    .LockRegion = ms_LockRegion,
    .UnlockRegion = ms_UnlockRegion,
    .Stat = ms_Stat,
    .Clone = ms_Clone,
};

static HRESULT WINAPI gl_QueryInterface(IDirectMusicGetLoader *iface, REFIID riid, void **out)
{
    return ms_QueryInterface(&impl_from_IDirectMusicGetLoader(iface)->IStream_iface, riid, out);
}
static ULONG WINAPI gl_AddRef(IDirectMusicGetLoader *iface)
{
    return ms_AddRef(&impl_from_IDirectMusicGetLoader(iface)->IStream_iface);
}
static ULONG WINAPI gl_Release(IDirectMusicGetLoader *iface)
{
    return ms_Release(&impl_from_IDirectMusicGetLoader(iface)->IStream_iface);
}
static HRESULT WINAPI gl_GetLoader(IDirectMusicGetLoader *iface, IDirectMusicLoader **loader);

static IDirectMusicGetLoaderVtbl gl_vtbl = {
    .QueryInterface = gl_QueryInterface,
    .AddRef = gl_AddRef,
    .Release = gl_Release,
    .GetLoader = gl_GetLoader,
};

static struct mstream *new_stream(const void *data, ULONG size, int has_loader)
{
    struct mstream *s = calloc(1, sizeof(*s));
    s->IStream_iface.lpVtbl = &ms_vtbl;
    s->IDirectMusicGetLoader_iface.lpVtbl = &gl_vtbl;
    s->ref = 1;
    s->data = data;
    s->size = size;
    s->id = ++stream_ids;
    s->has_loader = has_loader;
    streams_live++;
    return s;
}

static HRESULT WINAPI ms_Clone(IStream *iface, IStream **out)
{
    struct mstream *s = impl_from_IStream(iface), *c = new_stream(s->data, s->size, s->has_loader);
    c->pos = s->pos;
    printf("  s%d clone -> s%d at %lld\n", s->id, c->id, (long long)c->pos);
    *out = &c->IStream_iface;
    return S_OK;
}

/* ---- a loader whose GetObject prints what the script's Load hands it ---- */

static LONG loader_ref, object_ref;
static HRESULT loader_result = S_OK;

static ULONG WINAPI obj_AddRef(IDirectMusicObject *iface) { return InterlockedIncrement(&object_ref); }
static ULONG WINAPI obj_Release(IDirectMusicObject *iface)
{
    LONG ref = InterlockedDecrement(&object_ref);
    printf("  object release %ld\n", (long)ref);
    return ref;
}
static HRESULT WINAPI obj_QueryInterface(IDirectMusicObject *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static IDirectMusicObjectVtbl obj_vtbl = {
    .QueryInterface = obj_QueryInterface,
    .AddRef = obj_AddRef,
    .Release = obj_Release,
};
static IDirectMusicObject fake_object = {&obj_vtbl};

static ULONG WINAPI loader_AddRef(IDirectMusicLoader *iface) { return InterlockedIncrement(&loader_ref); }
static ULONG WINAPI loader_Release(IDirectMusicLoader *iface) { return InterlockedDecrement(&loader_ref); }
static HRESULT WINAPI loader_QueryInterface(IDirectMusicLoader *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static HRESULT WINAPI loader_GetObject(IDirectMusicLoader *iface, DMUS_OBJECTDESC *desc, REFIID riid, void **out)
{
    LARGE_INTEGER zero = {{0}};
    ULARGE_INTEGER pos = {{0}};
    printf("  loader getobject size=%lu valid=%lx class=%08lx iid=%08lx stream=%d\n",
           (unsigned long)desc->dwSize, (unsigned long)desc->dwValidData,
           (unsigned long)desc->guidClass.Data1, (unsigned long)riid->Data1, desc->pStream != NULL);
    if (desc->pStream)
    {
        IStream_Seek(desc->pStream, zero, STREAM_SEEK_CUR, &pos);
        printf("  loader stream at %lu\n", (unsigned long)pos.QuadPart);
    }
    if (FAILED(loader_result))
    {
        *out = NULL;
        return loader_result;
    }
    object_ref++;
    *out = &fake_object;
    return S_OK;
}
static IDirectMusicLoaderVtbl loader_vtbl = {
    .QueryInterface = loader_QueryInterface,
    .AddRef = loader_AddRef,
    .Release = loader_Release,
    .GetObject = loader_GetObject,
};
static IDirectMusicLoader fake_loader = {&loader_vtbl};

static HRESULT WINAPI gl_GetLoader(IDirectMusicGetLoader *iface, IDirectMusicLoader **loader)
{
    loader_ref++;
    *loader = &fake_loader;
    return S_OK;
}

/* ---- a performance that prints any call it gets (neither variant should make one) ---- */

static ULONG WINAPI perf_AddRef(IDirectMusicPerformance *iface)
{
    printf("  perf addref\n");
    return 2;
}
static ULONG WINAPI perf_Release(IDirectMusicPerformance *iface)
{
    printf("  perf release\n");
    return 1;
}
static HRESULT WINAPI perf_QueryInterface(IDirectMusicPerformance *iface, REFIID riid, void **out)
{
    printf("  perf qi %08lx\n", (unsigned long)riid->Data1);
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

static BYTE riff[4096];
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

static void chunk(FOURCC id, const void *data, DWORD size)
{
    put(&id, 4);
    put(&size, 4);
    put(data, size);
    if (size & 1)
        riff[riff_len++] = 0;
}

/* A NUL-terminated wide string chunk. */
static void wchunk(FOURCC id, const WCHAR *str)
{
    chunk(id, str, (DWORD)(lstrlenW(str) + 1) * sizeof(WCHAR));
}

/* ---- printing helpers ---- */

static void print_w(const WCHAR *s, int max)
{
    int i;
    putchar('"');
    for (i = 0; i < max && s[i]; i++)
        putchar(s[i] >= 0x20 && s[i] < 0x7f ? (char)s[i] : '?');
    putchar('"');
}

static void print_desc(const char *tag, const DMUS_OBJECTDESC *d)
{
    printf("%s size=%lu valid=%lx object=%08lx class=%08lx-%04x version=%lx.%lx date=%lx.%lx name=",
           tag, (unsigned long)d->dwSize, (unsigned long)d->dwValidData,
           (unsigned long)d->guidObject.Data1, (unsigned long)d->guidClass.Data1, d->guidClass.Data2,
           (unsigned long)d->vVersion.dwVersionMS, (unsigned long)d->vVersion.dwVersionLS,
           (unsigned long)d->ftDate.dwHighDateTime, (unsigned long)d->ftDate.dwLowDateTime);
    print_w(d->wszName, DMUS_MAX_NAME);
    printf(" category=");
    print_w(d->wszCategory, DMUS_MAX_CATEGORY);
    printf(" file=");
    print_w(d->wszFileName, DMUS_MAX_FILENAME);
    printf(" stream=%d\n", d->pStream != NULL);
}

/* AddRef then Release, in that order (printf's argument order is unspecified). */
static void addref_release(const char *tag, IUnknown *unk)
{
    ULONG a = unk->lpVtbl->AddRef(unk);
    ULONG r = unk->lpVtbl->Release(unk);
    printf("%s addref %lu release %lu\n", tag, a, r);
}

static IClassFactory *factory(REFCLSID clsid, const char *tag)
{
    IClassFactory *cf = NULL;
    HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(clsid, &IID_IClassFactory, (void **)&cf);
    printf("%s class object hr=%08lx\n", tag, (unsigned long)hr);
    return SUCCEEDED(hr) ? cf : NULL;
}

/* ---- the class objects ---- */

static const struct
{
    const GUID *clsid;
    const char *name;
} classes[] = {
    {&CLSID_DirectMusicScriptAutoImpSegment, "AutoImpSegment"},
    {&CLSID_DirectMusicScriptTrack, "ScriptTrack"},
    {&CLSID_AudioVBScript, "AudioVBScript"},
    {&CLSID_DirectMusicScript, "Script"},
    {&CLSID_DirectMusicScriptAutoImpPerformance, "AutoImpPerformance"},
    {&CLSID_DirectMusicScriptSourceCodeLoader, "SourceCodeLoader"},
    {&CLSID_DirectMusicScriptAutoImpSegmentState, "AutoImpSegmentState"},
    {&CLSID_DirectMusicScriptAutoImpAudioPathConfig, "AutoImpAudioPathConfig"},
    {&CLSID_DirectMusicScriptAutoImpAudioPath, "AutoImpAudioPath"},
    {&CLSID_DirectMusicScriptAutoImpSong, "AutoImpSong"},
};

static void class_objects(void)
{
    GETCLASS get = (GETCLASS)dx_proc("DllGetClassObject");
    static const GUID *iids[] = {&IID_IUnknown, &IID_IClassFactory, &IID_IDirectMusicScript,
                                 &IID_IDirectMusicTrack8, &IID_IPersistStream, &IID_IDirectMusicObject};
    char tag[96];
    void *out;
    int i, j;

    out = SENTINEL;
    HR("class object bogus", get(&IID_IUnknown, &IID_IClassFactory, &out));
    printf("  out untouched=%d\n", out == SENTINEL);
    out = SENTINEL;
    HR("class object NULL out bogus", get(&CLSID_DirectMusicBand, &IID_IClassFactory, NULL));

    for (i = 0; i < (int)(sizeof(classes) / sizeof(classes[0])); i++)
    {
        IClassFactory *cf;
        IUnknown *unk;
        /* Only IID_IClassFactory is answered; every other IID leaves *ppv as it was. */
        out = SENTINEL;
        sprintf(tag, "%s class object IUnknown", classes[i].name);
        HR(tag, get(classes[i].clsid, &IID_IUnknown, &out));
        printf("  out untouched=%d\n", out == SENTINEL);
        out = SENTINEL;
        sprintf(tag, "%s class object IDirectMusicScript", classes[i].name);
        HR(tag, get(classes[i].clsid, &IID_IDirectMusicScript, &out));
        printf("  out untouched=%d\n", out == SENTINEL);
        if (!(cf = factory(classes[i].clsid, classes[i].name)))
            continue;
        addref_release(" ", (IUnknown *)cf);
        unk = NULL;
        sprintf(tag, "  qi IUnknown");
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IUnknown, (void **)&unk));
        printf("  same=%d\n", unk == (IUnknown *)cf);
        unk = SENTINEL;
        HR("  qi IClassFactory", IClassFactory_QueryInterface(cf, &IID_IClassFactory, (void **)&unk));
        printf("  same=%d\n", unk == (IUnknown *)cf);
        unk = SENTINEL;
        HR("  qi IPersistStream", IClassFactory_QueryInterface(cf, &IID_IPersistStream, (void **)&unk));
        printf("  null=%d\n", unk == NULL);
        HR("  qi NULL out", IClassFactory_QueryInterface(cf, &IID_IUnknown, NULL));
        HR("  lock", IClassFactory_LockServer(cf, TRUE));
        HR("  unlock", IClassFactory_LockServer(cf, FALSE));
        for (j = 0; j < (int)(sizeof(iids) / sizeof(iids[0])); j++)
        {
            out = SENTINEL;
            sprintf(tag, "  create iid %08lx", (unsigned long)iids[j]->Data1);
            HR(tag, IClassFactory_CreateInstance(cf, NULL, iids[j], &out));
            printf("  out %s\n", out == SENTINEL ? "untouched" : out ? "set" : "null");
            if (out && out != SENTINEL)
                printf("  release %lu\n", IUnknown_Release((IUnknown *)out));
        }
        out = SENTINEL;
        HR("  create aggregated", IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, &out));
        printf("  out %s\n", out == SENTINEL ? "untouched" : out ? "set" : "null");
        /* The stubs never touch the out-pointer, so a NULL one is safe there. */
        if (!IsEqualGUID(classes[i].clsid, &CLSID_DirectMusicScript) &&
            !IsEqualGUID(classes[i].clsid, &CLSID_DirectMusicScriptTrack))
            HR("  create NULL out", IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, NULL));
        IClassFactory_Release(cf);
    }
}

/* ---- the script object ---- */

static IDirectMusicScript *new_script(void)
{
    IClassFactory *cf = factory(&CLSID_DirectMusicScript, "script");
    IDirectMusicScript *script = NULL;
    HRESULT hr;
    if (!cf)
        return NULL;
    hr = IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicScript, (void **)&script);
    printf("script create hr=%08lx\n", (unsigned long)hr);
    IClassFactory_Release(cf);
    return SUCCEEDED(hr) ? script : NULL;
}

static void get_desc(IDirectMusicScript *script, const char *tag)
{
    IDirectMusicObject *obj = NULL;
    DMUS_OBJECTDESC d;
    HRESULT hr;
    IDirectMusicScript_QueryInterface(script, &IID_IDirectMusicObject, (void **)&obj);
    memset(&d, 0xcc, sizeof(d));
    hr = IDirectMusicObject_GetDescriptor(obj, &d);
    printf("%s getdescriptor hr=%08lx\n", tag, (unsigned long)hr);
    if (SUCCEEDED(hr))
        print_desc(" ", &d);
    IDirectMusicObject_Release(obj);
}

static void script_basics(void)
{
    static const GUID *iids[] = {&IID_IUnknown, &IID_IDirectMusicScript, &IID_IDirectMusicObject,
                                 &IID_IPersistStream, &IID_IDirectMusicTrack, &IID_IDirectMusicTrack8,
                                 &IID_IClassFactory, &IID_IPersist};
    IDirectMusicScript *script = new_script();
    IDirectMusicObject *obj = NULL;
    IPersistStream *ps = NULL;
    DMUS_SCRIPT_ERRORINFO err;
    WCHAR name[] = L"Routine", buf[64];
    VARIANT v;
    LONG value;
    void *out;
    CLSID cls;
    int i;

    if (!script)
        return;
    addref_release("script", (IUnknown *)script);
    /* Each interface's QueryInterface, over the whole table: the object and persist parts
     * forward to the script through outer_unk. */
    for (i = 0; i < (int)(sizeof(iids) / sizeof(iids[0])); i++)
    {
        IUnknown *unk = SENTINEL;
        HRESULT hr = IDirectMusicScript_QueryInterface(script, iids[i], (void **)&unk);
        printf("script qi %08lx hr=%08lx %s", (unsigned long)iids[i]->Data1, (unsigned long)hr,
               unk == SENTINEL ? "untouched" : unk ? "set" : "null");
        if (unk && unk != SENTINEL)
            printf(" release %lu", IUnknown_Release(unk));
        printf("\n");
    }
    HR("script qi Object", IDirectMusicScript_QueryInterface(script, &IID_IDirectMusicObject, (void **)&obj));
    HR("script qi PersistStream", IDirectMusicScript_QueryInterface(script, &IID_IPersistStream, (void **)&ps));
    for (i = 0; obj && ps && i < (int)(sizeof(iids) / sizeof(iids[0])); i++)
    {
        IUnknown *a = NULL, *b = NULL, *c = NULL;
        HRESULT ha = IDirectMusicObject_QueryInterface(obj, iids[i], (void **)&a);
        HRESULT hb = IPersistStream_QueryInterface(ps, iids[i], (void **)&b);
        IDirectMusicScript_QueryInterface(script, iids[i], (void **)&c);
        printf("  via object %08lx hr=%08lx via persist hr=%08lx same=%d/%d\n",
               (unsigned long)iids[i]->Data1, (unsigned long)ha, (unsigned long)hb, a == c, b == c);
        if (a)
            IUnknown_Release(a);
        if (b)
            IUnknown_Release(b);
        if (c)
            IUnknown_Release(c);
    }
    if (obj)
        addref_release("object", (IUnknown *)obj);
    if (ps)
        addref_release("persist", (IUnknown *)ps);

    /* The IDirectMusicScript stubs: S_OK, and no out-parameter touched. */
    memset(&err, 0x5a, sizeof(err));
    HR("init NULL", IDirectMusicScript_Init(script, NULL, NULL));
    HR("init perf", IDirectMusicScript_Init(script, &perf, &err));
    HR("init again NULL", IDirectMusicScript_Init(script, NULL, &err));
    HR("callroutine", IDirectMusicScript_CallRoutine(script, name, &err));
    HR("callroutine NULL", IDirectMusicScript_CallRoutine(script, NULL, NULL));
    HR("setnumber", IDirectMusicScript_SetVariableNumber(script, name, 42, &err));
    value = 77;
    HR("getnumber", IDirectMusicScript_GetVariableNumber(script, name, &value, &err));
    printf("  value=%ld\n", (long)value);
    HR("getnumber NULL", IDirectMusicScript_GetVariableNumber(script, name, NULL, NULL));
    HR("setobject", IDirectMusicScript_SetVariableObject(script, name, (IUnknown *)&perf, &err));
    HR("setobject NULL", IDirectMusicScript_SetVariableObject(script, NULL, NULL, NULL));
    out = SENTINEL;
    HR("getobject", IDirectMusicScript_GetVariableObject(script, name, &IID_IUnknown, &out, &err));
    printf("  out untouched=%d\n", out == SENTINEL);
    HR("getobject NULL", IDirectMusicScript_GetVariableObject(script, name, NULL, NULL, NULL));
    /* VARIANT passed by value: on i386 stdcall the callee pops it, so a wrong size in the
     * Rust signature would unbalance the stack here. */
    VariantInit(&v);
    V_VT(&v) = VT_I4;
    V_I4(&v) = 1234;
    HR("setvariant", IDirectMusicScript_SetVariableVariant(script, name, v, TRUE, &err));
    HR("setvariant byval", IDirectMusicScript_SetVariableVariant(script, NULL, v, FALSE, NULL));
    V_VT(&v) = VT_EMPTY;
    HR("getvariant", IDirectMusicScript_GetVariableVariant(script, name, &v, &err));
    printf("  vt=%u\n", V_VT(&v));
    buf[0] = 'Q';
    buf[1] = 0;
    HR("enumroutine 0", IDirectMusicScript_EnumRoutine(script, 0, buf));
    HR("enumroutine 99", IDirectMusicScript_EnumRoutine(script, 99, buf));
    HR("enumvariable 0", IDirectMusicScript_EnumVariable(script, 0, buf));
    HR("enumvariable NULL", IDirectMusicScript_EnumVariable(script, 5, NULL));
    printf("  buf=");
    print_w(buf, 64);
    printf(" err untouched=%d\n", err.dwSize == 0x5a5a5a5a);

    /* IPersistStream: everything but Load is the unimplemented-in-native set. */
    if (ps)
    {
        ULARGE_INTEGER max = {{0}};
        memset(&cls, 0x11, sizeof(cls));
        HR("script GetClassID", IPersistStream_GetClassID(ps, &cls));
        printf("  class untouched=%d\n", cls.Data1 == 0x11111111);
        HR("script GetClassID NULL", IPersistStream_GetClassID(ps, NULL));
        HR("script IsDirty", IPersistStream_IsDirty(ps));
        HR("script Save", IPersistStream_Save(ps, NULL, TRUE));
        HR("script GetSizeMax", IPersistStream_GetSizeMax(ps, &max));
        HR("script GetSizeMax NULL", IPersistStream_GetSizeMax(ps, NULL));
    }

    /* The descriptor: the class is immutable, every other field is set as asked. */
    get_desc(script, "fresh");
    if (obj)
    {
        DMUS_OBJECTDESC d;
        struct mstream *s;
        HR("getdescriptor NULL", IDirectMusicObject_GetDescriptor(obj, NULL));
        HR("setdescriptor NULL", IDirectMusicObject_SetDescriptor(obj, NULL));
        memset(&d, 0, sizeof(d));
        d.dwSize = sizeof(d);
        d.dwValidData = DMUS_OBJ_OBJECT | DMUS_OBJ_CLASS | DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY |
                        DMUS_OBJ_VERSION | DMUS_OBJ_DATE | DMUS_OBJ_FILENAME;
        d.guidObject.Data1 = 0xabcdef01;
        d.guidClass = CLSID_DirectMusicSegment;
        d.vVersion.dwVersionMS = 0x10002;
        d.vVersion.dwVersionLS = 0x30004;
        d.ftDate.dwHighDateTime = 0x1d0;
        d.ftDate.dwLowDateTime = 0x12345678;
        lstrcpyW(d.wszName, L"Set Name");
        lstrcpyW(d.wszCategory, L"Set Cat");
        lstrcpyW(d.wszFileName, L"file.spt");
        HR("setdescriptor all", IDirectMusicObject_SetDescriptor(obj, &d));
        printf("  caller valid=%lx\n", (unsigned long)d.dwValidData);
        get_desc(script, "after set");
        memset(&d, 0, sizeof(d));
        d.dwSize = sizeof(d);
        d.dwValidData = DMUS_OBJ_NAME;
        lstrcpyW(d.wszName, L"Renamed");
        HR("setdescriptor name", IDirectMusicObject_SetDescriptor(obj, &d));
        printf("  caller valid=%lx\n", (unsigned long)d.dwValidData);
        /* DMUS_OBJ_STREAM: the object clones the stream and keeps the clone. */
        s = new_stream(riff, 0, 0);
        memset(&d, 0, sizeof(d));
        d.dwSize = sizeof(d);
        d.dwValidData = DMUS_OBJ_STREAM;
        d.pStream = &s->IStream_iface;
        HR("setdescriptor stream", IDirectMusicObject_SetDescriptor(obj, &d));
        printf("  streams live=%d\n", streams_live);
        IStream_Release(&s->IStream_iface);
        get_desc(script, "after stream");
    }

    if (obj)
        IDirectMusicObject_Release(obj);
    if (ps)
        IPersistStream_Release(ps);
    printf("script release %lu\n", IDirectMusicScript_Release(script));
}

/* ---- ParseDescriptor ---- */

static void build_script(int nested)
{
    static const DMUS_IO_SCRIPT_HEADER header = {DMUS_SCRIPTIOF_LOAD_ALL_CONTENT};
    static const DMUS_IO_VERSION script_version = {0x00010002, 0x00030004};
    static const DMUS_VERSION version = {0x00050006, 0x00070008};
    static const DWORD junk[2] = {0x01020304, 0x05060708};
    GUID guid = {0x11223344, 0x5566, 0x7788, {1, 2, 3, 4, 5, 6, 7, 8}};
    DWORD form, unfo, list;

    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
    chunk(DMUS_FOURCC_SCRIPT_CHUNK, &header, sizeof(header));
    chunk(DMUS_FOURCC_SCRIPTVERSION_CHUNK, &script_version, sizeof(script_version));
    wchunk(DMUS_FOURCC_SCRIPTLANGUAGE_CHUNK, L"VBScript");
    wchunk(DMUS_FOURCC_SCRIPTSOURCE_CHUNK, L"sub Foo\r\nend sub\r\n");
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid, sizeof(guid));
    chunk(DMUS_FOURCC_VERSION_CHUNK, &version, sizeof(version));
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"Category");
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wchunk(DMUS_FOURCC_UNAM_CHUNK, L"Unam name");
    wchunk(DMUS_FOURCC_UART_CHUNK, L"artist");
    wchunk(mmioFOURCC('I', 'A', 'R', 'T'), L"iart");
    wchunk(DMUS_FOURCC_UCOP_CHUNK, L"copy");
    wchunk(mmioFOURCC('I', 'C', 'O', 'P'), L"icop");
    wchunk(DMUS_FOURCC_USBJ_CHUNK, L"subject");
    wchunk(mmioFOURCC('I', 'S', 'B', 'J'), L"isbj");
    wchunk(DMUS_FOURCC_UCMT_CHUNK, L"comment");
    wchunk(mmioFOURCC('I', 'C', 'M', 'T'), L"icmt");
    chunk(mmioFOURCC('z', 'z', 'z', 'z'), junk, sizeof(junk));
    wchunk(mmioFOURCC('I', 'N', 'A', 'M'), L"Inam name");
    close_list(unfo);
    list = open_list(FOURCC_LIST, mmioFOURCC('a', 'b', 'c', 'd'));
    chunk(mmioFOURCC('q', 'q', 'q', 'q'), junk, sizeof(junk));
    close_list(list);
    chunk(mmioFOURCC('x', 'x', 'x', 'x'), junk, 6);
    if (nested)
    {
        list = open_list(FOURCC_RIFF, DMUS_FOURCC_CONTAINER_FORM);
        chunk(mmioFOURCC('c', 'o', 'h', 'd'), junk, sizeof(junk));
        close_list(list);
    }
    wchunk(DMUS_FOURCC_NAME_CHUNK, L"Plain name");
    close_list(form);
}

static void parse(IDirectMusicObject *obj, const char *tag, const void *data, ULONG size)
{
    struct mstream *s = new_stream(data, size, 0);
    DMUS_OBJECTDESC d;
    HRESULT hr;
    memset(&d, 0xcc, sizeof(d));
    d.pStream = NULL;
    printf("parse %s\n", tag);
    hr = IDirectMusicObject_ParseDescriptor(obj, &s->IStream_iface, &d);
    printf("  hr=%08lx at %lld\n", (unsigned long)hr, (long long)s->pos);
    if (SUCCEEDED(hr))
        print_desc(" ", &d);
    IStream_Release(&s->IStream_iface);
}

static void parse_descriptor(void)
{
    IDirectMusicScript *script = new_script();
    IDirectMusicObject *obj = NULL;
    DMUS_OBJECTDESC d;
    struct mstream *s;
    DWORD form;

    if (!script)
        return;
    IDirectMusicScript_QueryInterface(script, &IID_IDirectMusicObject, (void **)&obj);
    s = new_stream(riff, 0, 0);
    HR("parse NULL stream", IDirectMusicObject_ParseDescriptor(obj, NULL, &d));
    HR("parse NULL desc", IDirectMusicObject_ParseDescriptor(obj, &s->IStream_iface, NULL));
    IStream_Release(&s->IStream_iface);

    build_script(1);
    parse(obj, "full", riff, riff_len);
    parse(obj, "empty", riff, 0);
    parse(obj, "header only", riff, 8);
    parse(obj, "truncated", riff, 40);

    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
    close_list(form);
    parse(obj, "no descriptor chunks", riff, riff_len);

    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"seg");
    close_list(form);
    parse(obj, "wrong form", riff, riff_len);

    riff_len = 0;
    form = open_list(FOURCC_LIST, DMUS_FOURCC_SCRIPT_FORM);
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"lst");
    close_list(form);
    parse(obj, "list not riff", riff, riff_len);

    /* A version chunk of the wrong size is skipped; an INFO list is not supported. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
    {
        DWORD three[3] = {1, 2, 3};
        DWORD info;
        chunk(DMUS_FOURCC_VERSION_CHUNK, three, sizeof(three));
        info = open_list(FOURCC_LIST, DMUS_FOURCC_INFO_LIST);
        chunk(mmioFOURCC('I', 'N', 'A', 'M'), "info", 4);
        close_list(info);
    }
    close_list(form);
    parse(obj, "bad version, info list", riff, riff_len);

    get_desc(script, "after parse");
    IDirectMusicObject_Release(obj);
    printf("script release %lu\n", IDirectMusicScript_Release(script));
}

/* ---- IPersistStream::Load ---- */

static void load(IDirectMusicScript *script, const char *tag, const void *data, ULONG size, int has_loader)
{
    IPersistStream *ps = NULL;
    struct mstream *s = new_stream(data, size, has_loader);
    HRESULT hr;
    printf("load %s (%lu bytes)\n", tag, (unsigned long)size);
    stream_reads = 0;
    IDirectMusicScript_QueryInterface(script, &IID_IPersistStream, (void **)&ps);
    hr = IPersistStream_Load(ps, &s->IStream_iface);
    printf("  hr=%08lx at %lld reads=%d stream ref=%ld loader ref=%ld object ref=%ld\n",
           (unsigned long)hr, (long long)s->pos, stream_reads, (long)s->ref, (long)loader_ref,
           (long)object_ref);
    IPersistStream_Release(ps);
    IStream_Release(&s->IStream_iface);
    printf("  streams live=%d\n", streams_live);
}

static void loads(void)
{
    IDirectMusicScript *script;
    DWORD form, list;
    DWORD junk = 0x01020304;
    GUID guid = {0x99887766, 0x5544, 0x3322, {8, 7, 6, 5, 4, 3, 2, 1}};

    /* The full script, with a nested container the loader is asked for. */
    if (!(script = new_script()))
        return;
    build_script(1);
    load(script, "full", riff, riff_len, 1);
    get_desc(script, "full");
    /* Loading again overwrites the descriptor fields it meets and keeps the rest. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid, sizeof(guid));
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"Second");
    close_list(form);
    load(script, "second", riff, riff_len, 0);
    get_desc(script, "second");
    printf("script release %lu\n", IDirectMusicScript_Release(script));

    /* The nested container again, with the loader failing GetObject. */
    if (!(script = new_script()))
        return;
    build_script(1);
    loader_result = DMUS_E_LOADER_FAILEDOPEN;
    load(script, "loader fails", riff, riff_len, 1);
    loader_result = S_OK;
    get_desc(script, "loader fails");
    printf("script release %lu\n", IDirectMusicScript_Release(script));

    /* Not a script form: skips the rest of the RIFF and fails. */
    if (!(script = new_script()))
        return;
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid, sizeof(guid));
    close_list(form);
    load(script, "wrong form", riff, riff_len, 0);
    /* Not a RIFF at all: skips the chunk and fails. */
    riff_len = 0;
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid, sizeof(guid));
    load(script, "bare chunk", riff, riff_len, 0);
    get_desc(script, "rejected");
    /* Only the 8-byte header of a RIFF: the form type read comes up short. */
    build_script(0);
    load(script, "riff header only", riff, 8, 0);
    printf("script release %lu\n", IDirectMusicScript_Release(script));

    /* A RIFF that claims more than the stream holds: the last chunk header read is reused
     * until the claimed size is used up. */
    if (!(script = new_script()))
        return;
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
    chunk(mmioFOURCC('x', 'x', 'x', 'x'), &junk, sizeof(junk));
    close_list(form);
    {
        DWORD claimed = 40;
        memcpy(riff + 4, &claimed, 4);
    }
    load(script, "truncated", riff, riff_len, 0);
    /* An odd-sized chunk: Load does not skip the pad byte, so the next header is read one
     * byte early (here: one byte, the pad, at the very end of the stream). */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
    chunk(mmioFOURCC('x', 'x', 'x', 'x'), "odd!!", 5);
    close_list(form);
    load(script, "odd chunk", riff, riff_len, 0);
    /* An unknown LIST and an UNFO list holding only an unknown chunk. */
    riff_len = 0;
    form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
    list = open_list(FOURCC_LIST, mmioFOURCC('w', 'h', 'a', 't'));
    close_list(list);
    list = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    chunk(mmioFOURCC('y', 'y', 'y', 'y'), &junk, sizeof(junk));
    close_list(list);
    close_list(form);
    load(script, "lists", riff, riff_len, 0);
    get_desc(script, "lists");
    printf("script release %lu\n", IDirectMusicScript_Release(script));
}

/* ---- the script track ---- */

static IDirectMusicTrack8 *new_track(void)
{
    IClassFactory *cf = factory(&CLSID_DirectMusicScriptTrack, "track");
    IDirectMusicTrack8 *track = NULL;
    HRESULT hr;
    if (!cf)
        return NULL;
    hr = IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicTrack8, (void **)&track);
    printf("track create hr=%08lx\n", (unsigned long)hr);
    IClassFactory_Release(cf);
    return SUCCEEDED(hr) ? track : NULL;
}

static void track_basics(void)
{
    static const struct
    {
        const GUID *guid;
        const char *name;
    } params[] = {
        {&GUID_BandParam, "BandParam"},
        {&GUID_TempoParam, "TempoParam"},
        {&GUID_TimeSignature, "TimeSignature"},
        {&GUID_CommandParam, "CommandParam"},
        {&GUID_ChordParam, "ChordParam"},
        {&GUID_RhythmParam, "RhythmParam"},
        {&GUID_MuteParam, "MuteParam"},
        {&GUID_IDirectMusicStyle, "IDirectMusicStyle"},
        {&GUID_Variations, "Variations"},
        {&GUID_SeedVariations, "SeedVariations"},
        {&GUID_Download, "Download"},
        {&GUID_Clear_All_Bands, "Clear_All_Bands"},
        {&GUID_NOTIFICATION_SEGMENT, "NOTIFICATION_SEGMENT"},
        {&GUID_NOTIFICATION_PERFORMANCE, "NOTIFICATION_PERFORMANCE"},
        {&IID_IUnknown, "IUnknown"},
        {NULL, "NULL"},
    };
    static const GUID *iids[] = {&IID_IUnknown, &IID_IDirectMusicTrack, &IID_IDirectMusicTrack8,
                                 &IID_IPersistStream, &IID_IDirectMusicObject, &IID_IPersist,
                                 &IID_IDirectMusicScript};
    IDirectMusicTrack8 *track = new_track();
    IPersistStream *ps = NULL;
    IDirectMusicTrack *clone;
    MUSIC_TIME next;
    REFERENCE_TIME rtnext;
    DWORD param[4] = {1, 2, 3, 4};
    void *state;
    CLSID cls;
    char tag[96];
    int i;

    if (!track)
        return;
    addref_release("track", (IUnknown *)track);
    for (i = 0; i < (int)(sizeof(iids) / sizeof(iids[0])); i++)
    {
        IUnknown *unk = SENTINEL;
        HRESULT hr = IDirectMusicTrack8_QueryInterface(track, iids[i], (void **)&unk);
        printf("track qi %08lx hr=%08lx %s", (unsigned long)iids[i]->Data1, (unsigned long)hr,
               unk == SENTINEL ? "untouched" : unk ? "set" : "null");
        if (unk && unk != SENTINEL)
            printf(" same=%d release %lu", unk == (IUnknown *)track, IUnknown_Release(unk));
        printf("\n");
    }
    HR("track qi PersistStream", IDirectMusicTrack8_QueryInterface(track, &IID_IPersistStream, (void **)&ps));
    if (ps)
    {
        struct mstream *s;
        DWORD scrt, scrl, scre;
        DMUS_IO_SCRIPTTRACK_EVENTHEADER eh = {0, 100, 110};

        for (i = 0; i < (int)(sizeof(iids) / sizeof(iids[0])); i++)
        {
            IUnknown *unk = SENTINEL;
            HRESULT hr = IPersistStream_QueryInterface(ps, iids[i], (void **)&unk);
            printf("  persist qi %08lx hr=%08lx %s", (unsigned long)iids[i]->Data1,
                   (unsigned long)hr, unk == SENTINEL ? "untouched" : unk ? "set" : "null");
            if (unk && unk != SENTINEL)
                printf(" release %lu", IUnknown_Release(unk));
            printf("\n");
        }
        addref_release("  persist", (IUnknown *)ps);
        memset(&cls, 0, sizeof(cls));
        HR("track GetClassID", IPersistStream_GetClassID(ps, &cls));
        printf("  class %08lx-%04x-%04x\n", (unsigned long)cls.Data1, cls.Data2, cls.Data3);
        HR("track GetClassID NULL", IPersistStream_GetClassID(ps, NULL));
        HR("track IsDirty", IPersistStream_IsDirty(ps));
        HR("track Save", IPersistStream_Save(ps, NULL, FALSE));
        HR("track GetSizeMax", IPersistStream_GetSizeMax(ps, NULL));
        HR("track Load NULL", IPersistStream_Load(ps, NULL));

        /* A script-track list with one event: Load is a stub and reads none of it. */
        riff_len = 0;
        scrt = open_list(FOURCC_LIST, DMUS_FOURCC_SCRIPTTRACK_LIST);
        scrl = open_list(FOURCC_LIST, DMUS_FOURCC_SCRIPTTRACKEVENTS_LIST);
        scre = open_list(FOURCC_LIST, DMUS_FOURCC_SCRIPTTRACKEVENT_LIST);
        chunk(DMUS_FOURCC_SCRIPTTRACKEVENTHEADER_CHUNK, &eh, sizeof(eh));
        wchunk(DMUS_FOURCC_SCRIPTTRACKEVENTNAME_CHUNK, L"Routine");
        close_list(scre);
        close_list(scrl);
        close_list(scrt);
        s = new_stream(riff, riff_len, 1);
        stream_reads = 0;
        HR("track Load", IPersistStream_Load(ps, &s->IStream_iface));
        printf("  at %lld reads=%d ref=%ld\n", (long long)s->pos, stream_reads, (long)s->ref);
        IStream_Release(&s->IStream_iface);
        IPersistStream_Release(ps);
    }

    for (i = 0; i < (int)(sizeof(params) / sizeof(params[0])); i++)
    {
        sprintf(tag, "supported %s", params[i].name);
        HR(tag, IDirectMusicTrack8_IsParamSupported(track, params[i].guid));
        next = -7;
        sprintf(tag, "get %s", params[i].name);
        HR(tag, IDirectMusicTrack8_GetParam(track, params[i].guid, 10, &next, param));
        sprintf(tag, "set %s", params[i].name);
        HR(tag, IDirectMusicTrack8_SetParam(track, params[i].guid, 10, param));
    }
    HR("get NULLs", IDirectMusicTrack8_GetParam(track, &GUID_TempoParam, 0, NULL, NULL));
    printf("  next=%ld param=%lu\n", (long)next, (unsigned long)param[0]);

    HR("init NULL", IDirectMusicTrack8_Init(track, NULL));
    state = SENTINEL;
    HR("initplay", IDirectMusicTrack8_InitPlay(track, NULL, &perf, &state, 3, DMUS_SEGF_DEFAULT));
    printf("  state untouched=%d\n", state == SENTINEL);
    HR("initplay NULLs", IDirectMusicTrack8_InitPlay(track, NULL, NULL, NULL, 0, 0));
    HR("play", IDirectMusicTrack8_Play(track, NULL, 0, 768, 100, DMUS_TRACKF_START | DMUS_TRACKF_SEEK,
                                       &perf, NULL, 3));
    HR("play NULL perf", IDirectMusicTrack8_Play(track, NULL, 768, 0, -5, 0, NULL, NULL, 0));
    HR("endplay", IDirectMusicTrack8_EndPlay(track, NULL));
    HR("add notification", IDirectMusicTrack8_AddNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    HR("add notification NULL", IDirectMusicTrack8_AddNotificationType(track, NULL));
    HR("remove notification", IDirectMusicTrack8_RemoveNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    clone = SENTINEL;
    HR("clone", IDirectMusicTrack8_Clone(track, 0, 100, &clone));
    printf("  clone untouched=%d\n", clone == SENTINEL);
    HR("clone NULL", IDirectMusicTrack8_Clone(track, 0, 100, NULL));
    /* 64-bit REFERENCE_TIMEs by value: on i386 the callee pops them. */
    HR("playex", IDirectMusicTrack8_PlayEx(track, NULL, 10000000, 20000000, 5, DMUS_TRACKF_FLUSH,
                                           &perf, NULL, 1));
    rtnext = -3;
    HR("getparamex", IDirectMusicTrack8_GetParamEx(track, &GUID_TempoParam, 12345678901LL, &rtnext,
                                                   param, NULL, DMUS_TRACK_PARAMF_CLOCK));
    printf("  rtnext=%lld\n", (long long)rtnext);
    HR("setparamex", IDirectMusicTrack8_SetParamEx(track, &GUID_TempoParam, -1, param, NULL, 0));
    clone = SENTINEL;
    HR("compose", IDirectMusicTrack8_Compose(track, NULL, 1, &clone));
    HR("join", IDirectMusicTrack8_Join(track, NULL, 0, NULL, 1, &clone));
    printf("  out untouched=%d\n", clone == SENTINEL);
    printf("track release %lu\n", IDirectMusicTrack8_Release(track));

    /* A track created through each of its other interfaces. */
    {
        IClassFactory *cf = factory(&CLSID_DirectMusicScriptTrack, "track");
        IUnknown *unk = NULL;
        if (cf)
        {
            HR("track create Track", IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicTrack, (void **)&unk));
            if (unk)
                printf("  release %lu\n", IUnknown_Release(unk));
            unk = NULL;
            HR("track create PersistStream", IClassFactory_CreateInstance(cf, NULL, &IID_IPersistStream, (void **)&unk));
            if (unk)
            {
                memset(&cls, 0, sizeof(cls));
                IPersistStream_GetClassID((IPersistStream *)unk, &cls);
                printf("  class %08lx release %lu\n", (unsigned long)cls.Data1, IUnknown_Release(unk));
            }
            IClassFactory_Release(cf);
        }
    }
}

/* The C cannot survive these (and the Rust kept every one of the C's missing checks). The
 * first ones are defined in neither variant but do not crash; the last ones fault. */
static void invalid_calls(void)
{
    IDirectMusicScript *script = new_script();
    IDirectMusicTrack8 *track = new_track();
    IClassFactory *cf;
    DWORD form, list;
    DWORD junk = 0x01020304;

    if (script)
    {
        /* An unknown LIST whose size is below its own type field: the C computes the skip as
         * `Chunk.dwSize - sizeof(FOURCC)`, a size_t, so it seeks BACK 4 bytes on 64-bit and
         * forward 4G on i386 (script.c:439); the Rust always seeks forward 4G. */
        riff_len = 0;
        form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
        list = open_list(FOURCC_LIST, mmioFOURCC('t', 'i', 'n', 'y'));
        close_list(list);
        memset(riff + list + 4, 0, 4);
        chunk(mmioFOURCC('x', 'x', 'x', 'x'), &junk, sizeof(junk));
        close_list(form);
        load(script, "list smaller than its type", riff, riff_len, 0);
        /* A 32-byte GUID chunk: read straight over guidObject into guidClass (script.c:314). */
        riff_len = 0;
        form = open_list(FOURCC_RIFF, DMUS_FOURCC_SCRIPT_FORM);
        {
            DWORD big[8] = {0xaaaa0001, 0, 0, 0, 0xbbbb0002, 0, 0, 0};
            chunk(DMUS_FOURCC_GUID_CHUNK, big, sizeof(big));
        }
        close_list(form);
        load(script, "oversized guid", riff, riff_len, 0);
        get_desc(script, "oversized guid");
        /* An empty stream: the C switches on an uninitialized chunk header (script.c:253,262)
         * and seeks by its garbage size; the Rust's header is zeroed. */
        load(script, "empty", riff, 0, 0);
        /* A nested RIFF in a stream with no IDirectMusicGetLoader: the C calls GetLoader on
         * the NULL it got back (script.c:344-346). The Rust does the same. */
        build_script(1);
        load(script, "nested riff without loader", riff, riff_len, 0);
    }
    if ((cf = factory(&CLSID_DirectMusicScript, "script")))
    {
        /* NULL out-pointers: script.c:495, scripttrack.c:322, script.c:57, scripttrack.c:54,
         * dmscript_main.c:141. */
        HR("script create NULL out", IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicScript, NULL));
        IClassFactory_Release(cf);
    }
    if ((cf = factory(&CLSID_DirectMusicScriptTrack, "track")))
    {
        HR("track create NULL out", IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicTrack8, NULL));
        IClassFactory_Release(cf);
    }
    if (script)
    {
        HR("script qi NULL out", IDirectMusicScript_QueryInterface(script, &IID_IUnknown, NULL));
        printf("script release %lu\n", IDirectMusicScript_Release(script));
    }
    if (track)
    {
        HR("track qi NULL out", IDirectMusicTrack8_QueryInterface(track, &IID_IUnknown, NULL));
        printf("track release %lu\n", IDirectMusicTrack8_Release(track));
    }
    HR("class object NULL out", ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectMusicScript,
                                                                       &IID_IClassFactory, NULL));
}

int main(int argc, char **argv)
{
    IClassFactory *cf;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dmscript");
    CoInitialize(NULL);

    cf = factory(&CLSID_DirectMusicScript, "dmscript");
    if (!cf)
        return 1;
    IClassFactory_Release(cf);
    printf("dmscript create hr=00000000\n");

    class_objects();
    script_basics();
    parse_descriptor();
    loads();
    track_basics();
    printf("streams live=%d loader ref=%ld object ref=%ld\n", streams_live, (long)loader_ref,
           (long)object_ref);
    if (invalid)
        invalid_calls();
    HR("can unload", ((CANUNLOAD)dx_proc("DllCanUnloadNow"))());
    CoUninitialize();
    printf("probe done\n");
    return 0;
}
