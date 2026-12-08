/* modrun probe: dmusic (dll/directx/wine/dmusic -> dmusic-rust) against its pre-flip C.
 *
 * Grades the class factories (CreateInstance through the factory's create_instance pointer,
 * aggregation refused, a bogus CLSID), IDirectMusic8 (port and master-clock enumeration, the
 * default port, CreateMusicBuffer and its argument checks, SetDirectSound, CreatePort on the
 * default synth), IDirectMusicBuffer (pack, read back, times, flush, overflow), and the
 * collection object (descriptor, class id, a minimal DLS loaded from memory, a corrupt one).
 * Only values are printed -- HRESULTs, counts, sizes, flags -- never a pointer or a time, so
 * the C and Rust outputs diff byte for byte. */
#include "dx_probe.h"
#include <objbase.h>
#include <dmusici.h>
#include <dmusicc.h>

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);

static int invalid;

static void guid(const char *tag, const GUID *g)
{
    printf("%s %08lx-%04x-%04x-%02x%02x\n", tag, g->Data1, g->Data2, g->Data3, g->Data4[0],
           g->Data4[1]);
}

static IClassFactory *factory(REFCLSID clsid, const char *tag)
{
    IClassFactory *cf = NULL;
    HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(clsid, &IID_IClassFactory, (void **)&cf);
    printf("%s class object hr=%08lx\n", tag, (unsigned long)hr);
    return SUCCEEDED(hr) ? cf : NULL;
}

/* A DLS collection with no instruments and no waves: RIFF 'DLS ' { colh, ptbl, LIST lins,
 * LIST wvpl }. Every chunk the loader requires, nothing it must interpret further. */
static const BYTE dls_empty[] = {
    'R', 'I', 'F', 'F', 44, 0, 0, 0, 'D', 'L', 'S', ' ',
    'c', 'o', 'l', 'h', 4, 0, 0, 0, 0, 0, 0, 0,
    'p', 't', 'b', 'l', 8, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0,
    'L', 'I', 'S', 'T', 4, 0, 0, 0, 'l', 'i', 'n', 's',
    'L', 'I', 'S', 'T', 4, 0, 0, 0, 'w', 'v', 'p', 'l',
};

static IStream *stream_of(const void *bytes, size_t size)
{
    IStream *s = NULL;
    HGLOBAL h = GlobalAlloc(GMEM_MOVEABLE, size ? size : 1);
    memcpy(GlobalLock(h), bytes, size);
    GlobalUnlock(h);
    CreateStreamOnHGlobal(h, TRUE, &s);
    return s;
}

static void collection(void)
{
    IClassFactory *cf = factory(&CLSID_DirectMusicCollection, "collection");
    IDirectMusicCollection *col = NULL;
    IDirectMusicObject *obj = NULL;
    IPersistStream *ps = NULL;
    IDirectMusicInstrument *ins = NULL;
    DMUS_OBJECTDESC desc;
    CLSID cls;
    WCHAR name[64];
    DWORD patch;
    IStream *s;
    HRESULT hr;

    if (!cf)
        return;
    hr = IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicCollection, (void **)&col);
    printf("collection create hr=%08lx\n", (unsigned long)hr);
    IClassFactory_Release(cf);
    if (FAILED(hr))
        return;
    HR("collection object qi", IDirectMusicCollection_QueryInterface(col, &IID_IDirectMusicObject, (void **)&obj));
    HR("collection persist qi", IDirectMusicCollection_QueryInterface(col, &IID_IPersistStream, (void **)&ps));
    if (obj)
    {
        memset(&desc, 0, sizeof(desc));
        desc.dwSize = sizeof(desc);
        HR("collection descriptor", IDirectMusicObject_GetDescriptor(obj, &desc));
        printf("  valid %08lx\n", desc.dwValidData);
        guid("  class", &desc.guidClass);
    }
    if (ps)
    {
        HR("collection classid", IPersistStream_GetClassID(ps, &cls));
        guid("  clsid", &cls);
        HR("collection isdirty", IPersistStream_IsDirty(ps));
        s = stream_of(dls_empty, sizeof(dls_empty));
        HR("collection load empty dls", IPersistStream_Load(ps, s));
        IStream_Release(s);
        HR("collection enum 0", IDirectMusicCollection_EnumInstrument(col, 0, &patch, name, 64));
        HR("collection get patch 0", IDirectMusicCollection_GetInstrument(col, 0, &ins));
        if (ins)
            IDirectMusicInstrument_Release(ins);
        if (obj)
        {
            memset(&desc, 0, sizeof(desc));
            desc.dwSize = sizeof(desc);
            HR("collection descriptor after load", IDirectMusicObject_GetDescriptor(obj, &desc));
            printf("  valid %08lx\n", desc.dwValidData);
        }
        IPersistStream_Release(ps);
    }
    if (obj)
        IDirectMusicObject_Release(obj);
    printf("collection release %lu\n", IDirectMusicCollection_Release(col));

    /* A fresh object for each corrupt stream: a failed Load leaves no state to depend on. */
    {
        static const BYTE not_riff[] = {'J', 'U', 'N', 'K', 4, 0, 0, 0, 'D', 'L', 'S', ' '};
        static const BYTE wrong_form[] = {'R', 'I', 'F', 'F', 4, 0, 0, 0, 'W', 'A', 'V', 'E'};
        static const struct { const char *tag; const BYTE *b; size_t n; } bad[] = {
            {"collection load not riff", not_riff, sizeof(not_riff)},
            {"collection load wrong form", wrong_form, sizeof(wrong_form)},
            {"collection load truncated", dls_empty, 20},
            {"collection load empty stream", dls_empty, 0},
        };
        size_t i;
        for (i = 0; i < sizeof(bad) / sizeof(bad[0]); i++)
        {
            cf = factory(&CLSID_DirectMusicCollection, "collection");
            if (!cf)
                return;
            ps = NULL;
            IClassFactory_CreateInstance(cf, NULL, &IID_IPersistStream, (void **)&ps);
            IClassFactory_Release(cf);
            if (!ps)
                continue;
            s = stream_of(bad[i].b, bad[i].n);
            HR(bad[i].tag, IPersistStream_Load(ps, s));
            IStream_Release(s);
            IPersistStream_Release(ps);
        }
    }
}

static void buffer(IDirectMusic8 *dm)
{
    DMUS_BUFFERDESC d;
    IDirectMusicBuffer *b = NULL;
    REFERENCE_TIME rt;
    DWORD used, max, chan, len, i;
    BYTE *data;
    GUID fmt;
    BYTE sysex[40];
    HRESULT hr;

    memset(&d, 0, sizeof(d));
    HR("buffer null desc", IDirectMusic8_CreateMusicBuffer(dm, NULL, &b, NULL));
    HR("buffer null out", IDirectMusic8_CreateMusicBuffer(dm, &d, NULL, NULL));
    d.dwSize = sizeof(d);
    d.cbBuffer = 0;
    hr = IDirectMusic8_CreateMusicBuffer(dm, &d, &b, NULL);
    printf("buffer zero size hr=%08lx\n", (unsigned long)hr);
    if (b)
    {
        IDirectMusicBuffer_Release(b);
        b = NULL;
    }
    d.cbBuffer = 64;
    HR("buffer aggregated", IDirectMusic8_CreateMusicBuffer(dm, &d, &b, (IUnknown *)dm));
    if (b)
    {
        IDirectMusicBuffer_Release(b);
        b = NULL;
    }
    hr = IDirectMusic8_CreateMusicBuffer(dm, &d, &b, NULL);
    printf("buffer create hr=%08lx\n", (unsigned long)hr);
    if (FAILED(hr) || !b)
        return;
    HR("buffer max", IDirectMusicBuffer_GetMaxBytes(b, &max));
    printf("  max %lu\n", max);
    HR("buffer format", IDirectMusicBuffer_GetBufferFormat(b, &fmt));
    guid("  format", &fmt);
    HR("buffer set start", IDirectMusicBuffer_SetStartTime(b, 1000));
    HR("buffer get start", IDirectMusicBuffer_GetStartTime(b, &rt));
    printf("  start %ld\n", (long)rt);
    HR("buffer pack note on", IDirectMusicBuffer_PackStructured(b, 1100, 1, 0x00403c90));
    HR("buffer pack note off", IDirectMusicBuffer_PackStructured(b, 1200, 1, 0x00003c80));
    for (i = 0; i < sizeof(sysex); i++)
        sysex[i] = (BYTE)(i * 7);
    HR("buffer pack sysex", IDirectMusicBuffer_PackUnstructured(b, 1300, 2, sizeof(sysex), sysex));
    HR("buffer pack overflow", IDirectMusicBuffer_PackUnstructured(b, 1400, 2, sizeof(sysex), sysex));
    HR("buffer used", IDirectMusicBuffer_GetUsedBytes(b, &used));
    printf("  used %lu\n", used);
    HR("buffer total time", IDirectMusicBuffer_TotalTime(b, &rt));
    printf("  total %ld\n", (long)rt);
    HR("buffer reset read", IDirectMusicBuffer_ResetReadPtr(b));
    for (i = 0; i < 5; i++)
    {
        data = NULL;
        chan = len = 0;
        rt = 0;
        hr = IDirectMusicBuffer_GetNextEvent(b, &rt, &chan, &len, &data);
        printf("buffer event %lu hr=%08lx", i, (unsigned long)hr);
        if (hr == S_OK)
            printf(" time %ld chan %lu len %lu hash %08lx", (long)rt, chan, len,
                   data ? dx_hash(data, len) : 0);
        printf("\n");
    }
    HR("buffer raw", IDirectMusicBuffer_GetRawBufferPtr(b, &data));
    HR("buffer set used too big", IDirectMusicBuffer_SetUsedBytes(b, max + 1));
    HR("buffer set used 0", IDirectMusicBuffer_SetUsedBytes(b, 0));
    HR("buffer flush", IDirectMusicBuffer_Flush(b));
    HR("buffer used after flush", IDirectMusicBuffer_GetUsedBytes(b, &used));
    printf("  used %lu\n", used);
    HR("buffer next after flush", IDirectMusicBuffer_GetNextEvent(b, &rt, &chan, &len, &data));
    printf("buffer release %lu\n", IDirectMusicBuffer_Release(b));
}

static void ports(IDirectMusic8 *dm)
{
    DMUS_PORTCAPS caps;
    DMUS_CLOCKINFO clk;
    DMUS_PORTPARAMS params;
    IDirectMusicPort *port = NULL;
    IReferenceClock *rc = NULL;
    GUID def, g;
    DWORD i;
    HRESULT hr;

    memset(&caps, 0, sizeof(caps));
    HR("enum port bad size", IDirectMusic8_EnumPort(dm, 0, &caps));
    for (i = 0; i < 16; i++)
    {
        memset(&caps, 0, sizeof(caps));
        caps.dwSize = sizeof(caps);
        hr = IDirectMusic8_EnumPort(dm, i, &caps);
        printf("enum port %lu hr=%08lx", i, (unsigned long)hr);
        if (hr == S_OK)
            printf(" flags %08lx class %lu type %lu groups %lu voices %lu effects %08lx",
                   caps.dwFlags, caps.dwClass, caps.dwType, caps.dwMaxChannelGroups,
                   caps.dwMaxVoices, caps.dwEffectFlags);
        printf("\n");
        if (hr != S_OK)
            break;
    }
    for (i = 0; i < 8; i++)
    {
        memset(&clk, 0, sizeof(clk));
        clk.dwSize = sizeof(clk);
        hr = IDirectMusic8_EnumMasterClock(dm, i, &clk);
        printf("enum clock %lu hr=%08lx", i, (unsigned long)hr);
        if (hr == S_OK)
            printf(" type %lu flags %08lx", (unsigned long)clk.ctType, clk.dwFlags);
        printf("\n");
        if (hr != S_OK)
            break;
    }
    HR("master clock", IDirectMusic8_GetMasterClock(dm, &g, &rc));
    if (rc)
    {
        REFERENCE_TIME t1 = 0, t2 = 0;
        IReferenceClock_GetTime(rc, &t1);
        Sleep(20);
        HR("clock time", IReferenceClock_GetTime(rc, &t2));
        printf("  advances %d\n", t2 > t1);
        /* `invalid` only: the C stores through the NULL (0xc0000005). */
        if (invalid)
            HR("clock null time", IReferenceClock_GetTime(rc, NULL));
        IReferenceClock_Release(rc);
    }
    if (invalid) /* the C stores through the NULL (0xc0000005) */
        HR("default port null", IDirectMusic8_GetDefaultPort(dm, NULL));
    HR("default port", IDirectMusic8_GetDefaultPort(dm, &def));
    guid("  default", &def);
    HR("create port before dsound", IDirectMusic8_CreatePort(dm, &def, NULL, &port, NULL));
    if (port)
    {
        IDirectMusicPort_Release(port);
        port = NULL;
    }
    HR("set dsound", IDirectMusic8_SetDirectSound(dm, NULL, NULL));
    memset(&params, 0, sizeof(params));
    params.dwSize = sizeof(params);
    params.dwValidParams = DMUS_PORTPARAMS_CHANNELGROUPS;
    params.dwChannelGroups = 1;
    hr = IDirectMusic8_CreatePort(dm, &def, &params, &port, NULL);
    printf("create port hr=%08lx valid %08lx groups %lu\n", (unsigned long)hr,
           params.dwValidParams, params.dwChannelGroups);
    if (port)
    {
        memset(&caps, 0, sizeof(caps));
        caps.dwSize = sizeof(caps);
        HR("port caps", IDirectMusicPort_GetCaps(port, &caps));
        printf("  class %lu type %lu\n", caps.dwClass, caps.dwType);
        {
            static const DWORD at[][2] = {{1, 0}, {1, 9}, {1, 15}, {0, 0}, {2, 0}, {1, 16}};
            DWORD i, prio;
            /* Unreached while dmsynth is unbuilt (CreatePort fails without a synth); live once
             * it is. The port has one channel group of 16 channels. `invalid` adds the out-of-range
             * ones: the C indexes group[g - 1].channel[c] unchecked and reads out of bounds;
             * the Rust answers E_INVALIDARG. */
            for (i = 0; i < (invalid ? 6 : 3); i++)
            {
                prio = 0xdeadbeef;
                hr = IDirectMusicPort_GetChannelPriority(port, at[i][0], at[i][1], &prio);
                printf("  priority g%lu c%lu hr=%08lx prio=%08lx\n", at[i][0], at[i][1],
                       (unsigned long)hr, (unsigned long)(SUCCEEDED(hr) ? prio : 0));
            }
        }
        HR("port activate", IDirectMusicPort_Activate(port, TRUE));
        HR("port deactivate", IDirectMusicPort_Activate(port, FALSE));
        printf("port release %lu\n", IDirectMusicPort_Release(port));
    }
    HR("create port bogus", IDirectMusic8_CreatePort(dm, &IID_IUnknown, NULL, &port, NULL));
}

int main(int argc, char **argv)
{
    IClassFactory *cf;
    IDirectMusic8 *dm = NULL;
    IUnknown *unk = NULL;
    HRESULT hr;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dmusic");
    CoInitialize(NULL);

    HR("class object bogus", ((GETCLASS)dx_proc("DllGetClassObject"))(&IID_IUnknown, &IID_IClassFactory, (void **)&cf));
    cf = factory(&CLSID_DirectMusic, "dmusic");
    if (!cf)
        return 1;
    HR("dmusic aggregated", IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, (void **)&unk));
    HR("dmusic bad iid", IClassFactory_CreateInstance(cf, NULL, &IID_IClassFactory, (void **)&unk));
    HR("dmusic lock", IClassFactory_LockServer(cf, TRUE));
    HR("dmusic unlock", IClassFactory_LockServer(cf, FALSE));
    hr = IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusic8, (void **)&dm);
    printf("dmusic create hr=%08lx\n", (unsigned long)hr);
    IClassFactory_Release(cf);
    if (FAILED(hr))
        return 1;
    HR("dmusic qi IDirectMusic", IDirectMusic8_QueryInterface(dm, &IID_IDirectMusic, (void **)&unk));
    if (unk)
        IUnknown_Release(unk);
    HR("dmusic qi IDirectMusic2", IDirectMusic8_QueryInterface(dm, &IID_IDirectMusic2, (void **)&unk));
    if (unk)
        IUnknown_Release(unk);

    buffer(dm);
    ports(dm);
    HR("activate", IDirectMusic8_Activate(dm, TRUE));
    HR("deactivate", IDirectMusic8_Activate(dm, FALSE));
    printf("dmusic release %lu\n", IDirectMusic8_Release(dm));

    collection();
    HR("can unload", ((CANUNLOAD)dx_proc("DllCanUnloadNow"))());
    CoUninitialize();
    printf("probe done\n");
    return 0;
}
