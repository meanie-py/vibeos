/* compprobe.cpp: Chrome's software output path on Windows 11, one call at a time.
 *
 * On Win11 22H2+ Chrome's software compositor (even under --disable-gpu) is
 * SoftwareOutputDeviceWinSwapChain (components/viz/service/display_embedder/
 * software_output_device_win_swapchain.cc + output_device_backing.cc):
 *   D3D11CreateDevice(WARP, SINGLETHREADED), CreateDXGIFactory1,
 *   DCompositionCreateDevice(dxgi device), CreateTargetForHwnd, CreateVisual,
 *   CreateSwapChainForComposition, SetContent, SetRoot, Commit,
 *   then per frame: a CPU staging texture Map(WRITE)/Unmap, CopySubresourceRegion
 *   into the swap chain's buffer 0, Present1.
 * Any failure but E_ACCESSDENIED is a CHECK in Chrome. This probe runs the same
 * sequence on a window of its own, prints every HRESULT, and reads the window's
 * pixels back to see whether the frame reached the screen.
 * Every line starts "[COMPPROBE]"; the last is PASS or FAIL naming the first step that failed.
 */
#define INITGUID
#include <windows.h>
#include <stdio.h>
#include <d3d11.h>
#include <dxgi1_2.h>
#include <dcomp.h>

static const char *first_fail;

static HRESULT step(const char *what, HRESULT hr)
{
    printf("[COMPPROBE] %-36s hr=%08lx\n", what, (unsigned long)hr);
    fflush(stdout);
    if (FAILED(hr) && !first_fail)
        first_fail = what;
    return hr;
}

static int finish(void)
{
    if (first_fail)
        printf("[COMPPROBE] FAIL first failing step: %s\n", first_fail);
    else
        printf("[COMPPROBE] PASS the frame reached the window\n");
    fflush(stdout);
    return first_fail ? 1 : 0;
}

typedef HRESULT(WINAPI *PFN_DCOMP)(IDXGIDevice *, REFIID, void **);

int main(void)
{
    static const D3D_DRIVER_TYPE others[] = {D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_REFERENCE,
                                             D3D_DRIVER_TYPE_NULL};
    static const char *const other_names[] = {"HARDWARE", "REFERENCE", "NULL"};
    ID3D11Device *dev = NULL;
    ID3D11DeviceContext *ctx = NULL;
    D3D_FEATURE_LEVEL fl = (D3D_FEATURE_LEVEL)0;
    IDXGIFactory1 *f1 = NULL;
    IDXGIFactory2 *f2 = NULL;
    IDXGIDevice *dxgidev = NULL;
    IDCompositionDevice *dcomp = NULL;
    IDCompositionTarget *target = NULL;
    IDCompositionVisual *visual = NULL;
    IDXGISwapChain1 *sc = NULL;
    ID3D11Texture2D *staging = NULL, *back = NULL;
    D3D11_MAPPED_SUBRESOURCE map;
    DXGI_SWAP_CHAIN_DESC1 desc;
    D3D11_TEXTURE2D_DESC td;
    DXGI_PRESENT_PARAMETERS pp;
    PFN_DCOMP create_dcomp;
    HMODULE dcomp_dll;
    HWND hwnd;
    unsigned i, x, y, hits = 0;
    HDC dc;
    const int W = 200, H = 120;

    for (i = 0; i < 3; i++) {
        ID3D11Device *d = NULL;
        D3D_FEATURE_LEVEL got = (D3D_FEATURE_LEVEL)0;
        HRESULT hr = D3D11CreateDevice(NULL, others[i], NULL, D3D11_CREATE_DEVICE_SINGLETHREADED, NULL, 0,
                                       D3D11_SDK_VERSION, &d, &got, NULL);
        printf("[COMPPROBE] (info) D3D11CreateDevice(%s) hr=%08lx level=%x\n", other_names[i],
               (unsigned long)hr, (unsigned)got);
        if (d)
            d->Release();
    }

    if (FAILED(step("D3D11CreateDevice(WARP)",
                    D3D11CreateDevice(NULL, D3D_DRIVER_TYPE_WARP, NULL, D3D11_CREATE_DEVICE_SINGLETHREADED, NULL,
                                      0, D3D11_SDK_VERSION, &dev, &fl, &ctx))))
        return finish();
    printf("[COMPPROBE] (info) WARP feature level %x\n", (unsigned)fl);
    if (FAILED(step("CreateDXGIFactory1", CreateDXGIFactory1(IID_IDXGIFactory1, (void **)&f1))))
        return finish();
    if (FAILED(step("QI IDXGIFactory2", f1->QueryInterface(IID_IDXGIFactory2, (void **)&f2))))
        return finish();
    if (FAILED(step("QI IDXGIDevice", dev->QueryInterface(IID_IDXGIDevice, (void **)&dxgidev))))
        return finish();

    dcomp_dll = LoadLibraryA("dcomp.dll");
    create_dcomp = dcomp_dll ? (PFN_DCOMP)GetProcAddress(dcomp_dll, "DCompositionCreateDevice") : NULL;
    if (!create_dcomp) {
        step("load dcomp!DCompositionCreateDevice", HRESULT_FROM_WIN32(GetLastError()));
        return finish();
    }
    if (FAILED(step("DCompositionCreateDevice", create_dcomp(dxgidev, __uuidof(IDCompositionDevice), (void **)&dcomp))))
        return finish();

    hwnd = CreateWindowExA(0, "STATIC", "compprobe", WS_POPUP | WS_VISIBLE, 40, 40, W, H, NULL, NULL, NULL, NULL);
    printf("[COMPPROBE] (info) hwnd %p\n", (void *)hwnd);
    if (FAILED(step("CreateTargetForHwnd",
                    dcomp->CreateTargetForHwnd(hwnd, FALSE, &target))))
        return finish();
    if (FAILED(step("CreateVisual", dcomp->CreateVisual(&visual))))
        return finish();

    memset(&desc, 0, sizeof(desc));
    desc.Width = W;
    desc.Height = H;
    desc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    desc.SampleDesc.Count = 1;
    desc.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    desc.BufferCount = 2;
    desc.Scaling = DXGI_SCALING_STRETCH;
    desc.SwapEffect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
    desc.AlphaMode = DXGI_ALPHA_MODE_IGNORE;
    if (FAILED(step("CreateSwapChainForComposition",
                    f2->CreateSwapChainForComposition((IUnknown *)dev, &desc, NULL, &sc))))
        return finish();
    if (FAILED(step("Visual SetContent", visual->SetContent((IUnknown *)sc))))
        return finish();
    if (FAILED(step("Target SetRoot", target->SetRoot(visual))))
        return finish();
    if (FAILED(step("Device Commit", dcomp->Commit())))
        return finish();

    memset(&td, 0, sizeof(td));
    td.Width = W;
    td.Height = H;
    td.MipLevels = 1;
    td.ArraySize = 1;
    td.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    td.SampleDesc.Count = 1;
    td.Usage = D3D11_USAGE_STAGING;
    td.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE | D3D11_CPU_ACCESS_READ;
    if (FAILED(step("CreateTexture2D(staging)", dev->CreateTexture2D(&td, NULL, &staging))))
        return finish();
    if (FAILED(step("Map(staging, WRITE)",
                    ctx->Map((ID3D11Resource *)staging, 0, D3D11_MAP_WRITE, 0, &map))))
        return finish();
    for (y = 0; y < (unsigned)H; y++)
        for (x = 0; x < (unsigned)W; x++)
            ((DWORD *)((BYTE *)map.pData + y * map.RowPitch))[x] = 0xFF2080E0; /* B=E0 G=80 R=20 */
    ctx->Unmap((ID3D11Resource *)staging, 0);
    if (FAILED(step("GetBuffer(0)", sc->GetBuffer(0, IID_ID3D11Texture2D, (void **)&back))))
        return finish();
    ctx->CopySubresourceRegion((ID3D11Resource *)back, 0, 0, 0, 0, (ID3D11Resource *)staging,
                                              0, NULL);
    memset(&pp, 0, sizeof(pp));
    if (FAILED(step("Present1", sc->Present1(0, 0, &pp))))
        return finish();

    Sleep(500);
    dc = GetDC(NULL);
    for (y = 0; y < 4; y++)
        for (x = 0; x < 4; x++) {
            COLORREF c = GetPixel(dc, 40 + 20 + x * 40, 40 + 15 + y * 25);
            if (GetRValue(c) == 0x20 && GetGValue(c) == 0x80 && GetBValue(c) == 0xE0)
                hits++;
        }
    ReleaseDC(NULL, dc);
    printf("[COMPPROBE] (info) %u/16 screen samples show the frame's colour\n", hits);
    if (hits < 12)
        step("frame on screen", E_FAIL);
    return finish();
}
