/* modrun probe: dmband (dll/directx/wine/dmband -> dmband-rust) against its pre-flip C.
 *
 * Grades the class factories and the band track: QueryInterface, the parameter table
 * (IsParamSupported, Get/SetParam), the stubs, the band list SetParam builds and GetParam
 * walks, a band track loaded from an in-memory RIFF (bands with BANDITEM and BANDITEM2
 * headers, one carrying an instrument), and Init/InitPlay/Play/EndPlay against a fake
 * performance whose SendPMsg prints every patch message the track sends. The band objects
 * themselves are dmusic's band.c, kept C in both variants. Only values are printed --
 * HRESULTs, counts, times, patch bytes -- never a pointer, so the outputs diff byte for byte. */
#include "dx_probe.h"
#include <objbase.h>
#include <dmusici.h>
#include <dmusicf.h>

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);

static int invalid;

/* ---- a performance and graph that do just what band_send_messages needs ---- */

static ULONG WINAPI graph_AddRef(IDirectMusicGraph *iface) { return 2; }
static ULONG WINAPI graph_Release(IDirectMusicGraph *iface) { return 1; }
static HRESULT WINAPI graph_QueryInterface(IDirectMusicGraph *iface, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static HRESULT WINAPI graph_StampPMsg(IDirectMusicGraph *iface, DMUS_PMSG *msg)
{
    printf("  stamp type=%lu\n", (unsigned long)msg->dwType);
    return S_OK;
}
static IDirectMusicGraphVtbl graph_vtbl = {
    .QueryInterface = graph_QueryInterface,
    .AddRef = graph_AddRef,
    .Release = graph_Release,
    .StampPMsg = graph_StampPMsg,
};
static IDirectMusicGraph graph = {&graph_vtbl};

static int perf_graph_ok = 1;

static ULONG WINAPI perf_AddRef(IDirectMusicPerformance *iface) { return 2; }
static ULONG WINAPI perf_Release(IDirectMusicPerformance *iface) { return 1; }
static HRESULT WINAPI perf_QueryInterface(IDirectMusicPerformance *iface, REFIID riid, void **out)
{
    if (perf_graph_ok && IsEqualIID(riid, &IID_IDirectMusicGraph))
    {
        *out = &graph;
        return S_OK;
    }
    *out = NULL;
    return E_NOINTERFACE;
}
static HRESULT WINAPI perf_AllocPMsg(IDirectMusicPerformance *iface, ULONG size, DMUS_PMSG **msg)
{
    *msg = calloc(1, size);
    (*msg)->dwSize = size;
    return S_OK;
}
static HRESULT WINAPI perf_FreePMsg(IDirectMusicPerformance *iface, DMUS_PMSG *msg)
{
    free(msg);
    return S_OK;
}
static HRESULT WINAPI perf_SendPMsg(IDirectMusicPerformance *iface, DMUS_PMSG *msg)
{
    DMUS_PATCH_PMSG *p = (DMUS_PATCH_PMSG *)msg;
    printf("  send mt=%ld flags=%lx pch=%lu track=%lu type=%lu group=%lu ins=%u msb=%u lsb=%u\n",
           (long)p->mtTime, (unsigned long)p->dwFlags, (unsigned long)p->dwPChannel,
           (unsigned long)p->dwVirtualTrackID, (unsigned long)p->dwType,
           (unsigned long)p->dwGroupID, p->byInstrument, p->byMSB, p->byLSB);
    free(msg);
    return S_OK;
}
static IDirectMusicPerformanceVtbl perf_vtbl = {
    .QueryInterface = perf_QueryInterface,
    .AddRef = perf_AddRef,
    .Release = perf_Release,
    .SendPMsg = perf_SendPMsg,
    .AllocPMsg = perf_AllocPMsg,
    .FreePMsg = perf_FreePMsg,
};
static IDirectMusicPerformance perf = {&perf_vtbl};

/* ---- RIFF builder ---- */

static BYTE riff[1024];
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

static IStream *stream_of(const void *bytes, size_t size)
{
    IStream *s = NULL;
    HGLOBAL h = GlobalAlloc(GMEM_MOVEABLE, size ? size : 1);
    memcpy(GlobalLock(h), bytes, size);
    GlobalUnlock(h);
    CreateStreamOnHGlobal(h, TRUE, &s);
    return s;
}

/* One band item: a BANDITEM2 header (or the old BANDITEM one when physical < 0) and a band
 * form, with one instrument when `patch` is nonzero. */
static void band_item(MUSIC_TIME logical, MUSIC_TIME physical, DWORD patch, DWORD pchannel)
{
    DWORD lbnd = open_list(FOURCC_LIST, DMUS_FOURCC_BAND_LIST), dmbd;
    if (physical < 0)
    {
        DMUS_IO_BAND_ITEM_HEADER h = {logical};
        chunk(DMUS_FOURCC_BANDITEM_CHUNK, &h, sizeof(h));
    }
    else
    {
        DMUS_IO_BAND_ITEM_HEADER2 h = {logical, physical};
        chunk(DMUS_FOURCC_BANDITEM_CHUNK2, &h, sizeof(h));
    }
    dmbd = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
    if (patch)
    {
        DWORD lbil = open_list(FOURCC_LIST, DMUS_FOURCC_INSTRUMENTS_LIST);
        DWORD lbin = open_list(FOURCC_LIST, DMUS_FOURCC_INSTRUMENT_LIST);
        DMUS_IO_INSTRUMENT ins;
        memset(&ins, 0, sizeof(ins));
        ins.dwPatch = patch;
        ins.dwPChannel = pchannel;
        ins.bVolume = 100;
        ins.bPan = 64;
        chunk(DMUS_FOURCC_INSTRUMENT_CHUNK, &ins, sizeof(ins));
        close_list(lbin);
        close_list(lbil);
    }
    close_list(dmbd);
    close_list(lbnd);
}

static IClassFactory *factory(REFCLSID clsid, const char *tag)
{
    IClassFactory *cf = NULL;
    HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(clsid, &IID_IClassFactory, (void **)&cf);
    printf("%s class object hr=%08lx\n", tag, (unsigned long)hr);
    return SUCCEEDED(hr) ? cf : NULL;
}

static IDirectMusicTrack8 *new_track(void)
{
    IClassFactory *cf = factory(&CLSID_DirectMusicBandTrack, "track");
    IDirectMusicTrack8 *track = NULL;
    HRESULT hr;
    if (!cf)
        return NULL;
    hr = IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicTrack8, (void **)&track);
    printf("track create hr=%08lx\n", (unsigned long)hr);
    IClassFactory_Release(cf);
    return SUCCEEDED(hr) ? track : NULL;
}

static IDirectMusicBand *bands[4];

static int band_index(IDirectMusicBand *band)
{
    int i;
    for (i = 0; i < 4; i++)
        if (bands[i] && bands[i] == band)
            return i;
    return band ? 9 : -1;
}

/* GetParam(GUID_BandParam) at `time`: the band (by index; 9 = one the track loaded itself),
 * its physical time, and the next band's logical time. */
static void get_band(IDirectMusicTrack8 *track, MUSIC_TIME time)
{
    DMUS_BAND_PARAM bp = {0};
    MUSIC_TIME next = -7;
    HRESULT hr = IDirectMusicTrack8_GetParam(track, &GUID_BandParam, time, &next, &bp);
    printf("get band @%ld hr=%08lx", (long)time, (unsigned long)hr);
    if (SUCCEEDED(hr))
    {
        printf(" band=%d phys=%ld next=%ld", band_index(bp.pBand), (long)bp.mtTimePhysical,
               (long)next);
        IDirectMusicBand_Release(bp.pBand);
    }
    printf("\n");
}

static void set_band(IDirectMusicTrack8 *track, int i, MUSIC_TIME time, MUSIC_TIME phys)
{
    DMUS_BAND_PARAM bp = {phys, bands[i]};
    char tag[48];
    sprintf(tag, "set band %d @%ld", i, (long)time);
    HR(tag, IDirectMusicTrack8_SetParam(track, &GUID_BandParam, time, &bp));
}

static void track_basics(void)
{
    static const struct
    {
        const GUID *guid;
        const char *name;
    } params[] = {
        {&GUID_BandParam, "BandParam"},
        {&GUID_Clear_All_Bands, "Clear_All_Bands"},
        {&GUID_ConnectToDLSCollection, "ConnectToDLSCollection"},
        {&GUID_Disable_Auto_Download, "Disable_Auto_Download"},
        {&GUID_Download, "Download"},
        {&GUID_DownloadToAudioPath, "DownloadToAudioPath"},
        {&GUID_Enable_Auto_Download, "Enable_Auto_Download"},
        {&GUID_IDirectMusicBand, "IDirectMusicBand"},
        {&GUID_StandardMIDIFile, "StandardMIDIFile"},
        {&GUID_Unload, "Unload"},
        {&GUID_UnloadFromAudioPath, "UnloadFromAudioPath"},
        {&GUID_TempoParam, "TempoParam"},
        {&GUID_NOTIFICATION_SEGMENT, "NOTIFICATION_SEGMENT"},
        {&IID_IUnknown, "IUnknown"},
    };
    IDirectMusicTrack8 *track = new_track();
    IDirectMusicTrack *track1 = NULL, *clone = NULL;
    IPersistStream *ps = NULL;
    IUnknown *unk = NULL;
    DMUS_BAND_PARAM bp = {0};
    MUSIC_TIME next;
    CLSID cls;
    char tag[64];
    int i;

    if (!track)
        return;
    HR("track qi IUnknown", IDirectMusicTrack8_QueryInterface(track, &IID_IUnknown, (void **)&unk));
    if (unk)
        IUnknown_Release(unk);
    HR("track qi Track", IDirectMusicTrack8_QueryInterface(track, &IID_IDirectMusicTrack, (void **)&track1));
    if (track1)
        IDirectMusicTrack_Release(track1);
    HR("track qi Object", IDirectMusicTrack8_QueryInterface(track, &IID_IDirectMusicObject, (void **)&unk));
    HR("track qi Band", IDirectMusicTrack8_QueryInterface(track, &IID_IDirectMusicBand, (void **)&unk));
    HR("track qi PersistStream", IDirectMusicTrack8_QueryInterface(track, &IID_IPersistStream, (void **)&ps));
    if (ps)
    {
        memset(&cls, 0, sizeof(cls));
        HR("track GetClassID", IPersistStream_GetClassID(ps, &cls));
        printf("track class %08lx-%04x-%04x\n", cls.Data1, cls.Data2, cls.Data3);
        HR("track IsDirty", IPersistStream_IsDirty(ps));
        HR("track Save", IPersistStream_Save(ps, NULL, FALSE));
        HR("track GetSizeMax", IPersistStream_GetSizeMax(ps, NULL));
        HR("track persist qi Track8", IPersistStream_QueryInterface(ps, &IID_IDirectMusicTrack8, (void **)&unk));
        if (unk)
            IUnknown_Release(unk);
        IPersistStream_Release(ps);
    }

    for (i = 0; i < (int)(sizeof(params) / sizeof(params[0])); i++)
    {
        sprintf(tag, "supported %s", params[i].name);
        HR(tag, IDirectMusicTrack8_IsParamSupported(track, params[i].guid));
    }
    HR("supported NULL", IDirectMusicTrack8_IsParamSupported(track, NULL));

    HR("get empty", IDirectMusicTrack8_GetParam(track, &GUID_BandParam, 0, &next, &bp));
    HR("get unsupported", IDirectMusicTrack8_GetParam(track, &GUID_TempoParam, 0, &next, &bp));
    HR("get NULL type", IDirectMusicTrack8_GetParam(track, NULL, 0, &next, &bp));
    HR("set unsupported", IDirectMusicTrack8_SetParam(track, &GUID_TempoParam, 0, NULL));
    HR("set NULL type", IDirectMusicTrack8_SetParam(track, NULL, 0, NULL));
    HR("set band NULL", IDirectMusicTrack8_SetParam(track, &GUID_BandParam, 0, NULL));
    HR("set band NULL band", IDirectMusicTrack8_SetParam(track, &GUID_BandParam, 0, &bp));
    for (i = 1; i < 11; i++)
    {
        if (params[i].guid == &GUID_DownloadToAudioPath)
            continue;
        sprintf(tag, "set %s", params[i].name);
        HR(tag, IDirectMusicTrack8_SetParam(track, params[i].guid, 0, NULL));
    }

    HR("init NULL", IDirectMusicTrack8_Init(track, NULL));
    HR("initplay NULL perf", IDirectMusicTrack8_InitPlay(track, NULL, NULL, NULL, 0, 0));
    HR("initplay empty", IDirectMusicTrack8_InitPlay(track, NULL, &perf, NULL, 0, 0));
    HR("endplay empty", IDirectMusicTrack8_EndPlay(track, NULL));
    HR("play NULL perf", IDirectMusicTrack8_Play(track, NULL, 0, 100, 0, 0, NULL, NULL, 0));
    HR("play empty", IDirectMusicTrack8_Play(track, NULL, 0, 100, 0, 0, &perf, NULL, 0));
    perf_graph_ok = 0;
    HR("play no graph", IDirectMusicTrack8_Play(track, NULL, 0, 100, 0, 0, &perf, NULL, 0));
    perf_graph_ok = 1;
    HR("add notification", IDirectMusicTrack8_AddNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    HR("remove notification", IDirectMusicTrack8_RemoveNotificationType(track, &GUID_NOTIFICATION_SEGMENT));
    HR("clone", IDirectMusicTrack8_Clone(track, 0, 100, &clone));
    HR("playex", IDirectMusicTrack8_PlayEx(track, NULL, 0, 100, 0, 0, NULL, NULL, 0));
    HR("getparamex", IDirectMusicTrack8_GetParamEx(track, &GUID_BandParam, 0, NULL, NULL, NULL, 0));
    HR("setparamex", IDirectMusicTrack8_SetParamEx(track, &GUID_BandParam, 0, NULL, NULL, 0));
    HR("compose", IDirectMusicTrack8_Compose(track, NULL, 0, &clone));
    HR("join", IDirectMusicTrack8_Join(track, NULL, 0, NULL, 0, &clone));
    printf("track release %lu\n", IDirectMusicTrack8_Release(track));
}

/* The band list SetParam builds: in time order, each band inserted after the last one at or
 * before its time. */
static void band_list(void)
{
    IClassFactory *cf = factory(&CLSID_DirectMusicBand, "band");
    IDirectMusicTrack8 *track;
    IDirectMusicBand *b;
    HRESULT hr;
    int i;

    if (!cf)
        return;
    HR("band aggregated", IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, (void **)&b));
    for (i = 0; i < 4; i++)
    {
        hr = IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicBand, (void **)&bands[i]);
        printf("band %d create hr=%08lx\n", i, (unsigned long)hr);
    }
    IClassFactory_Release(cf);
    if (!(track = new_track()))
        return;

    set_band(track, 0, 100, 110);
    get_band(track, 0);
    get_band(track, 100);
    get_band(track, 500);
    set_band(track, 1, 300, 310);
    set_band(track, 2, 200, 210);
    set_band(track, 3, 200, 220);
    for (i = 0; i <= 400; i += 50)
        get_band(track, i);
    {
        DMUS_BAND_PARAM bp = {0};
        HR("get NULL next", IDirectMusicTrack8_GetParam(track, &GUID_BandParam, 250, NULL, &bp));
        printf("  band=%d\n", band_index(bp.pBand));
        if (bp.pBand)
            IDirectMusicBand_Release(bp.pBand);
    }

    /* The bands are empty, so the auto download and the audio-path unload touch nothing. */
    HR("set enable auto download", IDirectMusicTrack8_SetParam(track, &GUID_Enable_Auto_Download, 0, NULL));
    HR("initplay auto", IDirectMusicTrack8_InitPlay(track, NULL, &perf, NULL, 0, 0));
    HR("endplay auto", IDirectMusicTrack8_EndPlay(track, NULL));
    HR("set disable auto download", IDirectMusicTrack8_SetParam(track, &GUID_Disable_Auto_Download, 0, NULL));
    HR("set unload from audio path", IDirectMusicTrack8_SetParam(track, &GUID_UnloadFromAudioPath, 0, NULL));
    HR("set connect NULL collection", IDirectMusicTrack8_SetParam(track, &GUID_ConnectToDLSCollection, 0, NULL));
    HR("set download to audio path", IDirectMusicTrack8_SetParam(track, &GUID_DownloadToAudioPath, 0, (IUnknown *)&perf));
    printf("track release %lu\n", IDirectMusicTrack8_Release(track));
    for (i = 0; i < 4; i++)
        if (bands[i])
            printf("band %d release %lu\n", i, IDirectMusicBand_Release(bands[i]));
    memset(bands, 0, sizeof(bands));
}

static IDirectMusicTrack8 *load_track(const char *tag, const void *bytes, DWORD size)
{
    IDirectMusicTrack8 *track = new_track();
    IPersistStream *ps = NULL;
    IStream *s = stream_of(bytes, size);
    LARGE_INTEGER zero = {{0}};
    ULARGE_INTEGER pos;
    char t[64];

    if (!track)
        return NULL;
    IDirectMusicTrack8_QueryInterface(track, &IID_IPersistStream, (void **)&ps);
    sprintf(t, "%s load", tag);
    HR(t, IPersistStream_Load(ps, s));
    IStream_Seek(s, zero, STREAM_SEEK_CUR, &pos);
    printf("%s stream at %lu of %lu\n", tag, (unsigned long)pos.QuadPart, (unsigned long)size);
    IPersistStream_Release(ps);
    IStream_Release(s);
    return track;
}

static void play(IDirectMusicTrack8 *track, MUSIC_TIME start, MUSIC_TIME end, MUSIC_TIME offset,
                 DWORD flags)
{
    char tag[64];
    sprintf(tag, "play [%ld,%ld)+%ld flags=%lx", (long)start, (long)end, (long)offset,
            (unsigned long)flags);
    printf("%s\n", tag);
    HR(" ->", IDirectMusicTrack8_Play(track, NULL, start, end, offset, flags, &perf, NULL, 7));
}

static void loaded(void)
{
    IDirectMusicTrack8 *track;
    DWORD dmbt, lbdl, auto_dl = 1;
    int i;

    riff_len = 0;
    dmbt = open_list(FOURCC_RIFF, DMUS_FOURCC_BANDTRACK_FORM);
    chunk(DMUS_FOURCC_BANDTRACK_CHUNK, &auto_dl, sizeof(auto_dl));
    lbdl = open_list(FOURCC_LIST, DMUS_FOURCC_BANDS_LIST);
    band_item(-1, 5, 0x00010203, 3);
    band_item(0, 0, 0x00000010, 0);
    band_item(100, -1, 0x00000428, 9);
    band_item(300, 320, 0, 0);
    close_list(lbdl);
    chunk(mmioFOURCC('x', 'x', 'x', 'x'), "junk", 5);
    close_list(dmbt);

    if (!(track = load_track("bands", riff, riff_len)))
        return;
    for (i = -1; i <= 400; i += 100)
        get_band(track, i);
    HR("initplay loaded", IDirectMusicTrack8_InitPlay(track, NULL, &perf, NULL, 0, 0));
    play(track, 0, 100, 1000, 0);
    play(track, 100, 400, 0, 0);
    play(track, 0, 1, 0, DMUS_TRACKF_START);
    play(track, 500, 600, 0, DMUS_TRACKF_START);
    play(track, 50, 60, 0, 0);
    HR("endplay loaded", IDirectMusicTrack8_EndPlay(track, NULL));
    printf("track release %lu\n", IDirectMusicTrack8_Release(track));

    /* Not a band track; a band track that is only its header; a truncated one. */
    riff_len = 0;
    dmbt = open_list(FOURCC_RIFF, DMUS_FOURCC_BAND_FORM);
    close_list(dmbt);
    if ((track = load_track("wrong form", riff, riff_len)))
        printf("track release %lu\n", IDirectMusicTrack8_Release(track));
    riff_len = 0;
    dmbt = open_list(FOURCC_RIFF, DMUS_FOURCC_BANDTRACK_FORM);
    chunk(DMUS_FOURCC_BANDTRACK_CHUNK, &auto_dl, sizeof(auto_dl));
    close_list(dmbt);
    if ((track = load_track("header only", riff, riff_len)))
    {
        get_band(track, 0);
        printf("track release %lu\n", IDirectMusicTrack8_Release(track));
    }
    riff_len = 0;
    dmbt = open_list(FOURCC_RIFF, DMUS_FOURCC_BANDTRACK_FORM);
    lbdl = open_list(FOURCC_LIST, DMUS_FOURCC_BANDS_LIST);
    band_item(10, 20, 0x7f, 1);
    close_list(lbdl);
    close_list(dmbt);
    if ((track = load_track("truncated", riff, riff_len - 12)))
        printf("track release %lu\n", IDirectMusicTrack8_Release(track));
}

/* The C dereferences NULL or uninitialized memory on every one of these. */
static void invalid_calls(void)
{
    IClassFactory *cf = factory(&CLSID_DirectMusicBandTrack, "track");
    IDirectMusicTrack8 *track = new_track();
    IDirectMusicBand *band = NULL;
    DWORD dmbt, lbdl, lbnd;
    MUSIC_TIME next;

    if (cf)
    {
        HR("create NULL out", IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicTrack8, NULL));
        IClassFactory_Release(cf);
    }
    if (!track)
        return;
    HR("qi NULL out", IDirectMusicTrack8_QueryInterface(track, &IID_IDirectMusicTrack8, NULL));
    HR("set download to audio path NULL", IDirectMusicTrack8_SetParam(track, &GUID_DownloadToAudioPath, 0, NULL));
    if ((cf = factory(&CLSID_DirectMusicBand, "band")))
    {
        IClassFactory_CreateInstance(cf, NULL, &IID_IDirectMusicBand, (void **)&band);
        IClassFactory_Release(cf);
    }
    if (band)
    {
        DMUS_BAND_PARAM bp = {0, band};
        bands[0] = band;
        HR("set band", IDirectMusicTrack8_SetParam(track, &GUID_BandParam, 100, &bp));
        HR("get NULL param", IDirectMusicTrack8_GetParam(track, &GUID_BandParam, 0, &next, NULL));
        /* Earlier than the only band: the C inserts it second, out of time order. */
        bp.mtTimePhysical = 55;
        HR("set band earlier", IDirectMusicTrack8_SetParam(track, &GUID_BandParam, 50, &bp));
        get_band(track, 0);
        get_band(track, 60);
        get_band(track, 100);
    }
    printf("track release %lu\n", IDirectMusicTrack8_Release(track));
    if (band)
        printf("band release %lu\n", IDirectMusicBand_Release(band));
    bands[0] = NULL;

    /* A band item with a header and no band form: the C adds an uninitialized band. */
    riff_len = 0;
    dmbt = open_list(FOURCC_RIFF, DMUS_FOURCC_BANDTRACK_FORM);
    lbdl = open_list(FOURCC_LIST, DMUS_FOURCC_BANDS_LIST);
    lbnd = open_list(FOURCC_LIST, DMUS_FOURCC_BAND_LIST);
    {
        DMUS_IO_BAND_ITEM_HEADER2 h = {10, 20};
        chunk(DMUS_FOURCC_BANDITEM_CHUNK2, &h, sizeof(h));
    }
    close_list(lbnd);
    close_list(lbdl);
    close_list(dmbt);
    if ((track = load_track("no band form", riff, riff_len)))
    {
        get_band(track, 0);
        printf("track release %lu\n", IDirectMusicTrack8_Release(track));
    }
}

int main(int argc, char **argv)
{
    IClassFactory *cf;
    IUnknown *unk = NULL;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dmband");
    CoInitialize(NULL);

    HR("class object bogus", ((GETCLASS)dx_proc("DllGetClassObject"))(&IID_IUnknown, &IID_IClassFactory, (void **)&cf));
    HR("class object bad iid", ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectMusicBand, &IID_IDirectMusicBand, (void **)&cf));
    cf = factory(&CLSID_DirectMusicBandTrack, "dmband");
    if (!cf)
        return 1;
    HR("factory qi IUnknown", IClassFactory_QueryInterface(cf, &IID_IUnknown, (void **)&unk));
    HR("factory qi NULL", IClassFactory_QueryInterface(cf, &IID_IUnknown, NULL));
    HR("track aggregated", IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown, (void **)&unk));
    HR("track bad iid", IClassFactory_CreateInstance(cf, NULL, &IID_IClassFactory, (void **)&unk));
    HR("lock", IClassFactory_LockServer(cf, TRUE));
    HR("unlock", IClassFactory_LockServer(cf, FALSE));
    IClassFactory_Release(cf);
    printf("dmband create hr=00000000\n");

    track_basics();
    band_list();
    loaded();
    if (invalid)
        invalid_calls();
    HR("can unload", ((CANUNLOAD)dx_proc("DllCanUnloadNow"))());
    CoUninitialize();
    printf("probe done\n");
    return 0;
}
