/* modrun probe: d3d10 (dll/directx/wine/d3d10 -> d3d10-rust) against its pre-flip C.
 *
 * Grades what d3d10.dll compiles in from dll/directx/wine/d3dcompiler_43 -- reflection.c's
 * D3D10ReflectShader and blob.c's D3DCreateBlob / D3DGetInputSignatureBlob (now
 * d3dcompiler-common-rust) -- plus the effect loader that drives them. An effect needs a
 * device only for its Create* calls, so the device is a fake: the shader-creating methods
 * hand out counting objects, and every other slot exits with its index (an unexpected call
 * shows as `unexpected device slot N`, never a crash). The effect is Wine's fx_local_shader
 * (dlls/d3d10/tests/effect.c): VS/PS/GS variables, inline shaders, and a GS with stream output.
 * Printed: HRESULTs, counts, sizes, byte checksums, signature fields -- values only, so the
 * C (d3d10_probe as d3d10_c.exe beside d3d10_c.dll) and the Rust outputs diff byte for byte. */
#include "dx_probe.h"
#include <d3d10.h>

typedef HRESULT (WINAPI *CREATE_EFFECT)(void *, SIZE_T, UINT, ID3D10Device *, ID3D10EffectPool *,
                                        ID3D10Effect **);
typedef HRESULT (WINAPI *REFLECT)(const void *, SIZE_T, ID3D10ShaderReflection **);
static CREATE_EFFECT pCreateEffect;
static REFLECT pReflect;

static unsigned int sum(const void *p, SIZE_T n)
{
    const unsigned char *b = p;
    unsigned int h = 2166136261u;
    if (!p)
        return 0;
    while (n--)
        h = (h ^ *b++) * 16777619u;
    return h;
}

/* ---- counting child objects (shaders) -------------------------------------------------- */

static LONG live_objects;
struct fake_obj { const void *vtbl; LONG refs; };
static HRESULT WINAPI obj_QueryInterface(IUnknown *i, REFIID riid, void **out)
{
    *out = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI obj_AddRef(IUnknown *i) { return InterlockedIncrement(&((struct fake_obj *)i)->refs); }
static ULONG WINAPI obj_Release(IUnknown *i)
{
    struct fake_obj *o = (struct fake_obj *)i;
    LONG r = InterlockedDecrement(&o->refs);
    if (!r)
    {
        InterlockedDecrement(&live_objects);
        free(o);
    }
    return r;
}
static void *obj_vtbl[3] = {obj_QueryInterface, obj_AddRef, obj_Release};
static void *new_obj(void)
{
    struct fake_obj *o = malloc(sizeof(*o));
    o->vtbl = obj_vtbl;
    o->refs = 1;
    InterlockedIncrement(&live_objects);
    return o;
}

/* ---- the fake device ------------------------------------------------------------------- */

static LONG device_refs = 1, creates_vs, creates_ps, creates_gs, creates_gs_so, creates_buf;
static ID3D10DeviceVtbl device_vtbl;
static ID3D10Device fake_device = {&device_vtbl};

static void unexpected(int slot)
{
    printf("unexpected device slot %d\n", slot);
    ExitProcess(3);
}
static void WINAPI u0(void) { unexpected(0); }
static void WINAPI u1(void) { unexpected(1); }
static void WINAPI u2(void) { unexpected(2); }
static void WINAPI u3(void) { unexpected(3); }
static void WINAPI u4(void) { unexpected(4); }
static void WINAPI u5(void) { unexpected(5); }
static void WINAPI u6(void) { unexpected(6); }
static void WINAPI u7(void) { unexpected(7); }
static void WINAPI u8(void) { unexpected(8); }
static void WINAPI u9(void) { unexpected(9); }
static void WINAPI u10(void) { unexpected(10); }
static void WINAPI u11(void) { unexpected(11); }
static void WINAPI u12(void) { unexpected(12); }
static void WINAPI u13(void) { unexpected(13); }
static void WINAPI u14(void) { unexpected(14); }
static void WINAPI u15(void) { unexpected(15); }
static void WINAPI u16(void) { unexpected(16); }
static void WINAPI u17(void) { unexpected(17); }
static void WINAPI u18(void) { unexpected(18); }
static void WINAPI u19(void) { unexpected(19); }
static void WINAPI u20(void) { unexpected(20); }
static void WINAPI u21(void) { unexpected(21); }
static void WINAPI u22(void) { unexpected(22); }
static void WINAPI u23(void) { unexpected(23); }
static void WINAPI u24(void) { unexpected(24); }
static void WINAPI u25(void) { unexpected(25); }
static void WINAPI u26(void) { unexpected(26); }
static void WINAPI u27(void) { unexpected(27); }
static void WINAPI u28(void) { unexpected(28); }
static void WINAPI u29(void) { unexpected(29); }
static void WINAPI u30(void) { unexpected(30); }
static void WINAPI u31(void) { unexpected(31); }
static void WINAPI u32(void) { unexpected(32); }
static void WINAPI u33(void) { unexpected(33); }
static void WINAPI u34(void) { unexpected(34); }
static void WINAPI u35(void) { unexpected(35); }
static void WINAPI u36(void) { unexpected(36); }
static void WINAPI u37(void) { unexpected(37); }
static void WINAPI u38(void) { unexpected(38); }
static void WINAPI u39(void) { unexpected(39); }
static void WINAPI u40(void) { unexpected(40); }
static void WINAPI u41(void) { unexpected(41); }
static void WINAPI u42(void) { unexpected(42); }
static void WINAPI u43(void) { unexpected(43); }
static void WINAPI u44(void) { unexpected(44); }
static void WINAPI u45(void) { unexpected(45); }
static void WINAPI u46(void) { unexpected(46); }
static void WINAPI u47(void) { unexpected(47); }
static void WINAPI u48(void) { unexpected(48); }
static void WINAPI u49(void) { unexpected(49); }
static void WINAPI u50(void) { unexpected(50); }
static void WINAPI u51(void) { unexpected(51); }
static void WINAPI u52(void) { unexpected(52); }
static void WINAPI u53(void) { unexpected(53); }
static void WINAPI u54(void) { unexpected(54); }
static void WINAPI u55(void) { unexpected(55); }
static void WINAPI u56(void) { unexpected(56); }
static void WINAPI u57(void) { unexpected(57); }
static void WINAPI u58(void) { unexpected(58); }
static void WINAPI u59(void) { unexpected(59); }
static void WINAPI u60(void) { unexpected(60); }
static void WINAPI u61(void) { unexpected(61); }
static void WINAPI u62(void) { unexpected(62); }
static void WINAPI u63(void) { unexpected(63); }
static void WINAPI u64(void) { unexpected(64); }
static void WINAPI u65(void) { unexpected(65); }
static void WINAPI u66(void) { unexpected(66); }
static void WINAPI u67(void) { unexpected(67); }
static void WINAPI u68(void) { unexpected(68); }
static void WINAPI u69(void) { unexpected(69); }
static void WINAPI u70(void) { unexpected(70); }
static void WINAPI u71(void) { unexpected(71); }
static void WINAPI u72(void) { unexpected(72); }
static void WINAPI u73(void) { unexpected(73); }
static void WINAPI u74(void) { unexpected(74); }
static void WINAPI u75(void) { unexpected(75); }
static void WINAPI u76(void) { unexpected(76); }
static void WINAPI u77(void) { unexpected(77); }
static void WINAPI u78(void) { unexpected(78); }
static void WINAPI u79(void) { unexpected(79); }
static void WINAPI u80(void) { unexpected(80); }
static void WINAPI u81(void) { unexpected(81); }
static void WINAPI u82(void) { unexpected(82); }
static void WINAPI u83(void) { unexpected(83); }
static void WINAPI u84(void) { unexpected(84); }
static void WINAPI u85(void) { unexpected(85); }
static void WINAPI u86(void) { unexpected(86); }
static void WINAPI u87(void) { unexpected(87); }
static void WINAPI u88(void) { unexpected(88); }
static void WINAPI u89(void) { unexpected(89); }
static void WINAPI u90(void) { unexpected(90); }
static void WINAPI u91(void) { unexpected(91); }
static void WINAPI u92(void) { unexpected(92); }
static void WINAPI u93(void) { unexpected(93); }
static void WINAPI u94(void) { unexpected(94); }
static void WINAPI u95(void) { unexpected(95); }
static void WINAPI u96(void) { unexpected(96); }
static void WINAPI u97(void) { unexpected(97); }
static void WINAPI u98(void) { unexpected(98); }
static void WINAPI u99(void) { unexpected(99); }
static void WINAPI u100(void) { unexpected(100); }
static void WINAPI u101(void) { unexpected(101); }
static void WINAPI u102(void) { unexpected(102); }
static void WINAPI u103(void) { unexpected(103); }
static void WINAPI u104(void) { unexpected(104); }
static void WINAPI u105(void) { unexpected(105); }
static void WINAPI u106(void) { unexpected(106); }
static void WINAPI u107(void) { unexpected(107); }
static void WINAPI u108(void) { unexpected(108); }
static void WINAPI u109(void) { unexpected(109); }
static void *unexpected_slots[110] = {u0, u1, u2, u3, u4, u5, u6, u7, u8, u9, u10, u11, u12, u13, u14, u15, u16, u17, u18, u19, u20, u21, u22, u23, u24, u25, u26, u27, u28, u29, u30, u31, u32, u33, u34, u35, u36, u37, u38, u39, u40, u41, u42, u43, u44, u45, u46, u47, u48, u49, u50, u51, u52, u53, u54, u55, u56, u57, u58, u59, u60, u61, u62, u63, u64, u65, u66, u67, u68, u69, u70, u71, u72, u73, u74, u75, u76, u77, u78, u79, u80, u81, u82, u83, u84, u85, u86, u87, u88, u89, u90, u91, u92, u93, u94, u95, u96, u97, u98, u99, u100, u101, u102, u103, u104, u105, u106, u107, u108, u109};

static HRESULT WINAPI dev_QueryInterface(ID3D10Device *d, REFIID riid, void **out)
{
    printf("  device QueryInterface\n");
    *out = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI dev_AddRef(ID3D10Device *d) { return InterlockedIncrement(&device_refs); }
static ULONG WINAPI dev_Release(ID3D10Device *d) { return InterlockedDecrement(&device_refs); }
static HRESULT WINAPI dev_CreateBuffer(ID3D10Device *d, const D3D10_BUFFER_DESC *desc,
                                       const D3D10_SUBRESOURCE_DATA *data, ID3D10Buffer **buffer)
{
    creates_buf++;
    printf("  CreateBuffer width %u bind %#x data %08x\n", desc->ByteWidth, desc->BindFlags,
           data ? sum(data->pSysMem, desc->ByteWidth) : 0);
    *buffer = new_obj();
    return S_OK;
}
static HRESULT WINAPI dev_CreateVertexShader(ID3D10Device *d, const void *code, SIZE_T size,
                                             ID3D10VertexShader **shader)
{
    creates_vs++;
    printf("  CreateVertexShader size %lu code %08x\n", (unsigned long)size, sum(code, size));
    *shader = new_obj();
    return S_OK;
}
static HRESULT WINAPI dev_CreatePixelShader(ID3D10Device *d, const void *code, SIZE_T size,
                                            ID3D10PixelShader **shader)
{
    creates_ps++;
    printf("  CreatePixelShader size %lu code %08x\n", (unsigned long)size, sum(code, size));
    *shader = new_obj();
    return S_OK;
}
static HRESULT WINAPI dev_CreateGeometryShader(ID3D10Device *d, const void *code, SIZE_T size,
                                               ID3D10GeometryShader **shader)
{
    creates_gs++;
    printf("  CreateGeometryShader size %lu code %08x\n", (unsigned long)size, sum(code, size));
    *shader = new_obj();
    return S_OK;
}
static HRESULT WINAPI dev_CreateGeometryShaderWithStreamOutput(ID3D10Device *d, const void *code,
        SIZE_T size, const D3D10_SO_DECLARATION_ENTRY *entries, UINT count, UINT stride,
        ID3D10GeometryShader **shader)
{
    UINT i;
    creates_gs_so++;
    printf("  CreateGeometryShaderWithStreamOutput size %lu code %08x entries %u stride %u\n",
           (unsigned long)size, sum(code, size), count, stride);
    for (i = 0; i < count; ++i)
        printf("    so %u: %s %u start %u count %u slot %u\n", i,
               entries[i].SemanticName ? entries[i].SemanticName : "(null)",
               entries[i].SemanticIndex, entries[i].StartComponent, entries[i].ComponentCount,
               entries[i].OutputSlot);
    *shader = new_obj();
    return S_OK;
}

static void init_device(void)
{
    void **slots = (void **)&device_vtbl;
    size_t i, n = sizeof(device_vtbl) / sizeof(void *);
    if (n > ARRAYSIZE(unexpected_slots))
    {
        printf("device vtable larger than the probe's slot table (%u)\n", (unsigned)n);
        ExitProcess(2);
    }
    for (i = 0; i < n; ++i)
        slots[i] = unexpected_slots[i];
    device_vtbl.QueryInterface = dev_QueryInterface;
    device_vtbl.AddRef = dev_AddRef;
    device_vtbl.Release = dev_Release;
    device_vtbl.CreateBuffer = dev_CreateBuffer;
    device_vtbl.CreateVertexShader = dev_CreateVertexShader;
    device_vtbl.CreatePixelShader = dev_CreatePixelShader;
    device_vtbl.CreateGeometryShader = dev_CreateGeometryShader;
    device_vtbl.CreateGeometryShaderWithStreamOutput = dev_CreateGeometryShaderWithStreamOutput;
}

/* ---- reflection ------------------------------------------------------------------------ */

static void print_param(const char *dir, UINT i, const D3D10_SIGNATURE_PARAMETER_DESC *p)
{
    printf("    %s %u: %s %u reg %u sv %u type %u mask %#x rw %#x\n", dir, i, p->SemanticName,
           p->SemanticIndex, p->Register, p->SystemValueType, p->ComponentType, p->Mask,
           p->ReadWriteMask);
}

static void reflect(const char *tag, const void *code, SIZE_T size)
{
    ID3D10ShaderReflection *r = (void *)0x5a5a5a50;
    D3D10_SHADER_DESC desc;
    D3D10_SIGNATURE_PARAMETER_DESC p;
    HRESULT hr = pReflect(code, size, &r);
    UINT i;
    printf("  reflect %s hr=%08lx\n", tag, (unsigned long)hr);
    if (FAILED(hr))
        return;
    memset(&desc, 0, sizeof(desc));
    hr = ID3D10ShaderReflection_GetDesc(r, &desc);
    printf("    desc hr=%08lx version %#x cbs %u res %u in %u out %u instr %u temps %u\n",
           (unsigned long)hr, desc.Version, desc.ConstantBuffers, desc.BoundResources,
           desc.InputParameters, desc.OutputParameters, desc.InstructionCount,
           desc.TempRegisterCount);
    for (i = 0; i < desc.InputParameters; ++i)
        if (SUCCEEDED(ID3D10ShaderReflection_GetInputParameterDesc(r, i, &p)))
            print_param("in", i, &p);
    for (i = 0; i < desc.OutputParameters; ++i)
        if (SUCCEEDED(ID3D10ShaderReflection_GetOutputParameterDesc(r, i, &p)))
            print_param("out", i, &p);
    printf("    release %lu\n", ID3D10ShaderReflection_Release(r));
}

/* ---- the effect ------------------------------------------------------------------------ */

static void shader(const char *stage, ID3D10EffectPass *pass, HRESULT (WINAPI *get)(ID3D10EffectPass *, D3D10_PASS_SHADER_DESC *))
{
    D3D10_PASS_SHADER_DESC pd = {0};
    D3D10_EFFECT_SHADER_DESC sd;
    D3D10_SIGNATURE_PARAMETER_DESC p;
    HRESULT hr = get(pass, &pd);
    UINT i;
    printf("   %s hr=%08lx index %u valid %d\n", stage, (unsigned long)hr, pd.ShaderIndex,
           pd.pShaderVariable && pd.pShaderVariable->lpVtbl->IsValid(pd.pShaderVariable));
    if (FAILED(hr) || !pd.pShaderVariable->lpVtbl->IsValid(pd.pShaderVariable))
        return;
    memset(&sd, 0, sizeof(sd));
    hr = pd.pShaderVariable->lpVtbl->GetShaderDesc(pd.pShaderVariable, pd.ShaderIndex, &sd);
    printf("    shaderdesc hr=%08lx inline %d len %u code %08x so \"%s\" in %u out %u insig %d\n",
           (unsigned long)hr, sd.IsInline, sd.BytecodeLength, sum(sd.pBytecode, sd.BytecodeLength),
           sd.SODecl ? sd.SODecl : "(null)", sd.NumInputSignatureEntries,
           sd.NumOutputSignatureEntries, sd.pInputSignature != NULL);
    if (FAILED(hr))
        return;
    for (i = 0; i <= sd.NumInputSignatureEntries; ++i)
    {
        hr = pd.pShaderVariable->lpVtbl->GetInputSignatureElementDesc(pd.pShaderVariable, pd.ShaderIndex, i, &p);
        if (SUCCEEDED(hr)) print_param("sig in", i, &p);
        else printf("    sig in %u hr=%08lx\n", i, (unsigned long)hr);
    }
    for (i = 0; i <= sd.NumOutputSignatureEntries; ++i)
    {
        hr = pd.pShaderVariable->lpVtbl->GetOutputSignatureElementDesc(pd.pShaderVariable, pd.ShaderIndex, i, &p);
        if (SUCCEEDED(hr)) print_param("sig out", i, &p);
        else printf("    sig out %u hr=%08lx\n", i, (unsigned long)hr);
    }
    if (sd.pBytecode && sd.BytecodeLength)
        reflect(stage, sd.pBytecode, sd.BytecodeLength);
}

static DWORD fx_local_shader[] =
{
    0x43425844, 0x37f7879b, 0xb6640b9a, 0x373a9d5a, 0x84b37ed2, 0x00000001, 0x00001aab, 0x00000001,
    0x00000024, 0x30315846, 0x00001a7f, 0xfeff1001, 0x00000000, 0x00000000, 0x00000007, 0x00000000,
    0x00000000, 0x00000000, 0x00000001, 0x0000178b, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0000000f, 0x00000007, 0x00000000, 0x74726556,
    0x68537865, 0x72656461, 0x00000400, 0x00000200, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000600, 0x00307600, 0x65786950, 0x6168536c, 0x00726564, 0x00000030, 0x00000002, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000005, 0x47003070, 0x656d6f65, 0x53797274, 0x65646168,
    0x005b0072, 0x00020000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00070000, 0x30670000,
    0x00000400, 0x00000200, 0x00000200, 0x00000000, 0x00000000, 0x00000000, 0x00000600, 0xa8007600,
    0x44000001, 0x92434258, 0xa75ea3fc, 0x13affa34, 0x46be1a21, 0x0104d04a, 0xa8000000, 0x05000001,
    0x34000000, 0x80000000, 0xb4000000, 0xe8000000, 0x2c000000, 0x52000001, 0x44464544, 0x00000000,
    0x00000000, 0x00000000, 0x1c000000, 0x00000000, 0x00fffe04, 0x1c000001, 0x4d000000, 0x6f726369,
    0x74666f73, 0x29522820, 0x534c4820, 0x6853204c, 0x72656461, 0x6d6f4320, 0x656c6970, 0x30312072,
    0x4900312e, 0x2c4e4753, 0x01000000, 0x08000000, 0x20000000, 0x00000000, 0x00000000, 0x03000000,
    0x00000000, 0x0f000000, 0x5000000f, 0x5449534f, 0x004e4f49, 0x4fababab, 0x2c4e4753, 0x01000000,
    0x08000000, 0x20000000, 0x00000000, 0x01000000, 0x03000000, 0x00000000, 0x0f000000, 0x53000000,
    0x4f505f56, 0x49544953, 0x53004e4f, 0x3c524448, 0x40000000, 0x0f000100, 0x5f000000, 0xf2030000,
    0x00001010, 0x67000000, 0xf2040000, 0x00001020, 0x01000000, 0x36000000, 0xf2050000, 0x00001020,
    0x46000000, 0x0000101e, 0x3e000000, 0x53010000, 0x74544154, 0x02000000, 0x00000000, 0x00000000,
    0x02000000, 0x00000000, 0x00000000, 0x00000000, 0x01000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x01000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0xa8000000, 0x44000001, 0x84434258, 0xa05ac55b, 0x929a6a46, 0x4f0df40a,
    0x01a2fea3, 0xa8000000, 0x05000001, 0x34000000, 0x80000000, 0xb4000000, 0xe8000000, 0x2c000000,
    0x52000001, 0x44464544, 0x00000000, 0x00000000, 0x00000000, 0x1c000000, 0x00000000, 0x00fffe04,
    0x1c000001, 0x4d000000, 0x6f726369, 0x74666f73, 0x29522820, 0x534c4820, 0x6853204c, 0x72656461,
    0x6d6f4320, 0x656c6970, 0x30312072, 0x4900312e, 0x2c4e4753, 0x01000000, 0x08000000, 0x20000000,
    0x00000000, 0x00000000, 0x02000000, 0x00000000, 0x0f000000, 0x5000000f, 0x5449534f, 0x004e4f49,
    0x4fababab, 0x2c4e4753, 0x01000000, 0x08000000, 0x20000000, 0x00000000, 0x01000000, 0x03000000,
    0x00000000, 0x0f000000, 0x53000000, 0x4f505f56, 0x49544953, 0x53004e4f, 0x3c524448, 0x40000000,
    0x0f000100, 0x5f000000, 0xf2030000, 0x00001010, 0x67000000, 0xf2040000, 0x00001020, 0x01000000,
    0x2b000000, 0xf2050000, 0x00001020, 0x46000000, 0x0000101e, 0x3e000000, 0x53010000, 0x74544154,
    0x02000000, 0x00000000, 0x00000000, 0x02000000, 0x00000000, 0x00000000, 0x00000000, 0x01000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x01000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x70000000, 0x0001a400, 0x42584400,
    0xf4813443, 0xb6605b8e, 0xc69999b8, 0xcb75f1b5, 0x000001eb, 0x0001a400, 0x00000500, 0x00003400,
    0x00008000, 0x0000b400, 0x0000e800, 0x00012800, 0x45445200, 0x00004446, 0x00000000, 0x00000000,
    0x00000000, 0x00001c00, 0xff040000, 0x000100ff, 0x00001c00, 0x63694d00, 0x6f736f72, 0x28207466,
    0x48202952, 0x204c534c, 0x64616853, 0x43207265, 0x69706d6f, 0x2072656c, 0x312e3031, 0x47534900,
    0x00002c4e, 0x00000100, 0x00000800, 0x00002000, 0x00000000, 0x00000100, 0x00000300, 0x00000000,
    0x00000f00, 0x5f565300, 0x49534f50, 0x4e4f4954, 0x47534f00, 0x00002c4e, 0x00000100, 0x00000800,
    0x00002000, 0x00000000, 0x00000000, 0x00000300, 0x00000000, 0x00000f00, 0x5f565300, 0x67726154,
    0xab007465, 0x444853ab, 0x00003852, 0x00004000, 0x00000e00, 0x00006500, 0x1020f203, 0x00000000,
    0x00003600, 0x1020f208, 0x00000000, 0x00400200, 0x80000000, 0x8000003f, 0x0000003f, 0x80000000,
    0x00003e3f, 0x41545301, 0x00007454, 0x00000200, 0x00000000, 0x00000000, 0x00000100, 0x00000000,
    0x00000000, 0x00000000, 0x00000100, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000100, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x04006700, 0x44000002, 0x23434258, 0x6e8e325e, 0x5f0774e8, 0xbfe636e1, 0x01d3f67a, 0x04000000,
    0x05000002, 0x34000000, 0x80000000, 0xb4000000, 0xe8000000, 0x88000000, 0x52000001, 0x44464544,
    0x00000000, 0x00000000, 0x00000000, 0x1c000000, 0x00000000, 0x00475304, 0x1c000001, 0x4d000000,
    0x6f726369, 0x74666f73, 0x29522820, 0x534c4820, 0x6853204c, 0x72656461, 0x6d6f4320, 0x656c6970,
    0x30312072, 0x4900312e, 0x2c4e4753, 0x01000000, 0x08000000, 0x20000000, 0x00000000, 0x01000000,
    0x03000000, 0x00000000, 0x0f000000, 0x5300000f, 0x4f505f56, 0x49544953, 0x4f004e4f, 0x2c4e4753,
    0x01000000, 0x08000000, 0x20000000, 0x00000000, 0x01000000, 0x03000000, 0x00000000, 0x0f000000,
    0x53000000, 0x4f505f56, 0x49544953, 0x53004e4f, 0x98524448, 0x40000000, 0x26000200, 0x61000000,
    0xf2050000, 0x03002010, 0x00000000, 0x01000000, 0x5d000000, 0x5c010018, 0x67010028, 0xf2040000,
    0x00001020, 0x01000000, 0x5e000000, 0x03020000, 0x36000000, 0xf2060000, 0x00001020, 0x46000000,
    0x0000201e, 0x00000000, 0x13000000, 0x36010000, 0xf2060000, 0x00001020, 0x46000000, 0x0100201e,
    0x00000000, 0x13000000, 0x36010000, 0xf2060000, 0x00001020, 0x46000000, 0x0200201e, 0x00000000,
    0x13000000, 0x09010000, 0x3e010000, 0x53010000, 0x74544154, 0x08000000, 0x00000000, 0x00000000,
    0x02000000, 0x00000000, 0x00000000, 0x00000000, 0x01000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x01000000, 0x03000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x03000000, 0x05000000, 0x03000000, 0x00000000,
    0x00000000, 0x00000000, 0x5b000000, 0x02000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x08000000, 0x67000000, 0x006f735f, 0x00000204, 0x43425844, 0x8e325e23, 0x0774e86e, 0xe636e15f,
    0xd3f67abf, 0x00000001, 0x00000204, 0x00000005, 0x00000034, 0x00000080, 0x000000b4, 0x000000e8,
    0x00000188, 0x46454452, 0x00000044, 0x00000000, 0x00000000, 0x00000000, 0x0000001c, 0x47530400,
    0x00000100, 0x0000001c, 0x7263694d, 0x666f736f, 0x52282074, 0x4c482029, 0x53204c53, 0x65646168,
    0x6f432072, 0x6c69706d, 0x31207265, 0x00312e30, 0x4e475349, 0x0000002c, 0x00000001, 0x00000008,
    0x00000020, 0x00000000, 0x00000001, 0x00000003, 0x00000000, 0x00000f0f, 0x505f5653, 0x5449534f,
    0x004e4f49, 0x4e47534f, 0x0000002c, 0x00000001, 0x00000008, 0x00000020, 0x00000000, 0x00000001,
    0x00000003, 0x00000000, 0x0000000f, 0x505f5653, 0x5449534f, 0x004e4f49, 0x52444853, 0x00000098,
    0x00020040, 0x00000026, 0x05000061, 0x002010f2, 0x00000003, 0x00000000, 0x00000001, 0x0100185d,
    0x0100285c, 0x04000067, 0x001020f2, 0x00000000, 0x00000001, 0x0200005e, 0x00000003, 0x06000036,
    0x001020f2, 0x00000000, 0x00201e46, 0x00000000, 0x00000000, 0x01000013, 0x06000036, 0x001020f2,
    0x00000000, 0x00201e46, 0x00000001, 0x00000000, 0x01000013, 0x06000036, 0x001020f2, 0x00000000,
    0x00201e46, 0x00000002, 0x00000000, 0x01000013, 0x01000009, 0x0100003e, 0x54415453, 0x00000074,
    0x00000008, 0x00000000, 0x00000000, 0x00000002, 0x00000000, 0x00000000, 0x00000000, 0x00000001,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000003, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000003,
    0x00000005, 0x00000003, 0x00000000, 0x00000000, 0x00000000, 0x505f5653, 0x5449534f, 0x2e4e4f49,
    0x24203b78, 0x70696b53, 0x203b782e, 0x505f5653, 0x5449534f, 0x2e4e4f49, 0x52006267, 0x65646e65,
    0x30500072, 0x00315000, 0x00000001, 0x00000002, 0x00000000, 0x00000001, 0x00000002, 0x00000000,
    0x00000001, 0x00000002, 0x00000000, 0x01003250, 0x02000000, 0x00000000, 0x01000000, 0x02000000,
    0x00000000, 0x01000000, 0x02000000, 0x00000000, 0x50000000, 0x01a40033, 0x58440000, 0x81344342,
    0x605b8ef4, 0x9999b8b6, 0x75f1b5c6, 0x0001ebcb, 0x01a40000, 0x00050000, 0x00340000, 0x00800000,
    0x00b40000, 0x00e80000, 0x01280000, 0x44520000, 0x00444645, 0x00000000, 0x00000000, 0x00000000,
    0x001c0000, 0x04000000, 0x0100ffff, 0x001c0000, 0x694d0000, 0x736f7263, 0x2074666f, 0x20295228,
    0x4c534c48, 0x61685320, 0x20726564, 0x706d6f43, 0x72656c69, 0x2e303120, 0x53490031, 0x002c4e47,
    0x00010000, 0x00080000, 0x00200000, 0x00000000, 0x00010000, 0x00030000, 0x00000000, 0x000f0000,
    0x56530000, 0x534f505f, 0x4f495449, 0x534f004e, 0x002c4e47, 0x00010000, 0x00080000, 0x00200000,
    0x00000000, 0x00000000, 0x00030000, 0x00000000, 0x000f0000, 0x56530000, 0x7261545f, 0x00746567,
    0x4853abab, 0x00385244, 0x00400000, 0x000e0000, 0x00650000, 0x20f20300, 0x00000010, 0x00360000,
    0x20f20800, 0x00000010, 0x40020000, 0x00000000, 0x00003f80, 0x00003f80, 0x00000000, 0x003e3f80,
    0x54530100, 0x00745441, 0x00020000, 0x00000000, 0x00000000, 0x00010000, 0x00000000, 0x00000000,
    0x00000000, 0x00010000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00010000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0a5e0000,
    0x00000000, 0x01a80000, 0x58440000, 0xfc924342, 0x34a75ea3, 0x2113affa, 0x4a46be1a, 0x000104d0,
    0x01a80000, 0x00050000, 0x00340000, 0x00800000, 0x00b40000, 0x00e80000, 0x012c0000, 0x44520000,
    0x00444645, 0x00000000, 0x00000000, 0x00000000, 0x001c0000, 0x04000000, 0x0100fffe, 0x001c0000,
    0x694d0000, 0x736f7263, 0x2074666f, 0x20295228, 0x4c534c48, 0x61685320, 0x20726564, 0x706d6f43,
    0x72656c69, 0x2e303120, 0x53490031, 0x002c4e47, 0x00010000, 0x00080000, 0x00200000, 0x00000000,
    0x00000000, 0x00030000, 0x00000000, 0x0f0f0000, 0x4f500000, 0x49544953, 0xab004e4f, 0x534fabab,
    0x002c4e47, 0x00010000, 0x00080000, 0x00200000, 0x00000000, 0x00010000, 0x00030000, 0x00000000,
    0x000f0000, 0x56530000, 0x534f505f, 0x4f495449, 0x4853004e, 0x003c5244, 0x00400000, 0x000f0001,
    0x005f0000, 0x10f20300, 0x00000010, 0x00670000, 0x20f20400, 0x00000010, 0x00010000, 0x00360000,
    0x20f20500, 0x00000010, 0x1e460000, 0x00000010, 0x003e0000, 0x54530100, 0x00745441, 0x00020000,
    0x00000000, 0x00000000, 0x00020000, 0x00000000, 0x00000000, 0x00000000, 0x00010000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00010000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0c0e0000, 0x00000000, 0x02040000, 0x58440000,
    0x5e234342, 0xe86e8e32, 0xe15f0774, 0x7abfe636, 0x0001d3f6, 0x02040000, 0x00050000, 0x00340000,
    0x00800000, 0x00b40000, 0x00e80000, 0x01880000, 0x44520000, 0x00444645, 0x00000000, 0x00000000,
    0x00000000, 0x001c0000, 0x04000000, 0x01004753, 0x001c0000, 0x694d0000, 0x736f7263, 0x2074666f,
    0x20295228, 0x4c534c48, 0x61685320, 0x20726564, 0x706d6f43, 0x72656c69, 0x2e303120, 0x53490031,
    0x002c4e47, 0x00010000, 0x00080000, 0x00200000, 0x00000000, 0x00010000, 0x00030000, 0x00000000,
    0x0f0f0000, 0x56530000, 0x534f505f, 0x4f495449, 0x534f004e, 0x002c4e47, 0x00010000, 0x00080000,
    0x00200000, 0x00000000, 0x00010000, 0x00030000, 0x00000000, 0x000f0000, 0x56530000, 0x534f505f,
    0x4f495449, 0x4853004e, 0x00985244, 0x00400000, 0x00260002, 0x00610000, 0x10f20500, 0x00030020,
    0x00000000, 0x00010000, 0x185d0000, 0x285c0100, 0x00670100, 0x20f20400, 0x00000010, 0x00010000,
    0x005e0000, 0x00030200, 0x00360000, 0x20f20600, 0x00000010, 0x1e460000, 0x00000020, 0x00000000,
    0x00130000, 0x00360100, 0x20f20600, 0x00000010, 0x1e460000, 0x00010020, 0x00000000, 0x00130000,
    0x00360100, 0x20f20600, 0x00000010, 0x1e460000, 0x00020020, 0x00000000, 0x00130000, 0x00090100,
    0x003e0100, 0x54530100, 0x00745441, 0x00080000, 0x00000000, 0x00000000, 0x00020000, 0x00000000,
    0x00000000, 0x00000000, 0x00010000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00010000,
    0x00030000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00030000, 0x00050000, 0x00030000, 0x00000000, 0x00000000, 0x00000000,
    0x0dc20000, 0x00000000, 0x34500000, 0x0001a400, 0x42584400, 0xf4813443, 0xb6605b8e, 0xc69999b8,
    0xcb75f1b5, 0x000001eb, 0x0001a400, 0x00000500, 0x00003400, 0x00008000, 0x0000b400, 0x0000e800,
    0x00012800, 0x45445200, 0x00004446, 0x00000000, 0x00000000, 0x00000000, 0x00001c00, 0xff040000,
    0x000100ff, 0x00001c00, 0x63694d00, 0x6f736f72, 0x28207466, 0x48202952, 0x204c534c, 0x64616853,
    0x43207265, 0x69706d6f, 0x2072656c, 0x312e3031, 0x47534900, 0x00002c4e, 0x00000100, 0x00000800,
    0x00002000, 0x00000000, 0x00000100, 0x00000300, 0x00000000, 0x00000f00, 0x5f565300, 0x49534f50,
    0x4e4f4954, 0x47534f00, 0x00002c4e, 0x00000100, 0x00000800, 0x00002000, 0x00000000, 0x00000000,
    0x00000300, 0x00000000, 0x00000f00, 0x5f565300, 0x67726154, 0xab007465, 0x444853ab, 0x00003852,
    0x00004000, 0x00000e00, 0x00006500, 0x1020f203, 0x00000000, 0x00003600, 0x1020f208, 0x00000000,
    0x00400200, 0x80000000, 0x8000003f, 0x0000003f, 0x80000000, 0x00003e3f, 0x41545301, 0x00007454,
    0x00000200, 0x00000000, 0x00000000, 0x00000100, 0x00000000, 0x00000000, 0x00000000, 0x00000100,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000100, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x000fd500, 0x00000000, 0x0001a800,
    0x42584400, 0xc55b8443, 0x6a46a05a, 0xf40a929a, 0xfea34f0d, 0x000001a2, 0x0001a800, 0x00000500,
    0x00003400, 0x00008000, 0x0000b400, 0x0000e800, 0x00012c00, 0x45445200, 0x00004446, 0x00000000,
    0x00000000, 0x00000000, 0x00001c00, 0xfe040000, 0x000100ff, 0x00001c00, 0x63694d00, 0x6f736f72,
    0x28207466, 0x48202952, 0x204c534c, 0x64616853, 0x43207265, 0x69706d6f, 0x2072656c, 0x312e3031,
    0x47534900, 0x00002c4e, 0x00000100, 0x00000800, 0x00002000, 0x00000000, 0x00000000, 0x00000200,
    0x00000000, 0x000f0f00, 0x534f5000, 0x4f495449, 0xabab004e, 0x47534fab, 0x00002c4e, 0x00000100,
    0x00000800, 0x00002000, 0x00000000, 0x00000100, 0x00000300, 0x00000000, 0x00000f00, 0x5f565300,
    0x49534f50, 0x4e4f4954, 0x44485300, 0x00003c52, 0x01004000, 0x00000f00, 0x00005f00, 0x1010f203,
    0x00000000, 0x00006700, 0x1020f204, 0x00000000, 0x00000100, 0x00002b00, 0x1020f205, 0x00000000,
    0x101e4600, 0x00000000, 0x00003e00, 0x41545301, 0x00007454, 0x00000200, 0x00000000, 0x00000000,
    0x00000200, 0x00000000, 0x00000000, 0x00000000, 0x00000100, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000100, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00118500, 0x00000000, 0x00020400, 0x42584400, 0x325e2343, 0x74e86e8e,
    0x36e15f07, 0xf67abfe6, 0x000001d3, 0x00020400, 0x00000500, 0x00003400, 0x00008000, 0x0000b400,
    0x0000e800, 0x00018800, 0x45445200, 0x00004446, 0x00000000, 0x00000000, 0x00000000, 0x00001c00,
    0x53040000, 0x00010047, 0x00001c00, 0x63694d00, 0x6f736f72, 0x28207466, 0x48202952, 0x204c534c,
    0x64616853, 0x43207265, 0x69706d6f, 0x2072656c, 0x312e3031, 0x47534900, 0x00002c4e, 0x00000100,
    0x00000800, 0x00002000, 0x00000000, 0x00000100, 0x00000300, 0x00000000, 0x000f0f00, 0x5f565300,
    0x49534f50, 0x4e4f4954, 0x47534f00, 0x00002c4e, 0x00000100, 0x00000800, 0x00002000, 0x00000000,
    0x00000100, 0x00000300, 0x00000000, 0x00000f00, 0x5f565300, 0x49534f50, 0x4e4f4954, 0x44485300,
    0x00009852, 0x02004000, 0x00002600, 0x00006100, 0x2010f205, 0x00000300, 0x00000000, 0x00000100,
    0x00185d00, 0x00285c01, 0x00006701, 0x1020f204, 0x00000000, 0x00000100, 0x00005e00, 0x00000302,
    0x00003600, 0x1020f206, 0x00000000, 0x201e4600, 0x00000000, 0x00000000, 0x00001300, 0x00003601,
    0x1020f206, 0x00000000, 0x201e4600, 0x00000100, 0x00000000, 0x00001300, 0x00003601, 0x1020f206,
    0x00000000, 0x201e4600, 0x00000200, 0x00000000, 0x00001300, 0x00000901, 0x00003e01, 0x41545301,
    0x00007454, 0x00000800, 0x00000000, 0x00000000, 0x00000200, 0x00000000, 0x00000000, 0x00000000,
    0x00000100, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000100, 0x00000300, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000300, 0x00000500, 0x00000300, 0x00000000, 0x00000000, 0x00000000, 0x00133900, 0x00000000,
    0x00355000, 0xa5003650, 0x00000000, 0x50000000, 0x00a50037, 0x00010000, 0x38500000, 0x0000a500,
    0x00000100, 0x00020400, 0x42584400, 0x325e2343, 0x74e86e8e, 0x36e15f07, 0xf67abfe6, 0x000001d3,
    0x00020400, 0x00000500, 0x00003400, 0x00008000, 0x0000b400, 0x0000e800, 0x00018800, 0x45445200,
    0x00004446, 0x00000000, 0x00000000, 0x00000000, 0x00001c00, 0x53040000, 0x00010047, 0x00001c00,
    0x63694d00, 0x6f736f72, 0x28207466, 0x48202952, 0x204c534c, 0x64616853, 0x43207265, 0x69706d6f,
    0x2072656c, 0x312e3031, 0x47534900, 0x00002c4e, 0x00000100, 0x00000800, 0x00002000, 0x00000000,
    0x00000100, 0x00000300, 0x00000000, 0x000f0f00, 0x5f565300, 0x49534f50, 0x4e4f4954, 0x47534f00,
    0x00002c4e, 0x00000100, 0x00000800, 0x00002000, 0x00000000, 0x00000100, 0x00000300, 0x00000000,
    0x00000f00, 0x5f565300, 0x49534f50, 0x4e4f4954, 0x44485300, 0x00009852, 0x02004000, 0x00002600,
    0x00006100, 0x2010f205, 0x00000300, 0x00000000, 0x00000100, 0x00185d00, 0x00285c01, 0x00006701,
    0x1020f204, 0x00000000, 0x00000100, 0x00005e00, 0x00000302, 0x00003600, 0x1020f206, 0x00000000,
    0x201e4600, 0x00000000, 0x00000000, 0x00001300, 0x00003601, 0x1020f206, 0x00000000, 0x201e4600,
    0x00000100, 0x00000000, 0x00001300, 0x00003601, 0x1020f206, 0x00000000, 0x201e4600, 0x00000200,
    0x00000000, 0x00001300, 0x00000901, 0x00003e01, 0x41545301, 0x00007454, 0x00000800, 0x00000000,
    0x00000000, 0x00000200, 0x00000000, 0x00000000, 0x00000000, 0x00000100, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000100, 0x00000300, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000300, 0x00000500, 0x00000300,
    0x00000000, 0x00000000, 0x00000000, 0x5f565300, 0x49534f50, 0x4e4f4954, 0x6d00792e, 0x75000015,
    0x2d000017, 0x11000000, 0x00000000, 0xff000000, 0x00ffffff, 0x00000000, 0x58000000, 0x3c000000,
    0x00000000, 0xff000000, 0x00ffffff, 0x00000000, 0x86000000, 0x6a000000, 0x00000000, 0xff000000,
    0x00ffffff, 0x00000000, 0xa5000000, 0x89000000, 0x00000000, 0xff000000, 0xa7ffffff, 0x53000000,
    0x00000002, 0xff000000, 0x3c000003, 0x00000000, 0xff000000, 0x01ffffff, 0x00000004, 0xa9000000,
    0x6a000005, 0x00000000, 0xff000000, 0xabffffff, 0x00000005, 0xcf000000, 0xb3000007, 0x00000007,
    0xff000000, 0xd4ffffff, 0xdc000007, 0x00000009, 0x03000000, 0x0900000a, 0x00000000, 0x0a000000,
    0x0000000a, 0x00000000, 0x0d000000, 0x0300000a, 0x00000000, 0x07000000, 0x00000000, 0x01000000,
    0x10000000, 0x0600000a, 0x00000000, 0x01000000, 0x1c000000, 0x0800000a, 0x00000000, 0x01000000,
    0x28000000, 0x3400000a, 0x0300000a, 0x00000000, 0x07000000, 0x00000000, 0x01000000, 0x37000000,
    0x0600000a, 0x00000000, 0x01000000, 0x43000000, 0x0800000a, 0x00000000, 0x01000000, 0x4f000000,
    0x5b00000a, 0x0300000a, 0x00000000, 0x07000000, 0x00000000, 0x07000000, 0x06000000, 0x0600000c,
    0x00000000, 0x07000000, 0xba000000, 0x0800000d, 0x00000000, 0x07000000, 0xca000000, 0xd200000f,
    0x0300000f, 0x00000000, 0x07000000, 0x00000000, 0x07000000, 0x7d000000, 0x06000011, 0x00000000,
    0x07000000, 0x31000000, 0x08000013, 0x00000000, 0x07000000, 0x41000000, 0x49000015, 0x03000015,
    0x00000000, 0x07000000, 0x00000000, 0x02000000, 0x58000000, 0x06000000, 0x00000000, 0x02000000,
    0x2d000000, 0x08000000, 0x00000000, 0x02000000, 0x86000000, 0x4c000000, 0x03000015, 0x00000000,
    0x07000000, 0x00000000, 0x02000000, 0xff000000, 0x06000003, 0x00000000, 0x03000000, 0x4f000000,
    0x08000015, 0x00000000, 0x02000000, 0xa9000000, 0x57000005, 0x03000015, 0x00000000, 0x07000000,
    0x00000000, 0x02000000, 0xff000000, 0x06000003, 0x00000000, 0x03000000, 0x5a000000, 0x08000015,
    0x00000000, 0x02000000, 0xa9000000, 0x62000005, 0x03000015, 0x00000000, 0x07000000, 0x00000000,
    0x02000000, 0xff000000, 0x06000003, 0x00000000, 0x03000000, 0x65000000, 0x08000015, 0x00000000,
    0x07000000, 0x83000000, 0x00000017,
};

int main(int argc, char **argv)
{
    ID3D10Effect *effect = (void *)0x5a5a5a50;
    D3D10_EFFECT_DESC ed;
    D3D10_TECHNIQUE_DESC td;
    D3D10_PASS_DESC passdesc;
    ID3D10EffectTechnique *tech;
    ID3D10EffectPass *pass;
    static const DWORD junk[16] = {0x43425844, 1, 2, 3, 4, 1, 64, 0};
    HRESULT hr;
    UINT i;

    dx_load(L"d3d10");
    pCreateEffect = (CREATE_EFFECT)dx_proc("D3D10CreateEffectFromMemory");
    pReflect = (REFLECT)dx_proc("D3D10ReflectShader");
    init_device();

    /* D3D10ReflectShader on data that is not a shader. */
    reflect("junk", junk, sizeof(junk));
    reflect("truncated", fx_local_shader, 16);

    /* Every DXBC shader embedded in the effect (the outer container is the effect itself),
     * reflected directly: D3D10ReflectShader over vkd3d, independent of the effect parser. */
    for (i = 1; i + 8 < ARRAYSIZE(fx_local_shader); ++i)
        if (fx_local_shader[i] == 0x43425844 && fx_local_shader[i + 6] <= (ARRAYSIZE(fx_local_shader) - i) * 4)
        {
            char tag[32];
            sprintf(tag, "embedded@%u", i);
            reflect(tag, &fx_local_shader[i], fx_local_shader[i + 6]);
        }

    /* The DXBC total size (dword 6), as Wine's tests pass it: vkd3d checksums exactly that many
     * bytes, and the array is padded to a dword. */
    hr = pCreateEffect(fx_local_shader, fx_local_shader[6], 0, &fake_device, NULL, &effect);
    printf("create effect hr=%08lx device refs %ld live %ld\n", (unsigned long)hr, device_refs,
           live_objects);
    if (FAILED(hr))
    {
        printf("probe done\n");
        return 0;
    }
    hr = effect->lpVtbl->GetDesc(effect, &ed);
    printf("effect desc hr=%08lx cbs %u shared-cbs %u globals %u shared-globals %u techniques %u\n",
           (unsigned long)hr, ed.ConstantBuffers, ed.SharedConstantBuffers, ed.GlobalVariables,
           ed.SharedGlobalVariables, ed.Techniques);
    tech = effect->lpVtbl->GetTechniqueByIndex(effect, 0);
    hr = tech->lpVtbl->GetDesc(tech, &td);
    printf("technique hr=%08lx %s passes %u\n", (unsigned long)hr, td.Name, td.Passes);
    for (i = 0; i < td.Passes; ++i)
    {
        pass = tech->lpVtbl->GetPassByIndex(tech, i);
        memset(&passdesc, 0, sizeof(passdesc));
        hr = pass->lpVtbl->GetDesc(pass, &passdesc);
        printf(" pass %u hr=%08lx %s ia-sig %lu %08x\n", i, (unsigned long)hr, passdesc.Name,
               (unsigned long)passdesc.IAInputSignatureSize,
               sum(passdesc.pIAInputSignature, passdesc.IAInputSignatureSize));
        shader("vs", pass, pass->lpVtbl->GetVertexShaderDesc);
        shader("gs", pass, pass->lpVtbl->GetGeometryShaderDesc);
        shader("ps", pass, pass->lpVtbl->GetPixelShaderDesc);
    }
    printf("creates vs %ld ps %ld gs %ld gs-so %ld buffers %ld\n", creates_vs, creates_ps,
           creates_gs, creates_gs_so, creates_buf);
    printf("effect release %lu\n", effect->lpVtbl->Release(effect));
    printf("final device refs %ld live objects %ld\n", device_refs, live_objects);
    printf("probe done\n");
    return 0;
}
