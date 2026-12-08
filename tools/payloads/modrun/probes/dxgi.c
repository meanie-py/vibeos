/* modrun probe: dxgi (dll/directx/wine/dxgi -> dxgi-rust) against its pre-flip C.
 *
 * Both variants run on their own wined3d (dx_wined3d), on the no3d renderer, so every
 * difference is dxgi's: the factory's create flags and interface ladder, adapter enumeration
 * and its descriptions (DXGI_ADAPTER_DESC1..3 from the wined3d adapter identifier), output
 * enumeration, the display-mode list across formats and flags (the wined3d <-> DXGI format
 * tables in utils.c), FindClosestMatchingMode, private data, window association and the
 * feature checks. Values only: no pointer, handle or LUID value is printed (a LUID is
 * allocated per process), only whether it round-trips through EnumAdapterByLuid. */
#include "dx_probe.h"
#include <dxgi1_6.h>
#include <d3d10.h>
#include <d3d11.h>

typedef HRESULT(WINAPI *CREATE)(REFIID, void **);
typedef HRESULT(WINAPI *CREATE2)(UINT, REFIID, void **);
typedef HRESULT(WINAPI *DEBUG1)(UINT, REFIID, void **);

static const DXGI_FORMAT formats[] = {
    DXGI_FORMAT_UNKNOWN, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, DXGI_FORMAT_B8G8R8X8_UNORM,
    DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_B5G6R5_UNORM,
    DXGI_FORMAT_B5G5R5A1_UNORM, DXGI_FORMAT_R32G32B32A32_FLOAT, DXGI_FORMAT_D24_UNORM_S8_UINT,
    DXGI_FORMAT_BC1_UNORM, DXGI_FORMAT_R8_UNORM, DXGI_FORMAT_A8_UNORM,
    DXGI_FORMAT_B4G4R4A4_UNORM, DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM, (DXGI_FORMAT)200,
};
#define NFMT (sizeof(formats) / sizeof(formats[0]))

static const IID *const factory_iids[] = {
    &IID_IUnknown, &IID_IDXGIObject, &IID_IDXGIFactory, &IID_IDXGIFactory1, &IID_IDXGIFactory2,
    &IID_IDXGIFactory3, &IID_IDXGIFactory4, &IID_IDXGIFactory5, &IID_IDXGIFactory6,
    &IID_IDXGIFactory7, &IID_IDXGIAdapter, &IID_ID3D10Device,
};
static const IID *const adapter_iids[] = {
    &IID_IUnknown, &IID_IDXGIObject, &IID_IDXGIAdapter, &IID_IDXGIAdapter1, &IID_IDXGIAdapter2,
    &IID_IDXGIAdapter3, &IID_IDXGIAdapter4, &IID_IDXGIFactory, &IID_IDXGIOutput,
};
static const IID *const output_iids[] = {
    &IID_IUnknown, &IID_IDXGIObject, &IID_IDXGIOutput, &IID_IDXGIOutput1, &IID_IDXGIOutput2,
    &IID_IDXGIOutput3, &IID_IDXGIOutput4, &IID_IDXGIOutput5, &IID_IDXGIOutput6,
    &IID_IDXGIAdapter,
};

static void qi_ladder(const char *tag, IUnknown *obj, const IID *const *iids, size_t n)
{
    size_t i;
    for (i = 0; i < n; i++)
    {
        IUnknown *out = (IUnknown *)(ULONG_PTR)1;
        HRESULT hr = IUnknown_QueryInterface(obj, iids[i], (void **)&out);
        printf("%s qi[%u] hr=%08lx out=%d\n", tag, (unsigned)i, (unsigned long)hr,
               out == NULL ? 0 : out == (IUnknown *)(ULONG_PTR)1 ? 2 : 1);
        if (SUCCEEDED(hr) && out)
            IUnknown_Release(out);
    }
}

static void wstr(const char *tag, const WCHAR *s, size_t max)
{
    size_t i;
    printf("%s \"", tag);
    for (i = 0; i < max && s[i]; i++)
        printf("%c", s[i] < 0x80 ? (char)s[i] : '?');
    printf("\" len=%u\n", (unsigned)i);
}

static void private_data(IDXGIObject *obj)
{
    static const GUID key = {0x1a2b3c4d, 0x1111, 0x2222, {1, 2, 3, 4, 5, 6, 7, 8}};
    DWORD value = 0xfeedbeef, got = 0;
    UINT size;

    HR("priv set", IDXGIObject_SetPrivateData(obj, &key, sizeof(value), &value));
    size = sizeof(got);
    HR("priv get", IDXGIObject_GetPrivateData(obj, &key, &size, &got));
    printf("priv value %08lx size %u\n", (unsigned long)got, size);
    size = 1;
    HR("priv get small", IDXGIObject_GetPrivateData(obj, &key, &size, &got));
    printf("priv small size %u\n", size);
    size = 0;
    HR("priv get size", IDXGIObject_GetPrivateData(obj, &key, &size, NULL));
    printf("priv need size %u\n", size);
    HR("priv clear", IDXGIObject_SetPrivateData(obj, &key, 0, NULL));
    size = sizeof(got);
    HR("priv get gone", IDXGIObject_GetPrivateData(obj, &key, &size, &got));
    HR("priv iface", IDXGIObject_SetPrivateDataInterface(obj, &key, (IUnknown *)obj));
    HR("priv iface clear", IDXGIObject_SetPrivateDataInterface(obj, &key, NULL));
}

static void modes(IDXGIOutput *output)
{
    static const UINT flags[] = {0, DXGI_ENUM_MODES_INTERLACED, DXGI_ENUM_MODES_SCALING,
                                 DXGI_ENUM_MODES_STEREO};
    size_t f, g;
    for (f = 0; f < NFMT; f++)
        for (g = 0; g < sizeof(flags) / sizeof(flags[0]); g++)
        {
            UINT count = 0, got;
            DXGI_MODE_DESC *list;
            HRESULT hr = IDXGIOutput_GetDisplayModeList(output, formats[f], flags[g], &count, NULL);
            printf("modes fmt=%u flags=%x hr=%08lx count=%u", formats[f], flags[g],
                   (unsigned long)hr, count);
            if (SUCCEEDED(hr) && count)
            {
                got = count;
                list = calloc(count, sizeof(*list));
                hr = IDXGIOutput_GetDisplayModeList(output, formats[f], flags[g], &got, list);
                printf(" list hr=%08lx got=%u hash=%08lx", (unsigned long)hr, got,
                       dx_hash(list, got * sizeof(*list)));
                if (count > 1)
                {
                    got = 1;
                    hr = IDXGIOutput_GetDisplayModeList(output, formats[f], flags[g], &got, list);
                    printf(" short hr=%08lx got=%u", (unsigned long)hr, got);
                }
                free(list);
            }
            printf("\n");
        }
}

static void closest(IDXGIOutput *output)
{
    static const struct { UINT w, h, num, den; DXGI_FORMAT fmt; } want[] = {
        {640, 480, 60, 1, DXGI_FORMAT_R8G8B8A8_UNORM},
        {800, 600, 0, 0, DXGI_FORMAT_B8G8R8A8_UNORM},
        {0, 0, 0, 0, DXGI_FORMAT_R8G8B8A8_UNORM},
        {1023, 767, 75, 1, DXGI_FORMAT_R8G8B8A8_UNORM},
        {100000, 100000, 60, 1, DXGI_FORMAT_R8G8B8A8_UNORM},
        {800, 600, 60, 1, DXGI_FORMAT_UNKNOWN},
        {800, 600, 60, 1, DXGI_FORMAT_BC1_UNORM},
    };
    size_t i;
    for (i = 0; i < sizeof(want) / sizeof(want[0]); i++)
    {
        DXGI_MODE_DESC in, out;
        memset(&in, 0, sizeof(in));
        memset(&out, 0xcc, sizeof(out));
        in.Width = want[i].w;
        in.Height = want[i].h;
        in.RefreshRate.Numerator = want[i].num;
        in.RefreshRate.Denominator = want[i].den;
        in.Format = want[i].fmt;
        HR("closest", IDXGIOutput_FindClosestMatchingMode(output, &in, &out, NULL));
        dx_words("  mode", &out, sizeof(out));
    }
}

static void output_probe(IDXGIOutput *output, unsigned idx)
{
    DXGI_OUTPUT_DESC desc;
    DXGI_GAMMA_CONTROL_CAPABILITIES gamma;
    IDXGIOutput1 *output1;
    IDXGIOutput6 *output6;
    char tag[32];

    sprintf(tag, "output%u", idx);
    qi_ladder(tag, (IUnknown *)output, output_iids, sizeof(output_iids) / sizeof(output_iids[0]));
    memset(&desc, 0, sizeof(desc));
    HR("output desc", IDXGIOutput_GetDesc(output, &desc));
    wstr("  name", desc.DeviceName, 32);
    printf("  coords %ld %ld %ld %ld attached %d rotation %u monitor %d\n",
           desc.DesktopCoordinates.left, desc.DesktopCoordinates.top,
           desc.DesktopCoordinates.right, desc.DesktopCoordinates.bottom,
           desc.AttachedToDesktop, desc.Rotation, desc.Monitor != NULL);
    memset(&gamma, 0, sizeof(gamma));
    HR("gamma caps", IDXGIOutput_GetGammaControlCapabilities(output, &gamma));
    printf("  gamma scale %d points %u\n", gamma.ScaleAndOffsetSupported,
           gamma.NumGammaControlPoints);
    modes(output);
    closest(output);
    private_data((IDXGIObject *)output);
    if (SUCCEEDED(IDXGIOutput_QueryInterface(output, &IID_IDXGIOutput1, (void **)&output1)))
    {
        UINT count = 0;
        HRESULT hr = IDXGIOutput1_GetDisplayModeList1(output1, DXGI_FORMAT_R8G8B8A8_UNORM, 0,
                                                      &count, NULL);
        printf("modes1 hr=%08lx count=%u\n", (unsigned long)hr, count);
        IDXGIOutput1_Release(output1);
    }
    if (SUCCEEDED(IDXGIOutput_QueryInterface(output, &IID_IDXGIOutput6, (void **)&output6)))
    {
        DXGI_OUTPUT_DESC1 desc1;
        UINT support = 0xdead;
        memset(&desc1, 0, sizeof(desc1));
        HR("output desc1", IDXGIOutput6_GetDesc1(output6, &desc1));
        printf("  bpc %u colorspace %u primaries %08lx lum %08lx %08lx %08lx\n",
               desc1.BitsPerColor, desc1.ColorSpace, *(DWORD *)&desc1.RedPrimary[0],
               *(DWORD *)&desc1.MinLuminance, *(DWORD *)&desc1.MaxLuminance,
               *(DWORD *)&desc1.MaxFullFrameLuminance);
        HR("hw composition", IDXGIOutput6_CheckHardwareCompositionSupport(output6, &support));
        printf("  hw composition %x\n", support);
        IDXGIOutput6_Release(output6);
    }
}

static void adapter_probe(IDXGIFactory1 *factory, IDXGIAdapter1 *adapter, unsigned idx)
{
    DXGI_ADAPTER_DESC1 desc1;
    LARGE_INTEGER umd;
    IDXGIAdapter3 *adapter3;
    IDXGIAdapter4 *adapter4;
    IDXGIFactory6 *factory6;
    IDXGIOutput *output;
    IUnknown *parent;
    unsigned o;
    char tag[32];

    sprintf(tag, "adapter%u", idx);
    qi_ladder(tag, (IUnknown *)adapter, adapter_iids, sizeof(adapter_iids) / sizeof(adapter_iids[0]));
    memset(&desc1, 0, sizeof(desc1));
    HR("adapter desc1", IDXGIAdapter1_GetDesc1(adapter, &desc1));
    wstr("  description", desc1.Description, 128);
    printf("  ids %04x %04x %08x %02x mem %lu %lu %lu flags %x luid %d\n", desc1.VendorId,
           desc1.DeviceId, desc1.SubSysId, desc1.Revision, (unsigned long)desc1.DedicatedVideoMemory,
           (unsigned long)desc1.DedicatedSystemMemory, (unsigned long)desc1.SharedSystemMemory,
           desc1.Flags, desc1.AdapterLuid.LowPart || desc1.AdapterLuid.HighPart);
    umd.QuadPart = 0;
    HR("support d3d10", IDXGIAdapter1_CheckInterfaceSupport(adapter, &IID_ID3D10Device, &umd));
    HR("support d3d11", IDXGIAdapter1_CheckInterfaceSupport(adapter, &IID_ID3D11Device, &umd));
    HR("support dxgi", IDXGIAdapter1_CheckInterfaceSupport(adapter, &IID_IDXGIAdapter, &umd));
    HR("adapter parent", IDXGIAdapter1_GetParent(adapter, &IID_IDXGIFactory1, (void **)&parent));
    if (parent)
        printf("  parent is factory %d\n", parent == (IUnknown *)factory), IUnknown_Release(parent);

    if (SUCCEEDED(IDXGIAdapter1_QueryInterface(adapter, &IID_IDXGIAdapter3, (void **)&adapter3)))
    {
        static const DXGI_MEMORY_SEGMENT_GROUP groups[] = {DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
                                                           DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL,
                                                           (DXGI_MEMORY_SEGMENT_GROUP)7};
        size_t g;
        for (g = 0; g < sizeof(groups) / sizeof(groups[0]); g++)
        {
            DXGI_QUERY_VIDEO_MEMORY_INFO info;
            memset(&info, 0xcc, sizeof(info));
            HR("vidmem query", IDXGIAdapter3_QueryVideoMemoryInfo(adapter3, 0, groups[g], &info));
            printf("  budget %lx usage %lx\n", (unsigned long)(info.Budget >> 20),
                   (unsigned long)(info.CurrentUsage >> 20));
            HR("vidmem reserve", IDXGIAdapter3_SetVideoMemoryReservation(adapter3, 0, groups[g], 1 << 20));
        }
        HR("vidmem node1", IDXGIAdapter3_QueryVideoMemoryInfo(adapter3, 1, DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
                                                             &(DXGI_QUERY_VIDEO_MEMORY_INFO){0}));
        IDXGIAdapter3_Release(adapter3);
    }
    if (SUCCEEDED(IDXGIAdapter1_QueryInterface(adapter, &IID_IDXGIAdapter4, (void **)&adapter4)))
    {
        DXGI_ADAPTER_DESC3 desc3;
        memset(&desc3, 0, sizeof(desc3));
        HR("adapter desc3", IDXGIAdapter4_GetDesc3(adapter4, &desc3));
        printf("  desc3 flags %x preempt %u %u\n", desc3.Flags,
               desc3.GraphicsPreemptionGranularity, desc3.ComputePreemptionGranularity);
        IDXGIAdapter4_Release(adapter4);
    }
    {
        IDXGIAdapter1 *again = NULL;
        HR("by luid", IDXGIFactory4_EnumAdapterByLuid((IDXGIFactory4 *)factory, desc1.AdapterLuid,
                                                      &IID_IDXGIAdapter1, (void **)&again));
        if (again)
        {
            DXGI_ADAPTER_DESC1 d;
            IDXGIAdapter1_GetDesc1(again, &d);
            /* Field by field, never memcmp: the C fills a stack-local DXGI_ADAPTER_DESC3 and
             * copies it out whole, so Description past its NUL is uninitialized stack and two
             * calls differ there (the Rust zeroes its local, so it never leaks those bytes). */
            printf("  by luid same %d\n",
                   !wcscmp(d.Description, desc1.Description) && d.VendorId == desc1.VendorId
                       && d.DeviceId == desc1.DeviceId && d.SubSysId == desc1.SubSysId
                       && d.Revision == desc1.Revision && d.Flags == desc1.Flags
                       && d.DedicatedVideoMemory == desc1.DedicatedVideoMemory
                       && d.SharedSystemMemory == desc1.SharedSystemMemory
                       && !memcmp(&d.AdapterLuid, &desc1.AdapterLuid, sizeof(LUID)));
            IDXGIAdapter1_Release(again);
        }
    }
    if (SUCCEEDED(IDXGIFactory1_QueryInterface(factory, &IID_IDXGIFactory6, (void **)&factory6)))
    {
        static const DXGI_GPU_PREFERENCE prefs[] = {DXGI_GPU_PREFERENCE_UNSPECIFIED,
                                                    DXGI_GPU_PREFERENCE_MINIMUM_POWER,
                                                    DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
                                                    (DXGI_GPU_PREFERENCE)9};
        size_t p;
        for (p = 0; p < sizeof(prefs) / sizeof(prefs[0]); p++)
        {
            IDXGIAdapter *a = NULL;
            HR("by preference", IDXGIFactory6_EnumAdapterByGpuPreference(factory6, 0, prefs[p],
                                                                        &IID_IDXGIAdapter, (void **)&a));
            if (a)
                IDXGIAdapter_Release(a);
        }
        IDXGIFactory6_Release(factory6);
    }

    for (o = 0; o < 3; o++)
    {
        output = NULL;
        HRESULT hr = IDXGIAdapter1_EnumOutputs(adapter, o, &output);
        printf("enum output %u hr=%08lx\n", o, (unsigned long)hr);
        if (FAILED(hr))
            break;
        output_probe(output, o);
        printf("output release %lu\n", IDXGIOutput_Release(output));
    }
    private_data((IDXGIObject *)adapter);
}

static void factory_probe(IDXGIFactory1 *factory, HWND hwnd)
{
    IDXGIFactory5 *factory5;
    IDXGIFactory2 *factory2;
    IDXGIFactory3 *factory3;
    IDXGIAdapter1 *adapter;
    HWND assoc;
    unsigned i;

    qi_ladder("factory", (IUnknown *)factory, factory_iids, sizeof(factory_iids) / sizeof(factory_iids[0]));
    printf("factory current %d\n", IDXGIFactory1_IsCurrent(factory));
    private_data((IDXGIObject *)factory);
    {
        static const UINT flags[] = {0, DXGI_MWA_NO_WINDOW_CHANGES, DXGI_MWA_NO_ALT_ENTER,
                                     DXGI_MWA_NO_PRINT_SCREEN, DXGI_MWA_VALID, 0x80};
        size_t f;
        for (f = 0; f < sizeof(flags) / sizeof(flags[0]); f++)
        {
            HR("window assoc", IDXGIFactory1_MakeWindowAssociation(factory, hwnd, flags[f]));
            assoc = (HWND)(ULONG_PTR)1;
            HR("get assoc", IDXGIFactory1_GetWindowAssociation(factory, &assoc));
            printf("  assoc is window %d null %d\n", assoc == hwnd, assoc == NULL);
        }
        HR("window assoc null", IDXGIFactory1_MakeWindowAssociation(factory, NULL, 0));
    }
    if (SUCCEEDED(IDXGIFactory1_QueryInterface(factory, &IID_IDXGIFactory2, (void **)&factory2)))
    {
        DWORD cookie = 0;
        printf("stereo %d\n", IDXGIFactory2_IsWindowedStereoEnabled(factory2));
        HR("occlusion window", IDXGIFactory2_RegisterOcclusionStatusWindow(factory2, hwnd, WM_USER, &cookie));
        HR("stereo event", IDXGIFactory2_RegisterStereoStatusEvent(factory2, NULL, &cookie));
        IDXGIFactory2_Release(factory2);
    }
    if (SUCCEEDED(IDXGIFactory1_QueryInterface(factory, &IID_IDXGIFactory3, (void **)&factory3)))
    {
        printf("creation flags %x\n", IDXGIFactory3_GetCreationFlags(factory3));
        IDXGIFactory3_Release(factory3);
    }
    if (SUCCEEDED(IDXGIFactory1_QueryInterface(factory, &IID_IDXGIFactory5, (void **)&factory5)))
    {
        BOOL tearing = 7;
        HR("tearing", IDXGIFactory5_CheckFeatureSupport(factory5, DXGI_FEATURE_PRESENT_ALLOW_TEARING,
                                                        &tearing, sizeof(tearing)));
        printf("  tearing %d\n", tearing);
        HR("tearing small", IDXGIFactory5_CheckFeatureSupport(factory5, DXGI_FEATURE_PRESENT_ALLOW_TEARING,
                                                              &tearing, 1));
        HR("feature bogus", IDXGIFactory5_CheckFeatureSupport(factory5, (DXGI_FEATURE)5, &tearing,
                                                              sizeof(tearing)));
        IDXGIFactory5_Release(factory5);
    }
    {
        IDXGIAdapter *warp = NULL;
        HR("warp", IDXGIFactory4_EnumWarpAdapter((IDXGIFactory4 *)factory, &IID_IDXGIAdapter, (void **)&warp));
        if (warp)
            IDXGIAdapter_Release(warp);
        HR("software adapter", IDXGIFactory1_CreateSoftwareAdapter(factory, NULL, (IDXGIAdapter **)&warp));
    }
    for (i = 0; i < 3; i++)
    {
        adapter = NULL;
        HRESULT hr = IDXGIFactory1_EnumAdapters1(factory, i, &adapter);
        printf("enum adapter %u hr=%08lx\n", i, (unsigned long)hr);
        if (FAILED(hr))
            break;
        adapter_probe(factory, adapter, i);
        printf("adapter release %lu\n", IDXGIAdapter1_Release(adapter));
    }
    {
        IDXGIAdapter *plain = NULL;
        HR("enum adapters", IDXGIFactory1_EnumAdapters(factory, 0, &plain));
        if (plain)
            IDXGIAdapter_Release(plain);
    }
}

int main(int argc, char **argv)
{
    CREATE create, create1;
    CREATE2 create2;
    DEBUG1 debug1;
    IDXGIFactory1 *factory = NULL;
    IUnknown *obj;
    HWND hwnd;

    dx_renderer(argc, argv);
    dx_load(L"dxgi");
    dx_wined3d();
    create = (CREATE)dx_proc("CreateDXGIFactory");
    create1 = (CREATE)dx_proc("CreateDXGIFactory1");
    create2 = (CREATE2)dx_proc("CreateDXGIFactory2");
    debug1 = (DEBUG1)dx_proc("DXGIGetDebugInterface1");

    obj = NULL;
    HR("create factory", create(&IID_IDXGIFactory, (void **)&obj));
    if (obj)
        printf("factory release %lu\n", IUnknown_Release(obj));
    obj = NULL;
    HR("create factory bad iid", create(&IID_IDXGIAdapter, (void **)&obj));
    printf("  out null %d\n", obj == NULL);
    obj = NULL;
    HR("create2 debug", create2(DXGI_CREATE_FACTORY_DEBUG, &IID_IDXGIFactory2, (void **)&obj));
    if (obj)
        IUnknown_Release(obj);
    obj = NULL;
    HR("create2 bad flags", create2(0x80, &IID_IDXGIFactory2, (void **)&obj));
    if (obj)
        IUnknown_Release(obj);
    obj = NULL;
    HR("debug1", debug1(0, &IID_IUnknown, (void **)&obj));
    HR("debug1 flags", debug1(1, &IID_IUnknown, (void **)&obj));

    HR("create factory1", create1(&IID_IDXGIFactory1, (void **)&factory));
    if (!factory)
        return DONE();
    hwnd = dx_window();
    factory_probe(factory, hwnd);
    printf("factory1 release %lu\n", IDXGIFactory1_Release(factory));
    DestroyWindow(hwnd);
    return DONE();
}
