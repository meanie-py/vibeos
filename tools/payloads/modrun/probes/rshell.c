/* modrun probe: rshell (base/shell/rshell -> rshell-rust, `port cppapp`), shipping Rust against
 * the pre-flip C.
 *
 * Staged twice, like mmcshext's: named rshell_c.exe it loads rshell_c.dll (the C oracle) from
 * its own directory, under any other name the system rshell.dll. Values only, never pointers.
 *
 * Covered, none of which smoke reaches (explorer only probes rshell for exports it lacks):
 * - CBandSite_CreateInstance / CBandSiteMenu_CreateInstance: shellbars (shellbars-rust in
 *   rshell.dll; the oracle links the C++). Plain, and AGGREGATED the way explorer's taskbar
 *   site creates its band site (tbsite.cpp passes itself as the outer unknown): CBandSite is
 *   DECLARE_AGGREGATABLE, so its creator builds a CComAggObject whose contained interfaces
 *   count on the outer and answer IID_IUnknown with it. The aggregate's last Release is not
 *   printed: ReactOS's CComAggObject hands out its inner unknown without an AddRef, so the C
 *   returns 0xFFFFFFFF there (and leaks the object) where the Rust, as ATL does, returns 0.
 * - misc.cpp's class factory (CRShellClassFactory): an unknown CLSID, LockServer, the
 *   QuickLaunch CLSID (its CreateInstance is not called: CQuickLaunchBand::FinalConstruct opens
 *   SHBrowseForFolder, a modal dialog), and DllGetClassObject's NULL-ppv check.
 * - DllRegisterServer/DllUnregisterServer: the Quick Launch CLSID's keys, written and removed.
 *   (Its CATID_DeskBand registration goes through comcat; only its HRESULT is printed.) */
#define COBJMACROS
#include <windows.h>
#include <objbase.h>
#include <stdio.h>

static const CLSID CLSID_QuickLaunch = {0x260cb95d, 0x4544, 0x44f6, {0xa0, 0x79, 0x57, 0x5b, 0xaa, 0x60, 0xb7, 0x2f}};
static const CLSID CLSID_Nobody = {0x0BADF00D, 0x1234, 0x5678, {1, 2, 3, 4, 5, 6, 7, 8}};
static const WCHAR QL_KEY[] = L"CLSID\\{260CB95D-4544-44F6-A079-575BAA60B72F}";

typedef HRESULT(WINAPI *GCO)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *VOIDFN)(void);
typedef HRESULT(WINAPI *BANDSITE)(IUnknown *, REFIID, void **);
typedef HRESULT(WINAPI *RIIDPPV)(REFIID, void **);

static FARPROC need(HMODULE dll, const char *name)
{
    FARPROC f = GetProcAddress(dll, name);
    if (!f)
    {
        printf("missing export %s\n", name);
        fflush(stdout);
        ExitProcess(2);
    }
    return f;
}

static void show_value(const WCHAR *path, const WCHAR *value, const char *label)
{
    WCHAR buf[MAX_PATH * 2];
    DWORD cb = sizeof(buf) - sizeof(WCHAR), type = 0;
    HKEY k;
    LONG r = RegOpenKeyExW(HKEY_CLASSES_ROOT, path, 0, KEY_READ, &k);
    if (r)
    {
        printf("%s: no key (%ld)\n", label, r);
        return;
    }
    r = RegQueryValueExW(k, value, NULL, &type, (BYTE *)buf, &cb);
    RegCloseKey(k);
    if (r)
    {
        printf("%s: no value (%ld)\n", label, r);
        return;
    }
    buf[cb / sizeof(WCHAR)] = 0;
    WCHAR *shown = wcsrchr(buf, L'\\') ? wcsrchr(buf, L'\\') + 1 : buf;
    WCHAR *c = wcsstr(shown, L"_c.dll");
    if (c)
        lstrcpyW(c, L".dll"); /* the oracle registers itself as rshell_c.dll */
    printf("%s: type=%lu '%ls'\n", label, type, shown);
}

/* shobjidl.h's IBandSite and IOleWindow, spelled here so the probe needs no uuid.lib. */
static const IID IID_BandSite = {0x4cf504b0, 0xde96, 0x11d0, {0x8b, 0x3f, 0x00, 0xa0, 0xc9, 0x11, 0xe8, 0xe5}};
static const IID IID_OleWindow = {0x00000114, 0x0000, 0x0000, {0xc0, 0, 0, 0, 0, 0, 0, 0x46}};

/* A controlling unknown that counts, and forwards what it lacks to the aggregate. */
typedef struct
{
    IUnknownVtbl *lpVtbl;
    LONG refs;
    IUnknown *inner;
} OUTER;

static HRESULT WINAPI outer_qi(IUnknown *This, REFIID riid, void **ppv)
{
    OUTER *o = (OUTER *)This;
    if (IsEqualIID(riid, &IID_IUnknown))
    {
        *ppv = This;
        IUnknown_AddRef(This);
        return S_OK;
    }
    if (o->inner)
        return IUnknown_QueryInterface(o->inner, riid, ppv);
    *ppv = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI outer_add_ref(IUnknown *This) { return ++((OUTER *)This)->refs; }
static ULONG WINAPI outer_release(IUnknown *This) { return --((OUTER *)This)->refs; }
static IUnknownVtbl outer_vtbl = {outer_qi, outer_add_ref, outer_release};

static void aggregated_band_site(BANDSITE create)
{
    OUTER outer = {&outer_vtbl, 1, NULL};
    IUnknown *bs = NULL, *ctl = NULL, *ow = NULL;
    HRESULT hr = create((IUnknown *)&outer, &IID_IUnknown, (void **)&outer.inner);
    printf("aggregated bandsite %08lx %s outer refs %ld\n", hr, outer.inner ? "inner" : "null", outer.refs);
    if (!outer.inner)
        return;
    hr = IUnknown_QueryInterface(outer.inner, &IID_BandSite, (void **)&bs);
    printf("inner qi ibandsite %08lx outer refs %ld\n", hr, outer.refs);
    if (bs)
    {
        hr = IUnknown_QueryInterface(bs, &IID_IUnknown, (void **)&ctl);
        printf("contained qi iunknown %08lx %s outer refs %ld\n", hr,
               ctl == (IUnknown *)&outer ? "outer" : "other", outer.refs);
        if (ctl)
            IUnknown_Release(ctl);
        hr = IUnknown_QueryInterface(bs, &IID_OleWindow, (void **)&ow);
        printf("contained qi iolewindow %08lx %s outer refs %ld\n", hr, ow ? "object" : "null", outer.refs);
        if (ow)
            IUnknown_Release(ow);
        printf("contained release -> %lu\n", IUnknown_Release(bs));
    }
    IUnknown_Release(outer.inner);
    printf("aggregate released, outer refs %ld\n", outer.refs);
}

static void release(const char *what, IUnknown *p)
{
    if (p)
        printf("%s release -> %lu\n", what, IUnknown_Release(p));
}

int main(void)
{
    WCHAR self[MAX_PATH];
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH);
    HMODULE dll;
    HRESULT hr;
    IUnknown *unk;
    IClassFactory *cf;
    WCHAR inproc[MAX_PATH];

    CoInitialize(NULL);
    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        lstrcpyW(self + len - 4, L".dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"rshell.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    GCO pGetClassObject = (GCO)need(dll, "DllGetClassObject");
    VOIDFN pCanUnloadNow = (VOIDFN)need(dll, "DllCanUnloadNow");
    VOIDFN pRegister = (VOIDFN)need(dll, "DllRegisterServer");
    VOIDFN pUnregister = (VOIDFN)need(dll, "DllUnregisterServer");
    BANDSITE pBandSite = (BANDSITE)need(dll, "CBandSite_CreateInstance");
    RIIDPPV pBandSiteMenu = (RIIDPPV)need(dll, "CBandSiteMenu_CreateInstance");

    printf("unload at start %08lx\n", pCanUnloadNow());

    /* shellbars' CComObject<T>: the _pAtlModule path. */
    unk = NULL;
    hr = pBandSite(NULL, &IID_IUnknown, (void **)&unk);
    printf("bandsite %08lx %s\n", hr, unk ? "object" : "null");
    release("bandsite", unk);
    unk = NULL;
    hr = pBandSiteMenu(&IID_IUnknown, (void **)&unk);
    printf("bandsitemenu %08lx %s\n", hr, unk ? "object" : "null");
    release("bandsitemenu", unk);
    aggregated_band_site(pBandSite);

    /* misc.cpp's factory: made for any CLSID, refuses what it does not know at CreateInstance. */
    printf("class object null ppv %08lx\n", pGetClassObject(&CLSID_Nobody, &IID_IClassFactory, NULL));
    cf = NULL;
    hr = pGetClassObject(&CLSID_Nobody, &IID_IClassFactory, (void **)&cf);
    printf("class object unknown clsid %08lx %s\n", hr, cf ? "factory" : "null");
    if (cf)
    {
        unk = (IUnknown *)0x1;
        printf("unknown create %08lx %s\n", IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, (void **)&unk),
               unk ? "nonnull" : "null");
        printf("lockserver %08lx\n", IClassFactory_LockServer(cf, TRUE));
        unk = NULL;
        printf("factory qi iunknown %08lx\n", IClassFactory_QueryInterface(cf, &IID_IUnknown, (void **)&unk));
        release("factory qi", unk);
        release("factory", (IUnknown *)cf);
    }
    cf = NULL;
    hr = pGetClassObject(&CLSID_QuickLaunch, &IID_IClassFactory, (void **)&cf);
    printf("class object quicklaunch %08lx %s\n", hr, cf ? "factory" : "null");
    release("quicklaunch factory", (IUnknown *)cf);

    /* Registration: the Quick Launch CLSID only (the rest is `#if 0` in misc.cpp). */
    printf("register %08lx\n", pRegister());
    show_value(QL_KEY, NULL, "ql name");
    lstrcpyW(inproc, QL_KEY);
    lstrcatW(inproc, L"\\InprocServer32");
    show_value(inproc, NULL, "ql server");
    show_value(inproc, L"ThreadingModel", "ql threading");
    printf("unregister %08lx\n", pUnregister());
    show_value(QL_KEY, NULL, "ql after unregister");

    printf("unload at end %08lx\n", pCanUnloadNow());
    printf("probe done\n");
    fflush(stdout);
    CoUninitialize();
    return 0;
}
