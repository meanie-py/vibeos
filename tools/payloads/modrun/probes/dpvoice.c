/* modrun probe: dpvoice (dll/directx/wine/dpvoice -> dpvoice-rust) against its pre-flip C.
 *
 * Wine's DirectPlay Voice is a class factory over three objects whose methods are almost all
 * stubs. This grades what has logic -- the factory table (all three CLSIDs and a foreign one),
 * the static factory's refcount, CreateInstance, each object's QueryInterface and refcount,
 * and GetCompressionTypes' buffer-size protocol through both the client and the server -- and
 * every stub by the HRESULT it returns. mingw ships no dvoice.h, so the GUIDs come from
 * sdk/include/psdk/dvoice.h and methods are called by vtable slot.
 * Values only: no pointer is printed, only whether it is what it should be. */
#include "dx_probe.h"
#include <objbase.h>

DEFINE_GUID(CLSID_DirectPlayVoiceClient, 0xb9f3eb85, 0xb781, 0x4ac1, 0x8d, 0x90, 0x93, 0xa0, 0x5e, 0xe3, 0x7d, 0x7d);
DEFINE_GUID(CLSID_DirectPlayVoiceServer, 0xd3f5b8e6, 0x9b78, 0x4a4c, 0x94, 0xea, 0xca, 0x23, 0x97, 0xb6, 0x63, 0xd3);
DEFINE_GUID(CLSID_DirectPlayVoiceTest, 0x0f0f094b, 0xb01c, 0x4091, 0xa1, 0x4d, 0xdd, 0x0c, 0xd8, 0x07, 0x71, 0x1a);
DEFINE_GUID(IID_IDirectPlayVoiceClient, 0x1dfdc8ea, 0xbcf7, 0x41d6, 0xb2, 0x95, 0xab, 0x64, 0xb3, 0xb2, 0x33, 0x06);
DEFINE_GUID(IID_IDirectPlayVoiceServer, 0xfaa1c173, 0x0468, 0x43b6, 0x8a, 0x2a, 0xea, 0x8a, 0x4f, 0x20, 0x76, 0xc9);
DEFINE_GUID(IID_IDirectPlayVoiceTest, 0xd26af734, 0x208b, 0x41da, 0x82, 0x24, 0xe0, 0xce, 0x79, 0x81, 0x0b, 0xe1);

typedef struct
{
    DWORD dwSize;
    GUID guidType;
    WCHAR *lpszName, *lpszDescription;
    DWORD dwFlags, dwMaxBitsPerSecond;
} DVCOMPRESSIONINFO;

typedef struct
{
    void **lpVtbl;
} OBJ;

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CREATE)(const GUID *, void **);
typedef HRESULT(WINAPI *QI)(OBJ *, REFIID, void **);
typedef ULONG(WINAPI *REF)(OBJ *);
typedef HRESULT(WINAPI *A1)(OBJ *, void *);
typedef HRESULT(WINAPI *A2)(OBJ *, void *, void *);
typedef HRESULT(WINAPI *A3)(OBJ *, void *, void *, void *);
typedef HRESULT(WINAPI *A4)(OBJ *, void *, void *, void *, void *);
typedef HRESULT(WINAPI *A5)(OBJ *, void *, void *, void *, void *, void *);
typedef HRESULT(WINAPI *GETCOMP)(OBJ *, void *, DWORD *, DWORD *, DWORD);

static const IID *const iids[] = {
    &IID_IUnknown, &IID_IDirectPlayVoiceClient, &IID_IDirectPlayVoiceServer,
    &IID_IDirectPlayVoiceTest, &IID_IClassFactory,
};
#define NIIDS (sizeof(iids) / sizeof(iids[0]))

static void qi(const char *tag, OBJ *obj)
{
    size_t i;
    for (i = 0; i < NIIDS; i++)
    {
        OBJ *out = (OBJ *)(ULONG_PTR)1;
        HRESULT hr = ((QI)obj->lpVtbl[0])(obj, iids[i], (void **)&out);
        printf("  %s qi[%u] hr=%08lx same %d\n", tag, (unsigned)i, (unsigned long)hr,
               SUCCEEDED(hr) ? out == obj : out == (OBJ *)(ULONG_PTR)1 ? 3 : out == NULL ? 0 : 2);
        if (SUCCEEDED(hr))
            ((REF)obj->lpVtbl[2])(obj);
    }
    printf("  %s addref %lu release %lu\n", tag, ((REF)obj->lpVtbl[1])(obj),
           ((REF)obj->lpVtbl[2])(obj));
}

/* Each stub slot with null arguments (the stubs only log), at its EXACT arity: these are
 * stdcall on i386, where the callee pops its own arguments. `arity[i]` is slot 3+i's count
 * after `this`; 0 marks GetCompressionTypes, graded on its own. */
static void stubs(const char *tag, OBJ *obj, const unsigned char *arity, int n)
{
    int i;
    HRESULT hr;
    for (i = 0; i < n; i++)
    {
        void *f = obj->lpVtbl[3 + i];
        switch (arity[i])
        {
        case 0: continue;
        case 1: hr = ((A1)f)(obj, 0); break;
        case 2: hr = ((A2)f)(obj, 0, 0); break;
        case 3: hr = ((A3)f)(obj, 0, 0, 0); break;
        case 4: hr = ((A4)f)(obj, 0, 0, 0, 0); break;
        default: hr = ((A5)f)(obj, 0, 0, 0, 0, 0); break;
        }
        printf("  %s slot %d hr=%08lx\n", tag, 3 + i, (unsigned long)hr);
    }
}

static void wprint(const char *tag, const WCHAR *s)
{
    printf("%s \"", tag);
    for (; s && *s; s++)
        printf("%c", *s < 0x80 ? (char)*s : '?');
    printf("\"\n");
}

/* GetCompressionTypes: null size/count, flags, too small, null data, exact, generous. */
static void compression(const char *tag, OBJ *obj, int slot)
{
    GETCOMP get = (GETCOMP)obj->lpVtbl[slot];
    union
    {
        DVCOMPRESSIONINFO info;
        BYTE raw[256];
    } buf;
    DWORD size, count, need = 0;
    HRESULT hr;
    int i;

    count = 7;
    printf("  %s null size hr=%08lx\n", tag, (unsigned long)get(obj, &buf, NULL, &count, 0));
    size = sizeof(buf);
    printf("  %s null count hr=%08lx\n", tag, (unsigned long)get(obj, &buf, &size, NULL, 0));
    size = sizeof(buf), count = 7;
    hr = get(obj, &buf, &size, &count, 1);
    printf("  %s flags hr=%08lx size %lu count %lu\n", tag, (unsigned long)hr, size, count);
    size = 0, count = 7;
    hr = get(obj, NULL, &size, &count, 0);
    printf("  %s probe hr=%08lx size %lu count %lu\n", tag, (unsigned long)hr, size, count);
    need = size;
    size = need - 1;
    hr = get(obj, &buf, &size, &count, 0);
    printf("  %s short hr=%08lx size %lu\n", tag, (unsigned long)hr, size);
    size = need;
    hr = get(obj, NULL, &size, &count, 0);
    printf("  %s null data hr=%08lx size %lu\n", tag, (unsigned long)hr, size);
    for (i = 0; i < 2; i++)
    {
        memset(&buf, 0xcc, sizeof(buf));
        size = i ? sizeof(buf) : need, count = 7;
        hr = get(obj, &buf, &size, &count, 0);
        printf("  %s get[%d] hr=%08lx size %lu count %lu\n", tag, i, (unsigned long)hr, size,
               count);
        if (FAILED(hr))
            continue;
        printf("   info size %lu flags %lx bits %lu desc null %d name inline %d\n",
               buf.info.dwSize, buf.info.dwFlags, buf.info.dwMaxBitsPerSecond,
               buf.info.lpszDescription == NULL,
               buf.info.lpszName == (WCHAR *)(buf.raw + sizeof(DVCOMPRESSIONINFO)));
        dx_words("   guid", &buf.info.guidType, sizeof(GUID));
        wprint("   name", buf.info.lpszName);
        printf("   after %02x\n", buf.raw[need]); /* untouched past what it reported */
    }
}

int main(void)
{
    static const struct
    {
        const CLSID *clsid;
        const IID *iid;
        const char *tag;
        unsigned char arity[14];
        int n, comp;
    } classes[] = {
        /* client.c: Initialize, Connect, Disconnect, GetSessionDesc, Get/SetClientConfig,
         * GetCaps, GetCompressionTypes, Set/GetTransmitTargets, Create/Delete3DSoundBuffer,
         * SetNotifyMask, GetSoundDeviceConfig */
        {&CLSID_DirectPlayVoiceClient, &IID_IDirectPlayVoiceClient, "client",
         {5, 3, 1, 1, 1, 1, 1, 0, 3, 3, 5, 2, 2, 2}, 14, 10},
        /* server.c: Initialize, Start/StopSession, Get/SetSessionDesc, GetCaps,
         * GetCompressionTypes, Set/GetTransmitTargets, SetNotifyMask */
        {&CLSID_DirectPlayVoiceServer, &IID_IDirectPlayVoiceServer, "server",
         {5, 2, 1, 1, 1, 1, 0, 4, 4, 2}, 10, 9},
        /* client.c: CheckAudioSetup */
        {&CLSID_DirectPlayVoiceTest, &IID_IDirectPlayVoiceTest, "test", {4}, 1, 0},
    };
    GETCLASS get_class;
    IClassFactory *cf;
    OBJ *obj;
    HRESULT hr;
    size_t c;

    dx_load(L"dpvoice");
    get_class = (GETCLASS)dx_proc("DllGetClassObject");
    {
        void *out = (void *)(ULONG_PTR)1;
        printf("DirectPlayVoiceCreate hr=%08lx\n",
               (unsigned long)((CREATE)dx_proc("DirectPlayVoiceCreate"))(&IID_IDirectPlayVoiceClient, &out));
        cf = (IClassFactory *)(ULONG_PTR)1;
        hr = get_class(&IID_IUnknown, &IID_IClassFactory, (void **)&cf);
        printf("foreign clsid hr=%08lx untouched %d\n", (unsigned long)hr,
               cf == (IClassFactory *)(ULONG_PTR)1);
    }

    for (c = 0; c < sizeof(classes) / sizeof(classes[0]); c++)
    {
        const char *tag = classes[c].tag;
        cf = NULL;
        /* DllGetClassObject ignores riid: any IID gets the factory. */
        hr = get_class(classes[c].clsid, &IID_IUnknown, (void **)&cf);
        printf("%s factory hr=%08lx\n", tag, (unsigned long)hr);
        if (FAILED(hr) || !cf)
            continue;
        printf("  factory addref %lu release %lu\n", IClassFactory_AddRef(cf),
               IClassFactory_Release(cf));
        HR("  lock", IClassFactory_LockServer(cf, TRUE));
        HR("  unlock", IClassFactory_LockServer(cf, FALSE));
        obj = (OBJ *)(ULONG_PTR)1;
        hr = IClassFactory_CreateInstance(cf, NULL, &IID_IClassFactory, (void **)&obj);
        printf("  create bad iid hr=%08lx null %d\n", (unsigned long)hr, obj == NULL);
        obj = NULL;
        hr = IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, (void **)&obj);
        printf("  create unknown hr=%08lx\n", (unsigned long)hr);
        if (obj)
            printf("  unknown release %lu\n", ((REF)obj->lpVtbl[2])(obj));
        obj = NULL;
        hr = IClassFactory_CreateInstance(cf, NULL, classes[c].iid, (void **)&obj);
        printf("  create hr=%08lx got %d\n", (unsigned long)hr, obj != NULL);
        printf("  factory release %lu\n", IClassFactory_Release(cf));
        if (!obj)
            continue;
        qi(tag, obj);
        stubs(tag, obj, classes[c].arity, classes[c].n);
        if (classes[c].comp)
            compression(tag, obj, classes[c].comp);
        printf("  %s final release %lu\n", tag, ((REF)obj->lpVtbl[2])(obj));
    }
    printf("probe done\n");
    return 0;
}
