/* modrun probe: d3d9 (dll/directx/wine/d3d9 -> d3d9-rust) against its pre-flip C.
 *
 * Both variants run on the same wined3d (d3dwine.dll, still C), so every difference is the
 * front end's: the D3DFORMAT <-> wined3d format tables, the caps conversion, the usage and
 * pool checks, state get/set (the texture-stage lookup a translation once got wrong -- it
 * re-declared WINED3D_TSS_INVALID as 18), vertex declarations and resource descriptions.
 * Smoke never loads d3d9 at all. */
#include "dx_probe.h"
#include <stdlib.h>
#include <d3d9.h>

typedef IDirect3D9 *(WINAPI *CREATE9)(UINT);

static const D3DFORMAT formats[] = {
    D3DFMT_R8G8B8, D3DFMT_A8R8G8B8, D3DFMT_X8R8G8B8, D3DFMT_R5G6B5, D3DFMT_X1R5G5B5,
    D3DFMT_A1R5G5B5, D3DFMT_A4R4G4B4, D3DFMT_R3G3B2, D3DFMT_A8, D3DFMT_A8R3G3B2,
    D3DFMT_X4R4G4B4, D3DFMT_A2B10G10R10, D3DFMT_A8B8G8R8, D3DFMT_X8B8G8R8, D3DFMT_G16R16,
    D3DFMT_A2R10G10B10, D3DFMT_A16B16G16R16, D3DFMT_A8P8, D3DFMT_P8, D3DFMT_L8, D3DFMT_A8L8,
    D3DFMT_A4L4, D3DFMT_V8U8, D3DFMT_L6V5U5, D3DFMT_X8L8V8U8, D3DFMT_Q8W8V8U8, D3DFMT_V16U16,
    D3DFMT_A2W10V10U10, D3DFMT_UYVY, D3DFMT_R8G8_B8G8, D3DFMT_YUY2, D3DFMT_G8R8_G8B8,
    D3DFMT_DXT1, D3DFMT_DXT2, D3DFMT_DXT3, D3DFMT_DXT4, D3DFMT_DXT5, D3DFMT_D16_LOCKABLE,
    D3DFMT_D32, D3DFMT_D15S1, D3DFMT_D24S8, D3DFMT_D24X8, D3DFMT_D24X4S4, D3DFMT_D16,
    D3DFMT_D32F_LOCKABLE, D3DFMT_D24FS8, D3DFMT_L16, D3DFMT_INDEX16, D3DFMT_INDEX32,
    D3DFMT_Q16W16V16U16, D3DFMT_R16F, D3DFMT_G16R16F, D3DFMT_A16B16G16R16F, D3DFMT_R32F,
    D3DFMT_G32R32F, D3DFMT_A32B32G32R32F, D3DFMT_CxV8U8,
    (D3DFORMAT)MAKEFOURCC('A', 'T', 'I', '2'), (D3DFORMAT)MAKEFOURCC('N', 'V', 'D', 'B'),
    (D3DFORMAT)MAKEFOURCC('I', 'N', 'T', 'Z'), (D3DFORMAT)MAKEFOURCC('R', 'E', 'S', 'Z'),
    (D3DFORMAT)MAKEFOURCC('N', 'U', 'L', 'L'), (D3DFORMAT)0x12345678,
};
#define NFMT (sizeof(formats) / sizeof(formats[0]))

static const DWORD usages[] = {
    0, D3DUSAGE_RENDERTARGET, D3DUSAGE_DEPTHSTENCIL, D3DUSAGE_DYNAMIC, D3DUSAGE_AUTOGENMIPMAP,
    D3DUSAGE_QUERY_FILTER, D3DUSAGE_QUERY_SRGBREAD, D3DUSAGE_QUERY_SRGBWRITE,
    D3DUSAGE_QUERY_POSTPIXELSHADER_BLENDING, D3DUSAGE_QUERY_VERTEXTEXTURE,
    D3DUSAGE_QUERY_WRAPANDMIP, D3DUSAGE_QUERY_LEGACYBUMPMAP, D3DUSAGE_RENDERTARGET | D3DUSAGE_DYNAMIC,
};
static const D3DRESOURCETYPE rtypes[] = {
    D3DRTYPE_SURFACE, D3DRTYPE_VOLUME, D3DRTYPE_TEXTURE, D3DRTYPE_VOLUMETEXTURE,
    D3DRTYPE_CUBETEXTURE, D3DRTYPE_VERTEXBUFFER, D3DRTYPE_INDEXBUFFER,
};

static void adapter(IDirect3D9 *d3d)
{
    D3DADAPTER_IDENTIFIER9 id;
    D3DDISPLAYMODE mode;
    D3DFORMAT adapters[] = {D3DFMT_X8R8G8B8, D3DFMT_R5G6B5, D3DFMT_X1R5G5B5, D3DFMT_A8R8G8B8};
    UINT i, n;

    printf("adapters %u\n", IDirect3D9_GetAdapterCount(d3d));
    memset(&id, 0, sizeof(id));
    HR("identifier", IDirect3D9_GetAdapterIdentifier(d3d, 0, 0, &id));
    printf("  driver=%s desc=%s dev=%s\n", id.Driver, id.Description, id.DeviceName);
    printf("  vendor=%lx device=%lx subsys=%lx rev=%lx whql=%lx\n", id.VendorId, id.DeviceId,
           id.SubSysId, id.Revision, id.WHQLLevel);
    HR("identifier bad adapter", IDirect3D9_GetAdapterIdentifier(d3d, 7, 0, &id));
    HR("display mode", IDirect3D9_GetAdapterDisplayMode(d3d, 0, &mode));
    printf("  mode %ux%u fmt=%d\n", mode.Width, mode.Height, mode.Format);
    for (i = 0; i < 4; i++)
    {
        n = IDirect3D9_GetAdapterModeCount(d3d, 0, adapters[i]);
        printf("modes fmt=%d count=%u\n", adapters[i], n);
        if (n)
        {
            HR("  enum 0", IDirect3D9_EnumAdapterModes(d3d, 0, adapters[i], 0, &mode));
            printf("  %ux%u fmt=%d\n", mode.Width, mode.Height, mode.Format);
        }
        HR("  enum past end", IDirect3D9_EnumAdapterModes(d3d, 0, adapters[i], n, &mode));
    }
    for (i = 0; i < 4; i++)
    {
        printf("devtype adapter=%d ", adapters[i]);
        printf("hal=%08lx ", IDirect3D9_CheckDeviceType(d3d, 0, D3DDEVTYPE_HAL, adapters[i],
                                                           adapters[i], TRUE));
        printf("ref=%08lx ", IDirect3D9_CheckDeviceType(d3d, 0, D3DDEVTYPE_REF, adapters[i],
                                                           adapters[i], TRUE));
        printf("full=%08lx\n", IDirect3D9_CheckDeviceType(d3d, 0, D3DDEVTYPE_HAL, adapters[i],
                                                              adapters[i], FALSE));
    }
}

static void format_matrix(IDirect3D9 *d3d)
{
    UINT f, u, r;
    for (f = 0; f < NFMT; f++)
    {
        printf("fmt %08x", (unsigned)formats[f]);
        for (r = 0; r < sizeof(rtypes) / sizeof(rtypes[0]); r++)
            for (u = 0; u < sizeof(usages) / sizeof(usages[0]); u++)
            {
                HRESULT hr = IDirect3D9_CheckDeviceFormat(d3d, 0, D3DDEVTYPE_HAL, D3DFMT_X8R8G8B8,
                                                          usages[u], rtypes[r], formats[f]);
                /* One letter per cell keeps 6 KB of matrix readable in the serial log. */
                printf("%c", hr == D3D_OK ? 'y' : hr == D3DOK_NOAUTOGEN ? 'a'
                           : hr == D3DERR_NOTAVAILABLE ? 'n' : hr == D3DERR_INVALIDCALL ? 'i' : '?');
            }
        printf(" ms=%08lx", IDirect3D9_CheckDeviceMultiSampleType(
                               d3d, 0, D3DDEVTYPE_HAL, formats[f], TRUE, D3DMULTISAMPLE_4_SAMPLES, NULL));
        printf(" ds=%08lx", IDirect3D9_CheckDepthStencilMatch(d3d, 0, D3DDEVTYPE_HAL, D3DFMT_X8R8G8B8,
                                                               D3DFMT_X8R8G8B8, formats[f]));
        printf(" conv=%08lx\n", IDirect3D9_CheckDeviceFormatConversion(d3d, 0, D3DDEVTYPE_HAL,
                                                                       formats[f], D3DFMT_X8R8G8B8));
    }
}

/* The render target's pixels, read back through a sysmem copy, as one checksum. */
static void rt_hash(IDirect3DDevice9 *dev, const char *tag)
{
    IDirect3DSurface9 *rt, *copy;
    D3DLOCKED_RECT lr;
    HRESULT hr;

    if (FAILED(IDirect3DDevice9_GetRenderTarget(dev, 0, &rt)))
        return;
    hr = IDirect3DDevice9_CreateOffscreenPlainSurface(dev, 64, 64, D3DFMT_X8R8G8B8, D3DPOOL_SYSTEMMEM, &copy, NULL);
    if (SUCCEEDED(hr))
    {
        hr = IDirect3DDevice9_GetRenderTargetData(dev, rt, copy);
        printf("%s readback hr=%08lx", tag, (unsigned long)hr);
        if (SUCCEEDED(hr) && SUCCEEDED(IDirect3DSurface9_LockRect(copy, &lr, NULL, D3DLOCK_READONLY)))
        {
            /* X8: the unused byte is undefined, so hash colour bytes only. */
            unsigned long h = 2166136261u;
            int x, y;
            for (y = 0; y < 64; y++)
                for (x = 0; x < 64; x++)
                {
                    DWORD p = ((DWORD *)((BYTE *)lr.pBits + y * lr.Pitch))[x] & 0xffffff;
                    h = (h ^ p) * 16777619u;
                }
            printf(" hash=%08lx corner=%06lx centre=%06lx", h, ((DWORD *)lr.pBits)[0] & 0xffffff,
                   ((DWORD *)((BYTE *)lr.pBits + 32 * lr.Pitch))[32] & 0xffffff);
            IDirect3DSurface9_UnlockRect(copy);
        }
        printf("\n");
        IDirect3DSurface9_Release(copy);
    }
    /* The same pixels locked in place (the backbuffer is lockable): a second route, so a
     * readback path that returns nothing cannot pass as two matching hashes of zeros. */
    hr = IDirect3DSurface9_LockRect(rt, &lr, NULL, D3DLOCK_READONLY);
    printf("%s lock hr=%08lx", tag, (unsigned long)hr);
    if (SUCCEEDED(hr))
    {
        unsigned long h = 2166136261u;
        int x, y;
        for (y = 0; y < 64; y++)
            for (x = 0; x < 64; x++)
                h = (h ^ (((DWORD *)((BYTE *)lr.pBits + y * lr.Pitch))[x] & 0xffffff)) * 16777619u;
        printf(" hash=%08lx raw corner=%08lx centre=%08lx", h, ((DWORD *)lr.pBits)[0],
               ((DWORD *)((BYTE *)lr.pBits + 32 * lr.Pitch))[32]);
        IDirect3DSurface9_UnlockRect(rt);
    }
    printf("\n");
    IDirect3DSurface9_Release(rt);
}

/* Only reachable with a real 3D device (the gl case): d3d9's draw paths -- the UP streaming
 * buffers, FVF-to-declaration conversion, texture binding -- with the result read back. */
static void render(IDirect3DDevice9 *dev)
{
    struct { float x, y, z, rhw; DWORD c; } tri[3] = {
        {8.0f, 56.0f, 0.5f, 1.0f, 0xffff0000},
        {32.0f, 4.0f, 0.5f, 1.0f, 0xff00ff00},
        {56.0f, 56.0f, 0.5f, 1.0f, 0xff0000ff}};
    struct { float x, y, z, rhw, u, v; } quad[4] = {
        {0.0f, 0.0f, 0.1f, 1.0f, 0.0f, 0.0f}, {64.0f, 0.0f, 0.1f, 1.0f, 1.0f, 0.0f},
        {0.0f, 64.0f, 0.1f, 1.0f, 0.0f, 1.0f}, {64.0f, 64.0f, 0.1f, 1.0f, 1.0f, 1.0f}};
    WORD idx[6] = {0, 1, 2, 2, 1, 3};
    IDirect3DTexture9 *tex;
    D3DLOCKED_RECT lr;
    RECT r = {16, 16, 48, 32};
    D3DRECT dr = {40, 40, 60, 60};
    HRESULT hr;
    int x, y;

    D3DVIEWPORT9 full = {0, 0, 64, 64, 0.0f, 1.0f};

    /* device() left the viewport at its 30x40 test value, and a d3d9 Clear and every draw are
     * confined to it: the corner and centre pixels were always outside, and the hashes covered
     * a fraction of the target. */
    HR("r viewport", IDirect3DDevice9_SetViewport(dev, &full));
    IDirect3DDevice9_SetRenderState(dev, D3DRS_ZENABLE, D3DZB_FALSE);
    IDirect3DDevice9_SetRenderState(dev, D3DRS_LIGHTING, FALSE);
    IDirect3DDevice9_SetRenderState(dev, D3DRS_CULLMODE, D3DCULL_NONE);
    HR("r clear", IDirect3DDevice9_Clear(dev, 0, NULL, D3DCLEAR_TARGET, 0xff203040, 1.0f, 0));
    rt_hash(dev, "r cleared");
    HR("r clear rect", IDirect3DDevice9_Clear(dev, 1, &dr, D3DCLEAR_TARGET, 0xffc0c0c0, 1.0f, 0));
    rt_hash(dev, "r rect");
    HR("r begin", IDirect3DDevice9_BeginScene(dev));
    HR("r fvf", IDirect3DDevice9_SetFVF(dev, D3DFVF_XYZRHW | D3DFVF_DIFFUSE));
    HR("r tri", IDirect3DDevice9_DrawPrimitiveUP(dev, D3DPT_TRIANGLELIST, 1, tri, sizeof(tri[0])));
    HR("r end", IDirect3DDevice9_EndScene(dev));
    rt_hash(dev, "r triangle");

    hr = IDirect3DDevice9_CreateTexture(dev, 8, 8, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &tex, NULL);
    HR("r tex", hr);
    if (SUCCEEDED(hr))
    {
        if (SUCCEEDED(IDirect3DTexture9_LockRect(tex, 0, &lr, NULL, 0)))
        {
            for (y = 0; y < 8; y++)
                for (x = 0; x < 8; x++)
                    ((DWORD *)((BYTE *)lr.pBits + y * lr.Pitch))[x] = ((x ^ y) & 1) ? 0xffffffff : 0xff800000;
            IDirect3DTexture9_UnlockRect(tex, 0);
        }
        IDirect3DDevice9_SetTexture(dev, 0, (IDirect3DBaseTexture9 *)tex);
        IDirect3DDevice9_SetSamplerState(dev, 0, D3DSAMP_MINFILTER, D3DTEXF_POINT);
        IDirect3DDevice9_SetSamplerState(dev, 0, D3DSAMP_MAGFILTER, D3DTEXF_POINT);
        IDirect3DDevice9_BeginScene(dev);
        HR("r quad fvf", IDirect3DDevice9_SetFVF(dev, D3DFVF_XYZRHW | D3DFVF_TEX1));
        HR("r quad", IDirect3DDevice9_DrawIndexedPrimitiveUP(dev, D3DPT_TRIANGLELIST, 0, 4, 2, idx,
                                                              D3DFMT_INDEX16, quad, sizeof(quad[0])));
        IDirect3DDevice9_EndScene(dev);
        rt_hash(dev, "r textured");
        IDirect3DDevice9_SetTexture(dev, 0, NULL);
        printf("  r tex release %lu\n", IDirect3DTexture9_Release(tex));
    }
    HR("r scissor on", IDirect3DDevice9_SetRenderState(dev, D3DRS_SCISSORTESTENABLE, TRUE));
    HR("r scissor", IDirect3DDevice9_SetScissorRect(dev, &r));
    HR("r clear scissored", IDirect3DDevice9_Clear(dev, 0, NULL, D3DCLEAR_TARGET, 0xff00ffff, 1.0f, 0));
    rt_hash(dev, "r scissored");
    HR("r present", IDirect3DDevice9_Present(dev, NULL, NULL, NULL, NULL));
}

/* Hand-assembled shader bytecode (no d3dx here). Token layout: register type in bits 28-30
 * plus 11-12, write mask in 16-19, swizzle in 16-23, and from SM2 on the instruction length
 * in 24-27. Each pair is drawn and read back, so wined3d's bytecode parser (shader_sm1.c), its
 * GLSL generator (glsl_shader.c) and the shader/constant state all reach the pixels. */
static const DWORD vs11[] = {
    0xfffe0101,                                     /* vs_1_1 */
    0x0000001f, 0x80000000, 0x900f0000,             /* dcl_position v0 */
    0x0000001f, 0x8000000a, 0x900f0001,             /* dcl_color v1 */
    0x0000001f, 0x80000005, 0x900f0002,             /* dcl_texcoord v2 */
    0x00000001, 0xc00f0000, 0x90e40000,             /* mov oPos, v0 */
    0x00000005, 0xd00f0000, 0x90e40001, 0xa0e40000, /* mul oD0, v1, c0 */
    0x00000001, 0xe00f0000, 0x90e40002,             /* mov oT0, v2 */
    0x0000ffff};
static const DWORD ps11[] = {
    0xffff0101,                                     /* ps_1_1 */
    0x00000001, 0x800f0000, 0x90e40000,             /* mov r0, v0 */
    0x0000ffff};
static const DWORD ps20[] = {
    0xffff0200,                                     /* ps_2_0 */
    0x05000051, 0xa00f0001, 0x3e800000, 0x00000000, 0x00000000, 0x00000000, /* def c1, .25, 0, 0, 0 */
    0x0200001f, 0x80000000, 0xb0030000,             /* dcl t0.xy */
    0x0200001f, 0x90000000, 0xa00f0800,             /* dcl_2d s0 */
    0x03000042, 0x800f0000, 0xb0e40000, 0xa0e40800, /* texld r0, t0, s0 */
    0x03000005, 0x800f0000, 0x80e40000, 0xa0e40000, /* mul r0, r0, c0 */
    0x03000002, 0x800f0000, 0x80e40000, 0xa0e40001, /* add r0, r0, c1 */
    0x02000001, 0x800f0800, 0x80e40000,             /* mov oC0, r0 */
    0x0000ffff};
static const DWORD vs30[] = {
    0xfffe0300,                                     /* vs_3_0 */
    0x0200001f, 0x80000000, 0x900f0000,             /* dcl_position v0 */
    0x0200001f, 0x8000000a, 0x900f0001,             /* dcl_color v1 */
    0x0200001f, 0x80000000, 0xe00f0000,             /* dcl_position o0 */
    0x0200001f, 0x8000000a, 0xe00f0001,             /* dcl_color o1 */
    0x02000001, 0xe00f0000, 0x90e40000,             /* mov o0, v0 */
    0x03000005, 0xe00f0001, 0x90e40001, 0xa0e40000, /* mul o1, v1, c0 */
    0x0000ffff};
static const DWORD ps30[] = {
    0xffff0300,                                     /* ps_3_0 */
    0x0200001f, 0x8000000a, 0x900f0000,             /* dcl_color v0 */
    0x02000001, 0x800f0800, 0x90b40000,             /* mov oC0, v0.zxyw */
    0x0000ffff};
static const DWORD bad_version[] = {0xfffe0401, 0x0000ffff};

static void shader_pair(IDirect3DDevice9 *dev, const char *tag, const DWORD *vs_code,
                        const DWORD *ps_code, const void *verts, UINT stride)
{
    IDirect3DVertexShader9 *vs = NULL;
    IDirect3DPixelShader9 *ps = NULL;
    DWORD buf[64];
    UINT size;
    HRESULT hr;
    char t[64];

    hr = IDirect3DDevice9_CreateVertexShader(dev, vs_code, &vs);
    printf("%s vs hr=%08lx", tag, (unsigned long)hr);
    if (SUCCEEDED(hr))
    {
        size = 0;
        IDirect3DVertexShader9_GetFunction(vs, NULL, &size);
        memset(buf, 0, sizeof(buf));
        if (size <= sizeof(buf))
            IDirect3DVertexShader9_GetFunction(vs, buf, &size);
        printf(" size %u hash %08lx", size, dx_hash(buf, size <= sizeof(buf) ? size : 0));
    }
    if (ps_code)
    {
        hr = IDirect3DDevice9_CreatePixelShader(dev, ps_code, &ps);
        printf(" ps hr=%08lx", (unsigned long)hr);
        if (SUCCEEDED(hr))
        {
            size = 0;
            IDirect3DPixelShader9_GetFunction(ps, NULL, &size);
            printf(" size %u", size);
        }
    }
    printf("\n");
    if (!vs || (ps_code && !ps))
        goto done;
    IDirect3DDevice9_SetVertexShader(dev, vs);
    IDirect3DDevice9_SetPixelShader(dev, ps);
    IDirect3DDevice9_Clear(dev, 0, NULL, D3DCLEAR_TARGET, 0xff102030, 1.0f, 0);
    IDirect3DDevice9_BeginScene(dev);
    sprintf(t, "%s draw", tag);
    HR(t, IDirect3DDevice9_DrawPrimitiveUP(dev, D3DPT_TRIANGLELIST, 1, verts, stride));
    IDirect3DDevice9_EndScene(dev);
    rt_hash(dev, tag);
done:
    IDirect3DDevice9_SetVertexShader(dev, NULL);
    IDirect3DDevice9_SetPixelShader(dev, NULL);
    if (vs)
        printf("  %s vs release %lu\n", tag, IDirect3DVertexShader9_Release(vs));
    if (ps)
        printf("  %s ps release %lu\n", tag, IDirect3DPixelShader9_Release(ps));
}

/* Only with a real device: shader creation, the constant files, and draws through them, plus
 * an occlusion query counting the pixels a draw covered. */
static void shaders(IDirect3DDevice9 *dev)
{
    struct { float x, y, z, w; DWORD c; float u, v; } tri[3] = {
        {-0.75f, -0.75f, 0.5f, 1.0f, 0xffff0000, 0.0f, 1.0f},
        {0.0f, 0.75f, 0.5f, 1.0f, 0xff00ff00, 0.5f, 0.0f},
        {0.75f, -0.75f, 0.5f, 1.0f, 0xff0000ff, 1.0f, 1.0f}};
    static const D3DVERTEXELEMENT9 elems[] = {
        {0, 0, D3DDECLTYPE_FLOAT4, 0, D3DDECLUSAGE_POSITION, 0},
        {0, 16, D3DDECLTYPE_D3DCOLOR, 0, D3DDECLUSAGE_COLOR, 0},
        {0, 20, D3DDECLTYPE_FLOAT2, 0, D3DDECLUSAGE_TEXCOORD, 0},
        D3DDECL_END()};
    static const float c0[4] = {1.0f, 0.5f, 0.25f, 1.0f};
    float cf[8];
    int ci[8], i;
    BOOL cb[4];
    IDirect3DVertexDeclaration9 *decl;
    IDirect3DTexture9 *tex;
    IDirect3DQuery9 *q;
    IDirect3DVertexShader9 *vs;
    D3DLOCKED_RECT lr;
    DWORD pixels;
    HRESULT hr;
    int x, y;

    HR("s bad version", IDirect3DDevice9_CreateVertexShader(dev, bad_version, &vs));
    HR("s vs as ps", IDirect3DDevice9_CreatePixelShader(dev, vs11, (IDirect3DPixelShader9 **)&vs));
    HR("s vsconst", IDirect3DDevice9_SetVertexShaderConstantF(dev, 0, c0, 1));
    HR("s psconst", IDirect3DDevice9_SetPixelShaderConstantF(dev, 0, c0, 1));
    HR("s vsconst far", IDirect3DDevice9_SetVertexShaderConstantF(dev, 255, c0, 2));
    for (i = 0; i < 4; i++)
        ci[i] = i * 3 - 1;
    HR("s vsconst i", IDirect3DDevice9_SetVertexShaderConstantI(dev, 1, ci, 1));
    cb[0] = TRUE; cb[1] = FALSE; cb[2] = 7; cb[3] = TRUE;
    HR("s psconst b", IDirect3DDevice9_SetPixelShaderConstantB(dev, 2, cb, 4));
    memset(cf, 0xcc, sizeof(cf));
    memset(ci, 0xcc, sizeof(ci));
    memset(cb, 0xcc, sizeof(cb));
    HR("s get vsconst", IDirect3DDevice9_GetVertexShaderConstantF(dev, 0, cf, 2));
    dx_words("  c", cf, sizeof(cf));
    HR("s get vsconst i", IDirect3DDevice9_GetVertexShaderConstantI(dev, 1, ci, 1));
    dx_words("  i", ci, 16);
    HR("s get psconst b", IDirect3DDevice9_GetPixelShaderConstantB(dev, 2, cb, 4));
    dx_words("  b", cb, sizeof(cb));

    hr = IDirect3DDevice9_CreateVertexDeclaration(dev, elems, &decl);
    HR("s decl", hr);
    if (FAILED(hr))
        return;
    IDirect3DDevice9_SetVertexDeclaration(dev, decl);
    IDirect3DDevice9_SetRenderState(dev, D3DRS_ZENABLE, D3DZB_FALSE);
    IDirect3DDevice9_SetRenderState(dev, D3DRS_CULLMODE, D3DCULL_NONE);
    IDirect3DDevice9_SetRenderState(dev, D3DRS_SCISSORTESTENABLE, FALSE);

    shader_pair(dev, "s vs11 ffp", vs11, NULL, tri, sizeof(tri[0]));
    shader_pair(dev, "s vs11 ps11", vs11, ps11, tri, sizeof(tri[0]));
    hr = IDirect3DDevice9_CreateTexture(dev, 8, 8, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &tex, NULL);
    if (SUCCEEDED(hr))
    {
        if (SUCCEEDED(IDirect3DTexture9_LockRect(tex, 0, &lr, NULL, 0)))
        {
            for (y = 0; y < 8; y++)
                for (x = 0; x < 8; x++)
                    ((DWORD *)((BYTE *)lr.pBits + y * lr.Pitch))[x] = ((x ^ y) & 2) ? 0xff40c0ff : 0xff802000;
            IDirect3DTexture9_UnlockRect(tex, 0);
        }
        IDirect3DDevice9_SetTexture(dev, 0, (IDirect3DBaseTexture9 *)tex);
        IDirect3DDevice9_SetSamplerState(dev, 0, D3DSAMP_MINFILTER, D3DTEXF_POINT);
        IDirect3DDevice9_SetSamplerState(dev, 0, D3DSAMP_MAGFILTER, D3DTEXF_POINT);
    }
    shader_pair(dev, "s vs11 ps20", vs11, ps20, tri, sizeof(tri[0]));
    IDirect3DDevice9_SetTexture(dev, 0, NULL);
    if (SUCCEEDED(hr))
        printf("  s tex release %lu\n", IDirect3DTexture9_Release(tex));
    shader_pair(dev, "s vs30 ps30", vs30, ps30, tri, sizeof(tri[0]));

    hr = IDirect3DDevice9_CreateQuery(dev, D3DQUERYTYPE_OCCLUSION, &q);
    HR("s occlusion", hr);
    if (SUCCEEDED(hr))
    {
        IDirect3DDevice9_BeginScene(dev);
        HR("  q begin", IDirect3DQuery9_Issue(q, D3DISSUE_BEGIN));
        IDirect3DDevice9_DrawPrimitiveUP(dev, D3DPT_TRIANGLELIST, 1, tri, sizeof(tri[0]));
        HR("  q end", IDirect3DQuery9_Issue(q, D3DISSUE_END));
        IDirect3DDevice9_EndScene(dev);
        pixels = 0xdeadbeef;
        for (i = 0; i < 2000; i++)
        {
            hr = IDirect3DQuery9_GetData(q, &pixels, sizeof(pixels), D3DGETDATA_FLUSH);
            if (hr != S_FALSE)
                break;
            Sleep(1);
        }
        printf("  q data hr=%08lx pixels %lu size %lu\n", (unsigned long)hr, pixels,
               (unsigned long)IDirect3DQuery9_GetDataSize(q));
        printf("  q release %lu\n", IDirect3DQuery9_Release(q));
    }
    HR("s event", IDirect3DDevice9_CreateQuery(dev, D3DQUERYTYPE_EVENT, NULL));
    HR("s timestamp", IDirect3DDevice9_CreateQuery(dev, D3DQUERYTYPE_TIMESTAMP, NULL));
    IDirect3DDevice9_SetVertexDeclaration(dev, NULL);
    printf("  s decl release %lu\n", IDirect3DVertexDeclaration9_Release(decl));
}

static void device(IDirect3D9 *d3d, HWND hwnd)
{
    D3DPRESENT_PARAMETERS pp;
    IDirect3DDevice9 *dev = NULL;
    IDirect3DVertexBuffer9 *vb;
    IDirect3DIndexBuffer9 *ib;
    IDirect3DTexture9 *tex;
    IDirect3DCubeTexture9 *cube;
    IDirect3DVolumeTexture9 *vol;
    IDirect3DSurface9 *surf;
    IDirect3DVertexDeclaration9 *decl;
    IDirect3DStateBlock9 *sb;
    D3DVERTEXBUFFER_DESC vbd;
    D3DSURFACE_DESC sd;
    D3DVOLUME_DESC vd;
    D3DLOCKED_RECT lr;
    D3DVIEWPORT9 vp;
    D3DMATRIX m;
    D3DVERTEXELEMENT9 elems[] = {
        {0, 0, D3DDECLTYPE_FLOAT3, D3DDECLMETHOD_DEFAULT, D3DDECLUSAGE_POSITION, 0},
        {0, 12, D3DDECLTYPE_D3DCOLOR, D3DDECLMETHOD_DEFAULT, D3DDECLUSAGE_COLOR, 0},
        {1, 0, D3DDECLTYPE_FLOAT2, D3DDECLMETHOD_DEFAULT, D3DDECLUSAGE_TEXCOORD, 1},
        D3DDECL_END()};
    D3DVERTEXELEMENT9 back[8];
    D3DCAPS9 caps;
    void *data;
    DWORD v, i, s;
    UINT n;
    HRESULT hr;

    memset(&caps, 0, sizeof(caps));
    HR("caps hal", IDirect3D9_GetDeviceCaps(d3d, 0, D3DDEVTYPE_HAL, &caps));
    dx_words("caps", &caps, sizeof(caps));
    HR("caps ref", IDirect3D9_GetDeviceCaps(d3d, 0, D3DDEVTYPE_REF, &caps));
    HR("caps sw", IDirect3D9_GetDeviceCaps(d3d, 0, D3DDEVTYPE_SW, &caps));

    memset(&pp, 0, sizeof(pp));
    pp.Windowed = TRUE;
    pp.SwapEffect = D3DSWAPEFFECT_DISCARD;
    pp.Flags = D3DPRESENTFLAG_LOCKABLE_BACKBUFFER;
    pp.BackBufferFormat = D3DFMT_X8R8G8B8;
    pp.BackBufferWidth = 64;
    pp.BackBufferHeight = 64;
    pp.EnableAutoDepthStencil = TRUE;
    pp.AutoDepthStencilFormat = D3DFMT_D24S8;
    pp.hDeviceWindow = hwnd;
    hr = IDirect3D9_CreateDevice(d3d, 0, D3DDEVTYPE_HAL, hwnd,
                                 D3DCREATE_SOFTWARE_VERTEXPROCESSING, &pp, &dev);
    HR("create device", hr);
    if (FAILED(hr))
    {
        /* no3d may offer no depth format: retry without the auto depth-stencil. */
        pp.EnableAutoDepthStencil = FALSE;
        pp.AutoDepthStencilFormat = D3DFMT_UNKNOWN;
        hr = IDirect3D9_CreateDevice(d3d, 0, D3DDEVTYPE_HAL, hwnd, D3DCREATE_SOFTWARE_VERTEXPROCESSING, &pp, &dev);
        HR("create device no depth", hr);
    }
    if (FAILED(hr))
        return;

    printf("available mem nonzero %d\n", IDirect3DDevice9_GetAvailableTextureMem(dev) != 0);
    if (dx_invalid)
    {
        /* A stage past the last one is the last one: every state of 8 is that of 7, and what
         * is written to 9 is read back from 7. */
        DWORD last, same = 1;
        for (s = 0; s < 34; s++)
        {
            v = 0xdeadbeef;
            hr = IDirect3DDevice9_GetTextureStageState(dev, 8, (D3DTEXTURESTAGESTATETYPE)s, &v);
            printf("tss 8.%lu hr=%08lx v=%lx\n", s, (unsigned long)hr, v);
            last = 0xdeadbeef;
            IDirect3DDevice9_GetTextureStageState(dev, 7, (D3DTEXTURESTAGESTATETYPE)s, &last);
            same &= last == v;
        }
        IDirect3DDevice9_SetTextureStageState(dev, 9, D3DTSS_COLOROP, D3DTOP_ADD);
        IDirect3DDevice9_GetTextureStageState(dev, 7, D3DTSS_COLOROP, &v);
        printf("tss 8 is 7: %lu\n", same);
        printf("tss set 9 reads %lu from 7\n", v);
        printf("device release %lu\n", IDirect3DDevice9_Release(dev));
        return;
    }
    HR("test coop", IDirect3DDevice9_TestCooperativeLevel(dev));
    printf("swapchains %u\n", IDirect3DDevice9_GetNumberOfSwapChains(dev));

    /* Render and texture-stage state: set, read back, and an out-of-range stage/state. */
    for (s = 0; s < 210; s++)
    {
        v = 0xdeadbeef;
        hr = IDirect3DDevice9_GetRenderState(dev, (D3DRENDERSTATETYPE)s, &v);
        if (SUCCEEDED(hr))
            printf("rs %lu=%lx\n", s, v);
    }
    HR("rs set zenable", IDirect3DDevice9_SetRenderState(dev, D3DRS_ZENABLE, D3DZB_FALSE));
    HR("rs set cull", IDirect3DDevice9_SetRenderState(dev, D3DRS_CULLMODE, D3DCULL_CW));
    IDirect3DDevice9_GetRenderState(dev, D3DRS_CULLMODE, &v);
    printf("rs cull back %lx\n", v);
    for (i = 0; i < 8; i++) /* stage 8 is dx_invalid's */
        for (s = 0; s < 34; s++)
        {
            v = 0xdeadbeef;
            hr = IDirect3DDevice9_GetTextureStageState(dev, i, (D3DTEXTURESTAGESTATETYPE)s, &v);
            printf("tss %lu.%lu hr=%08lx v=%lx\n", i, s, (unsigned long)hr, v);
        }
    for (s = 0; s < 34; s++)
    {
        hr = IDirect3DDevice9_SetTextureStageState(dev, 1, (D3DTEXTURESTAGESTATETYPE)s, 5);
        v = 0xdeadbeef;
        IDirect3DDevice9_GetTextureStageState(dev, 1, (D3DTEXTURESTAGESTATETYPE)s, &v);
        printf("tss set 1.%lu hr=%08lx back=%lx\n", s, (unsigned long)hr, v);
    }
    for (s = 0; s < 14; s++)
    {
        v = 0xdeadbeef;
        hr = IDirect3DDevice9_GetSamplerState(dev, 0, (D3DSAMPLERSTATETYPE)s, &v);
        printf("samp 0.%lu hr=%08lx v=%lx\n", s, (unsigned long)hr, v);
    }
    memset(&m, 0, sizeof(m));
    m._11 = m._22 = m._33 = m._44 = 2.0f;
    m._41 = 0.5f;
    HR("set world", IDirect3DDevice9_SetTransform(dev, D3DTS_WORLDMATRIX(3), &m));
    memset(&m, 0, sizeof(m));
    HR("get world", IDirect3DDevice9_GetTransform(dev, D3DTS_WORLDMATRIX(3), &m));
    dx_words("world", &m, sizeof(m));
    HR("multiply", IDirect3DDevice9_MultiplyTransform(dev, D3DTS_WORLDMATRIX(3), &m));
    IDirect3DDevice9_GetTransform(dev, D3DTS_WORLDMATRIX(3), &m);
    dx_words("world^2", &m, sizeof(m));
    vp.X = 1; vp.Y = 2; vp.Width = 30; vp.Height = 40; vp.MinZ = 0.25f; vp.MaxZ = 0.75f;
    HR("set viewport", IDirect3DDevice9_SetViewport(dev, &vp));
    memset(&vp, 0, sizeof(vp));
    HR("get viewport", IDirect3DDevice9_GetViewport(dev, &vp));
    dx_words("viewport", &vp, sizeof(vp));

    /* Resources: descriptions, locks, and the pool/usage validation. */
    hr = IDirect3DDevice9_CreateVertexBuffer(dev, 96, D3DUSAGE_WRITEONLY, D3DFVF_XYZ | D3DFVF_DIFFUSE,
                                             D3DPOOL_MANAGED, &vb, NULL);
    HR("vb", hr);
    if (SUCCEEDED(hr))
    {
        IDirect3DVertexBuffer9_GetDesc(vb, &vbd);
        printf("  vb fmt=%d type=%d usage=%lx pool=%d size=%u fvf=%lx\n", vbd.Format, vbd.Type,
               vbd.Usage, vbd.Pool, vbd.Size, vbd.FVF);
        hr = IDirect3DVertexBuffer9_Lock(vb, 16, 32, &data, 0);
        HR("  vb lock", hr);
        if (SUCCEEDED(hr))
        {
            memset(data, 0x5a, 32);
            HR("  vb unlock", IDirect3DVertexBuffer9_Unlock(vb));
        }
        HR("  stream", IDirect3DDevice9_SetStreamSource(dev, 0, vb, 0, 16));
        printf("  vb release %lu\n", IDirect3DVertexBuffer9_Release(vb));
    }
    HR("vb default+dynamic", IDirect3DDevice9_CreateVertexBuffer(dev, 64, D3DUSAGE_DYNAMIC, 0,
                                                                  D3DPOOL_MANAGED, &vb, NULL));
    hr = IDirect3DDevice9_CreateIndexBuffer(dev, 64, 0, D3DFMT_INDEX16, D3DPOOL_SYSTEMMEM, &ib, NULL);
    HR("ib", hr);
    if (SUCCEEDED(hr))
        printf("  ib release %lu\n", IDirect3DIndexBuffer9_Release(ib));
    HR("ib bad fmt", IDirect3DDevice9_CreateIndexBuffer(dev, 64, 0, D3DFMT_X8R8G8B8,
                                                        D3DPOOL_SYSTEMMEM, &ib, NULL));
    hr = IDirect3DDevice9_CreateTexture(dev, 32, 16, 0, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &tex, NULL);
    HR("tex", hr);
    if (SUCCEEDED(hr))
    {
        n = IDirect3DTexture9_GetLevelCount(tex);
        printf("  levels %u lod %lu\n", n, IDirect3DTexture9_GetLOD(tex));
        for (i = 0; i < n; i++)
        {
            IDirect3DTexture9_GetLevelDesc(tex, i, &sd);
            printf("  level %lu %ux%u fmt=%d usage=%lx pool=%d ms=%d\n", i, sd.Width, sd.Height,
                   sd.Format, sd.Usage, sd.Pool, sd.MultiSampleType);
        }
        HR("  desc past end", IDirect3DTexture9_GetLevelDesc(tex, n, &sd));
        hr = IDirect3DTexture9_LockRect(tex, 1, &lr, NULL, 0);
        HR("  lock 1", hr);
        if (SUCCEEDED(hr))
        {
            printf("  pitch %d\n", lr.Pitch);
            memset(lr.pBits, 0x33, lr.Pitch * 8);
            IDirect3DTexture9_UnlockRect(tex, 1);
        }
        HR("  surface level 2", IDirect3DTexture9_GetSurfaceLevel(tex, 2, &surf));
        if (SUCCEEDED(IDirect3DTexture9_GetSurfaceLevel(tex, 2, &surf)))
        {
            IDirect3DSurface9_GetDesc(surf, &sd);
            printf("  surf %ux%u type=%d\n", sd.Width, sd.Height, sd.Type);
            IDirect3DSurface9_Release(surf);
            IDirect3DSurface9_Release(surf);
        }
        HR("  set texture", IDirect3DDevice9_SetTexture(dev, 0, (IDirect3DBaseTexture9 *)tex));
        HR("  unset texture", IDirect3DDevice9_SetTexture(dev, 0, NULL));
        printf("  tex release %lu\n", IDirect3DTexture9_Release(tex));
    }
    HR("tex dxt odd", IDirect3DDevice9_CreateTexture(dev, 3, 3, 1, 0, D3DFMT_DXT1, D3DPOOL_MANAGED, &tex, NULL));
    HR("tex rt managed", IDirect3DDevice9_CreateTexture(dev, 16, 16, 1, D3DUSAGE_RENDERTARGET,
                                                        D3DFMT_X8R8G8B8, D3DPOOL_MANAGED, &tex, NULL));
    hr = IDirect3DDevice9_CreateCubeTexture(dev, 16, 0, 0, D3DFMT_X8R8G8B8, D3DPOOL_MANAGED, &cube, NULL);
    HR("cube", hr);
    if (SUCCEEDED(hr))
    {
        printf("  cube levels %lu\n", (unsigned long)IDirect3DCubeTexture9_GetLevelCount(cube));
        HR("  cube face 5", IDirect3DCubeTexture9_GetCubeMapSurface(cube, D3DCUBEMAP_FACE_NEGATIVE_Z, 1, &surf));
        if (SUCCEEDED(IDirect3DCubeTexture9_GetCubeMapSurface(cube, D3DCUBEMAP_FACE_NEGATIVE_Z, 1, &surf)))
        {
            IDirect3DSurface9_Release(surf);
            IDirect3DSurface9_Release(surf);
        }
        printf("  cube release %lu\n", IDirect3DCubeTexture9_Release(cube));
    }
    hr = IDirect3DDevice9_CreateVolumeTexture(dev, 8, 4, 2, 0, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &vol, NULL);
    HR("volume", hr);
    if (SUCCEEDED(hr))
    {
        n = IDirect3DVolumeTexture9_GetLevelCount(vol);
        for (i = 0; i < n; i++)
        {
            IDirect3DVolumeTexture9_GetLevelDesc(vol, i, &vd);
            printf("  vlevel %lu %ux%ux%u fmt=%d\n", i, vd.Width, vd.Height, vd.Depth, vd.Format);
        }
        printf("  volume release %lu\n", IDirect3DVolumeTexture9_Release(vol));
    }
    hr = IDirect3DDevice9_CreateOffscreenPlainSurface(dev, 16, 16, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM, &surf, NULL);
    HR("offscreen", hr);
    if (SUCCEEDED(hr))
    {
        RECT r = {2, 2, 10, 6};
        HR("  colorfill sysmem", IDirect3DDevice9_ColorFill(dev, surf, &r, 0xff102030));
        if (SUCCEEDED(IDirect3DSurface9_LockRect(surf, &lr, NULL, D3DLOCK_READONLY)))
        {
            printf("  hash %08lx pitch %d\n", dx_hash(lr.pBits, lr.Pitch * 16), lr.Pitch);
            IDirect3DSurface9_UnlockRect(surf);
        }
        printf("  offscreen release %lu\n", IDirect3DSurface9_Release(surf));
    }

    hr = IDirect3DDevice9_CreateVertexDeclaration(dev, elems, &decl);
    HR("decl", hr);
    if (SUCCEEDED(hr))
    {
        n = 0;
        HR("  decl count", IDirect3DVertexDeclaration9_GetDeclaration(decl, NULL, &n));
        printf("  decl elements %u\n", n);
        memset(back, 0xcc, sizeof(back));
        IDirect3DVertexDeclaration9_GetDeclaration(decl, back, &n);
        for (i = 0; i < n; i++)
            printf("  el %u %u %u %u %u %u\n", back[i].Stream, back[i].Offset, back[i].Type,
                   back[i].Method, back[i].Usage, back[i].UsageIndex);
        HR("  set decl", IDirect3DDevice9_SetVertexDeclaration(dev, decl));
        HR("  fvf after decl", IDirect3DDevice9_GetFVF(dev, &v));
        printf("  fvf %lx\n", v);
        printf("  decl release %lu\n", IDirect3DVertexDeclaration9_Release(decl));
    }
    HR("set fvf", IDirect3DDevice9_SetFVF(dev, D3DFVF_XYZRHW | D3DFVF_TEX2 | D3DFVF_TEXCOORDSIZE3(1)));
    IDirect3DDevice9_GetFVF(dev, &v);
    printf("fvf back %lx\n", v);

    hr = IDirect3DDevice9_CreateStateBlock(dev, D3DSBT_ALL, &sb);
    HR("stateblock", hr);
    if (SUCCEEDED(hr))
    {
        IDirect3DDevice9_SetRenderState(dev, D3DRS_CULLMODE, D3DCULL_NONE);
        HR("  apply", IDirect3DStateBlock9_Apply(sb));
        IDirect3DDevice9_GetRenderState(dev, D3DRS_CULLMODE, &v);
        printf("  cull after apply %lx\n", v);
        printf("  sb release %lu\n", IDirect3DStateBlock9_Release(sb));
    }
    HR("begin sb", IDirect3DDevice9_BeginStateBlock(dev));
    IDirect3DDevice9_SetRenderState(dev, D3DRS_FOGENABLE, TRUE);
    hr = IDirect3DDevice9_EndStateBlock(dev, &sb);
    HR("end sb", hr);
    if (SUCCEEDED(hr))
        IDirect3DStateBlock9_Release(sb);

    HR("clear", IDirect3DDevice9_Clear(dev, 0, NULL, D3DCLEAR_TARGET | D3DCLEAR_ZBUFFER, 0xff00ff00, 1.0f, 0));
    HR("begin scene", IDirect3DDevice9_BeginScene(dev));
    HR("begin scene twice", IDirect3DDevice9_BeginScene(dev));
    HR("end scene", IDirect3DDevice9_EndScene(dev));
    HR("present", IDirect3DDevice9_Present(dev, NULL, NULL, NULL, NULL));
    HR("backbuffer", IDirect3DDevice9_GetBackBuffer(dev, 0, 0, D3DBACKBUFFER_TYPE_MONO, &surf));
    if (SUCCEEDED(IDirect3DDevice9_GetBackBuffer(dev, 0, 0, D3DBACKBUFFER_TYPE_MONO, &surf)))
    {
        IDirect3DSurface9_GetDesc(surf, &sd);
        printf("  bb %ux%u fmt=%d usage=%lx\n", sd.Width, sd.Height, sd.Format, sd.Usage);
        IDirect3DSurface9_Release(surf);
        IDirect3DSurface9_Release(surf);
    }
    render(dev);
    shaders(dev);
    printf("device release %lu\n", IDirect3DDevice9_Release(dev));
}

int main(int argc, char **argv)
{
    CREATE9 create;
    IDirect3D9 *d3d;
    HWND hwnd;

    dx_renderer(argc, argv);
    dx_load(L"d3d9");
    dx_wined3d();
    create = (CREATE9)dx_proc("Direct3DCreate9");
    /* wined3d ignores the SDK version, so this is a whole second d3d9 with its own wined3d
     * adapter: two adapter inits in one process. Each holds two Mesa softpipe contexts
     * (~200M of 262K heap blocks apiece), and until the heap merged a freed block's
     * decommitted pages into the range before it (rtl-heap RtlpDeCommitFreeBlock) the second
     * init could not reuse the first's and exhausted the i386 address space. */
    dx_vm("start");
    d3d = create(1);
    printf("create bad sdk %d\n", d3d != NULL);
    if (d3d)
        printf("bad sdk release %lu\n", IDirect3D9_Release(d3d));
    dx_vm("after first");
    d3d = create(D3D_SDK_VERSION);
    printf("create %d\n", d3d != NULL);
    dx_vm("after second");
    if (!d3d)
        return DONE();
    hwnd = dx_window();
    adapter(d3d);
    format_matrix(d3d);
    device(d3d, hwnd);
    printf("d3d release %lu\n", IDirect3D9_Release(d3d));
    DestroyWindow(hwnd);
    return DONE();
}
