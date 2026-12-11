/* modrun probe: dxdiagn (dll/directx/wine/dxdiagn -> dxdiagn-rust) against its pre-flip C.
 *
 * dxdiagn's provider builds a tree of containers and properties describing the machine --
 * system info, display devices (Direct3D 9, else the DirectDraw fallback), sound devices,
 * DirectShow filters, DirectX files -- and its containers walk that tree by index and by a
 * dotted path. This grades:
 *   - the factory, Initialize's argument checks, GetRootContainer before and after;
 *   - the WHOLE tree: every container's children and every property's VARIANT type and value;
 *   - the container API's edge cases: an index past the end, a zero or short buffer (and what
 *     the short buffer holds afterwards), NULL arguments, and dotted paths with empty, trailing
 *     and unknown components.
 * Both variants run on the same machine moments apart, so the tree must match, except the
 * clock and the page file, which move between the two runs: those properties print their type
 * only. Values only: no pointer is printed.
 *
 * Two modes. The default grades everything short of a real Initialize, and prints the SMBIOS
 * processor entries that Initialize's WMI query depends on. `tree` runs Initialize and walks
 * the result: with no SMBIOS processor, wbemprox's Win32_Processor view is empty, and the C
 * then calls a method on a NULL object (see the suite's `tree` case). */
#include "dx_probe.h"
#include <objbase.h>
#include <oleauto.h>
#include <dxdiag.h>

#ifndef ARRAY_SIZE
#define ARRAY_SIZE(a) (sizeof(a) / sizeof((a)[0]))
#endif

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);

/* What wbemprox's Win32_Processor is built from: GetSystemFirmwareTable('RSMB'), an 8-byte
 * prologue (the last DWORD is the table length), then type/length/handle entries, each
 * followed by its string set, which ends in a double NUL. */
static void smbios(void)
{
    BYTE *buf;
    UINT len = GetSystemFirmwareTable('RSMB', 0, NULL, 0), got, n = 0, cpus = 0;
    DWORD table;
    BYTE *p, *end;

    printf("rsmb size %u\n", len);
    if (len < 8 || !(buf = malloc(len)))
        return;
    got = GetSystemFirmwareTable('RSMB', 0, buf, len);
    memcpy(&table, buf + 4, 4);
    printf("rsmb got %u version %u.%u table %lu\n", got, buf[1], buf[2], (unsigned long)table);
    p = buf + 8;
    end = buf + 8 + (table < len - 8 ? table : len - 8);
    printf("rsmb types");
    while (p + 4 <= end && p[1] >= 4 && n < 64)
    {
        printf(" %u", p[0]);
        if (p[0] == 4)
            cpus++;
        if (p[0] == 127)
            break;
        p += p[1];
        while (p + 1 < end && (p[0] || p[1]))
            p++;
        p += 2;
        n++;
    }
    printf("\nrsmb entries %u processors %u\n", n, cpus);
    free(buf);
}

static void wout(const WCHAR *s)
{
    for (; s && *s; s++)
        putchar(*s < 0x80 ? (char)*s : '?');
}

/* The clock (szTime*) and the page file (ullUsed/AvailPageFile, szPageFile*) change between the
 * C and the Rust run. */
static int volatile_prop(const WCHAR *name)
{
    return !wcsncmp(name, L"szTime", 6) || wcsstr(name, L"PageFile") != NULL;
}

static void prop(const char *ind, IDxDiagContainer *c, const WCHAR *name)
{
    VARIANT v;
    HRESULT hr;

    VariantInit(&v);
    hr = IDxDiagContainer_GetProp(c, name, &v);
    printf("%s", ind);
    wout(name);
    printf(" hr=%08lx vt %u", (unsigned long)hr, V_VT(&v));
    if (SUCCEEDED(hr) && !volatile_prop(name))
    {
        switch (V_VT(&v))
        {
        case VT_BSTR:
            printf(" \"");
            wout(V_BSTR(&v));
            printf("\" len %u", SysStringLen(V_BSTR(&v)));
            break;
        case VT_UI4: printf(" %lu", (unsigned long)V_UI4(&v)); break;
        case VT_I4: printf(" %ld", (long)V_I4(&v)); break;
        case VT_BOOL: printf(" %d", V_BOOL(&v)); break;
        case VT_UI8: printf(" %llu", (unsigned long long)V_UI8(&v)); break;
        default: break;
        }
    }
    printf("\n");
    VariantClear(&v);
}

static void walk(IDxDiagContainer *c, int depth)
{
    char ind[24];
    WCHAR name[256];
    DWORD n = 0, i;
    HRESULT hr;
    int d;

    for (d = 0; d < depth * 2 && d < (int)sizeof(ind) - 1; d++)
        ind[d] = ' ';
    ind[d] = 0;

    hr = IDxDiagContainer_GetNumberOfProps(c, &n);
    printf("%sprops hr=%08lx %lu\n", ind, (unsigned long)hr, n);
    for (i = 0; SUCCEEDED(hr) && i < n; i++)
    {
        memset(name, 0, sizeof(name));
        if (SUCCEEDED(IDxDiagContainer_EnumPropNames(c, i, name, ARRAY_SIZE(name))))
            prop(ind, c, name);
        else
            printf("%sprop %lu: enum failed\n", ind, i);
    }
    printf("%sprop past end hr=%08lx\n", ind,
           (unsigned long)IDxDiagContainer_EnumPropNames(c, n, name, ARRAY_SIZE(name)));

    n = 0;
    hr = IDxDiagContainer_GetNumberOfChildContainers(c, &n);
    printf("%schildren hr=%08lx %lu\n", ind, (unsigned long)hr, n);
    for (i = 0; SUCCEEDED(hr) && i < n; i++)
    {
        IDxDiagContainer *sub = NULL;
        memset(name, 0, sizeof(name));
        hr = IDxDiagContainer_EnumChildContainerNames(c, i, name, ARRAY_SIZE(name));
        printf("%s[%lu] hr=%08lx \"", ind, i, (unsigned long)hr);
        wout(name);
        printf("\"\n");
        if (FAILED(hr))
            break;
        hr = IDxDiagContainer_GetChildContainer(c, name, &sub);
        if (SUCCEEDED(hr) && sub && depth < 6)
            walk(sub, depth + 1);
        else
            printf("%s get hr=%08lx\n", ind, (unsigned long)hr);
        if (sub)
            IDxDiagContainer_Release(sub);
    }
    printf("%schild past end hr=%08lx\n", ind,
           (unsigned long)IDxDiagContainer_EnumChildContainerNames(c, n, name, ARRAY_SIZE(name)));
}

static void path(IDxDiagContainer *root, const WCHAR *p)
{
    IDxDiagContainer *c = NULL;
    DWORD props = 0, kids = 0;
    HRESULT hr = IDxDiagContainer_GetChildContainer(root, p, &c);
    printf("path \"");
    wout(p);
    printf("\" hr=%08lx", (unsigned long)hr);
    if (SUCCEEDED(hr) && c)
    {
        IDxDiagContainer_GetNumberOfProps(c, &props);
        IDxDiagContainer_GetNumberOfChildContainers(c, &kids);
        printf(" props %lu children %lu", props, kids);
        IDxDiagContainer_Release(c);
    }
    printf("\n");
}

static void edges(IDxDiagContainer *root)
{
    WCHAR name[64];
    VARIANT v;
    DWORD len;
    HRESULT hr;

    printf("children null hr=%08lx\n",
           (unsigned long)IDxDiagContainer_GetNumberOfChildContainers(root, NULL));
    printf("props null hr=%08lx\n", (unsigned long)IDxDiagContainer_GetNumberOfProps(root, NULL));
    printf("enum child null hr=%08lx\n",
           (unsigned long)IDxDiagContainer_EnumChildContainerNames(root, 0, NULL, 10));
    printf("enum child zero hr=%08lx\n",
           (unsigned long)IDxDiagContainer_EnumChildContainerNames(root, 0, name, 0));

    memset(name, 0, sizeof(name));
    hr = IDxDiagContainer_EnumChildContainerNames(root, 0, name, ARRAY_SIZE(name));
    len = (DWORD)wcslen(name);
    printf("first child hr=%08lx len %lu\n", (unsigned long)hr, len);
    if (len)
    {
        /* Exactly the length (no room for the NUL), then one short. */
        DWORD tries[] = {len + 1, len, len - 1, 1};
        unsigned t, k;
        for (t = 0; t < 4; t++)
        {
            for (k = 0; k < ARRAY_SIZE(name); k++)
                name[k] = 'Z';
            hr = IDxDiagContainer_EnumChildContainerNames(root, 0, name, tries[t]);
            printf("child cch %lu hr=%08lx \"", tries[t], (unsigned long)hr);
            for (k = 0; k < len + 1 && name[k]; k++)
                putchar(name[k] < 0x80 ? (char)name[k] : '?');
            printf("\" nul at %u\n", k);
        }
    }
    {
        IDxDiagContainer *none = NULL;
        printf("get child null name hr=%08lx\n",
               (unsigned long)IDxDiagContainer_GetChildContainer(root, NULL, &none));
    }
    printf("get child null out hr=%08lx\n",
           (unsigned long)IDxDiagContainer_GetChildContainer(root, L"DxDiag_SystemInfo", NULL));
    VariantInit(&v);
    printf("prop null name hr=%08lx\n", (unsigned long)IDxDiagContainer_GetProp(root, NULL, &v));
    printf("prop null out hr=%08lx\n",
           (unsigned long)IDxDiagContainer_GetProp(root, L"dwOSMajorVersion", NULL));
    printf("prop unknown hr=%08lx vt %u\n",
           (unsigned long)IDxDiagContainer_GetProp(root, L"nosuch", &v), V_VT(&v));
    VariantClear(&v);

    path(root, L"DxDiag_SystemInfo");
    path(root, L"DxDiag_SystemInfo.");
    path(root, L"DxDiag_SystemInfo..");
    path(root, L"DxDiag_DisplayDevices.0");
    path(root, L"DxDiag_DisplayDevices.0.");
    path(root, L"DxDiag_DisplayDevices..0");
    path(root, L".DxDiag_SystemInfo");
    path(root, L"DxDiag_SystemInfo.nosuch");
    path(root, L"dxdiag_systeminfo");
    path(root, L"nosuch");
    path(root, L"");
    path(root, L".");
}

int main(int argc, char **argv)
{
    int tree = argc > 1 && !strcmp(argv[1], "tree");
    GETCLASS get_class;
    IClassFactory *cf = NULL;
    IDxDiagProvider *prov = NULL;
    IDxDiagContainer *root = NULL;
    DXDIAG_INIT_PARAMS params;
    HRESULT hr;

    CoInitialize(NULL);
    if (!tree)
        smbios();
    dx_load(L"dxdiagn");
    get_class = (GETCLASS)dx_proc("DllGetClassObject");
    hr = get_class(&IID_IUnknown, &IID_IClassFactory, (void **)&cf);
    printf("foreign clsid hr=%08lx\n", (unsigned long)hr);
    cf = NULL;
    hr = get_class(&CLSID_DxDiagProvider, &IID_IClassFactory, (void **)&cf);
    printf("factory hr=%08lx\n", (unsigned long)hr);
    if (!cf)
        return 1;
    HR("lock", IClassFactory_LockServer(cf, TRUE));
    HR("unlock", IClassFactory_LockServer(cf, FALSE));
    hr = IClassFactory_CreateInstance(cf, NULL, &IID_IDxDiagContainer, (void **)&prov);
    printf("create wrong iid hr=%08lx null %d\n", (unsigned long)hr, prov == NULL);
    prov = NULL;
    hr = IClassFactory_CreateInstance(cf, NULL, &IID_IDxDiagProvider, (void **)&prov);
    printf("create hr=%08lx\n", (unsigned long)hr);
    IClassFactory_Release(cf);
    if (!prov)
        return 1;

    hr = IDxDiagProvider_GetRootContainer(prov, &root);
    printf("root before init hr=%08lx null %d\n", (unsigned long)hr, root == NULL);
    if (root)
        IDxDiagContainer_Release(root), root = NULL;
    printf("init null hr=%08lx\n", (unsigned long)IDxDiagProvider_Initialize(prov, NULL));
    memset(&params, 0, sizeof(params));
    params.dwSize = sizeof(params) - 1;
    params.dwDxDiagHeaderVersion = DXDIAG_DX9_SDK_VERSION;
    printf("init size hr=%08lx\n", (unsigned long)IDxDiagProvider_Initialize(prov, &params));
    params.dwSize = sizeof(params);
    params.dwDxDiagHeaderVersion = DXDIAG_DX9_SDK_VERSION + 1;
    printf("init version hr=%08lx\n", (unsigned long)IDxDiagProvider_Initialize(prov, &params));
    params.dwDxDiagHeaderVersion = DXDIAG_DX9_SDK_VERSION;
    if (!tree)
    {
        printf("provider release %lu\n", IDxDiagProvider_Release(prov));
        printf("probe done\n");
        return 0;
    }
    printf("init hr=%08lx\n", (unsigned long)IDxDiagProvider_Initialize(prov, &params));
    printf("init again hr=%08lx\n", (unsigned long)IDxDiagProvider_Initialize(prov, &params));
    printf("root null hr=%08lx\n", (unsigned long)IDxDiagProvider_GetRootContainer(prov, NULL));
    hr = IDxDiagProvider_GetRootContainer(prov, &root);
    printf("root hr=%08lx\n", (unsigned long)hr);
    if (root)
    {
        walk(root, 0);
        edges(root);
        printf("root release %lu\n", IDxDiagContainer_Release(root));
    }
    printf("provider release %lu\n", IDxDiagProvider_Release(prov));
    printf("probe done\n");
    return 0;
}
