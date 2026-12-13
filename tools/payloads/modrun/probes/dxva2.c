/* modrun probe: dxva2 (dll/directx/wine/dxva2 -> dxva2-rust) against its pre-flip C.
 *
 * dxva2 is a device manager (a token-guarded slot table of device handles over one
 * IDirect3DDevice9, with lock/unlock and saved state blocks), a video-processor service over
 * it, a software VideoProcessBlt, and ~35 monitor-control stubs. None of the manager needs a
 * real GPU: it only AddRefs/Releases the device, saves state through CreateStateBlock, and the
 * blit only asks the target surface for its device and then ColorFills/StretchRects on it. So
 * the device, surfaces and state blocks here are fakes that COUNT what dxva2 does to them, and
 * the whole state machine is graded without Direct3D.
 *
 * Modes. The default grades everything both variants should agree on. `reuse` closes a handle
 * in the middle and opens another (the C leaks the freed slot, see the suite), and `colors`
 * blits saturated background colours (out-of-range float -> BYTE, undefined in the C). */
#include "dx_probe.h"
#include <objbase.h>
#include <d3d9.h>
#include <dxva2api.h>

/* ---- fakes ------------------------------------------------------------------------------ */

static LONG dev_refs, sb_created, sb_applied, sb_released, surf_refs, fills, stretches;
static D3DCOLOR last_fill;
static RECT last_fill_rect;

static IDirect3DDevice9 fake_device;
static IDirect3DStateBlock9 fake_sb;

static HRESULT WINAPI dev_QueryInterface(IDirect3DDevice9 *iface, REFIID riid, void **obj)
{
    *obj = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI dev_AddRef(IDirect3DDevice9 *iface) { return InterlockedIncrement(&dev_refs); }
static ULONG WINAPI dev_Release(IDirect3DDevice9 *iface) { return InterlockedDecrement(&dev_refs); }
static HRESULT WINAPI dev_CreateStateBlock(IDirect3DDevice9 *iface, D3DSTATEBLOCKTYPE type, IDirect3DStateBlock9 **sb)
{
    sb_created++;
    printf("  device CreateStateBlock type %d\n", type);
    *sb = &fake_sb;
    return S_OK;
}
static HRESULT WINAPI dev_ColorFill(IDirect3DDevice9 *iface, IDirect3DSurface9 *surface, const RECT *rect, D3DCOLOR color)
{
    fills++;
    last_fill = color;
    if (rect)
        last_fill_rect = *rect;
    printf("  device ColorFill color %08lx rect %ld,%ld,%ld,%ld\n", (unsigned long)color,
           rect ? rect->left : -1, rect ? rect->top : -1, rect ? rect->right : -1, rect ? rect->bottom : -1);
    return S_OK;
}
static HRESULT WINAPI dev_StretchRect(IDirect3DDevice9 *iface, IDirect3DSurface9 *src, const RECT *src_rect,
                                      IDirect3DSurface9 *dst, const RECT *dst_rect, D3DTEXTUREFILTERTYPE filter)
{
    stretches++;
    printf("  device StretchRect src %ld,%ld,%ld,%ld dst %ld,%ld,%ld,%ld filter %d\n",
           src_rect->left, src_rect->top, src_rect->right, src_rect->bottom,
           dst_rect->left, dst_rect->top, dst_rect->right, dst_rect->bottom, filter);
    return S_OK;
}
static HRESULT WINAPI dev_CreateOffscreenPlainSurface(IDirect3DDevice9 *iface, UINT w, UINT h, D3DFORMAT format,
                                                      D3DPOOL pool, IDirect3DSurface9 **surface, HANDLE *shared)
{
    printf("  device CreateOffscreenPlainSurface %ux%u format %08x pool %d\n", w, h, (unsigned)format, pool);
    *surface = NULL;
    return D3DERR_NOTAVAILABLE;
}

static HRESULT WINAPI sb_QueryInterface(IDirect3DStateBlock9 *iface, REFIID riid, void **obj)
{
    *obj = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI sb_AddRef(IDirect3DStateBlock9 *iface) { return 2; }
static ULONG WINAPI sb_Release(IDirect3DStateBlock9 *iface) { sb_released++; return 0; }
static HRESULT WINAPI sb_Apply(IDirect3DStateBlock9 *iface) { sb_applied++; return S_OK; }

static IDirect3DSurface9 fake_surface;
static HRESULT WINAPI surf_QueryInterface(IDirect3DSurface9 *iface, REFIID riid, void **obj)
{
    *obj = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI surf_AddRef(IDirect3DSurface9 *iface) { return InterlockedIncrement(&surf_refs); }
static ULONG WINAPI surf_Release(IDirect3DSurface9 *iface) { return InterlockedDecrement(&surf_refs); }
static HRESULT WINAPI surf_GetDevice(IDirect3DSurface9 *iface, IDirect3DDevice9 **device)
{
    *device = &fake_device;
    IDirect3DDevice9_AddRef(*device);
    return S_OK;
}

static IDirect3DDevice9Vtbl dev_vtbl;
static IDirect3DStateBlock9Vtbl sb_vtbl;
static IDirect3DSurface9Vtbl surf_vtbl;

static void fakes_init(void)
{
    /* Only the slots dxva2 calls; a call through any other is a NULL call and crashes the
     * variant, which the diff reports. */
    dev_vtbl.QueryInterface = dev_QueryInterface;
    dev_vtbl.AddRef = dev_AddRef;
    dev_vtbl.Release = dev_Release;
    dev_vtbl.CreateStateBlock = dev_CreateStateBlock;
    dev_vtbl.ColorFill = dev_ColorFill;
    dev_vtbl.StretchRect = dev_StretchRect;
    dev_vtbl.CreateOffscreenPlainSurface = dev_CreateOffscreenPlainSurface;
    fake_device.lpVtbl = &dev_vtbl;
    sb_vtbl.QueryInterface = sb_QueryInterface;
    sb_vtbl.AddRef = sb_AddRef;
    sb_vtbl.Release = sb_Release;
    sb_vtbl.Apply = sb_Apply;
    fake_sb.lpVtbl = &sb_vtbl;
    surf_vtbl.QueryInterface = surf_QueryInterface;
    surf_vtbl.AddRef = surf_AddRef;
    surf_vtbl.Release = surf_Release;
    surf_vtbl.GetDevice = surf_GetDevice;
    fake_surface.lpVtbl = &surf_vtbl;
}

/* ---- entry points ----------------------------------------------------------------------- */

typedef HRESULT(WINAPI *CREATEMGR)(UINT *, IDirect3DDeviceManager9 **);
typedef HRESULT(WINAPI *CREATESVC)(IDirect3DDevice9 *, REFIID, void **);
static CREATEMGR pCreateMgr;
static CREATESVC pCreateSvc;

/* A handle is a 1-based slot index, so its value is deterministic and printable. */
#define H(h) ((unsigned long)(ULONG_PTR)(h))

static void counts(const char *when)
{
    printf("%s: dev_refs %ld sb created %ld applied %ld released %ld fills %ld stretches %ld surf_refs %ld\n",
           when, dev_refs, sb_created, sb_applied, sb_released, fills, stretches, surf_refs);
}

static IDirect3DDeviceManager9 *new_manager(UINT *token)
{
    IDirect3DDeviceManager9 *mgr = (IDirect3DDeviceManager9 *)0x1;
    HRESULT hr = pCreateMgr(token, &mgr);
    printf("create manager hr=%08lx null %d token nonzero %d\n", hr, mgr == NULL, *token != 0);
    return SUCCEEDED(hr) ? mgr : NULL;
}

static void desc_init(DXVA2_VideoDesc *desc, D3DFORMAT format)
{
    memset(desc, 0, sizeof(*desc));
    desc->SampleWidth = 64;
    desc->SampleHeight = 48;
    desc->Format = format;
}

static void print_guid_name(const GUID *g)
{
    if (IsEqualGUID(g, &DXVA2_VideoProcSoftwareDevice))
        printf(" software");
    else if (IsEqualGUID(g, &DXVA2_VideoProcProgressiveDevice))
        printf(" progressive");
    else
        printf(" {%08lx}", (unsigned long)g->Data1);
}

static void print_caps(const char *what, HRESULT hr, const DXVA2_VideoProcessorCaps *c)
{
    printf("%s hr=%08lx", what, hr);
    if (SUCCEEDED(hr))
        printf(" devcaps %u pool %d ops %08x", c->DeviceCaps, c->InputPool, c->VideoProcessorOperations);
    printf("\n");
}

static void processor_service(IDirectXVideoProcessorService *svc)
{
    static const D3DFORMAT formats[] = {
        D3DFMT_A8R8G8B8, D3DFMT_X8R8G8B8, D3DFMT_YUY2, (D3DFORMAT)MAKEFOURCC('N','V','1','2'), D3DFMT_P8, D3DFMT_UNKNOWN,
    };
    static const GUID *devices[] = { &DXVA2_VideoProcSoftwareDevice, &DXVA2_VideoProcProgressiveDevice, &DXVA2_VideoProcBobDevice };
    DXVA2_VideoDesc desc;
    DXVA2_VideoProcessorCaps caps;
    DXVA2_ValueRange range;
    IDirectXVideoProcessor *proc;
    IDirectXVideoProcessorService *back;
    IUnknown *unk;
    unsigned int i, j;
    HRESULT hr;

    hr = IDirectXVideoProcessorService_QueryInterface(svc, &IID_IDirectXVideoAccelerationService, (void **)&unk);
    printf("svc qi accel hr=%08lx same %d\n", hr, (void *)unk == (void *)svc);
    if (SUCCEEDED(hr)) IUnknown_Release(unk);
    hr = IDirectXVideoProcessorService_QueryInterface(svc, &IID_IDirectXVideoDecoderService, (void **)&unk);
    printf("svc qi decoder hr=%08lx other %d\n", hr, unk && (void *)unk != (void *)svc);
    if (SUCCEEDED(hr))
    {
        IDirectXVideoDecoderService *dec = (IDirectXVideoDecoderService *)unk;
        UINT n = 7;
        GUID *g = NULL;
        D3DFORMAT *f = NULL;
        printf("dec guids hr=%08lx n %u\n", IDirectXVideoDecoderService_GetDecoderDeviceGuids(dec, &n, &g), n);
        printf("dec rts hr=%08lx\n", IDirectXVideoDecoderService_GetDecoderRenderTargets(dec, &DXVA2_ModeMPEG2_VLD, &n, &f));
        hr = IDirectXVideoDecoderService_QueryInterface(dec, &IID_IDirectXVideoProcessorService, (void **)&back);
        printf("dec qi processor hr=%08lx null %d\n", hr, back == NULL);
        IUnknown_Release(unk);
    }
    hr = IDirectXVideoProcessorService_QueryInterface(svc, &IID_IDirect3DDevice9, (void **)&unk);
    printf("svc qi device hr=%08lx null %d\n", hr, unk == NULL);

    for (i = 0; i < ARRAYSIZE(formats); ++i)
    {
        UINT n = 99;
        GUID *g = (GUID *)0x1;
        desc_init(&desc, formats[i]);
        hr = IDirectXVideoProcessorService_GetVideoProcessorDeviceGuids(svc, &desc, &n, &g);
        printf("guids format %08x hr=%08lx n %u null %d:", (unsigned)formats[i], hr, n, g == NULL);
        for (j = 0; SUCCEEDED(hr) && j < n; ++j)
            print_guid_name(&g[j]);
        printf("\n");
        if (SUCCEEDED(hr)) CoTaskMemFree(g);

        for (j = 0; j < ARRAYSIZE(devices); ++j)
        {
            D3DFORMAT *rt = NULL;
            UINT k;
            n = 99;
            hr = IDirectXVideoProcessorService_GetVideoProcessorRenderTargets(svc, devices[j], &desc, &n, &rt);
            printf("  rts dev %u hr=%08lx", j, hr);
            if (SUCCEEDED(hr))
            {
                printf(" n %u:", n);
                for (k = 0; k < n; ++k) printf(" %08x", (unsigned)rt[k]);
                CoTaskMemFree(rt);
            }
            printf("\n");
        }
    }

    desc_init(&desc, D3DFMT_YUY2);
    for (j = 0; j < ARRAYSIZE(devices); ++j)
    {
        char what[32];
        memset(&caps, 0xcc, sizeof(caps));
        snprintf(what, sizeof(what), "svc caps dev %u", j);
        print_caps(what, IDirectXVideoProcessorService_GetVideoProcessorCaps(svc, devices[j], &desc, D3DFMT_X8R8G8B8, &caps), &caps);
    }
    printf("svc procamp hr=%08lx\n", IDirectXVideoProcessorService_GetProcAmpRange(svc, devices[0], &desc, D3DFMT_X8R8G8B8, DXVA2_ProcAmp_Brightness, &range));
    printf("svc filter hr=%08lx\n", IDirectXVideoProcessorService_GetFilterPropertyRange(svc, devices[0], &desc, D3DFMT_X8R8G8B8, DXVA2_NoiseFilterLumaLevel, &range));
    printf("svc substreams hr=%08lx\n", IDirectXVideoProcessorService_GetVideoProcessorSubStreamFormats(svc, devices[0], &desc, D3DFMT_X8R8G8B8, NULL, NULL));
    printf("svc register hr=%08lx\n", IDirectXVideoProcessorService_RegisterVideoProcessorSoftwareDevice(svc, NULL));

    proc = (IDirectXVideoProcessor *)0x1;
    hr = IDirectXVideoProcessorService_CreateVideoProcessor(svc, devices[0], &desc, D3DFMT_X8R8G8B8, 16, &proc);
    printf("create proc substreams 16 hr=%08lx\n", hr);

    for (j = 0; j < ARRAYSIZE(devices); ++j)
    {
        GUID g;
        DXVA2_VideoDesc got;
        D3DFORMAT rt = 0;
        UINT subs = 99;
        DXVA2_VideoProcessBltParams params;
        DXVA2_VideoSample samples[4];
        HANDLE complete = NULL;
        char what[32];

        proc = NULL;
        hr = IDirectXVideoProcessorService_CreateVideoProcessor(svc, devices[j], &desc, D3DFMT_A8R8G8B8, 15, &proc);
        printf("create proc dev %u hr=%08lx\n", j, hr);
        if (FAILED(hr))
            continue;
        printf("  params none hr=%08lx\n", IDirectXVideoProcessor_GetCreationParameters(proc, NULL, NULL, NULL, NULL));
        printf("  params subs only hr=%08lx subs %u\n", IDirectXVideoProcessor_GetCreationParameters(proc, NULL, NULL, NULL, &subs), subs);
        memset(&got, 0, sizeof(got));
        hr = IDirectXVideoProcessor_GetCreationParameters(proc, &g, &got, &rt, &subs);
        printf("  params all hr=%08lx", hr);
        print_guid_name(&g);
        printf(" %ux%u format %08x rt %08x subs %u\n", got.SampleWidth, got.SampleHeight, (unsigned)got.Format, (unsigned)rt, subs);
        memset(&caps, 0xcc, sizeof(caps));
        snprintf(what, sizeof(what), "  proc caps");
        print_caps(what, IDirectXVideoProcessor_GetVideoProcessorCaps(proc, &caps), &caps);
        printf("  proc procamp hr=%08lx filter hr=%08lx\n",
               IDirectXVideoProcessor_GetProcAmpRange(proc, DXVA2_ProcAmp_Brightness, &range),
               IDirectXVideoProcessor_GetFilterPropertyRange(proc, DXVA2_NoiseFilterLumaLevel, &range));
        back = NULL;
        hr = IDirectXVideoProcessor_GetVideoProcessorService(proc, &back);
        printf("  proc service hr=%08lx same %d\n", hr, back == svc);
        if (back) IDirectXVideoProcessorService_Release(back);
        hr = IDirectXVideoProcessor_QueryInterface(proc, &IID_IUnknown, (void **)&unk);
        printf("  proc qi unk hr=%08lx same %d\n", hr, (void *)unk == (void *)proc);
        if (SUCCEEDED(hr)) IUnknown_Release(unk);
        hr = IDirectXVideoProcessor_QueryInterface(proc, &IID_IDirectXVideoProcessorService, (void **)&unk);
        printf("  proc qi svc hr=%08lx null %d\n", hr, unk == NULL);

        if (j == 0)
        {
            /* The blit: an alpha other than 0xffff is refused before the surface is touched;
             * then a background fill over the target rect and one StretchRect per sample whose
             * destination intersects it (empty and disjoint ones are skipped). */
            memset(&params, 0, sizeof(params));
            memset(samples, 0, sizeof(samples));
            SetRect(&params.TargetRect, 0, 0, 64, 48);
            params.BackgroundColor.Y = 0x1000;
            params.BackgroundColor.Cb = 0x8000;
            params.BackgroundColor.Cr = 0x8000;
            params.BackgroundColor.Alpha = 0xfffe;
            printf("  blit alpha fffe hr=%08lx\n", IDirectXVideoProcessor_VideoProcessBlt(proc, &fake_surface, &params, samples, 0, &complete));
            params.BackgroundColor.Alpha = 0xffff;
            samples[0].SrcSurface = &fake_surface;
            SetRect(&samples[0].SrcRect, 0, 0, 32, 24);
            SetRect(&samples[0].DstRect, 10, 10, 100, 30);
            samples[1].SrcSurface = &fake_surface;
            SetRect(&samples[1].SrcRect, 1, 2, 3, 4);
            SetRect(&samples[1].DstRect, 64, 0, 80, 48);
            samples[2].SrcSurface = &fake_surface;
            SetRect(&samples[2].SrcRect, 5, 6, 7, 8);
            SetRect(&samples[2].DstRect, 5, 5, 5, 20);
            samples[3].SrcSurface = &fake_surface;
            SetRect(&samples[3].SrcRect, 0, 0, 8, 8);
            SetRect(&samples[3].DstRect, -10, -10, 4, 4);
            hr = IDirectXVideoProcessor_VideoProcessBlt(proc, &fake_surface, &params, samples, 4, &complete);
            printf("  blit black hr=%08lx\n", hr);
            /* In-range colours: these convert exactly the same in both. */
            {
                static const WORD ycbcr[][3] = {
                    { 0x1000, 0x8000, 0x8000 }, { 0x7e00, 0x8000, 0x8000 }, { 0x5100, 0x5a00, 0xf000 },
                    { 0x9100, 0x3600, 0x2200 }, { 0x2900, 0xf000, 0x6e00 }, { 0xa000, 0x7000, 0x9000 },
                };
                unsigned int c;
                for (c = 0; c < ARRAYSIZE(ycbcr); ++c)
                {
                    params.BackgroundColor.Y = ycbcr[c][0];
                    params.BackgroundColor.Cb = ycbcr[c][1];
                    params.BackgroundColor.Cr = ycbcr[c][2];
                    hr = IDirectXVideoProcessor_VideoProcessBlt(proc, &fake_surface, &params, samples, 0, &complete);
                    printf("  blit ycbcr %04x %04x %04x hr=%08lx\n", ycbcr[c][0], ycbcr[c][1], ycbcr[c][2], hr);
                }
            }
        }
        printf("  proc release %lu\n", IDirectXVideoProcessor_Release(proc));
    }
}

static void manager_logic(void)
{
    IDirect3DDeviceManager9 *mgr;
    IDirect3DDevice9 *dev;
    IDirectXVideoProcessorService *svc;
    IUnknown *unk;
    HANDLE h1, h2, h3, h;
    UINT token = 0;
    HRESULT hr;

    if (!(mgr = new_manager(&token)))
        return;
    hr = IDirect3DDeviceManager9_QueryInterface(mgr, &IID_IUnknown, (void **)&unk);
    printf("mgr qi unk hr=%08lx same %d\n", hr, (void *)unk == (void *)mgr);
    if (SUCCEEDED(hr)) IUnknown_Release(unk);
    hr = IDirect3DDeviceManager9_QueryInterface(mgr, &IID_IDirectXVideoProcessorService, (void **)&unk);
    printf("mgr qi svc hr=%08lx null %d\n", hr, unk == NULL);

    /* No device yet. */
    h = (HANDLE)0x55;
    hr = IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h);
    printf("open before reset hr=%08lx h %lu\n", hr, H(h));
    dev = NULL;
    printf("lock before reset hr=%08lx\n", IDirect3DDeviceManager9_LockDevice(mgr, (HANDLE)1, &dev, FALSE));
    printf("test before reset hr=%08lx\n", IDirect3DDeviceManager9_TestDevice(mgr, (HANDLE)1));
    printf("close before reset hr=%08lx\n", IDirect3DDeviceManager9_CloseDeviceHandle(mgr, (HANDLE)1));
    printf("unlock before reset hr=%08lx\n", IDirect3DDeviceManager9_UnlockDevice(mgr, (HANDLE)1, FALSE));
    printf("unlock null before reset hr=%08lx\n", IDirect3DDeviceManager9_UnlockDevice(mgr, NULL, FALSE));
    printf("reset bad token hr=%08lx\n", IDirect3DDeviceManager9_ResetDevice(mgr, &fake_device, token + 1));
    printf("reset hr=%08lx\n", IDirect3DDeviceManager9_ResetDevice(mgr, &fake_device, token));
    counts("after reset");

    IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h1);
    IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h2);
    hr = IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h3);
    printf("open three hr=%08lx handles %lu %lu %lu\n", hr, H(h1), H(h2), H(h3));
    printf("test h1 hr=%08lx null hr=%08lx past hr=%08lx\n", IDirect3DDeviceManager9_TestDevice(mgr, h1),
           IDirect3DDeviceManager9_TestDevice(mgr, NULL), IDirect3DDeviceManager9_TestDevice(mgr, (HANDLE)4));

    /* Closing the LAST handle shrinks the table, so its value then reads as out of range. */
    printf("close h3 hr=%08lx\n", IDirect3DDeviceManager9_CloseDeviceHandle(mgr, h3));
    printf("test h3 hr=%08lx close again hr=%08lx\n", IDirect3DDeviceManager9_TestDevice(mgr, h3),
           IDirect3DDeviceManager9_CloseDeviceHandle(mgr, h3));
    hr = IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h3);
    printf("reopen hr=%08lx h %lu\n", hr, H(h3));

    /* Lock / unlock, with a saved state that the next lock applies and releases. */
    dev = NULL;
    hr = IDirect3DDeviceManager9_LockDevice(mgr, h1, &dev, FALSE);
    printf("lock h1 hr=%08lx same %d\n", hr, dev == &fake_device);
    if (dev) IDirect3DDevice9_Release(dev);
    dev = NULL;
    printf("lock h2 nonblock hr=%08lx null %d\n", IDirect3DDeviceManager9_LockDevice(mgr, h2, &dev, FALSE), dev == NULL);
    printf("unlock h2 hr=%08lx\n", IDirect3DDeviceManager9_UnlockDevice(mgr, h2, FALSE));
    printf("close locked h1 hr=%08lx\n", IDirect3DDeviceManager9_CloseDeviceHandle(mgr, h1));
    printf("lock h2 after close hr=%08lx\n", IDirect3DDeviceManager9_LockDevice(mgr, h2, &dev, FALSE));
    printf("unlock h2 savestate hr=%08lx\n", IDirect3DDeviceManager9_UnlockDevice(mgr, h2, TRUE));
    if (dev) IDirect3DDevice9_Release(dev);
    counts("after save");
    dev = NULL;
    printf("relock h2 hr=%08lx\n", IDirect3DDeviceManager9_LockDevice(mgr, h2, &dev, TRUE));
    if (dev) IDirect3DDevice9_Release(dev);
    counts("after restore");
    printf("unlock h2 hr=%08lx\n", IDirect3DDeviceManager9_UnlockDevice(mgr, h2, FALSE));

    /* The video service, through a handle. */
    svc = NULL;
    printf("service closed h1 hr=%08lx\n", IDirect3DDeviceManager9_GetVideoService(mgr, h1, &IID_IDirectXVideoProcessorService, (void **)&svc));
    printf("service null hr=%08lx\n", IDirect3DDeviceManager9_GetVideoService(mgr, NULL, &IID_IDirectXVideoProcessorService, (void **)&svc));
    hr = IDirect3DDeviceManager9_GetVideoService(mgr, h2, &IID_IDirectXVideoProcessorService, (void **)&svc);
    printf("service h2 hr=%08lx\n", hr);
    if (SUCCEEDED(hr))
    {
        processor_service(svc);
        printf("svc release %lu\n", IDirectXVideoProcessorService_Release(svc));
    }

    /* A new device invalidates every open handle until it is closed and reopened. */
    printf("reset again hr=%08lx\n", IDirect3DDeviceManager9_ResetDevice(mgr, &fake_device, token));
    counts("after second reset");
    dev = NULL;
    printf("invalid: test hr=%08lx lock hr=%08lx service hr=%08lx\n", IDirect3DDeviceManager9_TestDevice(mgr, h2),
           IDirect3DDeviceManager9_LockDevice(mgr, h2, &dev, FALSE),
           IDirect3DDeviceManager9_GetVideoService(mgr, h2, &IID_IDirectXVideoProcessorService, (void **)&svc));
    printf("close invalid h2 hr=%08lx\n", IDirect3DDeviceManager9_CloseDeviceHandle(mgr, h2));
    printf("close h3 hr=%08lx\n", IDirect3DDeviceManager9_CloseDeviceHandle(mgr, h3));
    printf("mgr addref %lu release %lu\n", IDirect3DDeviceManager9_AddRef(mgr), IDirect3DDeviceManager9_Release(mgr));
    printf("mgr release %lu\n", IDirect3DDeviceManager9_Release(mgr));
    counts("after manager release");
}

static void create_video_service(void)
{
    IUnknown *unk = (IUnknown *)0x1;
    HRESULT hr;

    hr = pCreateSvc(&fake_device, &IID_IDirectXVideoProcessorService, (void **)&unk);
    printf("create service processor hr=%08lx\n", hr);
    counts("  holding service");
    if (SUCCEEDED(hr)) printf("  release %lu\n", IUnknown_Release(unk));
    hr = pCreateSvc(&fake_device, &IID_IDirectXVideoDecoderService, (void **)&unk);
    printf("create service decoder hr=%08lx\n", hr);
    if (SUCCEEDED(hr)) printf("  release %lu\n", IUnknown_Release(unk));
    unk = (IUnknown *)0x1;
    hr = pCreateSvc(&fake_device, &IID_IDirect3DDevice9, (void **)&unk);
    printf("create service device hr=%08lx null %d\n", hr, unk == NULL);
    counts("after create service");
}

/* The monitor API is all stubs: FALSE + ERROR_CALL_NOT_IMPLEMENTED, or E_NOTIMPL. Each is
 * called at its exact stdcall arity, so a wrong argument count would unbalance the stack on
 * i386 and show up in the next line. */
typedef BOOL(WINAPI *B1)(void *);
typedef BOOL(WINAPI *B2)(void *, void *);
typedef BOOL(WINAPI *B3)(void *, void *, void *);
typedef BOOL(WINAPI *B4)(void *, void *, void *, void *);
typedef BOOL(WINAPI *B5)(void *, void *, void *, void *, void *);

static void stubs(void)
{
    static const struct { const char *name; int arity; int hresult; } fns[] = {
        { "CapabilitiesRequestAndCapabilitiesReply", 3, 0 }, { "DegaussMonitor", 1, 0 },
        { "DestroyPhysicalMonitor", 1, 0 }, { "DestroyPhysicalMonitors", 2, 0 },
        { "GetCapabilitiesStringLength", 2, 0 }, { "GetMonitorBrightness", 4, 0 },
        { "GetMonitorCapabilities", 3, 0 }, { "GetMonitorColorTemperature", 2, 0 },
        { "GetMonitorContrast", 4, 0 }, { "GetMonitorDisplayAreaPosition", 5, 0 },
        { "GetMonitorDisplayAreaSize", 5, 0 }, { "GetMonitorRedGreenOrBlueDrive", 5, 0 },
        { "GetMonitorRedGreenOrBlueGain", 5, 0 }, { "GetMonitorTechnologyType", 2, 0 },
        { "GetNumberOfPhysicalMonitorsFromHMONITOR", 2, 0 }, { "GetNumberOfPhysicalMonitorsFromIDirect3DDevice9", 2, 1 },
        { "GetPhysicalMonitorsFromHMONITOR", 3, 0 }, { "GetPhysicalMonitorsFromIDirect3DDevice9", 3, 1 },
        { "GetTimingReport", 2, 0 }, { "GetVCPFeatureAndVCPFeatureReply", 5, 0 },
        { "OPMGetVideoOutputsFromHMONITOR", 4, 1 }, { "OPMGetVideoOutputsFromIDirect3DDevice9Object", 4, 1 },
        { "RestoreMonitorFactoryColorDefaults", 1, 0 }, { "RestoreMonitorFactoryDefaults", 1, 0 },
        { "SaveCurrentMonitorSettings", 1, 0 }, { "SaveCurrentSettings", 1, 0 },
        { "SetMonitorBrightness", 2, 0 }, { "SetMonitorColorTemperature", 2, 0 },
        { "SetMonitorContrast", 2, 0 }, { "SetMonitorDisplayAreaPosition", 3, 0 },
        { "SetMonitorDisplayAreaSize", 3, 0 }, { "SetMonitorRedGreenOrBlueDrive", 3, 0 },
        { "SetMonitorRedGreenOrBlueGain", 3, 0 }, { "SetVCPFeature", 3, 0 },
        { "DXVAHD_CreateDevice", 5, 1 },
    };
    DWORD a = 0, b = 0, c = 0;
    unsigned int i;

    for (i = 0; i < ARRAYSIZE(fns); ++i)
    {
        FARPROC f = GetProcAddress(dx_dll, fns[i].name);
        LONG_PTR r = -1;
        if (!f)
        {
            printf("stub %s missing\n", fns[i].name);
            continue;
        }
        SetLastError(0xdeadbeef);
        switch (fns[i].arity)
        {
        case 1: r = ((B1)f)(NULL); break;
        case 2: r = ((B2)f)(NULL, &a); break;
        case 3: r = ((B3)f)(NULL, (void *)1, &a); break;
        case 4: r = ((B4)f)(NULL, &a, &b, &c); break;
        case 5: r = ((B5)f)(NULL, (void *)1, &a, &b, &c); break;
        }
        if (fns[i].hresult)
            printf("stub %s hr=%08lx\n", fns[i].name, (unsigned long)(HRESULT)r);
        else
            printf("stub %s ret %ld err %lu\n", fns[i].name, (long)(BOOL)r, GetLastError());
    }
}

/* The C's slot scan finds the closed handle 2, marks it open, then appends handle 4 anyway;
 * then the same after a reset, where the Rust's reused slot must not stay invalid. */
static void reuse(void)
{
    IDirect3DDeviceManager9 *mgr;
    HANDLE h1, h2, h3, h4;
    UINT token;

    if (!(mgr = new_manager(&token)))
        return;
    IDirect3DDeviceManager9_ResetDevice(mgr, &fake_device, token);
    IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h1);
    IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h2);
    IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h3);
    printf("close middle h%lu hr=%08lx\n", H(h2), IDirect3DDeviceManager9_CloseDeviceHandle(mgr, h2));
    printf("reopen hr=%08lx h %lu\n", IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h4), H(h4));
    printf("slot 2 test hr=%08lx close hr=%08lx\n", IDirect3DDeviceManager9_TestDevice(mgr, (HANDLE)2),
           IDirect3DDeviceManager9_CloseDeviceHandle(mgr, (HANDLE)2));
    printf("slot 4 test hr=%08lx\n", IDirect3DDeviceManager9_TestDevice(mgr, (HANDLE)4));
    /* A reset marks every slot invalid, closed ones included; a slot reused after it must be
     * a fresh handle, not an invalid one. */
    printf("reset hr=%08lx\n", IDirect3DDeviceManager9_ResetDevice(mgr, &fake_device, token));
    printf("close h1 hr=%08lx\n", IDirect3DDeviceManager9_CloseDeviceHandle(mgr, h1));
    printf("reopen after reset hr=%08lx h %lu\n", IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h4), H(h4));
    printf("  test hr=%08lx\n", IDirect3DDeviceManager9_TestDevice(mgr, h4));
    printf("mgr release %lu\n", IDirect3DDeviceManager9_Release(mgr));
    counts("after reuse");
}

/* Saturated colours: r/g/b fall outside 0..255, where the C's double -> BYTE is undefined. */
static void colors(void)
{
    static const WORD ycbcr[][3] = {
        { 0xeb00, 0x8000, 0xf000 }, { 0xeb00, 0xf000, 0x1000 }, { 0x1000, 0x1000, 0x1000 }, { 0xff00, 0xff00, 0xff00 },
    };
    IDirect3DDeviceManager9 *mgr;
    IDirectXVideoProcessorService *svc = NULL;
    IDirectXVideoProcessor *proc = NULL;
    DXVA2_VideoProcessBltParams params;
    DXVA2_VideoDesc desc;
    HANDLE h, complete;
    UINT token;
    unsigned int c;

    if (!(mgr = new_manager(&token)))
        return;
    IDirect3DDeviceManager9_ResetDevice(mgr, &fake_device, token);
    IDirect3DDeviceManager9_OpenDeviceHandle(mgr, &h);
    IDirect3DDeviceManager9_GetVideoService(mgr, h, &IID_IDirectXVideoProcessorService, (void **)&svc);
    desc_init(&desc, D3DFMT_YUY2);
    if (svc && SUCCEEDED(IDirectXVideoProcessorService_CreateVideoProcessor(svc, &DXVA2_VideoProcSoftwareDevice, &desc,
                                                                            D3DFMT_X8R8G8B8, 0, &proc)))
    {
        memset(&params, 0, sizeof(params));
        SetRect(&params.TargetRect, 0, 0, 8, 8);
        params.BackgroundColor.Alpha = 0xffff;
        for (c = 0; c < ARRAYSIZE(ycbcr); ++c)
        {
            params.BackgroundColor.Y = ycbcr[c][0];
            params.BackgroundColor.Cb = ycbcr[c][1];
            params.BackgroundColor.Cr = ycbcr[c][2];
            printf("blit ycbcr %04x %04x %04x hr=%08lx\n", ycbcr[c][0], ycbcr[c][1], ycbcr[c][2],
                   IDirectXVideoProcessor_VideoProcessBlt(proc, &fake_surface, &params, NULL, 0, &complete));
        }
        IDirectXVideoProcessor_Release(proc);
    }
    if (svc) IDirectXVideoProcessorService_Release(svc);
    IDirect3DDeviceManager9_Release(mgr);
}

int main(int argc, char **argv)
{
    const char *mode = argc > 1 ? argv[1] : "logic";

    dx_load(L"dxva2");
    fakes_init();
    pCreateMgr = (CREATEMGR)GetProcAddress(dx_dll, "DXVA2CreateDirect3DDeviceManager9");
    pCreateSvc = (CREATESVC)GetProcAddress(dx_dll, "DXVA2CreateVideoService");
    printf("mode %s exports %d %d\n", mode, pCreateMgr != NULL, pCreateSvc != NULL);
    if (!pCreateMgr || !pCreateSvc)
        return 1;

    if (!strcmp(mode, "reuse"))
        reuse();
    else if (!strcmp(mode, "colors"))
        colors();
    else
    {
        manager_logic();
        create_video_service();
        stubs();
    }
    printf("probe done\n");
    return 0;
}
