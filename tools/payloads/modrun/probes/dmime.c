/* modrun probe: dmime (dll/directx/wine/dmime -> dmime-rust) against its pre-flip C.
 *
 * Grades every class DllGetClassObject serves and what each object does without audio
 * hardware: QueryInterface tables; the nine tracks (tempo, timesig, marker, lyrics,
 * paramcontrol, seq, sysex, segment trigger, wave) through IsParamSupported / GetParam /
 * SetParam over a shared GUID table, the play stubs, Clone, and Load from in-memory RIFF
 * (well-formed, wrong form, malformed, truncated); the tempo list SetParam builds and GetParam
 * walks; seq Play against a fake performance that prints every message it is sent; the
 * segment (lengths, repeats, loop and start points, the track list, Get/SetParam through it,
 * graph, Clone, InitPlay) and its Load from a 'DMSG' form with tempo/timesig/seq/lyrics
 * tracks, a RIFF WAVE and two Standard MIDI files; the tool graph (InsertTool order,
 * GetTool, RemoveTool, StampPMsg walking fake tools); the audio-path config Load; the segment
 * state; and the performance without Init (times, PMsg alloc/clone/free, its own graph and
 * output tool, notifications, PChannel blocks against a fake port, global params, the calls
 * that answer DMUS_E_NO_MASTER_CLOCK or DMUS_E_AUDIOPATH_INACTIVE). The segment and MIDI
 * loaders create tracks with CoCreateInstance, so the probe registers this variant's own
 * factories process-locally first: otherwise the C variant would load the system (Rust)
 * tracks. References (segment trigger, wave items) resolve through a fake loader reached from
 * the stream's IDirectMusicGetLoader. The band/chord tracks a MIDI file needs come from the
 * system dmband/dmstyle, and the chunk helpers and wave object are dmusic's dmobject.c and
 * wave.c, the same code in both variants.
 * Only values are printed -- HRESULTs, counts, times, flags, GUID words, names this probe
 * wrote, stream positions, reference counts -- never a pointer, so the outputs diff byte for
 * byte. The argument `invalid` adds the calls the C cannot survive (see invalid_calls). */
#include "dx_probe.h"
#include <objbase.h>
#include <dmusici.h>
#include <dmusicf.h>
#include <dmplugin.h>
#include <stddef.h>

/* GUID_NULL lives in cguid.h, whose uuid import is not in every llvm-mingw libuuid. */
static const GUID probe_guid_null;
#undef GUID_NULL
#define GUID_NULL probe_guid_null

#ifndef ARRAY_SIZE
#define ARRAY_SIZE(a) (sizeof(a) / sizeof((a)[0]))
#endif

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);

/* The on-disk layouts the module reads. */
_Static_assert(sizeof(DMUS_IO_TEMPO_ITEM) == 16, "DMUS_IO_TEMPO_ITEM");
_Static_assert(sizeof(DMUS_IO_TIMESIGNATURE_ITEM) == 8, "DMUS_IO_TIMESIGNATURE_ITEM");
_Static_assert(sizeof(DMUS_IO_SEQ_ITEM) == 20, "DMUS_IO_SEQ_ITEM");
_Static_assert(sizeof(DMUS_IO_CURVE_ITEM) == 32, "DMUS_IO_CURVE_ITEM");
_Static_assert(sizeof(DMUS_IO_SEGMENT_HEADER) == 64, "DMUS_IO_SEGMENT_HEADER");
_Static_assert(sizeof(DMUS_IO_TRACK_HEADER) == 32, "DMUS_IO_TRACK_HEADER");
_Static_assert(sizeof(DMUS_IO_REFERENCE) == 20, "DMUS_IO_REFERENCE");
_Static_assert(sizeof(DMUS_IO_LYRICSTRACK_EVENTHEADER) == 16, "DMUS_IO_LYRICSTRACK_EVENTHEADER");
_Static_assert(sizeof(DMUS_IO_PCHANNELTOBUFFER_HEADER) == 16, "DMUS_IO_PCHANNELTOBUFFER_HEADER");

static int invalid;

static const GUID guid_obj = {0x11223344, 0x5566, 0x7788, {1, 2, 3, 4, 5, 6, 7, 8}};
static const GUID guid_ref = {0x99aabbcc, 0xddee, 0xff00, {8, 7, 6, 5, 4, 3, 2, 1}};
static const GUID guid_bogus = {0xdeadbeef, 0x1234, 0x5678, {9, 9, 9, 9, 9, 9, 9, 9}};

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

/* ---- RIFF builder ---- */

static BYTE riff[16384];
static DWORD riff_len;

static void put(const void *data, DWORD size)
{
    memcpy(riff + riff_len, data, size);
    riff_len += size;
}

static void put32(DWORD v) { put(&v, 4); }

static DWORD open_list(FOURCC id, FOURCC type)
{
    DWORD at = riff_len;
    put32(id);
    put32(0);
    put32(type);
    return at;
}

/* A plain chunk whose body follows (its size is patched by close_list). */
static DWORD open_chunk(FOURCC id)
{
    DWORD at = riff_len;
    put32(id);
    put32(0);
    return at;
}

static void close_list(DWORD at)
{
    DWORD size = riff_len - at - 8;
    memcpy(riff + at + 4, &size, 4);
    if (size & 1)
        riff[riff_len++] = 0;
}

static void chunk(FOURCC id, const void *data, DWORD size)
{
    put32(id);
    put32(size);
    put(data, size);
    if (size & 1)
        riff[riff_len++] = 0;
}

static void wchunk(FOURCC id, const WCHAR *s)
{
    chunk(id, s, (DWORD)(lstrlenW(s) + 1) * sizeof(WCHAR));
}

/* A chunk holding an element size then `count` elements. */
static void array_chunk(FOURCC id, DWORD elem, const void *items, DWORD count)
{
    put32(id);
    put32(4 + elem * count);
    put32(elem);
    put(items, elem * count);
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
    IStream_Seek(s, zero, STREAM_SEEK_CUR, &pos);
    return (unsigned long)pos.QuadPart;
}

/* ---- fake referenced objects (what the fake loader hands out) ---- */

struct fobj
{
    IDirectMusicObject IDirectMusicObject_iface;
    LONG ref;
    int id;
};

static struct fobj fobjs[16];
static int nfobjs;

static struct fobj *impl_from_fobj(IDirectMusicObject *iface)
{
    return CONTAINING_RECORD(iface, struct fobj, IDirectMusicObject_iface);
}
static HRESULT WINAPI fobj_QueryInterface(IDirectMusicObject *iface, REFIID riid, void **out)
{
    if (IsEqualIID(riid, &IID_IUnknown) || IsEqualIID(riid, &IID_IDirectMusicObject))
    {
        *out = iface;
        IDirectMusicObject_AddRef(iface);
        return S_OK;
    }
    printf("  obj#%d QueryInterface %08lx\n", impl_from_fobj(iface)->id, riid->Data1);
    *out = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI fobj_AddRef(IDirectMusicObject *iface)
{
    return InterlockedIncrement(&impl_from_fobj(iface)->ref);
}
static ULONG WINAPI fobj_Release(IDirectMusicObject *iface)
{
    struct fobj *o = impl_from_fobj(iface);
    LONG ref = InterlockedDecrement(&o->ref);
    printf("  obj#%d release -> %ld\n", o->id, ref);
    return ref;
}
static HRESULT WINAPI fobj_GetDescriptor(IDirectMusicObject *iface, DMUS_OBJECTDESC *desc)
{
    return E_NOTIMPL;
}
static HRESULT WINAPI fobj_SetDescriptor(IDirectMusicObject *iface, DMUS_OBJECTDESC *desc)
{
    return E_NOTIMPL;
}
static HRESULT WINAPI fobj_ParseDescriptor(IDirectMusicObject *iface, IStream *stream, DMUS_OBJECTDESC *desc)
{
    return E_NOTIMPL;
}
static IDirectMusicObjectVtbl fobj_vtbl = {
    fobj_QueryInterface, fobj_AddRef, fobj_Release,
    fobj_GetDescriptor, fobj_SetDescriptor, fobj_ParseDescriptor,
};

static IDirectMusicObject *new_fobj(void)
{
    struct fobj *o = &fobjs[nfobjs % 16];
    o->IDirectMusicObject_iface.lpVtbl = &fobj_vtbl;
    o->ref = 1;
    o->id = nfobjs++;
    return &o->IDirectMusicObject_iface;
}

/* ---- a stream that hands out a loader, for references ---- */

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

static int loader_fail;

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
    printf("  loader GetObject riid=%08lx size=%lu valid=%lx", riid->Data1,
           (unsigned long)desc->dwSize, (unsigned long)desc->dwValidData);
    if (desc->dwValidData & DMUS_OBJ_CLASS)
        printf(" class=%08lx", desc->guidClass.Data1);
    if (desc->dwValidData & DMUS_OBJ_OBJECT)
        printf(" object=%08lx-%04x", desc->guidObject.Data1, desc->guidObject.Data2);
    if (desc->dwValidData & DMUS_OBJ_NAME)
        printf(" name=%s", w2a(desc->wszName));
    printf("%s\n", loader_fail ? " (fail)" : "");
    *out = NULL;
    if (loader_fail)
        return DMUS_E_LOADER_FAILEDCREATE;
    *out = new_fobj();
    printf("  -> obj#%d\n", nfobjs - 1);
    return S_OK;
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

/* ---- a fake performance and graph for the tracks' Play ---- */

static int fperf_p8;

static ULONG WINAPI fgraph_AddRef(IDirectMusicGraph *iface) { return 2; }
static ULONG WINAPI fgraph_Release(IDirectMusicGraph *iface) { return 1; }
static HRESULT WINAPI fgraph_QueryInterface(IDirectMusicGraph *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static HRESULT WINAPI fgraph_StampPMsg(IDirectMusicGraph *iface, DMUS_PMSG *msg)
{
    printf("  stamp type=%lu\n", (unsigned long)msg->dwType);
    return S_OK;
}
static IDirectMusicGraphVtbl fgraph_vtbl = {
    .QueryInterface = fgraph_QueryInterface,
    .AddRef = fgraph_AddRef,
    .Release = fgraph_Release,
    .StampPMsg = fgraph_StampPMsg,
};
static IDirectMusicGraph fgraph = {&fgraph_vtbl};

static ULONG WINAPI fperf_AddRef(IDirectMusicPerformance *iface) { return 2; }
static ULONG WINAPI fperf_Release(IDirectMusicPerformance *iface)
{
    printf("  fake perf Release\n");
    return 1;
}
static HRESULT WINAPI fperf_QueryInterface(IDirectMusicPerformance *iface, REFIID riid, void **out)
{
    if (IsEqualIID(riid, &IID_IDirectMusicGraph))
    {
        *out = &fgraph;
        return S_OK;
    }
    if (fperf_p8 && IsEqualIID(riid, &IID_IDirectMusicPerformance8))
    {
        printf("  fake perf QueryInterface Performance8\n");
        *out = iface;
        return S_OK;
    }
    printf("  fake perf QueryInterface %08lx\n", riid->Data1);
    *out = NULL;
    return E_NOINTERFACE;
}
static HRESULT WINAPI fperf_AllocPMsg(IDirectMusicPerformance *iface, ULONG size, DMUS_PMSG **msg)
{
    *msg = calloc(1, size);
    (*msg)->dwSize = size;
    return S_OK;
}
static HRESULT WINAPI fperf_FreePMsg(IDirectMusicPerformance *iface, DMUS_PMSG *msg)
{
    free(msg);
    return S_OK;
}
static HRESULT WINAPI fperf_SendPMsg(IDirectMusicPerformance *iface, DMUS_PMSG *msg)
{
    printf("  send size=%lu mt=%ld flags=%lx pch=%lu track=%lu type=%lu group=%lu",
           (unsigned long)msg->dwSize, (long)msg->mtTime, (unsigned long)msg->dwFlags,
           (unsigned long)msg->dwPChannel, (unsigned long)msg->dwVirtualTrackID,
           (unsigned long)msg->dwType, (unsigned long)msg->dwGroupID);
    if (msg->dwType == DMUS_PMSGT_NOTE)
    {
        DMUS_NOTE_PMSG *n = (DMUS_NOTE_PMSG *)msg;
        printf(" dur=%ld value=%u offset=%d vel=%u flags=%u midi=%u", (long)n->mtDuration,
               n->wMusicValue, n->nOffset, n->bVelocity, n->bFlags, n->bMidiValue);
    }
    else if (msg->dwType == DMUS_PMSGT_MIDI)
    {
        DMUS_MIDI_PMSG *m = (DMUS_MIDI_PMSG *)msg;
        printf(" status=%02x b1=%02x b2=%02x", m->bStatus, m->bByte1, m->bByte2);
    }
    else if (msg->dwType == DMUS_PMSGT_CURVE)
    {
        DMUS_CURVE_PMSG *c = (DMUS_CURVE_PMSG *)msg;
        printf(" dur=%ld orig=%ld reset=%ld start=%d end=%d resetv=%d offset=%d type=%u shape=%u"
               " cc=%u flags=%u param=%u merge=%u",
               (long)c->mtDuration, (long)c->mtOriginalStart, (long)c->mtResetDuration,
               c->nStartValue, c->nEndValue, c->nResetValue, c->nOffset, c->bType,
               c->bCurveShape, c->bCCData, c->bFlags, c->wParamType, c->wMergeIndex);
    }
    printf("\n");
    free(msg);
    return S_OK;
}
static IDirectMusicPerformanceVtbl fperf_vtbl = {
    .QueryInterface = fperf_QueryInterface,
    .AddRef = fperf_AddRef,
    .Release = fperf_Release,
    .SendPMsg = fperf_SendPMsg,
    .AllocPMsg = fperf_AllocPMsg,
    .FreePMsg = fperf_FreePMsg,
};
static IDirectMusicPerformance fperf = {&fperf_vtbl};

/* ---- fake tools, for the graphs ---- */

struct ftool
{
    IDirectMusicTool IDirectMusicTool_iface;
    LONG ref;
    char name;
    DWORD delivery;
    HRESULT delivery_hr;
};

static struct ftool *impl_from_ftool(IDirectMusicTool *iface)
{
    return CONTAINING_RECORD(iface, struct ftool, IDirectMusicTool_iface);
}
static HRESULT WINAPI ftool_QueryInterface(IDirectMusicTool *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI ftool_AddRef(IDirectMusicTool *iface)
{
    return InterlockedIncrement(&impl_from_ftool(iface)->ref);
}
static ULONG WINAPI ftool_Release(IDirectMusicTool *iface)
{
    return InterlockedDecrement(&impl_from_ftool(iface)->ref);
}
static HRESULT WINAPI ftool_Init(IDirectMusicTool *iface, IDirectMusicGraph *graph)
{
    printf("  tool %c Init\n", impl_from_ftool(iface)->name);
    return S_OK;
}
static HRESULT WINAPI ftool_GetMsgDeliveryType(IDirectMusicTool *iface, DWORD *type)
{
    struct ftool *t = impl_from_ftool(iface);
    printf("  tool %c GetMsgDeliveryType\n", t->name);
    *type = t->delivery;
    return t->delivery_hr;
}
static HRESULT WINAPI ftool_GetMediaTypeArraySize(IDirectMusicTool *iface, DWORD *size)
{
    return E_NOTIMPL;
}
static HRESULT WINAPI ftool_GetMediaTypes(IDirectMusicTool *iface, DWORD **types, DWORD size)
{
    return E_NOTIMPL;
}
static HRESULT WINAPI ftool_ProcessPMsg(IDirectMusicTool *iface, IDirectMusicPerformance *perf, DMUS_PMSG *msg)
{
    return E_NOTIMPL;
}
static HRESULT WINAPI ftool_Flush(IDirectMusicTool *iface, IDirectMusicPerformance *perf, DMUS_PMSG *msg,
                                  REFERENCE_TIME time)
{
    return E_NOTIMPL;
}
static IDirectMusicToolVtbl ftool_vtbl = {
    ftool_QueryInterface, ftool_AddRef, ftool_Release, ftool_Init, ftool_GetMsgDeliveryType,
    ftool_GetMediaTypeArraySize, ftool_GetMediaTypes, ftool_ProcessPMsg, ftool_Flush,
};
static struct ftool tools[3] = {
    {{&ftool_vtbl}, 0, 'A', DMUS_PMSGF_TOOL_QUEUE, S_OK},
    {{&ftool_vtbl}, 0, 'B', DMUS_PMSGF_TOOL_ATTIME, S_OK},
    {{&ftool_vtbl}, 0, 'C', DMUS_PMSGF_TOOL_QUEUE, E_FAIL},
};
static IDirectMusicTool *perf_tool; /* the real performance's output tool, when known */

static const char *tool_name(IDirectMusicTool *t)
{
    static char b[2];
    int i;
    if (!t)
        return "null";
    if (t == perf_tool)
        return "perf";
    for (i = 0; i < 3; i++)
        if (t == &tools[i].IDirectMusicTool_iface)
        {
            b[0] = tools[i].name;
            return b;
        }
    return "?";
}

/* ---- a fake port, for the performance's PChannel blocks ---- */

static LONG fport_ref = 1;
static HRESULT WINAPI fport_QueryInterface(IDirectMusicPort *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI fport_AddRef(IDirectMusicPort *iface) { return InterlockedIncrement(&fport_ref); }
static ULONG WINAPI fport_Release(IDirectMusicPort *iface) { return InterlockedDecrement(&fport_ref); }
static IDirectMusicPortVtbl fport_vtbl = {
    .QueryInterface = fport_QueryInterface,
    .AddRef = fport_AddRef,
    .Release = fport_Release,
};
static IDirectMusicPort fport = {&fport_vtbl};

/* ---- class objects ---- */

static const struct
{
    const CLSID *clsid;
    const char *name;
} classes[] = {
    {&CLSID_DirectMusicPerformance, "Performance"},
    {&CLSID_DirectMusicSegment, "Segment"},
    {&CLSID_DirectMusicSegmentState, "SegmentState"},
    {&CLSID_DirectMusicGraph, "Graph"},
    {&CLSID_DirectMusicTempoTrack, "TempoTrack"},
    {&CLSID_DirectMusicSeqTrack, "SeqTrack"},
    {&CLSID_DirectMusicSysExTrack, "SysExTrack"},
    {&CLSID_DirectMusicTimeSigTrack, "TimeSigTrack"},
    {&CLSID_DirectMusicParamControlTrack, "ParamControlTrack"},
    {&CLSID_DirectMusicMarkerTrack, "MarkerTrack"},
    {&CLSID_DirectMusicLyricsTrack, "LyricsTrack"},
    {&CLSID_DirectMusicSegTriggerTrack, "SegTriggerTrack"},
    {&CLSID_DirectMusicAudioPathConfig, "AudioPathConfig"},
    {&CLSID_DirectMusicWaveTrack, "WaveTrack"},
};

static const struct
{
    const IID *iid;
    const char *name;
} iids[] = {
    {&IID_IUnknown, "IUnknown"},
    {&IID_IDirectMusicTrack, "Track"},
    {&IID_IDirectMusicTrack8, "Track8"},
    {&IID_IPersistStream, "PersistStream"},
    {&IID_IPersist, "Persist"},
    {&IID_IDirectMusicObject, "Object"},
    {&IID_IDirectMusicSegment, "Segment"},
    {&IID_IDirectMusicSegment2, "Segment2"},
    {&IID_IDirectMusicSegment8, "Segment8"},
    {&IID_IDirectMusicSegmentState, "SegmentState"},
    {&IID_IDirectMusicSegmentState8, "SegmentState8"},
    {&IID_IDirectMusicGraph, "Graph"},
    {&IID_IDirectMusicPerformance, "Performance"},
    {&IID_IDirectMusicPerformance2, "Performance2"},
    {&IID_IDirectMusicPerformance8, "Performance8"},
    {&IID_IDirectMusicTool, "Tool"},
    {&IID_IDirectMusicAudioPath, "AudioPath"},
    {&IID_IClassFactory, "ClassFactory"},
};

static IClassFactory *factory(REFCLSID clsid, const char *tag)
{
    IClassFactory *cf = NULL;
    HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(clsid, &IID_IClassFactory, (void **)&cf);
    printf("%s class object hr=%08lx\n", tag, (unsigned long)hr);
    return SUCCEEDED(hr) ? cf : NULL;
}

static void *create(REFCLSID clsid, REFIID iid, const char *tag)
{
    IClassFactory *cf = NULL;
    void *obj = NULL;
    HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(clsid, &IID_IClassFactory, (void **)&cf);
    if (FAILED(hr))
    {
        printf("%s class object hr=%08lx\n", tag, (unsigned long)hr);
        return NULL;
    }
    hr = IClassFactory_CreateInstance(cf, NULL, iid, &obj);
    printf("%s create hr=%08lx\n", tag, (unsigned long)hr);
    IClassFactory_Release(cf);
    return SUCCEEDED(hr) ? obj : NULL;
}

static ULONG release(IUnknown *unk)
{
    return unk ? IUnknown_Release(unk) : 0;
}

/* Every IID against one object: the HRESULT, whether the out-pointer was cleared, and
 * whether the answer is the object's own IUnknown. */
static void qi_table(const char *tag, IUnknown *obj)
{
    IUnknown *self = NULL, *out;
    unsigned int i;
    HRESULT hr;

    IUnknown_QueryInterface(obj, &IID_IUnknown, (void **)&self);
    for (i = 0; i < ARRAY_SIZE(iids); i++)
    {
        out = (IUnknown *)(ULONG_PTR)0xdeadbeef;
        hr = IUnknown_QueryInterface(obj, iids[i].iid, (void **)&out);
        printf("%s qi %s hr=%08lx out=%s\n", tag, iids[i].name, (unsigned long)hr,
               out == (IUnknown *)(ULONG_PTR)0xdeadbeef ? "untouched"
               : !out                                   ? "null"
               : out == self                            ? "self"
                                                        : "other");
        if (SUCCEEDED(hr) && out)
            IUnknown_Release(out);
    }
    if (self)
        IUnknown_Release(self);
}

static void class_objects(void)
{
    IClassFactory *cf;
    IUnknown *unk;
    unsigned int i;
    char tag[64];

    HR("class object bogus", ((GETCLASS)dx_proc("DllGetClassObject"))(&guid_bogus, &IID_IClassFactory, (void **)&cf));
    HR("class object bad iid", ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectMusicSegment, &IID_IUnknown, (void **)&cf));
    HR("class object bogus NULL", ((GETCLASS)dx_proc("DllGetClassObject"))(&guid_bogus, &IID_IClassFactory, NULL));
    for (i = 0; i < ARRAY_SIZE(classes); i++)
    {
        if (!(cf = factory(classes[i].clsid, classes[i].name)))
            continue;
        unk = NULL;
        sprintf(tag, "%s factory qi IUnknown", classes[i].name);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IUnknown, (void **)&unk));
        sprintf(tag, "%s factory qi Track", classes[i].name);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IDirectMusicTrack, (void **)&unk));
        sprintf(tag, "%s factory qi NULL", classes[i].name);
        HR(tag, IClassFactory_QueryInterface(cf, &IID_IClassFactory, NULL));
        unk = NULL;
        sprintf(tag, "%s aggregated", classes[i].name);
        HR(tag, IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, (void **)&unk));
        unk = (IUnknown *)(ULONG_PTR)0xdeadbeef;
        sprintf(tag, "%s bad iid", classes[i].name);
        HR(tag, IClassFactory_CreateInstance(cf, NULL, &IID_IClassFactory, (void **)&unk));
        printf("  out %s\n", unk == (IUnknown *)(ULONG_PTR)0xdeadbeef ? "untouched" : unk ? "set" : "null");
        unk = NULL;
        sprintf(tag, "%s create", classes[i].name);
        HR(tag, IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, (void **)&unk));
        if (unk)
        {
            qi_table(classes[i].name, unk);
            printf("%s release %lu\n", classes[i].name, release(unk));
        }
        sprintf(tag, "%s lock", classes[i].name);
        HR(tag, IClassFactory_LockServer(cf, TRUE));
        HR("  unlock", IClassFactory_LockServer(cf, FALSE));
        printf("%s factory release %lu\n", classes[i].name, IClassFactory_Release(cf));
    }
}

/* The segment and the MIDI parser create tracks through CoCreateInstance: point those CLSIDs
 * at this variant's own factories. */
static DWORD cookies[ARRAY_SIZE(classes)];

static void register_classes(void)
{
    unsigned int i;
    for (i = 0; i < ARRAY_SIZE(classes); i++)
    {
        IClassFactory *cf = NULL;
        HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(classes[i].clsid, &IID_IClassFactory, (void **)&cf);
        if (SUCCEEDED(hr))
            hr = CoRegisterClassObject(classes[i].clsid, (IUnknown *)cf, CLSCTX_INPROC_SERVER,
                                       REGCLS_MULTIPLEUSE, &cookies[i]);
        printf("register %s hr=%08lx\n", classes[i].name, (unsigned long)hr);
    }
}

static void revoke_classes(void)
{
    unsigned int i;
    for (i = 0; i < ARRAY_SIZE(classes); i++)
        if (cookies[i])
            CoRevokeClassObject(cookies[i]);
}

/* ---- tracks: the shared surface ---- */

static const struct
{
    const GUID *guid;
    const char *name;
} params[] = {
    {&GUID_TempoParam, "TempoParam"},
    {&GUID_DisableTempo, "DisableTempo"},
    {&GUID_EnableTempo, "EnableTempo"},
    {&GUID_TimeSignature, "TimeSignature"},
    {&GUID_DisableTimeSig, "DisableTimeSig"},
    {&GUID_EnableTimeSig, "EnableTimeSig"},
    {&GUID_Play_Marker, "Play_Marker"},
    {&GUID_Valid_Start_Time, "Valid_Start_Time"},
    {&GUID_Disable_Auto_Download, "Disable_Auto_Download"},
    {&GUID_Download, "Download"},
    {&GUID_DownloadToAudioPath, "DownloadToAudioPath"},
    {&GUID_Enable_Auto_Download, "Enable_Auto_Download"},
    {&GUID_Unload, "Unload"},
    {&GUID_UnloadFromAudioPath, "UnloadFromAudioPath"},
    {&GUID_BandParam, "BandParam"},
    {&GUID_CommandParam, "CommandParam"},
    {&GUID_NOTIFICATION_SEGMENT, "NOTIFICATION_SEGMENT"},
    {&IID_IUnknown, "IUnknown"},
};

static IDirectMusicTrack *new_track(const CLSID *clsid, const char *tag)
{
    return create(clsid, &IID_IDirectMusicTrack, tag);
}

static void track_generic(const CLSID *clsid, const char *name)
{
    IDirectMusicTrack *track = new_track(clsid, name);
    IDirectMusicTrack8 *t8 = NULL;
    IDirectMusicTrack *clone;
    IPersistStream *ps = NULL;
    union
    {
        BYTE bytes[64];
        double align;
    } buf;
    MUSIC_TIME next;
    void *state;
    CLSID cls;
    char tag[96];
    unsigned int i;
    HRESULT hr;

    if (!track)
        return;
    sprintf(tag, "%s qi Track8", name);
    HR(tag, IDirectMusicTrack_QueryInterface(track, &IID_IDirectMusicTrack8, (void **)&t8));
    if (SUCCEEDED(IDirectMusicTrack_QueryInterface(track, &IID_IPersistStream, (void **)&ps)))
    {
        memset(&cls, 0, sizeof(cls));
        sprintf(tag, "%s GetClassID", name);
        HR(tag, IPersistStream_GetClassID(ps, &cls));
        printf("  class %08lx-%04x\n", cls.Data1, cls.Data2);
        sprintf(tag, "%s GetClassID NULL", name);
        HR(tag, IPersistStream_GetClassID(ps, NULL));
        sprintf(tag, "%s IsDirty", name);
        HR(tag, IPersistStream_IsDirty(ps));
        sprintf(tag, "%s Save", name);
        HR(tag, IPersistStream_Save(ps, NULL, FALSE));
        sprintf(tag, "%s GetSizeMax", name);
        HR(tag, IPersistStream_GetSizeMax(ps, NULL));
        IPersistStream_Release(ps);
    }

    for (i = 0; i < ARRAY_SIZE(params); i++)
    {
        sprintf(tag, "%s supported %s", name, params[i].name);
        HR(tag, IDirectMusicTrack_IsParamSupported(track, params[i].guid));
    }
    for (i = 0; i < ARRAY_SIZE(params); i++)
    {
        memset(&buf, 0, sizeof(buf));
        next = -7;
        hr = IDirectMusicTrack_GetParam(track, params[i].guid, 10, &next, &buf);
        printf("%s get %s hr=%08lx next=%ld", name, params[i].name, (unsigned long)hr, (long)next);
        dx_words(" param", &buf, 16);
        sprintf(tag, "%s get %s NULL", name, params[i].name);
        HR(tag, IDirectMusicTrack_GetParam(track, params[i].guid, 10, NULL, NULL));
    }
    for (i = 0; i < ARRAY_SIZE(params); i++)
    {
        /* DownloadToAudioPath wants an object (wave_track's is graded on its own). */
        if (params[i].guid == &GUID_DownloadToAudioPath)
            continue;
        memset(&buf, 0, sizeof(buf));
        sprintf(tag, "%s set %s", name, params[i].name);
        HR(tag, IDirectMusicTrack_SetParam(track, params[i].guid, 20, &buf));
        sprintf(tag, "%s set %s NULL", name, params[i].name);
        HR(tag, IDirectMusicTrack_SetParam(track, params[i].guid, 20, NULL));
    }

    sprintf(tag, "%s Init NULL", name);
    HR(tag, IDirectMusicTrack_Init(track, NULL));
    state = NULL;
    sprintf(tag, "%s InitPlay", name);
    HR(tag, IDirectMusicTrack_InitPlay(track, NULL, &fperf, &state, 3, 0));
    printf("  state %s\n", state ? "set" : "null");
    sprintf(tag, "%s Play", name);
    HR(tag, IDirectMusicTrack_Play(track, state, 0, 100, 0, 0, &fperf, NULL, 3));
    sprintf(tag, "%s EndPlay", name);
    HR(tag, IDirectMusicTrack_EndPlay(track, state));
    sprintf(tag, "%s EndPlay NULL", name);
    HR(tag, IDirectMusicTrack_EndPlay(track, NULL));
    sprintf(tag, "%s add notification", name);
    HR(tag, IDirectMusicTrack_AddNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    sprintf(tag, "%s remove notification", name);
    HR(tag, IDirectMusicTrack_RemoveNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    clone = (IDirectMusicTrack *)(ULONG_PTR)0xdeadbeef;
    sprintf(tag, "%s Clone", name);
    HR(tag, IDirectMusicTrack_Clone(track, 0, 100, &clone));
    printf("  clone %s\n", clone == (IDirectMusicTrack *)(ULONG_PTR)0xdeadbeef ? "untouched" : clone ? "set" : "null");
    if (clone && clone != (IDirectMusicTrack *)(ULONG_PTR)0xdeadbeef)
        printf("  clone release %lu\n", IDirectMusicTrack_Release(clone));
    if (t8)
    {
        REFERENCE_TIME rnext = -7;
        sprintf(tag, "%s PlayEx", name);
        HR(tag, IDirectMusicTrack8_PlayEx(t8, NULL, 0, 100, 0, 0, NULL, NULL, 0));
        sprintf(tag, "%s GetParamEx", name);
        HR(tag, IDirectMusicTrack8_GetParamEx(t8, &GUID_TempoParam, 0, &rnext, NULL, NULL, 0));
        sprintf(tag, "%s SetParamEx", name);
        HR(tag, IDirectMusicTrack8_SetParamEx(t8, &GUID_TempoParam, 0, NULL, NULL, 0));
        clone = NULL;
        sprintf(tag, "%s Compose", name);
        HR(tag, IDirectMusicTrack8_Compose(t8, NULL, 0, &clone));
        sprintf(tag, "%s Join", name);
        HR(tag, IDirectMusicTrack8_Join(t8, NULL, 0, NULL, 0, &clone));
        printf("%s track8 release %lu\n", name, IDirectMusicTrack8_Release(t8));
    }
    printf("%s release %lu\n", name, IDirectMusicTrack_Release(track));
}

/* Load `riff[0..size)` into a fresh track (through a loader stream when `with_loader`). */
static IDirectMusicTrack *load_track(const CLSID *clsid, const char *tag, DWORD size, int with_loader)
{
    IDirectMusicTrack *track = new_track(clsid, tag);
    IPersistStream *ps = NULL;
    IStream *s;
    char t[96];

    if (!track)
        return NULL;
    s = with_loader ? loader_stream_of(riff, size) : stream_of(riff, size);
    IDirectMusicTrack_QueryInterface(track, &IID_IPersistStream, (void **)&ps);
    sprintf(t, "%s load", tag);
    HR(t, IPersistStream_Load(ps, s));
    printf("%s stream at %lu of %lu\n", tag, stream_pos(s), (unsigned long)size);
    IPersistStream_Release(ps);
    IStream_Release(s);
    return track;
}

static void load_and_release(const CLSID *clsid, const char *tag, DWORD size, int with_loader)
{
    IDirectMusicTrack *track = load_track(clsid, tag, size, with_loader);
    if (track)
        printf("%s release %lu\n", tag, IDirectMusicTrack_Release(track));
}

/* ---- tempo ---- */

static void get_tempo(IDirectMusicTrack *track, MUSIC_TIME time)
{
    DMUS_TEMPO_PARAM tp = {-99, -1.0};
    MUSIC_TIME next = -7;
    HRESULT hr = IDirectMusicTrack_GetParam(track, &GUID_TempoParam, time, &next, &tp);
    printf("  tempo @%ld hr=%08lx", (long)time, (unsigned long)hr);
    if (SUCCEEDED(hr))
        printf(" mt=%ld tempo=%.3f next=%ld", (long)tp.mtTime, tp.dblTempo, (long)next);
    printf("\n");
}

static void set_tempo(IDirectMusicTrack *track, MUSIC_TIME time, double tempo)
{
    DMUS_TEMPO_PARAM tp = {12345, tempo};
    char tag[64];
    sprintf(tag, "  set tempo %.1f @%ld", tempo, (long)time);
    HR(tag, IDirectMusicTrack_SetParam(track, &GUID_TempoParam, time, &tp));
}

static void tempo_track(void)
{
    static const MUSIC_TIME times[] = {-10, 0, 49, 50, 99, 100, 150, 200, 250, 300, 400};
    DMUS_IO_TEMPO_ITEM items[3];
    IDirectMusicTrack *track = new_track(&CLSID_DirectMusicTempoTrack, "tempo");
    DMUS_TEMPO_PARAM tp;
    unsigned int i;
    DWORD at;

    if (track)
    {
        get_tempo(track, 0);
        set_tempo(track, 100, 120.0);
        for (i = 0; i < ARRAY_SIZE(times); i++)
            get_tempo(track, times[i]);
        set_tempo(track, 300, 90.0);
        set_tempo(track, 200, 60.0);
        set_tempo(track, 200, 66.0);
        for (i = 0; i < ARRAY_SIZE(times); i++)
            get_tempo(track, times[i]);
        /* Earlier than the first item: the walk only ever inserts after one. */
        set_tempo(track, 50, 30.0);
        for (i = 0; i < ARRAY_SIZE(times); i++)
            get_tempo(track, times[i]);
        HR("  get NULL next", IDirectMusicTrack_GetParam(track, &GUID_TempoParam, 250, NULL, &tp));
        printf("  -> mt=%ld tempo=%.3f\n", (long)tp.mtTime, tp.dblTempo);
        printf("tempo release %lu\n", IDirectMusicTrack_Release(track));
    }

    memset(items, 0, sizeof(items));
    items[0].lTime = 0, items[0].dblTempo = 100.0;
    items[1].lTime = 768, items[1].dblTempo = 140.5;
    items[2].lTime = 1536, items[2].dblTempo = 70.25;
    riff_len = 0;
    array_chunk(DMUS_FOURCC_TEMPO_TRACK, sizeof(DMUS_IO_TEMPO_ITEM), items, 3);
    if ((track = load_track(&CLSID_DirectMusicTempoTrack, "tempo loaded", riff_len, 0)))
    {
        static const MUSIC_TIME lt[] = {-5, 0, 500, 768, 1000, 1536, 9999};
        for (i = 0; i < ARRAY_SIZE(lt); i++)
            get_tempo(track, lt[i]);
        printf("tempo loaded release %lu\n", IDirectMusicTrack_Release(track));
    }
    /* Extra bytes after the last item; a wrong element size; the wrong chunk; an empty
     * stream; a stream that ends right after the element size. */
    riff_len = 0;
    at = open_chunk(DMUS_FOURCC_TEMPO_TRACK);
    put32(sizeof(DMUS_IO_TEMPO_ITEM));
    put(items, sizeof(items[0]));
    put32(0x77777777);
    close_list(at);
    if ((track = load_track(&CLSID_DirectMusicTempoTrack, "tempo extra", riff_len, 0)))
    {
        get_tempo(track, 0);
        printf("tempo extra release %lu\n", IDirectMusicTrack_Release(track));
    }
    riff_len = 0;
    array_chunk(DMUS_FOURCC_TEMPO_TRACK, 12, items, 2);
    load_and_release(&CLSID_DirectMusicTempoTrack, "tempo elem size", riff_len, 0);
    riff_len = 0;
    array_chunk(DMUS_FOURCC_TIMESIG_CHUNK, sizeof(DMUS_IO_TEMPO_ITEM), items, 1);
    load_and_release(&CLSID_DirectMusicTempoTrack, "tempo wrong chunk", riff_len, 0);
    load_and_release(&CLSID_DirectMusicTempoTrack, "tempo empty", 0, 0);
    riff_len = 0;
    array_chunk(DMUS_FOURCC_TEMPO_TRACK, sizeof(DMUS_IO_TEMPO_ITEM), items, 3);
    load_and_release(&CLSID_DirectMusicTempoTrack, "tempo truncated", 12, 0);
    riff_len = 0;
    at = open_chunk(DMUS_FOURCC_TEMPO_TRACK);
    put(items, 2);
    close_list(at);
    load_and_release(&CLSID_DirectMusicTempoTrack, "tempo short", riff_len, 0);
}

/* ---- timesig ---- */

static void timesig_track(void)
{
    DMUS_IO_TIMESIGNATURE_ITEM ts[2] = {{0, 4, 4, 2}, {1536, 3, 8, 4}};
    IDirectMusicTrack *track;
    DWORD list;
    BYTE buf[16];
    MUSIC_TIME next;

    riff_len = 0;
    list = open_list(FOURCC_LIST, DMUS_FOURCC_TIMESIGTRACK_LIST);
    array_chunk(DMUS_FOURCC_TIMESIG_CHUNK, sizeof(ts[0]), ts, 2);
    close_list(list);
    if ((track = load_track(&CLSID_DirectMusicTimeSigTrack, "timesig loaded", riff_len, 0)))
    {
        next = -7;
        HR("  get TimeSignature", IDirectMusicTrack_GetParam(track, &GUID_TimeSignature, 0, &next, buf));
        printf("  next=%ld\n", (long)next);
        printf("timesig loaded release %lu\n", IDirectMusicTrack_Release(track));
    }
    riff_len = 0;
    list = open_list(FOURCC_LIST, DMUS_FOURCC_TEMPO_TRACK);
    array_chunk(DMUS_FOURCC_TIMESIG_CHUNK, sizeof(ts[0]), ts, 2);
    close_list(list);
    load_and_release(&CLSID_DirectMusicTimeSigTrack, "timesig wrong form", riff_len, 0);
    riff_len = 0;
    list = open_list(FOURCC_LIST, DMUS_FOURCC_TIMESIGTRACK_LIST);
    array_chunk(DMUS_FOURCC_TEMPO_TRACK, sizeof(ts[0]), ts, 2);
    close_list(list);
    load_and_release(&CLSID_DirectMusicTimeSigTrack, "timesig wrong chunk", riff_len, 0);
    riff_len = 0;
    list = open_list(FOURCC_LIST, DMUS_FOURCC_TIMESIGTRACK_LIST);
    array_chunk(DMUS_FOURCC_TIMESIG_CHUNK, 6, ts, 2);
    close_list(list);
    load_and_release(&CLSID_DirectMusicTimeSigTrack, "timesig elem size", riff_len, 0);
    riff_len = 0;
    list = open_list(FOURCC_LIST, DMUS_FOURCC_TIMESIGTRACK_LIST);
    close_list(list);
    load_and_release(&CLSID_DirectMusicTimeSigTrack, "timesig empty list", riff_len, 0);
    load_and_release(&CLSID_DirectMusicTimeSigTrack, "timesig empty", 0, 0);
}

/* ---- lyrics ---- */

static void lyric_event(DWORD hsize, const WCHAR *text, DWORD tsize)
{
    DMUS_IO_LYRICSTRACK_EVENTHEADER h = {1, 2, 300, 310};
    DWORD lyre = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENT_LIST), at;
    BYTE hb[64] = {0};
    memcpy(hb, &h, sizeof(h));
    chunk(DMUS_FOURCC_LYRICSTRACKEVENTHEADER_CHUNK, hb, hsize);
    at = open_chunk(DMUS_FOURCC_LYRICSTRACKEVENTTEXT_CHUNK);
    if (tsize)
    {
        DWORD n = tsize, len = (DWORD)(lstrlenW(text) + 1) * sizeof(WCHAR);
        while (n)
        {
            DWORD k = n < len ? n : len;
            put(text, k);
            n -= k;
        }
    }
    close_list(at);
    close_list(lyre);
}

static void lyrics_track(void)
{
    DWORD lyrt, lyrl, lyre;
    DMUS_IO_LYRICSTRACK_EVENTHEADER h = {0};

    riff_len = 0;
    lyrt = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACK_LIST);
    lyrl = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENTS_LIST);
    lyric_event(sizeof(DMUS_IO_LYRICSTRACK_EVENTHEADER), L"hello", 12);
    lyric_event(4, L"x", 4);
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    lyric_event(sizeof(DMUS_IO_LYRICSTRACK_EVENTHEADER), L"world!", 14);
    close_list(lyrl);
    close_list(lyrt);
    load_and_release(&CLSID_DirectMusicLyricsTrack, "lyrics loaded", riff_len, 0);

    riff_len = 0;
    lyrt = open_list(FOURCC_LIST, DMUS_FOURCC_TIMESIGTRACK_LIST);
    close_list(lyrt);
    load_and_release(&CLSID_DirectMusicLyricsTrack, "lyrics wrong form", riff_len, 0);
    riff_len = 0;
    lyrt = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACK_LIST);
    lyrl = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENT_LIST);
    close_list(lyrl);
    close_list(lyrt);
    load_and_release(&CLSID_DirectMusicLyricsTrack, "lyrics wrong list", riff_len, 0);
    /* An event with the text first, and one with a header and no text. */
    riff_len = 0;
    lyrt = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACK_LIST);
    lyrl = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENTS_LIST);
    lyre = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENT_LIST);
    wchunk(DMUS_FOURCC_LYRICSTRACKEVENTTEXT_CHUNK, L"oops");
    close_list(lyre);
    close_list(lyrl);
    close_list(lyrt);
    load_and_release(&CLSID_DirectMusicLyricsTrack, "lyrics text first", riff_len, 0);
    riff_len = 0;
    lyrt = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACK_LIST);
    lyrl = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENTS_LIST);
    lyre = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENT_LIST);
    chunk(DMUS_FOURCC_LYRICSTRACKEVENTHEADER_CHUNK, &h, sizeof(h));
    close_list(lyre);
    close_list(lyrl);
    close_list(lyrt);
    load_and_release(&CLSID_DirectMusicLyricsTrack, "lyrics no text", riff_len, 0);
    riff_len = 0;
    lyrt = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACK_LIST);
    close_list(lyrt);
    load_and_release(&CLSID_DirectMusicLyricsTrack, "lyrics empty", riff_len, 0);
}

/* ---- the do-nothing loaders ---- */

static void stub_loads(void)
{
    riff_len = 0;
    array_chunk(DMUS_FOURCC_TEMPO_TRACK, 4, "abcdabcd", 2);
    load_and_release(&CLSID_DirectMusicMarkerTrack, "marker load", riff_len, 0);
    load_and_release(&CLSID_DirectMusicParamControlTrack, "paramcontrol load", riff_len, 0);
    load_and_release(&CLSID_DirectMusicSysExTrack, "sysex load", riff_len, 0);
}

/* ---- seq ---- */

static const DMUS_IO_SEQ_ITEM seq_items[] = {
    {0, 96, 1, 0, 0x90, 60, 100},
    {48, 0, 2, 0, 0xb0, 7, 64},
    {96, 24, 3, -5, 0x90, 62, 90},
    {200, 0, 4, 0, 0xe0, 0, 64},
    {400, 10, 5, 0, 0x90, 64, 80},
};
static DMUS_IO_CURVE_ITEM curve_items[2];

static void seq_play(IDirectMusicTrack *track, MUSIC_TIME start, MUSIC_TIME end, MUSIC_TIME offset)
{
    char tag[64];
    sprintf(tag, "  play [%ld,%ld)+%ld", (long)start, (long)end, (long)offset);
    printf("%s\n", tag);
    HR("  ->", IDirectMusicTrack_Play(track, NULL, start, end, offset, 0, &fperf, NULL, 9));
}

static void seq_track(void)
{
    IDirectMusicTrack *track;
    DWORD seqt, i;
    BYTE old[2 * 28];

    memset(curve_items, 0, sizeof(curve_items));
    curve_items[0].mtStart = 50, curve_items[0].mtDuration = 100, curve_items[0].mtResetDuration = 5;
    curve_items[0].dwPChannel = 6, curve_items[0].nOffset = 3, curve_items[0].nStartValue = 1;
    curve_items[0].nEndValue = 127, curve_items[0].nResetValue = 64, curve_items[0].bType = DMUS_CURVET_CCCURVE;
    curve_items[0].bCurveShape = 1, curve_items[0].bCCData = 7, curve_items[0].bFlags = 2;
    curve_items[0].wParamType = 9, curve_items[0].wMergeIndex = 11;
    curve_items[1] = curve_items[0];
    curve_items[1].mtStart = 300, curve_items[1].dwPChannel = 7;

    riff_len = 0;
    seqt = open_chunk(DMUS_FOURCC_SEQ_TRACK);
    array_chunk(DMUS_FOURCC_SEQ_LIST, sizeof(DMUS_IO_SEQ_ITEM), seq_items, ARRAY_SIZE(seq_items));
    array_chunk(DMUS_FOURCC_CURVE_LIST, sizeof(DMUS_IO_CURVE_ITEM), curve_items, 2);
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    close_list(seqt);
    if ((track = load_track(&CLSID_DirectMusicSeqTrack, "seq loaded", riff_len, 0)))
    {
        seq_play(track, 0, 1000, 0);
        seq_play(track, 48, 300, 1000);
        seq_play(track, 400, 401, -400);
        seq_play(track, 500, 600, 0);
        printf("seq loaded release %lu\n", IDirectMusicTrack_Release(track));
    }
    /* The pre-DX8 curve layout (no wParamType / wMergeIndex). */
    for (i = 0; i < 2; i++)
        memcpy(old + i * 28, &curve_items[i], 28);
    riff_len = 0;
    seqt = open_chunk(DMUS_FOURCC_SEQ_TRACK);
    array_chunk(DMUS_FOURCC_CURVE_LIST, 28, old, 2);
    close_list(seqt);
    if ((track = load_track(&CLSID_DirectMusicSeqTrack, "seq old curves", riff_len, 0)))
    {
        seq_play(track, 0, 1000, 0);
        printf("seq old curves release %lu\n", IDirectMusicTrack_Release(track));
    }
    /* An element size that is neither. */
    riff_len = 0;
    seqt = open_chunk(DMUS_FOURCC_SEQ_TRACK);
    array_chunk(DMUS_FOURCC_SEQ_LIST, 12, seq_items, 2);
    close_list(seqt);
    load_and_release(&CLSID_DirectMusicSeqTrack, "seq elem size", riff_len, 0);
    riff_len = 0;
    seqt = open_chunk(DMUS_FOURCC_SEQ_TRACK);
    array_chunk(DMUS_FOURCC_CURVE_LIST, 12, seq_items, 2);
    close_list(seqt);
    load_and_release(&CLSID_DirectMusicSeqTrack, "seq curve elem size", riff_len, 0);
    riff_len = 0;
    seqt = open_list(FOURCC_LIST, DMUS_FOURCC_SEQ_TRACK);
    close_list(seqt);
    load_and_release(&CLSID_DirectMusicSeqTrack, "seq wrong form", riff_len, 0);
    load_and_release(&CLSID_DirectMusicSeqTrack, "seq empty", 0, 0);
    riff_len = 0;
    seqt = open_chunk(DMUS_FOURCC_SEQ_TRACK);
    close_list(seqt);
    if ((track = load_track(&CLSID_DirectMusicSeqTrack, "seq no events", riff_len, 0)))
    {
        seq_play(track, 0, 1000, 0);
        printf("seq no events release %lu\n", IDirectMusicTrack_Release(track));
    }
}

/* ---- references: segment trigger and wave tracks ---- */

static void ref_list(const CLSID *cls, DWORD valid, const WCHAR *name, int with_guid)
{
    DWORD dmrf = open_list(FOURCC_LIST, DMUS_FOURCC_REF_LIST);
    DMUS_IO_REFERENCE ref = {*cls, valid};
    chunk(DMUS_FOURCC_REF_CHUNK, &ref, sizeof(ref));
    if (with_guid)
        chunk(DMUS_FOURCC_GUID_CHUNK, &guid_ref, sizeof(guid_ref));
    if (name)
        wchunk(DMUS_FOURCC_NAME_CHUNK, name);
    close_list(dmrf);
}

static void seg_item(DWORD flags, const WCHAR *motif, int header, int with_ref)
{
    DWORD lseg = open_list(FOURCC_LIST, DMUS_FOURCC_SEGMENT_LIST);
    DMUS_IO_SEGMENT_ITEM_HEADER h = {100, 110, 0x20, flags};
    if (header)
        chunk(DMUS_FOURCC_SEGMENTITEM_CHUNK, &h, sizeof(h));
    if (with_ref)
        ref_list(&CLSID_DirectMusicSegment, DMUS_OBJ_OBJECT | DMUS_OBJ_NAME, L"seg", 1);
    if (motif)
        wchunk(DMUS_FOURCC_SEGMENTITEMNAME_CHUNK, motif);
    close_list(lseg);
}

static void segtrigger_track(void)
{
    DMUS_IO_SEGMENT_TRACK_HEADER th = {0};
    DWORD segt, lsgl;

    riff_len = 0;
    segt = open_list(FOURCC_LIST, DMUS_FOURCC_SEGTRACK_LIST);
    chunk(DMUS_FOURCC_SEGTRACK_CHUNK, &th, sizeof(th));
    lsgl = open_list(FOURCC_LIST, DMUS_FOURCC_SEGMENTS_LIST);
    seg_item(0, NULL, 1, 1);
    seg_item(DMUS_SEGMENTTRACKF_MOTIF, L"motif", 1, 1);
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    close_list(lsgl);
    close_list(segt);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger loaded", riff_len, 1);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger no loader", riff_len, 0);
    loader_fail = 1;
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger loader fails", riff_len, 1);
    loader_fail = 0;

    /* No (optional) header chunk; a header with flags set. */
    riff_len = 0;
    segt = open_list(FOURCC_LIST, DMUS_FOURCC_SEGTRACK_LIST);
    lsgl = open_list(FOURCC_LIST, DMUS_FOURCC_SEGMENTS_LIST);
    seg_item(0, NULL, 1, 1);
    close_list(lsgl);
    close_list(segt);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger no header", riff_len, 1);
    riff_len = 0;
    th.dwFlags = 5;
    segt = open_list(FOURCC_LIST, DMUS_FOURCC_SEGTRACK_LIST);
    chunk(DMUS_FOURCC_SEGTRACK_CHUNK, &th, sizeof(th));
    lsgl = open_list(FOURCC_LIST, DMUS_FOURCC_SEGMENTS_LIST);
    close_list(lsgl);
    close_list(segt);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger header flags", riff_len, 1);
    th.dwFlags = 0;
    /* An item without its header; one without its reference; a motif with no name chunk. */
    riff_len = 0;
    segt = open_list(FOURCC_LIST, DMUS_FOURCC_SEGTRACK_LIST);
    lsgl = open_list(FOURCC_LIST, DMUS_FOURCC_SEGMENTS_LIST);
    seg_item(0, NULL, 0, 1);
    close_list(lsgl);
    close_list(segt);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger no item header", riff_len, 1);
    riff_len = 0;
    segt = open_list(FOURCC_LIST, DMUS_FOURCC_SEGTRACK_LIST);
    lsgl = open_list(FOURCC_LIST, DMUS_FOURCC_SEGMENTS_LIST);
    seg_item(0, NULL, 1, 0);
    close_list(lsgl);
    close_list(segt);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger no ref", riff_len, 1);
    riff_len = 0;
    segt = open_list(FOURCC_LIST, DMUS_FOURCC_SEGTRACK_LIST);
    lsgl = open_list(FOURCC_LIST, DMUS_FOURCC_SEGMENTS_LIST);
    seg_item(DMUS_SEGMENTTRACKF_MOTIF, NULL, 1, 1);
    close_list(lsgl);
    close_list(segt);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger motif no name", riff_len, 1);
    /* Not a segment trigger track; a header and no segments list. */
    riff_len = 0;
    segt = open_list(FOURCC_LIST, DMUS_FOURCC_SEGMENTS_LIST);
    close_list(segt);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger wrong form", riff_len, 1);
    riff_len = 0;
    segt = open_list(FOURCC_LIST, DMUS_FOURCC_SEGTRACK_LIST);
    chunk(DMUS_FOURCC_SEGTRACK_CHUNK, &th, sizeof(th));
    close_list(segt);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger header only", riff_len, 1);
    load_and_release(&CLSID_DirectMusicSegTriggerTrack, "segtrigger empty", 0, 1);
}

static void wave_item(int with_ref)
{
    DWORD wavi = open_list(FOURCC_LIST, DMUS_FOURCC_WAVEITEM_LIST);
    DWORD wave = open_list(FOURCC_LIST, DMUS_FOURCC_WAVE_LIST);
    DMUS_IO_WAVE_ITEM_HEADER h;
    memset(&h, 0, sizeof(h));
    h.lVolume = -100, h.lPitch = 5, h.rtTime = 10, h.rtDuration = 1000;
    chunk(DMUS_FOURCC_WAVEITEM_CHUNK, &h, sizeof(h));
    if (with_ref)
        ref_list(&CLSID_DirectSoundWave, DMUS_OBJ_OBJECT, NULL, 1);
    close_list(wave);
    close_list(wavi);
}

static void wave_part(int items)
{
    DWORD wavp = open_list(FOURCC_LIST, DMUS_FOURCC_WAVEPART_LIST);
    DMUS_IO_WAVE_PART_HEADER h = {-50, 1, 3, 0, 0, 0};
    int i;
    chunk(DMUS_FOURCC_WAVEPART_CHUNK, &h, sizeof(h));
    for (i = 0; i < items; i++)
        wave_item(1);
    close_list(wavp);
}

static void wave_play(IDirectMusicTrack *track, IDirectMusicSegmentState *state, DWORD flags)
{
    char tag[64];
    sprintf(tag, "  play flags=%lx", (unsigned long)flags);
    HR(tag, IDirectMusicTrack_Play(track, NULL, 0, 1000, 0, flags, &fperf, state, 4));
}

static void wave_track(void)
{
    DMUS_IO_WAVE_TRACK_HEADER th = {-10, 0};
    IDirectMusicSegmentState *state = create(&CLSID_DirectMusicSegmentState,
                                             &IID_IDirectMusicSegmentState, "wave segstate");
    IDirectMusicPerformance8 *perf = create(&CLSID_DirectMusicPerformance,
                                            &IID_IDirectMusicPerformance8, "wave perf");
    IDirectMusicTrack *track;
    DWORD wavt;

    riff_len = 0;
    wavt = open_list(FOURCC_LIST, DMUS_FOURCC_WAVETRACK_LIST);
    chunk(DMUS_FOURCC_WAVETRACK_CHUNK, &th, sizeof(th));
    wave_part(2);
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    wave_part(1);
    close_list(wavt);
    if ((track = load_track(&CLSID_DirectMusicWaveTrack, "wave loaded", riff_len, 1)))
    {
        wave_play(track, state, 0);
        wave_play(track, state, DMUS_TRACKF_DIRTY);
        if (state)
            wave_play(track, state, DMUS_TRACKF_START);
        wave_play(track, NULL, DMUS_TRACKF_FLUSH);
        HR("  set unload from audio path", IDirectMusicTrack_SetParam(track, &GUID_UnloadFromAudioPath, 0, NULL));
        if (perf)
            HR("  set download to audio path (perf, no dsound)",
               IDirectMusicTrack_SetParam(track, &GUID_DownloadToAudioPath, 0, (IUnknown *)perf));
        fperf_p8 = 1;
        HR("  set download to audio path (fake perf)",
           IDirectMusicTrack_SetParam(track, &GUID_DownloadToAudioPath, 0, (IUnknown *)&fperf));
        fperf_p8 = 0;
        printf("wave loaded release %lu\n", IDirectMusicTrack_Release(track));
    }
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave no loader", riff_len, 0);
    loader_fail = 1;
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave loader fails", riff_len, 1);
    loader_fail = 0;

    riff_len = 0;
    wavt = open_list(FOURCC_LIST, DMUS_FOURCC_WAVETRACK_LIST);
    chunk(DMUS_FOURCC_WAVETRACK_CHUNK, &th, sizeof(th));
    close_list(wavt);
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave header only", riff_len, 1);
    riff_len = 0;
    wavt = open_list(FOURCC_LIST, DMUS_FOURCC_WAVETRACK_LIST);
    wave_part(1);
    close_list(wavt);
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave no header", riff_len, 1);
    riff_len = 0;
    wavt = open_list(FOURCC_LIST, DMUS_FOURCC_WAVETRACK_LIST);
    chunk(DMUS_FOURCC_WAVETRACK_CHUNK, &th, 4);
    close_list(wavt);
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave short header", riff_len, 1);
    riff_len = 0;
    wavt = open_list(FOURCC_LIST, DMUS_FOURCC_WAVETRACK_LIST);
    chunk(DMUS_FOURCC_WAVETRACK_CHUNK, &th, sizeof(th));
    {
        DWORD wavp = open_list(FOURCC_LIST, DMUS_FOURCC_WAVEPART_LIST);
        DWORD wavi = open_list(FOURCC_LIST, DMUS_FOURCC_WAVEITEM_LIST);
        DWORD wave = open_list(FOURCC_LIST, DMUS_FOURCC_WAVE_LIST);
        DMUS_IO_WAVE_PART_HEADER ph = {0};
        DMUS_IO_WAVE_ITEM_HEADER ih;
        memset(&ih, 0, sizeof(ih));
        close_list(wave);
        close_list(wavi);
        (void)ph;
        (void)ih;
        close_list(wavp);
    }
    close_list(wavt);
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave part no header", riff_len, 1);
    riff_len = 0;
    wavt = open_list(FOURCC_LIST, DMUS_FOURCC_WAVETRACK_LIST);
    chunk(DMUS_FOURCC_WAVETRACK_CHUNK, &th, sizeof(th));
    {
        DWORD wavp = open_list(FOURCC_LIST, DMUS_FOURCC_WAVEPART_LIST);
        DMUS_IO_WAVE_PART_HEADER ph = {0};
        chunk(DMUS_FOURCC_WAVEPART_CHUNK, &ph, sizeof(ph));
        wave_item(0);
        close_list(wavp);
    }
    close_list(wavt);
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave item no ref", riff_len, 1);
    riff_len = 0;
    wavt = open_list(FOURCC_LIST, DMUS_FOURCC_WAVEPART_LIST);
    close_list(wavt);
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave wrong form", riff_len, 1);
    /* An empty stream: stream_get_chunk fails, and the C's misplaced parenthesis returns
     * the comparison (1, S_FALSE) instead of the failure. */
    load_and_release(&CLSID_DirectMusicWaveTrack, "wave empty", 0, 1);

    if (state)
        printf("wave segstate release %lu\n", IDirectMusicSegmentState_Release(state));
    if (perf)
        printf("wave perf release %lu\n", IDirectMusicPerformance8_Release(perf));
}

/* ---- the tool graph ---- */

static void stamp(IDirectMusicGraph *graph, DMUS_PMSG *msg, const char *tag)
{
    HRESULT hr = IDirectMusicGraph_StampPMsg(graph, msg);
    printf("  %s hr=%08lx tool=%s graph=%s flags=%lx\n", tag, (unsigned long)hr,
           tool_name(msg->pTool), msg->pGraph == graph ? "self" : msg->pGraph ? "other" : "null",
           (unsigned long)msg->dwFlags);
}

static void graph_object(void)
{
    IDirectMusicGraph *graph = create(&CLSID_DirectMusicGraph, &IID_IDirectMusicGraph, "graph");
    IDirectMusicTool *tool;
    IDirectMusicObject *obj = NULL;
    IPersistStream *ps = NULL;
    DMUS_OBJECTDESC desc;
    DMUS_PMSG msg;
    IStream *s;
    DWORD dmtg;
    int i;

    if (!graph)
        return;
    memset(&msg, 0, sizeof(msg));
    msg.dwSize = sizeof(msg);
    HR("graph stamp NULL", IDirectMusicGraph_StampPMsg(graph, NULL));
    stamp(graph, &msg, "stamp empty");
    HR("graph insert NULL", IDirectMusicGraph_InsertTool(graph, NULL, NULL, 0, 0));
    HR("graph insert A", IDirectMusicGraph_InsertTool(graph, &tools[0].IDirectMusicTool_iface, NULL, 0, 0));
    HR("graph insert B front", IDirectMusicGraph_InsertTool(graph, &tools[1].IDirectMusicTool_iface, NULL, 0, -1));
    HR("graph insert C end", IDirectMusicGraph_InsertTool(graph, &tools[2].IDirectMusicTool_iface, NULL, 0, 9));
    HR("graph insert A again", IDirectMusicGraph_InsertTool(graph, &tools[0].IDirectMusicTool_iface, NULL, 0, 9));
    for (i = 0; i < 4; i++)
    {
        tool = NULL;
        HRESULT hr = IDirectMusicGraph_GetTool(graph, i, &tool);
        printf("  get tool %d hr=%08lx tool=%s\n", i, (unsigned long)hr, tool_name(tool));
        if (tool)
            IDirectMusicTool_Release(tool);
    }
    HR("graph get tool NULL", IDirectMusicGraph_GetTool(graph, 0, NULL));
    for (i = 0; i < 3; i++)
        printf("  tool %c ref=%ld\n", tools[i].name, tools[i].ref);
    msg.dwFlags = DMUS_PMSGF_TOOL_IMMEDIATE | DMUS_PMSGF_REFTIME;
    for (i = 0; i < 4; i++)
        stamp(graph, &msg, "stamp walk");
    /* From a tool the graph does not hold: back to the first. */
    msg.pTool = &tools[0].IDirectMusicTool_iface;
    IDirectMusicTool_AddRef(msg.pTool);
    HR("graph remove A", IDirectMusicGraph_RemoveTool(graph, &tools[0].IDirectMusicTool_iface));
    HR("graph remove A again", IDirectMusicGraph_RemoveTool(graph, &tools[0].IDirectMusicTool_iface));
    HR("graph remove NULL", IDirectMusicGraph_RemoveTool(graph, NULL));
    stamp(graph, &msg, "stamp foreign");
    stamp(graph, &msg, "stamp next");
    if (msg.pTool)
        IDirectMusicTool_Release(msg.pTool);
    if (msg.pGraph)
        printf("  msg graph release %lu\n", IDirectMusicGraph_Release(msg.pGraph));
    for (i = 0; i < 3; i++)
        printf("  tool %c ref=%ld\n", tools[i].name, tools[i].ref);

    /* Its descriptor, and Load (which is ParseDescriptor into its own). */
    IDirectMusicGraph_QueryInterface(graph, &IID_IDirectMusicObject, (void **)&obj);
    IDirectMusicGraph_QueryInterface(graph, &IID_IPersistStream, (void **)&ps);
    riff_len = 0;
    dmtg = open_list(FOURCC_RIFF, DMUS_FOURCC_TOOLGRAPH_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_obj, sizeof(guid_obj));
    {
        DMUS_VERSION v = {0x00010002, 0x00030004};
        chunk(DMUS_FOURCC_VERSION_CHUNK, &v, sizeof(v));
    }
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"cat");
    {
        DWORD unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
        wchunk(DMUS_FOURCC_UNAM_CHUNK, L"toolgraph");
        close_list(unfo);
    }
    close_list(dmtg);
    if (obj && ps)
    {
        memset(&desc, 0, sizeof(desc));
        desc.dwSize = sizeof(desc);
        HR("graph GetDescriptor", IDirectMusicObject_GetDescriptor(obj, &desc));
        printf("  valid=%lx class=%08lx\n", (unsigned long)desc.dwValidData, desc.guidClass.Data1);
        s = stream_of(riff, riff_len);
        HR("graph load", IPersistStream_Load(ps, s));
        printf("  stream at %lu of %lu\n", stream_pos(s), (unsigned long)riff_len);
        IStream_Release(s);
        memset(&desc, 0, sizeof(desc));
        desc.dwSize = sizeof(desc);
        HR("graph GetDescriptor loaded", IDirectMusicObject_GetDescriptor(obj, &desc));
        printf("  valid=%lx class=%08lx object=%08lx name=%s cat=%s ver=%lx.%lx\n",
               (unsigned long)desc.dwValidData, desc.guidClass.Data1, desc.guidObject.Data1,
               w2a(desc.wszName), w2a(desc.wszCategory), (unsigned long)desc.vVersion.dwVersionMS,
               (unsigned long)desc.vVersion.dwVersionLS);
        s = stream_of(riff, riff_len);
        memset(&desc, 0, sizeof(desc));
        HR("graph parse bad size", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
        HR("graph parse NULL desc", IDirectMusicObject_ParseDescriptor(obj, s, NULL));
        HR("graph parse NULL stream", IDirectMusicObject_ParseDescriptor(obj, NULL, &desc));
        IStream_Release(s);
        riff_len = 0;
        dmtg = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
        close_list(dmtg);
        s = stream_of(riff, riff_len);
        memset(&desc, 0, sizeof(desc));
        desc.dwSize = sizeof(desc);
        HR("graph parse wrong form", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
        printf("  stream at %lu of %lu\n", stream_pos(s), (unsigned long)riff_len);
        IStream_Release(s);
        s = stream_of(riff, 0);
        HR("graph parse empty", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
        IStream_Release(s);
    }
    if (ps)
        IPersistStream_Release(ps);
    if (obj)
        IDirectMusicObject_Release(obj);
    printf("graph release %lu\n", IDirectMusicGraph_Release(graph));
    for (i = 0; i < 3; i++)
        printf("  tool %c ref=%ld\n", tools[i].name, tools[i].ref);
}

/* ---- segment ---- */

static void dump_tracks(IDirectMusicSegment8 *seg, const char *tag)
{
    IDirectMusicTrack *track;
    IPersistStream *ps;
    DWORD i, group;
    CLSID cls;
    HRESULT hr;

    for (i = 0; i < 8; i++)
    {
        track = NULL;
        if ((hr = IDirectMusicSegment8_GetTrack(seg, &GUID_NULL, -1, i, &track)) != S_OK)
        {
            printf("  %s track %lu hr=%08lx\n", tag, i, (unsigned long)hr);
            break;
        }
        memset(&cls, 0, sizeof(cls));
        if (SUCCEEDED(IDirectMusicTrack_QueryInterface(track, &IID_IPersistStream, (void **)&ps)))
        {
            IPersistStream_GetClassID(ps, &cls);
            IPersistStream_Release(ps);
        }
        group = 0xdead;
        hr = IDirectMusicSegment8_GetTrackGroup(seg, track, &group);
        printf("  %s track %lu class=%08lx group hr=%08lx %lx\n", tag, i, cls.Data1,
               (unsigned long)hr, (unsigned long)group);
        IDirectMusicTrack_Release(track);
    }
}

static void dump_segment(IDirectMusicSegment8 *seg, const char *tag)
{
    MUSIC_TIME len = -1, start = -1, ls = -1, le = -1;
    DWORD rep = 77, res = 77;
    HRESULT hr;

    hr = IDirectMusicSegment8_GetLength(seg, &len);
    printf("  %s length hr=%08lx %ld", tag, (unsigned long)hr, (long)len);
    hr = IDirectMusicSegment8_GetRepeats(seg, &rep);
    printf(" repeats hr=%08lx %lu", (unsigned long)hr, (unsigned long)rep);
    hr = IDirectMusicSegment8_GetDefaultResolution(seg, &res);
    printf(" resolution hr=%08lx %lu", (unsigned long)hr, (unsigned long)res);
    hr = IDirectMusicSegment8_GetStartPoint(seg, &start);
    printf(" start hr=%08lx %ld", (unsigned long)hr, (long)start);
    hr = IDirectMusicSegment8_GetLoopPoints(seg, &ls, &le);
    printf(" loop hr=%08lx %ld-%ld\n", (unsigned long)hr, (long)ls, (long)le);
}

static void seg_tempo(IDirectMusicSegment8 *seg, MUSIC_TIME time, DWORD index)
{
    DMUS_TEMPO_PARAM tp = {-99, -1.0};
    MUSIC_TIME next = -7;
    HRESULT hr = IDirectMusicSegment8_GetParam(seg, &GUID_TempoParam, -1, index, time, &next, &tp);
    printf("  seg tempo @%ld index %lx hr=%08lx", (long)time, (unsigned long)index, (unsigned long)hr);
    if (SUCCEEDED(hr))
        printf(" mt=%ld tempo=%.3f next=%ld", (long)tp.mtTime, tp.dblTempo, (long)next);
    printf("\n");
}

static void segment_basics(void)
{
    IDirectMusicSegment8 *seg = create(&CLSID_DirectMusicSegment, &IID_IDirectMusicSegment8, "segment");
    IDirectMusicTrack *tempo, *timesig, *track;
    IDirectMusicSegment *clone = NULL;
    IDirectMusicSegmentState *state = NULL;
    IDirectMusicGraph *graph, *g;
    DMUS_TEMPO_PARAM tp = {0, 77.0};
    IUnknown *unk;
    MUSIC_TIME mt;
    DWORD group;

    if (!seg)
        return;
    dump_segment(seg, "new");
    HR("seg GetLength NULL", IDirectMusicSegment8_GetLength(seg, NULL));
    HR("seg GetRepeats NULL", IDirectMusicSegment8_GetRepeats(seg, NULL));
    HR("seg GetDefaultResolution NULL", IDirectMusicSegment8_GetDefaultResolution(seg, NULL));
    HR("seg GetStartPoint NULL", IDirectMusicSegment8_GetStartPoint(seg, NULL));
    HR("seg GetLoopPoints NULL", IDirectMusicSegment8_GetLoopPoints(seg, NULL, &mt));
    HR("seg GetTrack NULL", IDirectMusicSegment8_GetTrack(seg, &GUID_NULL, -1, 0, NULL));
    HR("seg GetTrackGroup NULL", IDirectMusicSegment8_GetTrackGroup(seg, NULL, NULL));
    HR("seg SetStartPoint 0 (empty)", IDirectMusicSegment8_SetStartPoint(seg, 0));
    HR("seg SetLength", IDirectMusicSegment8_SetLength(seg, 1000));
    HR("seg SetRepeats", IDirectMusicSegment8_SetRepeats(seg, 3));
    HR("seg SetDefaultResolution", IDirectMusicSegment8_SetDefaultResolution(seg, DMUS_SEGF_BEAT));
    HR("seg SetStartPoint 100", IDirectMusicSegment8_SetStartPoint(seg, 100));
    HR("seg SetStartPoint 1000", IDirectMusicSegment8_SetStartPoint(seg, 1000));
    HR("seg SetLoopPoints 200-800", IDirectMusicSegment8_SetLoopPoints(seg, 200, 800));
    HR("seg SetLoopPoints 800-200", IDirectMusicSegment8_SetLoopPoints(seg, 800, 200));
    HR("seg SetLoopPoints 0-1001", IDirectMusicSegment8_SetLoopPoints(seg, 0, 1001));
    HR("seg SetLoopPoints 1000-1000", IDirectMusicSegment8_SetLoopPoints(seg, 1000, 1000));
    dump_segment(seg, "set");
    HR("seg SetLoopPoints 0-0", IDirectMusicSegment8_SetLoopPoints(seg, 0, 0));
    HR("seg SetPChannelsUsed", IDirectMusicSegment8_SetPChannelsUsed(seg, 0, NULL));
    HR("seg SetTrackConfig", IDirectMusicSegment8_SetTrackConfig(seg, &GUID_NULL, 1, 0, 0, 0));
    unk = NULL;
    HR("seg GetAudioPathConfig", IDirectMusicSegment8_GetAudioPathConfig(seg, &unk));
    printf("  config %s\n", unk ? "set" : "null");
    HR("seg Compose", IDirectMusicSegment8_Compose(seg, 0, NULL, NULL, NULL));
    HR("seg add notification", IDirectMusicSegment8_AddNotificationType(seg, &GUID_NOTIFICATION_SEGMENT));
    HR("seg remove notification", IDirectMusicSegment8_RemoveNotificationType(seg, &GUID_NOTIFICATION_SEGMENT));

    g = (IDirectMusicGraph *)(ULONG_PTR)0xdeadbeef;
    HR("seg GetGraph empty", IDirectMusicSegment8_GetGraph(seg, &g));
    printf("  graph %s\n", g == (IDirectMusicGraph *)(ULONG_PTR)0xdeadbeef ? "untouched" : g ? "set" : "null");
    HR("seg GetGraph NULL", IDirectMusicSegment8_GetGraph(seg, NULL));
    if ((graph = create(&CLSID_DirectMusicGraph, &IID_IDirectMusicGraph, "seg graph")))
    {
        HR("seg SetGraph", IDirectMusicSegment8_SetGraph(seg, graph));
        g = NULL;
        HR("seg GetGraph", IDirectMusicSegment8_GetGraph(seg, &g));
        printf("  graph %s\n", g == graph ? "same" : g ? "other" : "null");
        if (g)
            IDirectMusicGraph_Release(g);
    }

    HR("seg InitPlay NULL", IDirectMusicSegment8_InitPlay(seg, NULL, NULL, 0));
    HR("seg InitPlay", IDirectMusicSegment8_InitPlay(seg, &state, NULL, 0));
    if (state)
    {
        IDirectMusicSegment *s2 = (IDirectMusicSegment *)(ULONG_PTR)0xdeadbeef;
        HR("  state GetSegment", IDirectMusicSegmentState_GetSegment(state, &s2));
        printf("  segment %s\n", s2 == (IDirectMusicSegment *)(ULONG_PTR)0xdeadbeef ? "untouched" : s2 ? "set" : "null");
        printf("  state release %lu\n", IDirectMusicSegmentState_Release(state));
    }

    /* The track list. */
    tempo = new_track(&CLSID_DirectMusicTempoTrack, "seg tempo");
    timesig = new_track(&CLSID_DirectMusicTimeSigTrack, "seg timesig");
    if (tempo && timesig)
    {
        HR("seg insert group 0", IDirectMusicSegment8_InsertTrack(seg, tempo, 0));
        HR("seg insert tempo", IDirectMusicSegment8_InsertTrack(seg, tempo, 1));
        HR("seg insert tempo again", IDirectMusicSegment8_InsertTrack(seg, tempo, 2));
        HR("seg insert timesig", IDirectMusicSegment8_InsertTrack(seg, timesig, 6));
        dump_tracks(seg, "list");
        track = NULL;
        HR("seg get tempo by class", IDirectMusicSegment8_GetTrack(seg, &CLSID_DirectMusicTempoTrack, -1, 0, &track));
        printf("  %s\n", track == tempo ? "tempo" : track ? "other" : "null");
        if (track)
            IDirectMusicTrack_Release(track);
        track = NULL;
        HR("seg get tempo by class index 1", IDirectMusicSegment8_GetTrack(seg, &CLSID_DirectMusicTempoTrack, -1, 1, &track));
        HR("seg get group 4", IDirectMusicSegment8_GetTrack(seg, &GUID_NULL, 4, 0, &track));
        printf("  %s\n", track == timesig ? "timesig" : track ? "other" : "null");
        if (track)
            IDirectMusicTrack_Release(track);
        track = NULL;
        HR("seg get group 8", IDirectMusicSegment8_GetTrack(seg, &GUID_NULL, 8, 0, &track));
        HR("seg get bogus class", IDirectMusicSegment8_GetTrack(seg, &guid_bogus, -1, 0, &track));
        group = 0xdead;
        HR("seg group of graph", IDirectMusicSegment8_GetTrackGroup(seg, (IDirectMusicTrack *)graph, &group));
        printf("  group %lx\n", (unsigned long)group);

        seg_tempo(seg, 0, 0);
        HR("seg set tempo all", IDirectMusicSegment8_SetParam(seg, &GUID_TempoParam, -1, DMUS_SEG_ALLTRACKS, 100, &tp));
        tp.dblTempo = 88.0;
        HR("seg set tempo group 1 index 0", IDirectMusicSegment8_SetParam(seg, &GUID_TempoParam, 1, 0, 300, &tp));
        HR("seg set tempo group 1 index 1", IDirectMusicSegment8_SetParam(seg, &GUID_TempoParam, 1, 1, 500, &tp));
        HR("seg set timesig", IDirectMusicSegment8_SetParam(seg, &GUID_EnableTimeSig, -1, 0, 0, &tp));
        HR("seg set unsupported", IDirectMusicSegment8_SetParam(seg, &GUID_BandParam, -1, 0, 0, &tp));
        seg_tempo(seg, 0, 0);
        seg_tempo(seg, 150, 0);
        seg_tempo(seg, 400, DMUS_SEG_ANYTRACK);
        seg_tempo(seg, 400, 1);
        HR("seg get timesig", IDirectMusicSegment8_GetParam(seg, &GUID_TimeSignature, -1, 0, 0, NULL, &tp));
        HR("seg get unsupported", IDirectMusicSegment8_GetParam(seg, &GUID_BandParam, -1, 0, 0, NULL, &tp));
        HR("seg get NULL type", IDirectMusicSegment8_GetParam(seg, NULL, -1, 0, 0, NULL, &tp));
        HR("seg Download NULL", IDirectMusicSegment8_Download(seg, NULL));
        HR("seg Unload NULL", IDirectMusicSegment8_Unload(seg, NULL));

        /* Clone of a segment with tracks is in invalid_calls: every dmime track's Clone is a
         * stub that hands back nothing. */
        HR("seg remove tempo", IDirectMusicSegment8_RemoveTrack(seg, tempo));
        HR("seg remove tempo again", IDirectMusicSegment8_RemoveTrack(seg, tempo));
        HR("seg remove NULL", IDirectMusicSegment8_RemoveTrack(seg, NULL));
        dump_tracks(seg, "after remove");
        HR("seg remove timesig", IDirectMusicSegment8_RemoveTrack(seg, timesig));
    }
    if (tempo)
        printf("seg tempo release %lu\n", IDirectMusicTrack_Release(tempo));
    if (timesig)
        printf("seg timesig release %lu\n", IDirectMusicTrack_Release(timesig));

    HR("seg Clone NULL", IDirectMusicSegment8_Clone(seg, 0, 0, NULL));
    HR("seg Clone", IDirectMusicSegment8_Clone(seg, 0, 500, &clone));
    if (clone)
    {
        IDirectMusicSegment8 *c8 = NULL;
        IDirectMusicSegment_QueryInterface(clone, &IID_IDirectMusicSegment8, (void **)&c8);
        if (c8)
        {
            dump_segment(c8, "clone");
            g = NULL;
            HR("  clone GetGraph", IDirectMusicSegment8_GetGraph(c8, &g));
            printf("  graph %s\n", g == graph ? "same" : g ? "other" : "null");
            if (g)
                IDirectMusicGraph_Release(g);
            IDirectMusicSegment8_Release(c8);
        }
        printf("  clone release %lu\n", IDirectMusicSegment_Release(clone));
    }
    HR("seg SetGraph NULL", IDirectMusicSegment8_SetGraph(seg, NULL));
    printf("segment release %lu\n", IDirectMusicSegment8_Release(seg));
    if (graph)
        printf("seg graph release %lu\n", IDirectMusicGraph_Release(graph));
}

/* A 'DMTK' track form: its header, optional extras, then the track's own data. */
static void track_form(const CLSID *cls, DWORD group, FOURCC ckid, FOURCC fcc, int extras)
{
    DWORD dmtk = open_list(FOURCC_RIFF, DMUS_FOURCC_TRACK_FORM);
    DMUS_IO_TRACK_HEADER th = {*cls, 0, group, ckid, fcc};
    chunk(DMUS_FOURCC_TRACK_CHUNK, &th, sizeof(th));
    if (extras)
    {
        DMUS_IO_TRACK_EXTRAS_HEADER x = {0x30, 5};
        chunk(DMUS_FOURCC_TRACK_EXTRAS_CHUNK, &x, sizeof(x));
    }
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    if (cls == &CLSID_DirectMusicTempoTrack && ckid)
    {
        DMUS_IO_TEMPO_ITEM t[2];
        memset(t, 0, sizeof(t));
        t[0].lTime = 0, t[0].dblTempo = 111.0;
        t[1].lTime = 384, t[1].dblTempo = 55.5;
        array_chunk(ckid, sizeof(t[0]), t, 2);
    }
    else if (cls == &CLSID_DirectMusicTimeSigTrack && fcc)
    {
        DMUS_IO_TIMESIGNATURE_ITEM ts = {0, 3, 4, 2};
        DWORD list = open_list(FOURCC_LIST, fcc);
        array_chunk(DMUS_FOURCC_TIMESIG_CHUNK, sizeof(ts), &ts, 1);
        close_list(list);
    }
    else if (cls == &CLSID_DirectMusicSeqTrack && ckid)
    {
        DWORD seqt = open_chunk(ckid);
        array_chunk(DMUS_FOURCC_SEQ_LIST, sizeof(DMUS_IO_SEQ_ITEM), seq_items, 3);
        close_list(seqt);
    }
    else if (cls == &CLSID_DirectMusicLyricsTrack && fcc)
    {
        DWORD lyrt = open_list(FOURCC_LIST, fcc);
        DWORD lyrl = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENTS_LIST);
        lyric_event(sizeof(DMUS_IO_LYRICSTRACK_EVENTHEADER), L"la", 6);
        close_list(lyrl);
        close_list(lyrt);
    }
    close_list(dmtk);
}

static IDirectMusicSegment8 *load_segment(const char *tag, DWORD size)
{
    IDirectMusicSegment8 *seg = create(&CLSID_DirectMusicSegment, &IID_IDirectMusicSegment8, tag);
    IPersistStream *ps = NULL;
    IStream *s;
    char t[96];

    if (!seg)
        return NULL;
    s = stream_of(riff, size);
    IDirectMusicSegment8_QueryInterface(seg, &IID_IPersistStream, (void **)&ps);
    sprintf(t, "%s load", tag);
    HR(t, IPersistStream_Load(ps, s));
    printf("%s stream at %lu of %lu\n", tag, stream_pos(s), (unsigned long)size);
    IPersistStream_Release(ps);
    IStream_Release(s);
    return seg;
}

static void describe(IUnknown *unk, const char *tag)
{
    IDirectMusicObject *obj = NULL;
    DMUS_OBJECTDESC desc;
    HRESULT hr;

    if (FAILED(IUnknown_QueryInterface(unk, &IID_IDirectMusicObject, (void **)&obj)))
        return;
    memset(&desc, 0, sizeof(desc));
    desc.dwSize = sizeof(desc);
    hr = IDirectMusicObject_GetDescriptor(obj, &desc);
    printf("  %s desc hr=%08lx valid=%lx class=%08lx", tag, (unsigned long)hr,
           (unsigned long)desc.dwValidData, desc.guidClass.Data1);
    if (desc.dwValidData & DMUS_OBJ_OBJECT)
        printf(" object=%08lx", desc.guidObject.Data1);
    if (desc.dwValidData & DMUS_OBJ_NAME)
        printf(" name=%s", w2a(desc.wszName));
    if (desc.dwValidData & DMUS_OBJ_CATEGORY)
        printf(" cat=%s", w2a(desc.wszCategory));
    if (desc.dwValidData & DMUS_OBJ_VERSION)
        printf(" ver=%lx.%lx", (unsigned long)desc.vVersion.dwVersionMS,
               (unsigned long)desc.vVersion.dwVersionLS);
    printf("\n");
    IDirectMusicObject_Release(obj);
}

static void seg_play_track(IDirectMusicSegment8 *seg, const CLSID *cls, MUSIC_TIME end)
{
    IDirectMusicTrack *track = NULL;
    if (IDirectMusicSegment8_GetTrack(seg, cls, -1, 0, &track) == S_OK)
    {
        HR("  play", IDirectMusicTrack_Play(track, NULL, 0, end, 0, 0, &fperf, NULL, 2));
        IDirectMusicTrack_Release(track);
    }
}

static void dmsg_header(DWORD size)
{
    DMUS_IO_SEGMENT_HEADER h;
    memset(&h, 0, sizeof(h));
    h.dwRepeats = 2;
    h.mtLength = 3072;
    h.mtPlayStart = 10;
    h.mtLoopStart = 20;
    h.mtLoopEnd = 3000;
    h.dwResolution = DMUS_SEGF_MEASURE;
    h.rtLength = 123456;
    h.dwFlags = 1;
    h.rtLoopStart = 7;
    h.rtLoopEnd = 8;
    h.rtPlayStart = 9;
    chunk(DMUS_FOURCC_SEGMENT_CHUNK, &h, size);
}

static void segment_loads(void)
{
    IDirectMusicSegment8 *seg;
    IDirectMusicObject *obj;
    DMUS_OBJECTDESC desc;
    DWORD dmsg, trkl, unfo;
    IStream *s;

    /* A full DMSG. */
    riff_len = 0;
    dmsg = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_obj, sizeof(guid_obj));
    {
        DMUS_VERSION v = {0x00050006, 0x00070008};
        chunk(DMUS_FOURCC_VERSION_CHUNK, &v, sizeof(v));
    }
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wchunk(DMUS_FOURCC_UNAM_CHUNK, L"segname");
    close_list(unfo);
    wchunk(DMUS_FOURCC_CATEGORY_CHUNK, L"segcat");
    dmsg_header(sizeof(DMUS_IO_SEGMENT_HEADER));
    trkl = open_list(FOURCC_LIST, DMUS_FOURCC_TRACK_LIST);
    track_form(&CLSID_DirectMusicTempoTrack, 1, DMUS_FOURCC_TEMPO_TRACK, 0, 1);
    track_form(&CLSID_DirectMusicTimeSigTrack, 2, 0, DMUS_FOURCC_TIMESIGTRACK_LIST, 0);
    track_form(&CLSID_DirectMusicSeqTrack, 4, DMUS_FOURCC_SEQ_TRACK, 0, 1);
    track_form(&CLSID_DirectMusicLyricsTrack, 8, 0, DMUS_FOURCC_LYRICSTRACK_LIST, 0);
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    close_list(trkl);
    {
        DWORD r = open_list(FOURCC_RIFF, DMUS_FOURCC_TOOLGRAPH_FORM);
        close_list(r);
    }
    close_list(dmsg);
    if ((seg = load_segment("dmsg", riff_len)))
    {
        dump_segment(seg, "dmsg");
        dump_tracks(seg, "dmsg");
        describe((IUnknown *)seg, "dmsg");
        seg_tempo(seg, 0, 0);
        seg_tempo(seg, 400, 0);
        seg_play_track(seg, &CLSID_DirectMusicSeqTrack, 1000);
        printf("dmsg release %lu\n", IDirectMusicSegment8_Release(seg));
    }
    /* ParseDescriptor on the same bytes, a WAVE and the wrong form. */
    if ((seg = create(&CLSID_DirectMusicSegment, &IID_IDirectMusicSegment8, "parse seg")))
    {
        IDirectMusicSegment8_QueryInterface(seg, &IID_IDirectMusicObject, (void **)&obj);
        s = stream_of(riff, riff_len);
        memset(&desc, 0, sizeof(desc));
        desc.dwSize = sizeof(desc);
        HR("seg parse", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
        printf("  valid=%lx class=%08lx object=%08lx name=%s ver=%lx stream at %lu\n",
               (unsigned long)desc.dwValidData, desc.guidClass.Data1, desc.guidObject.Data1,
               (desc.dwValidData & DMUS_OBJ_NAME) ? w2a(desc.wszName) : "-",
               (unsigned long)desc.vVersion.dwVersionMS, stream_pos(s));
        HR("seg parse NULL desc", IDirectMusicObject_ParseDescriptor(obj, s, NULL));
        HR("seg parse NULL stream", IDirectMusicObject_ParseDescriptor(obj, NULL, &desc));
        IStream_Release(s);
        riff_len = 0;
        dmsg = open_list(FOURCC_RIFF, DMUS_FOURCC_TOOLGRAPH_FORM);
        close_list(dmsg);
        s = stream_of(riff, riff_len);
        HR("seg parse wrong form", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
        printf("  stream at %lu\n", stream_pos(s));
        IStream_Release(s);
        riff_len = 0;
        dmsg = open_list(FOURCC_RIFF, mmioFOURCC('W', 'A', 'V', 'E'));
        {
            DWORD info = open_list(FOURCC_LIST, DMUS_FOURCC_INFO_LIST);
            chunk(mmioFOURCC('I', 'N', 'A', 'M'), "wavname", 8);
            close_list(info);
        }
        close_list(dmsg);
        s = stream_of(riff, riff_len);
        memset(&desc, 0, sizeof(desc));
        desc.dwSize = sizeof(desc);
        HR("seg parse wave", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
        printf("  valid=%lx name=%s\n", (unsigned long)desc.dwValidData,
               (desc.dwValidData & DMUS_OBJ_NAME) ? w2a(desc.wszName) : "-");
        IStream_Release(s);
        IDirectMusicObject_Release(obj);
        printf("parse seg release %lu\n", IDirectMusicSegment8_Release(seg));
    }

    /* The DX7 and DX8 header sizes, the DX9 one without rtPlayStart, and a wrong size. */
    {
        static const DWORD sizes[] = {offsetof(DMUS_IO_SEGMENT_HEADER, rtLength),
                                      offsetof(DMUS_IO_SEGMENT_HEADER, rtLoopStart),
                                      offsetof(DMUS_IO_SEGMENT_HEADER, rtPlayStart), 30};
        unsigned int i;
        char tag[32];
        for (i = 0; i < ARRAY_SIZE(sizes); i++)
        {
            riff_len = 0;
            dmsg = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
            dmsg_header(sizes[i]);
            close_list(dmsg);
            sprintf(tag, "segh %lu", (unsigned long)sizes[i]);
            if ((seg = load_segment(tag, riff_len)))
            {
                dump_segment(seg, tag);
                printf("%s release %lu\n", tag, IDirectMusicSegment8_Release(seg));
            }
        }
    }

    /* Track forms that fail: the tracks before them stay. */
    {
        static const struct
        {
            const char *tag;
            int kind;
        } bad[] = {
            {"trk no header", 0},
            {"trk ckid and fcc", 1},
            {"trk neither", 2},
            {"trk data missing", 3},
            {"trk unknown class", 4},
            {"trk load fails", 5},
        };
        unsigned int i;
        for (i = 0; i < ARRAY_SIZE(bad); i++)
        {
            riff_len = 0;
            dmsg = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
            trkl = open_list(FOURCC_LIST, DMUS_FOURCC_TRACK_LIST);
            track_form(&CLSID_DirectMusicTempoTrack, 1, DMUS_FOURCC_TEMPO_TRACK, 0, 0);
            switch (bad[i].kind)
            {
            case 0:
            {
                DWORD dmtk = open_list(FOURCC_RIFF, DMUS_FOURCC_TRACK_FORM);
                chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
                close_list(dmtk);
                break;
            }
            case 1:
                track_form(&CLSID_DirectMusicTempoTrack, 1, DMUS_FOURCC_TEMPO_TRACK, DMUS_FOURCC_TIMESIGTRACK_LIST, 0);
                break;
            case 2:
                track_form(&CLSID_DirectMusicTempoTrack, 1, 0, 0, 0);
                break;
            case 3:
                track_form(&CLSID_DirectMusicMarkerTrack, 1, mmioFOURCC('n', 'o', 'n', 'e'), 0, 0);
                break;
            case 4:
                track_form(&guid_bogus, 1, mmioFOURCC('j', 'u', 'n', 'k'), 0, 0);
                break;
            case 5:
                track_form(&CLSID_DirectMusicTimeSigTrack, 1, mmioFOURCC('j', 'u', 'n', 'k'), 0, 0);
                break;
            }
            track_form(&CLSID_DirectMusicSeqTrack, 2, DMUS_FOURCC_SEQ_TRACK, 0, 0);
            close_list(trkl);
            close_list(dmsg);
            if ((seg = load_segment(bad[i].tag, riff_len)))
            {
                dump_tracks(seg, bad[i].tag);
                printf("%s release %lu\n", bad[i].tag, IDirectMusicSegment8_Release(seg));
            }
        }
    }

    /* Not a segment at all; an empty stream; a DMSG holding only its descriptor. */
    riff_len = 0;
    dmsg = open_list(FOURCC_RIFF, DMUS_FOURCC_TOOLGRAPH_FORM);
    close_list(dmsg);
    if ((seg = load_segment("seg wrong form", riff_len)))
        printf("seg wrong form release %lu\n", IDirectMusicSegment8_Release(seg));
    if ((seg = load_segment("seg empty", 0)))
        printf("seg empty release %lu\n", IDirectMusicSegment8_Release(seg));
    riff_len = 0;
    dmsg = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
    unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
    wchunk(DMUS_FOURCC_UNAM_CHUNK, L"bare");
    close_list(unfo);
    close_list(dmsg);
    if ((seg = load_segment("seg bare", riff_len)))
    {
        dump_segment(seg, "bare");
        describe((IUnknown *)seg, "bare");
        printf("seg bare release %lu\n", IDirectMusicSegment8_Release(seg));
    }

    /* A RIFF WAVE: one wave track, length 1. */
    riff_len = 0;
    dmsg = open_list(FOURCC_RIFF, mmioFOURCC('W', 'A', 'V', 'E'));
    {
        PCMWAVEFORMAT fmt = {{WAVE_FORMAT_PCM, 1, 8000, 16000, 2}, 16};
        BYTE data[64] = {0};
        chunk(mmioFOURCC('f', 'm', 't', ' '), &fmt, sizeof(fmt));
        chunk(mmioFOURCC('d', 'a', 't', 'a'), data, sizeof(data));
    }
    close_list(dmsg);
    if ((seg = load_segment("seg wave", riff_len)))
    {
        IDirectMusicSegmentState *state = create(&CLSID_DirectMusicSegmentState,
                                                 &IID_IDirectMusicSegmentState, "seg wave state");
        IDirectMusicTrack *track = NULL;
        dump_segment(seg, "wave");
        dump_tracks(seg, "wave");
        if (state && IDirectMusicSegment8_GetTrack(seg, &GUID_NULL, -1, 0, &track) == S_OK)
        {
            wave_play(track, state, DMUS_TRACKF_START);
            HR("  set unload from audio path", IDirectMusicTrack_SetParam(track, &GUID_UnloadFromAudioPath, 0, NULL));
            IDirectMusicTrack_Release(track);
        }
        if (state)
            IDirectMusicSegmentState_Release(state);
        printf("seg wave release %lu\n", IDirectMusicSegment8_Release(seg));
    }
}

/* ---- Standard MIDI files ---- */

static const BYTE midi_track1[] = {
    0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20, /* tempo 500000 */
    0x00, 0xc0, 0x05,                         /* program change */
    0x00, 0x90, 0x3c, 0x64,                   /* note on */
    0x30, 0x80, 0x3c, 0x00,                   /* note off, +48 */
    0x00, 0xb0, 0x07, 0x64,                   /* control change */
    0x00, 0xe0, 0x00, 0x40,                   /* pitch bend */
    0x00, 0xd1, 0x30,                         /* channel pressure */
    0x18, 0x91, 0x3e, 0x50,                   /* note on ch1, +24 */
    0x00, 0x3e, 0x60,                         /* running status: on again */
    0x18, 0x3e, 0x00,                         /* velocity 0: off, +24 */
    0x00, 0xf0, 0x02, 0x7e, 0xf7,             /* sysex */
    0x00, 0xff, 0x01, 0x03, 'a', 'b', 'c',    /* text */
    0x83, 0x00, 0xff, 0x51, 0x03, 0x0f, 0x42, 0x40, /* tempo 1000000, +384 */
    0x00, 0x92, 0x40, 0x70,                   /* note on, never off */
    0x00, 0xff, 0x2f, 0x00,                   /* end of track */
};
static const BYTE midi_track2[] = {
    0x00, 0x93, 0x41, 0x70,
    0x60, 0x83, 0x41, 0x00,
    0x00, 0xff, 0x2f, 0x00,
};

static void midi_put_track(const BYTE *events, DWORD size, DWORD claimed)
{
    DWORD be = ((claimed & 0xff) << 24) | ((claimed & 0xff00) << 8) | ((claimed >> 8) & 0xff00) | (claimed >> 24);
    put("MTrk", 4);
    put(&be, 4);
    put(events, size);
}

static void midi_header(WORD format, WORD tracks, WORD division)
{
    BYTE h[14] = {'M', 'T', 'h', 'd', 0, 0, 0, 6};
    h[8] = format >> 8, h[9] = format & 0xff;
    h[10] = tracks >> 8, h[11] = tracks & 0xff;
    h[12] = division >> 8, h[13] = division & 0xff;
    put(h, sizeof(h));
}

static void midi_case(const char *tag)
{
    IDirectMusicSegment8 *seg = load_segment(tag, riff_len);
    if (!seg)
        return;
    dump_segment(seg, tag);
    dump_tracks(seg, tag);
    seg_tempo(seg, 0, 0);
    seg_tempo(seg, 1000, 0);
    seg_tempo(seg, 5000, 0);
    seg_play_track(seg, &CLSID_DirectMusicSeqTrack, 100000);
    printf("%s release %lu\n", tag, IDirectMusicSegment8_Release(seg));
}

static void midi_loads(void)
{
    riff_len = 0;
    midi_header(1, 2, 96);
    midi_put_track(midi_track1, sizeof(midi_track1), sizeof(midi_track1));
    midi_put_track(midi_track2, sizeof(midi_track2), sizeof(midi_track2));
    midi_case("midi");

    /* Division 480, one track, its length claiming more than there is. */
    riff_len = 0;
    midi_header(0, 1, 480);
    midi_put_track(midi_track2, sizeof(midi_track2), sizeof(midi_track2) + 40);
    midi_case("midi long track");

    /* A track list that stops at something that is not MTrk. */
    riff_len = 0;
    midi_header(1, 2, 96);
    midi_put_track(midi_track2, sizeof(midi_track2), sizeof(midi_track2));
    put("XTrk\0\0\0\0", 8);
    midi_case("midi foreign chunk");

    /* SMPTE division; a header with no tracks. */
    riff_len = 0;
    midi_header(0, 1, 0xe728);
    midi_put_track(midi_track2, sizeof(midi_track2), sizeof(midi_track2));
    midi_case("midi smpte");
    riff_len = 0;
    midi_header(0, 0, 96);
    midi_case("midi no tracks");
    /* A set-tempo event of the wrong length. */
    {
        static const BYTE bad_tempo[] = {0x00, 0xff, 0x51, 0x02, 0x07, 0xa1, 0x00, 0xff, 0x2f, 0x00};
        riff_len = 0;
        midi_header(0, 1, 96);
        midi_put_track(bad_tempo, sizeof(bad_tempo), sizeof(bad_tempo));
        midi_case("midi bad tempo");
    }
}

/* ---- audio path config ---- */

static void port_config(DWORD pch_count, DWORD buffer_count, const GUID *buffers, DWORD params_size)
{
    DWORD pcfl = open_list(FOURCC_LIST, DMUS_FOURCC_PORTCONFIG_LIST), pchl, dbfl, at;
    DMUS_IO_PORTCONFIG_HEADER h;
    memset(&h, 0, sizeof(h));
    h.dwPChannelCount = 32;
    DMUS_PORTPARAMS8 p;
    DMUS_IO_PCHANNELTOBUFFER_HEADER b = {0, pch_count, buffer_count, 0};

    chunk(DMUS_FOURCC_PORTCONFIG_ITEM, &h, sizeof(h));
    memset(&p, 0, sizeof(p));
    p.dwSize = sizeof(p);
    p.dwValidParams = DMUS_PORTPARAMS_VOICES | DMUS_PORTPARAMS_CHANNELGROUPS | DMUS_PORTPARAMS_SAMPLERATE;
    p.dwVoices = 32, p.dwChannelGroups = 2, p.dwSampleRate = 22050;
    chunk(DMUS_FOURCC_PORTPARAMS_ITEM, &p, params_size);
    pchl = open_list(FOURCC_LIST, DMUS_FOURCC_PCHANNELS_LIST);
    at = open_chunk(DMUS_FOURCC_PCHANNELS_ITEM);
    put(&b, sizeof(b));
    /* At most the two GUIDs given: a count of 3 then disagrees with the chunk size. */
    put(buffers, (buffer_count < 2 ? buffer_count : 2) * sizeof(GUID));
    close_list(at);
    {
        DWORD unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
        close_list(unfo);
    }
    chunk(mmioFOURCC('p', 'b', 'g', 'd'), "xxxx", 4);
    close_list(pchl);
    dbfl = open_list(FOURCC_LIST, DMUS_FOURCC_DSBUFFER_LIST);
    close_list(dbfl);
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    close_list(pcfl);
}

static void load_config(const char *tag, DWORD size)
{
    IUnknown *cfg = create(&CLSID_DirectMusicAudioPathConfig, &IID_IUnknown, tag);
    IPersistStream *ps = NULL;
    IStream *s;
    char t[96];

    if (!cfg)
        return;
    s = stream_of(riff, size);
    IUnknown_QueryInterface(cfg, &IID_IPersistStream, (void **)&ps);
    sprintf(t, "%s load", tag);
    HR(t, IPersistStream_Load(ps, s));
    printf("%s stream at %lu of %lu\n", tag, stream_pos(s), (unsigned long)size);
    describe(cfg, tag);
    IPersistStream_Release(ps);
    IStream_Release(s);
    printf("%s release %lu\n", tag, IUnknown_Release(cfg));
}

static void audiopath_config(void)
{
    GUID bufs[2] = {GUID_Buffer_Stereo, GUID_Buffer_Reverb};
    IDirectMusicObject *obj = NULL;
    IUnknown *cfg;
    DMUS_OBJECTDESC desc;
    DWORD dmap, pcsl;
    IStream *s;

    riff_len = 0;
    dmap = open_list(FOURCC_RIFF, DMUS_FOURCC_AUDIOPATH_FORM);
    chunk(DMUS_FOURCC_GUID_CHUNK, &guid_obj, sizeof(guid_obj));
    {
        DMUS_VERSION v = {1, 2};
        chunk(DMUS_FOURCC_VERSION_CHUNK, &v, sizeof(v));
        DWORD unfo = open_list(FOURCC_LIST, DMUS_FOURCC_UNFO_LIST);
        wchunk(DMUS_FOURCC_UNAM_CHUNK, L"path");
        close_list(unfo);
    }
    pcsl = open_list(FOURCC_LIST, DMUS_FOURCC_PORTCONFIGS_LIST);
    port_config(16, 2, bufs, sizeof(DMUS_PORTPARAMS8));
    port_config(16, 1, bufs, sizeof(DMUS_PORTPARAMS8));
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    close_list(pcsl);
    {
        DWORD l = open_list(FOURCC_LIST, DMUS_FOURCC_DSBUFFER_LIST);
        close_list(l);
        l = open_list(FOURCC_LIST, mmioFOURCC('p', 'a', 'p', 'd'));
        close_list(l);
    }
    chunk(mmioFOURCC('j', 'u', 'n', 'k'), "junk", 4);
    close_list(dmap);
    load_config("config", riff_len);

    if ((cfg = create(&CLSID_DirectMusicAudioPathConfig, &IID_IUnknown, "config parse")))
    {
        IUnknown_QueryInterface(cfg, &IID_IDirectMusicObject, (void **)&obj);
        s = stream_of(riff, riff_len);
        memset(&desc, 0, sizeof(desc));
        desc.dwSize = sizeof(desc);
        HR("config parse", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
        printf("  valid=%lx class=%08lx name=%s stream at %lu\n", (unsigned long)desc.dwValidData,
               desc.guidClass.Data1, (desc.dwValidData & DMUS_OBJ_NAME) ? w2a(desc.wszName) : "-",
               stream_pos(s));
        desc.dwSize = 4;
        HR("config parse bad size", IDirectMusicObject_ParseDescriptor(obj, s, &desc));
        HR("config parse NULL stream", IDirectMusicObject_ParseDescriptor(obj, NULL, &desc));
        IStream_Release(s);
        IDirectMusicObject_Release(obj);
        printf("config parse release %lu\n", IUnknown_Release(cfg));
    }

    /* A buffer count that does not match the GUIDs; a short port config header; a short
     * params chunk; the wrong form; empty. */
    riff_len = 0;
    dmap = open_list(FOURCC_RIFF, DMUS_FOURCC_AUDIOPATH_FORM);
    pcsl = open_list(FOURCC_LIST, DMUS_FOURCC_PORTCONFIGS_LIST);
    port_config(16, 3, bufs, sizeof(DMUS_PORTPARAMS8));
    close_list(pcsl);
    close_list(dmap);
    load_config("config bad count", riff_len);
    riff_len = 0;
    dmap = open_list(FOURCC_RIFF, DMUS_FOURCC_AUDIOPATH_FORM);
    pcsl = open_list(FOURCC_LIST, DMUS_FOURCC_PORTCONFIGS_LIST);
    port_config(16, 2, bufs, 12);
    close_list(pcsl);
    close_list(dmap);
    load_config("config short params", riff_len);
    riff_len = 0;
    dmap = open_list(FOURCC_RIFF, DMUS_FOURCC_SEGMENT_FORM);
    close_list(dmap);
    load_config("config wrong form", riff_len);
    load_config("config empty", 0);
}

/* ---- segment state ---- */

static void segment_state(void)
{
    IDirectMusicSegmentState8 *state = create(&CLSID_DirectMusicSegmentState,
                                              &IID_IDirectMusicSegmentState8, "segstate");
    IDirectMusicSegment *seg;
    IDirectMusicGraph *graph = NULL;
    IDirectMusicTool *tool;
    MUSIC_TIME mt;
    DWORD d;

    if (!state)
        return;
    HR("segstate qi NULL", IDirectMusicSegmentState8_QueryInterface(state, &IID_IUnknown, NULL));
    d = 77;
    HR("segstate GetRepeats", IDirectMusicSegmentState8_GetRepeats(state, &d));
    printf("  %lu\n", (unsigned long)d);
    seg = (IDirectMusicSegment *)(ULONG_PTR)0xdeadbeef;
    HR("segstate GetSegment", IDirectMusicSegmentState8_GetSegment(state, &seg));
    printf("  %s\n", seg == (IDirectMusicSegment *)(ULONG_PTR)0xdeadbeef ? "untouched" : seg ? "set" : "null");
    mt = 77;
    HR("segstate GetStartTime", IDirectMusicSegmentState8_GetStartTime(state, &mt));
    printf("  %ld\n", (long)mt);
    mt = 77;
    HR("segstate GetSeek", IDirectMusicSegmentState8_GetSeek(state, &mt));
    printf("  %ld\n", (long)mt);
    mt = 77;
    HR("segstate GetStartPoint", IDirectMusicSegmentState8_GetStartPoint(state, &mt));
    printf("  %ld\n", (long)mt);
    HR("segstate SetTrackConfig", IDirectMusicSegmentState8_SetTrackConfig(state, &GUID_NULL, 1, 0, 0, 0));
    HR("segstate GetObjectInPath", IDirectMusicSegmentState8_GetObjectInPath(state, 0, DMUS_PATH_SEGMENT, 0,
                                                                            &GUID_NULL, 0, &IID_IUnknown, NULL));
    HR("segstate qi graph", IDirectMusicSegmentState8_QueryInterface(state, &IID_IDirectMusicGraph, (void **)&graph));
    if (graph)
    {
        HR("  graph stamp NULL", IDirectMusicGraph_StampPMsg(graph, NULL));
        HR("  graph insert", IDirectMusicGraph_InsertTool(graph, &tools[0].IDirectMusicTool_iface, NULL, 0, 0));
        HR("  graph get", IDirectMusicGraph_GetTool(graph, 0, &tool));
        HR("  graph remove", IDirectMusicGraph_RemoveTool(graph, &tools[0].IDirectMusicTool_iface));
        printf("  graph release %lu\n", IDirectMusicGraph_Release(graph));
    }
    printf("segstate release %lu\n", IDirectMusicSegmentState8_Release(state));
}

/* ---- performance, without Init ---- */

static DMUS_PMSG *alloc_msg(IDirectMusicPerformance8 *perf, ULONG size, DWORD type, DWORD flags)
{
    DMUS_PMSG *msg = NULL;
    if (FAILED(IDirectMusicPerformance8_AllocPMsg(perf, size, &msg)))
        return NULL;
    msg->dwType = type;
    msg->dwFlags = flags;
    msg->mtTime = 100;
    return msg;
}

static void process(IDirectMusicPerformance8 *perf, IDirectMusicTool *tool, DMUS_PMSG *msg, const char *tag)
{
    HRESULT hr;
    if (!msg)
        return;
    hr = IDirectMusicTool_ProcessPMsg(tool, (IDirectMusicPerformance *)perf, msg);
    printf("  process %s hr=%08lx mt=%ld flags=%lx\n", tag, (unsigned long)hr, (long)msg->mtTime,
           (unsigned long)msg->dwFlags);
    if (hr != S_OK)
        HR("  free", IDirectMusicPerformance8_FreePMsg(perf, msg));
}

static void performance(void)
{
    IDirectMusicPerformance8 *perf = create(&CLSID_DirectMusicPerformance, &IID_IDirectMusicPerformance8, "perf");
    IDirectMusicGraph *pgraph = NULL, *graph, *g;
    IDirectMusicTool *tool = NULL;
    IDirectMusicSegment8 *seg;
    IDirectMusicSegmentState *state;
    IDirectMusicAudioPath *path;
    IDirectMusicPort *port;
    DMUS_NOTIFICATION_PMSG *notif;
    DMUS_PMSG *msg, *clone;
    REFERENCE_TIME rt;
    MUSIC_TIME mt;
    DWORD d, group, chan;
    BYTE gbuf[8];
    BOOL autodl = TRUE;
    char groove = 5;
    float mtempo = 1.5f;
    long mvol = -300;
    IUnknown *cfg;

    if (!perf)
        return;
    d = 0;
    HR("perf GetPrepareTime", IDirectMusicPerformance8_GetPrepareTime(perf, &d));
    printf("  %lu\n", (unsigned long)d);
    HR("perf SetPrepareTime", IDirectMusicPerformance8_SetPrepareTime(perf, 333));
    HR("perf GetPrepareTime", IDirectMusicPerformance8_GetPrepareTime(perf, &d));
    printf("  %lu\n", (unsigned long)d);
    HR("perf GetPrepareTime NULL", IDirectMusicPerformance8_GetPrepareTime(perf, NULL));
    HR("perf GetBumperLength", IDirectMusicPerformance8_GetBumperLength(perf, &d));
    printf("  %lu\n", (unsigned long)d);
    HR("perf SetBumperLength", IDirectMusicPerformance8_SetBumperLength(perf, 44));
    HR("perf GetBumperLength", IDirectMusicPerformance8_GetBumperLength(perf, &d));
    printf("  %lu\n", (unsigned long)d);
    HR("perf GetBumperLength NULL", IDirectMusicPerformance8_GetBumperLength(perf, NULL));

    /* Messages. */
    HR("perf AllocPMsg NULL", IDirectMusicPerformance8_AllocPMsg(perf, sizeof(DMUS_PMSG), NULL));
    msg = (DMUS_PMSG *)(ULONG_PTR)0xdeadbeef;
    HR("perf AllocPMsg small", IDirectMusicPerformance8_AllocPMsg(perf, sizeof(DMUS_PMSG) - 1, &msg));
    msg = NULL;
    HR("perf AllocPMsg", IDirectMusicPerformance8_AllocPMsg(perf, sizeof(DMUS_NOTE_PMSG), &msg));
    if (msg)
    {
        printf("  size=%lu type=%lu flags=%lx\n", (unsigned long)msg->dwSize, (unsigned long)msg->dwType,
               (unsigned long)msg->dwFlags);
        msg->dwType = DMUS_PMSGT_NOTE;
        msg->mtTime = 55;
        HR("perf SendPMsg", IDirectMusicPerformance8_SendPMsg(perf, msg));
        clone = NULL;
        HR("perf ClonePMsg", IDirectMusicPerformance8_ClonePMsg(perf, msg, &clone));
        if (clone)
        {
            printf("  clone size=%lu type=%lu mt=%ld\n", (unsigned long)clone->dwSize,
                   (unsigned long)clone->dwType, (long)clone->mtTime);
            HR("perf FreePMsg clone", IDirectMusicPerformance8_FreePMsg(perf, clone));
        }
        HR("perf ClonePMsg NULL", IDirectMusicPerformance8_ClonePMsg(perf, msg, NULL));
        HR("perf FreePMsg", IDirectMusicPerformance8_FreePMsg(perf, msg));
    }
    HR("perf FreePMsg NULL", IDirectMusicPerformance8_FreePMsg(perf, NULL));
    HR("perf SendPMsg NULL", IDirectMusicPerformance8_SendPMsg(perf, NULL));
    HR("perf ClonePMsg NULL msg", IDirectMusicPerformance8_ClonePMsg(perf, NULL, &clone));

    /* Times: there is no master clock. */
    rt = 77;
    HR("perf MusicToReferenceTime", IDirectMusicPerformance8_MusicToReferenceTime(perf, 100, &rt));
    printf("  %ld\n", (long)rt);
    HR("perf MusicToReferenceTime NULL", IDirectMusicPerformance8_MusicToReferenceTime(perf, 100, NULL));
    mt = 77;
    HR("perf ReferenceToMusicTime", IDirectMusicPerformance8_ReferenceToMusicTime(perf, 100, &mt));
    printf("  %ld\n", (long)mt);
    HR("perf ReferenceToMusicTime NULL", IDirectMusicPerformance8_ReferenceToMusicTime(perf, 100, NULL));
    HR("perf GetTime", IDirectMusicPerformance8_GetTime(perf, &rt, &mt));
    rt = 77;
    HR("perf GetLatencyTime", IDirectMusicPerformance8_GetLatencyTime(perf, &rt));
    printf("  %ld\n", (long)rt);
    HR("perf GetQueueTime", IDirectMusicPerformance8_GetQueueTime(perf, &rt));
    HR("perf AdjustTime", IDirectMusicPerformance8_AdjustTime(perf, 10));
    HR("perf GetResolvedTime", IDirectMusicPerformance8_GetResolvedTime(perf, 0, &rt, 0));
    HR("perf IsPlaying", IDirectMusicPerformance8_IsPlaying(perf, NULL, NULL));
    state = (IDirectMusicSegmentState *)(ULONG_PTR)0xdeadbeef;
    HR("perf GetSegmentState", IDirectMusicPerformance8_GetSegmentState(perf, &state, 0));
    printf("  %s\n", state == (IDirectMusicSegmentState *)(ULONG_PTR)0xdeadbeef ? "untouched" : state ? "set" : "null");
    HR("perf GetSegmentState NULL", IDirectMusicPerformance8_GetSegmentState(perf, NULL, 0));
    HR("perf MIDIToMusic", IDirectMusicPerformance8_MIDIToMusic(perf, 60, NULL, 0, 0, NULL));
    HR("perf MusicToMIDI", IDirectMusicPerformance8_MusicToMIDI(perf, 60, NULL, 0, 0, NULL));
    HR("perf TimeToRhythm", IDirectMusicPerformance8_TimeToRhythm(perf, 0, NULL, NULL, NULL, NULL, NULL));
    HR("perf RhythmToTime", IDirectMusicPerformance8_RhythmToTime(perf, 0, 0, 0, 0, NULL, NULL));
    HR("perf Invalidate", IDirectMusicPerformance8_Invalidate(perf, 0, 0));
    mt = 77;
    HR("perf GetParam", IDirectMusicPerformance8_GetParam(perf, &GUID_TempoParam, -1, 0, 0, &mt, gbuf));
    printf("  next %ld\n", (long)mt);
    HR("perf SetParam", IDirectMusicPerformance8_SetParam(perf, &GUID_TempoParam, -1, 0, 0, NULL));
    HR("perf GetParamEx", IDirectMusicPerformance8_GetParamEx(perf, &GUID_TempoParam, 0, -1, 0, 0, NULL, NULL));

    /* Global params, each its own size. */
    HR("perf set autodownload", IDirectMusicPerformance8_SetGlobalParam(perf, &GUID_PerfAutoDownload, &autodl, sizeof(autodl)));
    HR("perf set groove", IDirectMusicPerformance8_SetGlobalParam(perf, &GUID_PerfMasterGrooveLevel, &groove, sizeof(groove)));
    HR("perf set tempo", IDirectMusicPerformance8_SetGlobalParam(perf, &GUID_PerfMasterTempo, &mtempo, sizeof(mtempo)));
    HR("perf set volume", IDirectMusicPerformance8_SetGlobalParam(perf, &GUID_PerfMasterVolume, &mvol, sizeof(mvol)));
    HR("perf set bogus", IDirectMusicPerformance8_SetGlobalParam(perf, &guid_bogus, &mvol, sizeof(mvol)));
    {
        static const struct
        {
            const GUID *guid;
            const char *name;
        } g[] = {
            {&GUID_PerfAutoDownload, "autodownload"},
            {&GUID_PerfMasterGrooveLevel, "groove"},
            {&GUID_PerfMasterTempo, "tempo"},
            {&GUID_PerfMasterVolume, "volume"},
            {&guid_bogus, "bogus"},
        };
        unsigned int i;
        char tag[64];
        for (i = 0; i < ARRAY_SIZE(g); i++)
        {
            memset(gbuf, 0xcc, sizeof(gbuf));
            sprintf(tag, "perf get %s", g[i].name);
            HR(tag, IDirectMusicPerformance8_GetGlobalParam(perf, g[i].guid, gbuf, 4));
            dx_words("  value", gbuf, 8);
        }
    }

    /* Its graph: no tool graph yet. */
    g = (IDirectMusicGraph *)(ULONG_PTR)0xdeadbeef;
    HR("perf GetGraph", IDirectMusicPerformance8_GetGraph(perf, &g));
    printf("  %s\n", g == (IDirectMusicGraph *)(ULONG_PTR)0xdeadbeef ? "untouched" : g ? "set" : "null");
    HR("perf GetGraph NULL", IDirectMusicPerformance8_GetGraph(perf, NULL));
    IDirectMusicPerformance8_QueryInterface(perf, &IID_IDirectMusicGraph, (void **)&pgraph);
    IDirectMusicPerformance8_QueryInterface(perf, &IID_IDirectMusicTool, (void **)&tool);
    perf_tool = tool;
    if (pgraph && tool)
    {
        DMUS_PMSG m;
        memset(&m, 0, sizeof(m));
        m.dwSize = sizeof(m);
        m.dwFlags = DMUS_PMSGF_TOOL_IMMEDIATE | DMUS_PMSGF_MUSICTIME;
        HR("perf graph stamp NULL", IDirectMusicGraph_StampPMsg(pgraph, NULL));
        stamp(pgraph, &m, "perf graph stamp");
        HR("perf graph insert", IDirectMusicGraph_InsertTool(pgraph, &tools[0].IDirectMusicTool_iface, NULL, 0, 0));
        HR("perf graph get", IDirectMusicGraph_GetTool(pgraph, 0, &tool));
        HR("perf graph remove", IDirectMusicGraph_RemoveTool(pgraph, &tools[0].IDirectMusicTool_iface));
        if ((graph = create(&CLSID_DirectMusicGraph, &IID_IDirectMusicGraph, "perf tool graph")))
        {
            HR("  insert A", IDirectMusicGraph_InsertTool(graph, &tools[0].IDirectMusicTool_iface, NULL, 0, 0));
            HR("perf SetGraph", IDirectMusicPerformance8_SetGraph(perf, graph));
            g = NULL;
            HR("perf GetGraph", IDirectMusicPerformance8_GetGraph(perf, &g));
            printf("  %s\n", g == graph ? "same" : g ? "other" : "null");
            if (g)
                IDirectMusicGraph_Release(g);
            if (m.pTool)
                IDirectMusicTool_Release(m.pTool);
            m.pTool = NULL;
            stamp(pgraph, &m, "perf graph stamp (tool graph)");
            stamp(pgraph, &m, "perf graph stamp again");
            stamp(pgraph, &m, "perf graph stamp third");
            if (m.pTool)
                IDirectMusicTool_Release(m.pTool);
            if (m.pGraph)
                IDirectMusicGraph_Release(m.pGraph);
            HR("perf SetGraph NULL", IDirectMusicPerformance8_SetGraph(perf, NULL));
            printf("  tool graph release %lu\n", IDirectMusicGraph_Release(graph));
        }
        else if (m.pTool)
            IDirectMusicTool_Release(m.pTool);

        /* Its output tool. */
        HR("perf tool Init", IDirectMusicTool_Init(tool, NULL));
        d = 0;
        HR("perf tool GetMsgDeliveryType", IDirectMusicTool_GetMsgDeliveryType(tool, &d));
        printf("  %lx\n", (unsigned long)d);
        d = 7;
        HR("perf tool GetMediaTypeArraySize", IDirectMusicTool_GetMediaTypeArraySize(tool, &d));
        printf("  %lu\n", (unsigned long)d);
        HR("perf tool GetMediaTypes", IDirectMusicTool_GetMediaTypes(tool, NULL, 0));
        HR("perf tool Flush", IDirectMusicTool_Flush(tool, NULL, NULL, 0));
        process(perf, tool, alloc_msg(perf, sizeof(DMUS_MIDI_PMSG), DMUS_PMSGT_MIDI, DMUS_PMSGF_MUSICTIME), "midi");
        if ((msg = alloc_msg(perf, sizeof(DMUS_NOTE_PMSG), DMUS_PMSGT_NOTE, DMUS_PMSGF_MUSICTIME)))
        {
            ((DMUS_NOTE_PMSG *)msg)->nOffset = 7;
            process(perf, tool, msg, "note off");
        }
        if ((msg = alloc_msg(perf, sizeof(DMUS_NOTE_PMSG), DMUS_PMSGT_NOTE, DMUS_PMSGF_MUSICTIME)))
        {
            ((DMUS_NOTE_PMSG *)msg)->nOffset = 7;
            ((DMUS_NOTE_PMSG *)msg)->bFlags = DMUS_NOTEF_NOTEON;
            ((DMUS_NOTE_PMSG *)msg)->mtDuration = 20;
            process(perf, tool, msg, "note on");
        }
        if ((msg = alloc_msg(perf, sizeof(DMUS_CURVE_PMSG), DMUS_PMSGT_CURVE, DMUS_PMSGF_MUSICTIME)))
        {
            ((DMUS_CURVE_PMSG *)msg)->nOffset = 3;
            ((DMUS_CURVE_PMSG *)msg)->bType = DMUS_CURVET_CCCURVE;
            process(perf, tool, msg, "curve cc");
        }
        if ((msg = alloc_msg(perf, sizeof(DMUS_CURVE_PMSG), DMUS_PMSGT_CURVE, DMUS_PMSGF_MUSICTIME)))
        {
            ((DMUS_CURVE_PMSG *)msg)->bType = DMUS_CURVET_PBCURVE;
            process(perf, tool, msg, "curve pb");
        }
        process(perf, tool, alloc_msg(perf, sizeof(DMUS_PATCH_PMSG), DMUS_PMSGT_PATCH, DMUS_PMSGF_MUSICTIME), "patch");
        process(perf, tool, alloc_msg(perf, sizeof(DMUS_PMSG), DMUS_PMSGT_USER, DMUS_PMSGF_MUSICTIME), "user");

        /* Notifications. */
        if ((msg = alloc_msg(perf, sizeof(DMUS_NOTIFICATION_PMSG), DMUS_PMSGT_NOTIFICATION, DMUS_PMSGF_TOOL_ATTIME)))
        {
            ((DMUS_NOTIFICATION_PMSG *)msg)->guidNotificationType = GUID_NOTIFICATION_PERFORMANCE;
            process(perf, tool, msg, "notification disabled");
        }
        HR("perf add notification performance", IDirectMusicPerformance8_AddNotificationType(perf, &GUID_NOTIFICATION_PERFORMANCE));
        HR("perf add notification performance again", IDirectMusicPerformance8_AddNotificationType(perf, &GUID_NOTIFICATION_PERFORMANCE));
        HR("perf add notification segment", IDirectMusicPerformance8_AddNotificationType(perf, &GUID_NOTIFICATION_SEGMENT));
        HR("perf add notification bogus", IDirectMusicPerformance8_AddNotificationType(perf, &guid_bogus));
        HR("perf SetNotificationHandle", IDirectMusicPerformance8_SetNotificationHandle(perf, NULL, 0));
        notif = (DMUS_NOTIFICATION_PMSG *)(ULONG_PTR)0xdeadbeef;
        HR("perf GetNotificationPMsg empty", IDirectMusicPerformance8_GetNotificationPMsg(perf, &notif));
        printf("  %s\n", notif == (DMUS_NOTIFICATION_PMSG *)(ULONG_PTR)0xdeadbeef ? "untouched" : notif ? "set" : "null");
        HR("perf GetNotificationPMsg NULL", IDirectMusicPerformance8_GetNotificationPMsg(perf, NULL));
        if ((msg = alloc_msg(perf, sizeof(DMUS_NOTIFICATION_PMSG), DMUS_PMSGT_NOTIFICATION, DMUS_PMSGF_TOOL_IMMEDIATE)))
        {
            ((DMUS_NOTIFICATION_PMSG *)msg)->guidNotificationType = GUID_NOTIFICATION_PERFORMANCE;
            process(perf, tool, msg, "notification immediate");
        }
        if ((msg = alloc_msg(perf, sizeof(DMUS_NOTIFICATION_PMSG), DMUS_PMSGT_NOTIFICATION, DMUS_PMSGF_TOOL_ATTIME)))
        {
            ((DMUS_NOTIFICATION_PMSG *)msg)->guidNotificationType = GUID_NOTIFICATION_SEGMENT;
            ((DMUS_NOTIFICATION_PMSG *)msg)->dwNotificationOption = DMUS_NOTIFICATION_SEGSTART;
            process(perf, tool, msg, "notification queued");
            notif = NULL;
            HR("perf GetNotificationPMsg", IDirectMusicPerformance8_GetNotificationPMsg(perf, &notif));
            printf("  %s option=%lu\n", notif == (DMUS_NOTIFICATION_PMSG *)msg ? "same" : notif ? "other" : "null",
                   notif ? (unsigned long)notif->dwNotificationOption : 0ul);
            if (notif)
                HR("  free", IDirectMusicPerformance8_FreePMsg(perf, (DMUS_PMSG *)notif));
        }
        HR("perf remove notification performance", IDirectMusicPerformance8_RemoveNotificationType(perf, &GUID_NOTIFICATION_PERFORMANCE));
        HR("perf remove notification performance again", IDirectMusicPerformance8_RemoveNotificationType(perf, &GUID_NOTIFICATION_PERFORMANCE));
        HR("perf remove notification bogus", IDirectMusicPerformance8_RemoveNotificationType(perf, &guid_bogus));
    }

    /* PChannels against a fake port. */
    HR("perf AddPort NULL", IDirectMusicPerformance8_AddPort(perf, NULL));
    HR("perf AssignPChannelBlock NULL port", IDirectMusicPerformance8_AssignPChannelBlock(perf, 0, NULL, 1));
    HR("perf AssignPChannelBlock huge", IDirectMusicPerformance8_AssignPChannelBlock(perf, MAXDWORD / 16 + 1, &fport, 1));
    HR("perf AssignPChannelBlock", IDirectMusicPerformance8_AssignPChannelBlock(perf, 0, &fport, 1));
    printf("  port ref=%ld\n", fport_ref);
    HR("perf AssignPChannel NULL port", IDirectMusicPerformance8_AssignPChannel(perf, 20, NULL, 2, 3));
    HR("perf AssignPChannel", IDirectMusicPerformance8_AssignPChannel(perf, 20, &fport, 2, 3));
    HR("perf AssignPChannel again", IDirectMusicPerformance8_AssignPChannel(perf, 5, &fport, 7, 9));
    printf("  port ref=%ld\n", fport_ref);
    {
        static const DWORD chans[] = {0, 5, 15, 16, 20, 21, 31, 32};
        unsigned int i;
        for (i = 0; i < ARRAY_SIZE(chans); i++)
        {
            port = NULL, group = 77, chan = 77;
            HRESULT hr = IDirectMusicPerformance8_PChannelInfo(perf, chans[i], &port, &group, &chan);
            printf("  pchannel %lu hr=%08lx port=%s group=%lu channel=%lu\n", (unsigned long)chans[i],
                   (unsigned long)hr, port == &fport ? "fake" : port ? "other" : "null",
                   (unsigned long)group, (unsigned long)chan);
            if (port)
                IDirectMusicPort_Release(port);
        }
        HR("perf PChannelInfo no outs", IDirectMusicPerformance8_PChannelInfo(perf, 3, NULL, NULL, NULL));
    }
    HR("perf DownloadInstrument unassigned", IDirectMusicPerformance8_DownloadInstrument(perf, NULL, 99, NULL, NULL, 0, NULL, NULL, NULL));
    printf("  port ref=%ld\n", fport_ref);

    /* What needs Init or audio paths. */
    HR("perf CreateStandardAudioPath", IDirectMusicPerformance8_CreateStandardAudioPath(perf, DMUS_APATH_DYNAMIC_STEREO, 16, TRUE, &path));
    HR("perf CreateStandardAudioPath NULL", IDirectMusicPerformance8_CreateStandardAudioPath(perf, DMUS_APATH_DYNAMIC_STEREO, 16, TRUE, NULL));
    if ((cfg = create(&CLSID_DirectMusicAudioPathConfig, &IID_IUnknown, "perf config")))
    {
        HR("perf CreateAudioPath", IDirectMusicPerformance8_CreateAudioPath(perf, cfg, TRUE, &path));
        HR("perf CreateAudioPath NULL config", IDirectMusicPerformance8_CreateAudioPath(perf, NULL, TRUE, &path));
        IUnknown_Release(cfg);
    }
    HR("perf SetDefaultAudioPath NULL", IDirectMusicPerformance8_SetDefaultAudioPath(perf, NULL));
    path = (IDirectMusicAudioPath *)(ULONG_PTR)0xdeadbeef;
    HR("perf GetDefaultAudioPath", IDirectMusicPerformance8_GetDefaultAudioPath(perf, &path));
    HR("perf GetDefaultAudioPath NULL", IDirectMusicPerformance8_GetDefaultAudioPath(perf, NULL));
    if ((seg = create(&CLSID_DirectMusicSegment, &IID_IDirectMusicSegment8, "perf segment")))
    {
        state = (IDirectMusicSegmentState *)(ULONG_PTR)0xdeadbeef;
        HR("perf PlaySegment", IDirectMusicPerformance8_PlaySegment(perf, (IDirectMusicSegment *)seg, 0, 0, &state));
        printf("  %s\n", state == (IDirectMusicSegmentState *)(ULONG_PTR)0xdeadbeef ? "untouched" : state ? "set" : "null");
        HR("perf PlaySegmentEx control", IDirectMusicPerformance8_PlaySegmentEx(perf, (IUnknown *)seg, NULL, NULL,
                                                                               DMUS_SEGF_CONTROL | DMUS_SEGF_SECONDARY, 0, NULL, NULL, NULL));
        HR("perf PlaySegmentEx start time", IDirectMusicPerformance8_PlaySegmentEx(perf, (IUnknown *)seg, NULL, NULL, 0, 0, NULL, NULL, NULL));
        mt = 77;
        HR("perf GetParam after", IDirectMusicPerformance8_GetParam(perf, &GUID_TempoParam, -1, 0, 0, &mt, gbuf));
        printf("segment ref %lu\n", (IDirectMusicSegment8_AddRef(seg), IDirectMusicSegment8_Release(seg)));
        HR("perf Stop", IDirectMusicPerformance8_Stop(perf, NULL, NULL, 0, 0));
        HR("perf Stop at", IDirectMusicPerformance8_Stop(perf, (IDirectMusicSegment *)seg, NULL, 5, 0));
        HR("perf Stop all at", IDirectMusicPerformance8_Stop(perf, NULL, NULL, 5, 0));
        HR("perf StopEx", IDirectMusicPerformance8_StopEx(perf, (IUnknown *)seg, 0, 0));
        printf("perf segment release %lu\n", IDirectMusicSegment8_Release(seg));
    }
    if ((graph = create(&CLSID_DirectMusicGraph, &IID_IDirectMusicGraph, "perf not a segment")))
    {
        HR("perf PlaySegmentEx graph", IDirectMusicPerformance8_PlaySegmentEx(perf, (IUnknown *)graph, NULL, NULL, 0, 0, NULL, NULL, NULL));
        IDirectMusicGraph_Release(graph);
    }
    HR("perf CloseDown", IDirectMusicPerformance8_CloseDown(perf));
    HR("perf CloseDown again", IDirectMusicPerformance8_CloseDown(perf));
    if (pgraph)
        IDirectMusicGraph_Release(pgraph);
    if (perf_tool)
        IDirectMusicTool_Release(perf_tool);
    perf_tool = NULL;
    printf("perf release %lu\n", IDirectMusicPerformance8_Release(perf));
    printf("  port ref=%ld\n", fport_ref);
}

/* ---- the calls the C cannot survive ---- */

static void invalid_calls(void)
{
    static const CLSID *tracks[] = {
        &CLSID_DirectMusicTempoTrack, &CLSID_DirectMusicTimeSigTrack, &CLSID_DirectMusicMarkerTrack,
        &CLSID_DirectMusicWaveTrack,
    };
    IClassFactory *cf;
    IUnknown *unk;
    IDirectMusicTrack *track, *t2;
    IDirectMusicSegment8 *seg;
    IDirectMusicSegment *clone;
    IDirectMusicSegmentState8 *state;
    IDirectMusicPerformance8 *perf;
    IDirectMusicGraph *graph;
    unsigned int i;
    char tag[96];
    DWORD lyrt, lyrl;
    BYTE buf[64];

    printf("invalid\n");
    /* NULL out-pointers: DllGetClassObject, CreateInstance, every object's QueryInterface. */
    HR("inv class object NULL", ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectMusicSegment, &IID_IClassFactory, NULL));
    for (i = 0; i < ARRAY_SIZE(classes); i++)
    {
        if (!(cf = factory(classes[i].clsid, classes[i].name)))
            continue;
        sprintf(tag, "inv %s create NULL", classes[i].name);
        HR(tag, IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, NULL));
        unk = NULL;
        IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, (void **)&unk);
        if (unk)
        {
            sprintf(tag, "inv %s qi NULL", classes[i].name);
            HR(tag, IUnknown_QueryInterface(unk, &IID_IUnknown, NULL));
            sprintf(tag, "inv %s qi bogus NULL", classes[i].name);
            HR(tag, IUnknown_QueryInterface(unk, &guid_bogus, NULL));
            printf("inv %s release %lu\n", classes[i].name, IUnknown_Release(unk));
        }
        IClassFactory_Release(cf);
    }

    /* NULL parameter GUIDs. */
    for (i = 0; i < ARRAY_SIZE(tracks); i++)
    {
        if (!(track = new_track(tracks[i], "inv track")))
            continue;
        memset(buf, 0, sizeof(buf));
        HR("inv supported NULL", IDirectMusicTrack_IsParamSupported(track, NULL));
        HR("inv get NULL type", IDirectMusicTrack_GetParam(track, NULL, 0, NULL, buf));
        HR("inv set NULL type", IDirectMusicTrack_SetParam(track, NULL, 0, buf));
        printf("inv track release %lu\n", IDirectMusicTrack_Release(track));
    }

    /* Tempo InitPlay with nowhere to put its state. */
    if ((track = new_track(&CLSID_DirectMusicTempoTrack, "inv tempo")))
    {
        HR("inv tempo InitPlay NULL state", IDirectMusicTrack_InitPlay(track, NULL, NULL, NULL, 0, 0));
        printf("inv tempo release %lu\n", IDirectMusicTrack_Release(track));
    }

    /* A seq track played without a performance, and one whose events never arrived (the
     * array helper leaves the count with a NULL array). */
    if ((track = new_track(&CLSID_DirectMusicSeqTrack, "inv seq")))
    {
        HR("inv seq Play NULL perf", IDirectMusicTrack_Play(track, NULL, 0, 100, 0, 0, NULL, NULL, 0));
        printf("inv seq release %lu\n", IDirectMusicTrack_Release(track));
    }
    {
        DWORD seqt;
        riff_len = 0;
        seqt = open_chunk(DMUS_FOURCC_SEQ_TRACK);
        array_chunk(DMUS_FOURCC_SEQ_LIST, sizeof(DMUS_IO_SEQ_ITEM), seq_items, 3);
        close_list(seqt);
        /* Cut right after the element size: the item read gets nothing. */
        if ((track = load_track(&CLSID_DirectMusicSeqTrack, "inv seq truncated", 20, 0)))
        {
            seq_play(track, 0, 1000, 0);
            printf("inv seq truncated release %lu\n", IDirectMusicTrack_Release(track));
        }
        riff_len = 0;
        seqt = open_chunk(DMUS_FOURCC_SEQ_TRACK);
        array_chunk(DMUS_FOURCC_CURVE_LIST, sizeof(DMUS_IO_CURVE_ITEM), curve_items, 2);
        close_list(seqt);
        if ((track = load_track(&CLSID_DirectMusicSeqTrack, "inv seq curves truncated", 20, 0)))
        {
            seq_play(track, 0, 1000, 0);
            printf("inv seq curves truncated release %lu\n", IDirectMusicTrack_Release(track));
        }
        if ((track = new_track(&CLSID_DirectMusicSeqTrack, "inv seq NULL stream")))
        {
            IPersistStream *ps = NULL;
            IDirectMusicTrack_QueryInterface(track, &IID_IPersistStream, (void **)&ps);
            HR("inv seq load NULL", IPersistStream_Load(ps, NULL));
            IPersistStream_Release(ps);
            printf("inv seq NULL stream release %lu\n", IDirectMusicTrack_Release(track));
        }
    }

    /* Lyrics chunks bigger than the buffers they are read into: a 64-byte event header and a
     * 4 KiB text into a 256-WCHAR array on the stack. */
    riff_len = 0;
    lyrt = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACK_LIST);
    lyrl = open_list(FOURCC_LIST, DMUS_FOURCC_LYRICSTRACKEVENTS_LIST);
    lyric_event(64, L"big header", 22);
    lyric_event(sizeof(DMUS_IO_LYRICSTRACK_EVENTHEADER), L"0123456789abcdef", 4096);
    close_list(lyrl);
    close_list(lyrt);
    load_and_release(&CLSID_DirectMusicLyricsTrack, "inv lyrics oversized", riff_len, 0);

    /* The wave track: Play from the start without a segment state, DownloadToAudioPath with
     * no object and with one that is neither a performance nor an audio path. */
    riff_len = 0;
    {
        DMUS_IO_WAVE_TRACK_HEADER th = {0, 0};
        DWORD wavt = open_list(FOURCC_LIST, DMUS_FOURCC_WAVETRACK_LIST);
        chunk(DMUS_FOURCC_WAVETRACK_CHUNK, &th, sizeof(th));
        wave_part(1);
        close_list(wavt);
    }
    if ((track = load_track(&CLSID_DirectMusicWaveTrack, "inv wave", riff_len, 1)))
    {
        HR("inv wave Play start NULL state", IDirectMusicTrack_Play(track, NULL, 0, 1000, 0, DMUS_TRACKF_START, &fperf, NULL, 4));
        HR("inv wave download NULL", IDirectMusicTrack_SetParam(track, &GUID_DownloadToAudioPath, 0, NULL));
        HR("inv wave download foreign", IDirectMusicTrack_SetParam(track, &GUID_DownloadToAudioPath, 0, (IUnknown *)&fgraph));
        printf("inv wave release %lu\n", IDirectMusicTrack_Release(track));
    }

    /* Segment: InsertTrack(NULL), GetTrack by a NULL class, Clone of tracks whose Clone hands
     * back nothing, Download through a wave track with no audio path. */
    if ((seg = create(&CLSID_DirectMusicSegment, &IID_IDirectMusicSegment8, "inv segment")))
    {
        HR("inv seg insert NULL", IDirectMusicSegment8_InsertTrack(seg, NULL, 1));
        track = NULL;
        HR("inv seg get NULL class", IDirectMusicSegment8_GetTrack(seg, NULL, -1, 0, &track));
        if ((track = new_track(&CLSID_DirectMusicTempoTrack, "inv seg tempo")))
        {
            HR("inv seg insert tempo", IDirectMusicSegment8_InsertTrack(seg, track, 1));
            t2 = NULL;
            HR("inv seg get NULL class", IDirectMusicSegment8_GetTrack(seg, NULL, -1, 0, &t2));
            if (t2)
                IDirectMusicTrack_Release(t2);
            clone = NULL;
            HR("inv seg Clone", IDirectMusicSegment8_Clone(seg, 0, 100, &clone));
            if (clone)
            {
                IDirectMusicSegment8 *c8 = NULL;
                IDirectMusicSegment_QueryInterface(clone, &IID_IDirectMusicSegment8, (void **)&c8);
                if (c8)
                {
                    dump_tracks(c8, "inv clone");
                    IDirectMusicSegment8_Release(c8);
                }
                printf("  clone release %lu\n", IDirectMusicSegment_Release(clone));
            }
            printf("inv seg tempo release %lu\n", IDirectMusicTrack_Release(track));
        }
        if ((track = new_track(&CLSID_DirectMusicWaveTrack, "inv seg wave")))
        {
            HR("inv seg insert wave", IDirectMusicSegment8_InsertTrack(seg, track, 1));
            HR("inv seg Download NULL", IDirectMusicSegment8_Download(seg, NULL));
            printf("inv seg wave release %lu\n", IDirectMusicTrack_Release(track));
        }
        printf("inv segment release %lu\n", IDirectMusicSegment8_Release(seg));
    }

    /* A MIDI file with a division of 0, which every time conversion divides by. */
    riff_len = 0;
    midi_header(0, 1, 0);
    midi_put_track(midi_track2, sizeof(midi_track2), sizeof(midi_track2));
    midi_case("inv midi division 0");

    /* Segment state: NULL out-pointers, and its graph with no parent graph to stamp through. */
    if ((state = create(&CLSID_DirectMusicSegmentState, &IID_IDirectMusicSegmentState8, "inv segstate")))
    {
        DMUS_PMSG m;
        HR("inv segstate GetRepeats NULL", IDirectMusicSegmentState8_GetRepeats(state, NULL));
        HR("inv segstate GetSegment NULL", IDirectMusicSegmentState8_GetSegment(state, NULL));
        HR("inv segstate GetStartTime NULL", IDirectMusicSegmentState8_GetStartTime(state, NULL));
        HR("inv segstate GetSeek NULL", IDirectMusicSegmentState8_GetSeek(state, NULL));
        HR("inv segstate GetStartPoint NULL", IDirectMusicSegmentState8_GetStartPoint(state, NULL));
        graph = NULL;
        IDirectMusicSegmentState8_QueryInterface(state, &IID_IDirectMusicGraph, (void **)&graph);
        if (graph)
        {
            memset(&m, 0, sizeof(m));
            m.dwSize = sizeof(m);
            HR("inv segstate graph stamp", IDirectMusicGraph_StampPMsg(graph, &m));
            IDirectMusicGraph_Release(graph);
        }
        printf("inv segstate release %lu\n", IDirectMusicSegmentState8_Release(state));
    }

    /* Performance: NULL buffers and sizes larger than the field for the global params,
     * RemovePort(NULL), PlaySegment(NULL), a NULL notification type. */
    if ((perf = create(&CLSID_DirectMusicPerformance, &IID_IDirectMusicPerformance8, "inv perf")))
    {
        memset(buf, 0x41, sizeof(buf));
        HR("inv perf get global NULL", IDirectMusicPerformance8_GetGlobalParam(perf, &GUID_PerfMasterVolume, NULL, 4));
        HR("inv perf set global NULL", IDirectMusicPerformance8_SetGlobalParam(perf, &GUID_PerfMasterVolume, NULL, 4));
        HR("inv perf set global oversized", IDirectMusicPerformance8_SetGlobalParam(perf, &GUID_PerfMasterTempo, buf, sizeof(buf)));
        memset(buf, 0, sizeof(buf));
        HR("inv perf get global tempo", IDirectMusicPerformance8_GetGlobalParam(perf, &GUID_PerfMasterTempo, buf, 4));
        dx_words("  value", buf, 8);
        HR("inv perf get global volume", IDirectMusicPerformance8_GetGlobalParam(perf, &GUID_PerfMasterVolume, buf, 4));
        dx_words("  value", buf, 8);
        memset(buf, 0xee, sizeof(buf));
        HR("inv perf get global short", IDirectMusicPerformance8_GetGlobalParam(perf, &GUID_PerfMasterVolume, buf, 1));
        dx_words("  value", buf, 8);
        HR("inv perf RemovePort NULL", IDirectMusicPerformance8_RemovePort(perf, NULL));
        HR("inv perf PlaySegment NULL", IDirectMusicPerformance8_PlaySegment(perf, NULL, 0, 0, NULL));
        HR("inv perf PlaySegmentEx NULL", IDirectMusicPerformance8_PlaySegmentEx(perf, NULL, NULL, NULL, 0, 0, NULL, NULL, NULL));
        HR("inv perf add notification NULL", IDirectMusicPerformance8_AddNotificationType(perf, NULL));
        HR("inv perf remove notification NULL", IDirectMusicPerformance8_RemoveNotificationType(perf, NULL));
        printf("inv perf release %lu\n", IDirectMusicPerformance8_Release(perf));
    }
}

int main(int argc, char **argv)
{
    int i;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dmime");
    CoInitialize(NULL);

    class_objects();
    register_classes();
    printf("dmime create hr=00000000\n");

    for (i = 4; i < (int)ARRAY_SIZE(classes); i++)
        if (classes[i].clsid != &CLSID_DirectMusicAudioPathConfig)
            track_generic(classes[i].clsid, classes[i].name);
    tempo_track();
    timesig_track();
    lyrics_track();
    stub_loads();
    seq_track();
    segtrigger_track();
    wave_track();
    graph_object();
    segment_basics();
    segment_loads();
    midi_loads();
    audiopath_config();
    segment_state();
    performance();
    if (invalid)
        invalid_calls();
    revoke_classes();
    HR("can unload", ((CANUNLOAD)dx_proc("DllCanUnloadNow"))());
    CoUninitialize();
    printf("probe done\n");
    return 0;
}
