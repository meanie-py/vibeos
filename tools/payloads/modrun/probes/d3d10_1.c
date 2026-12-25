/* modrun probe: d3d10_1 (dll/directx/wine/d3d10_1 -> d3d10_1-rust) against its pre-flip C.
 *
 * d3d10_1 is two exports over one helper: pick an adapter (the caller's, or one from a fresh
 * DXGI factory chosen by driver type), hand it to d3d10core, and optionally wrap a swap chain
 * around the device. Creating a real device needs a GPU the VM does not have, so this grades
 * every path that ends BEFORE d3d10core: argument checks, out-parameter clearing, a caller
 * adapter whose GetParent fails (a fake that counts its references -- no AddRef may leak), the
 * software type without a rasterizer, the reference type without d3d10ref.dll, and a driver
 * type no branch takes. Both variants print values only, so the outputs must match. */
#include "dx_probe.h"
#include <objbase.h>
#include <d3d10_1.h>

typedef HRESULT (WINAPI *CREATE1)(IDXGIAdapter *, D3D10_DRIVER_TYPE, HMODULE, UINT,
                                  D3D10_FEATURE_LEVEL1, UINT, ID3D10Device1 **);
typedef HRESULT (WINAPI *CREATESC1)(IDXGIAdapter *, D3D10_DRIVER_TYPE, HMODULE, UINT,
                                    D3D10_FEATURE_LEVEL1, UINT, DXGI_SWAP_CHAIN_DESC *,
                                    IDXGISwapChain **, ID3D10Device1 **);
static CREATE1 pCreate1;
static CREATESC1 pCreateSC1;

/* ---- a caller adapter whose factory cannot be reached ------------------------------------ */

static LONG adapter_refs, parent_calls;
static IDXGIAdapterVtbl adapter_vtbl;
static IDXGIAdapter fake_adapter = {&adapter_vtbl};

static HRESULT WINAPI ad_QueryInterface(IDXGIAdapter *iface, REFIID riid, void **obj)
{
    *obj = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI ad_AddRef(IDXGIAdapter *iface) { return InterlockedIncrement(&adapter_refs); }
static ULONG WINAPI ad_Release(IDXGIAdapter *iface) { return InterlockedDecrement(&adapter_refs); }
static HRESULT WINAPI ad_GetParent(IDXGIAdapter *iface, REFIID riid, void **parent)
{
    parent_calls++;
    printf("  adapter GetParent factory-iid %d\n", IsEqualGUID(riid, &IID_IDXGIFactory));
    *parent = NULL;
    return DXGI_ERROR_NOT_FOUND;
}

/* A sentinel the exports must overwrite with NULL. */
#define STALE ((void *)(ULONG_PTR)0x5a5a5a50)

static void create1(const char *tag, IDXGIAdapter *adapter, D3D10_DRIVER_TYPE type, HMODULE swrast,
                    D3D10_FEATURE_LEVEL1 level)
{
    ID3D10Device1 *device = STALE;
    HRESULT hr = pCreate1(adapter, type, swrast, 0, level, D3D10_1_SDK_VERSION, &device);
    printf("%s hr=%08lx device-cleared %d adapter refs %ld\n", tag, (unsigned long)hr,
           device == NULL, adapter_refs);
}

static void create_sc1(const char *tag, IDXGIAdapter *adapter, D3D10_DRIVER_TYPE type,
                       D3D10_FEATURE_LEVEL1 level, int want_swapchain, int want_device)
{
    ID3D10Device1 *device = STALE;
    IDXGISwapChain *swapchain = STALE;
    DXGI_SWAP_CHAIN_DESC desc = {0};
    HRESULT hr = pCreateSC1(adapter, type, NULL, 0, level, D3D10_1_SDK_VERSION, &desc,
                            want_swapchain ? &swapchain : NULL, want_device ? &device : NULL);
    printf("%s hr=%08lx swapchain-cleared %d device-cleared %d\n", tag, (unsigned long)hr,
           want_swapchain ? swapchain == NULL : -1, want_device ? device == NULL : -1);
}

int main(int argc, char **argv)
{
    HMODULE refrast;

    dx_load(L"d3d10_1");
    pCreate1 = (CREATE1)dx_proc("D3D10CreateDevice1");
    pCreateSC1 = (CREATESC1)dx_proc("D3D10CreateDeviceAndSwapChain1");
    adapter_vtbl.QueryInterface = ad_QueryInterface;
    adapter_vtbl.AddRef = ad_AddRef;
    adapter_vtbl.Release = ad_Release;
    adapter_vtbl.GetParent = ad_GetParent;
    /* The reference type loads d3d10ref.dll by name; the expectations below assume none. */
    refrast = LoadLibraryA("d3d10ref.dll");
    printf("d3d10ref present %d\n", refrast != NULL);
    if (refrast)
        FreeLibrary(refrast);

    printf("null device hr=%08lx\n", (unsigned long)pCreate1(NULL, D3D10_DRIVER_TYPE_HARDWARE, NULL,
           0, D3D10_FEATURE_LEVEL_10_0, D3D10_1_SDK_VERSION, NULL));
    create1("zero level", NULL, D3D10_DRIVER_TYPE_HARDWARE, NULL, 0);
    create1("adapter no parent", &fake_adapter, D3D10_DRIVER_TYPE_HARDWARE, NULL, D3D10_FEATURE_LEVEL_10_1);
    printf("adapter GetParent calls %ld\n", parent_calls);
    create1("software no rasterizer", NULL, D3D10_DRIVER_TYPE_SOFTWARE, NULL, D3D10_FEATURE_LEVEL_10_0);
    create1("reference no refrast", NULL, D3D10_DRIVER_TYPE_REFERENCE, NULL, D3D10_FEATURE_LEVEL_10_0);
    create1("null type no refrast", NULL, D3D10_DRIVER_TYPE_NULL, NULL, D3D10_FEATURE_LEVEL_9_3);
    create1("unknown type", NULL, (D3D10_DRIVER_TYPE)4, NULL, D3D10_FEATURE_LEVEL_10_0);
    create1("software with adapter", &fake_adapter, D3D10_DRIVER_TYPE_SOFTWARE, NULL, D3D10_FEATURE_LEVEL_10_0);

    create_sc1("sc null device", NULL, D3D10_DRIVER_TYPE_HARDWARE, D3D10_FEATURE_LEVEL_10_0, 1, 0);
    create_sc1("sc zero level", NULL, D3D10_DRIVER_TYPE_HARDWARE, 0, 1, 1);
    create_sc1("sc software", NULL, D3D10_DRIVER_TYPE_SOFTWARE, D3D10_FEATURE_LEVEL_10_0, 1, 1);
    create_sc1("sc adapter no parent", &fake_adapter, D3D10_DRIVER_TYPE_HARDWARE, D3D10_FEATURE_LEVEL_10_0, 0, 1);
    printf("final adapter refs %ld GetParent calls %ld\n", adapter_refs, parent_calls);
    printf("probe done\n");
    return 0;
}
