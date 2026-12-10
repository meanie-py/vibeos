/* modrun probe: dpnet (dll/directx/wine/dpnet -> dpnet-rust) against its pre-flip C.
 *
 * Wine's DirectPlay 8 is mostly stubs, so this grades what has logic -- the class factory
 * table (all seven CLSIDs), the address object (components of every data type, replace,
 * lookup by name and index, URL building in W and A with their buffer-size protocol,
 * Duplicate, SP), the service-provider enumeration shared by client/server/peer, the peer's
 * Initialize/SetPeerInfo/SP caps, and the thread pool's state machine -- and every stub by
 * the HRESULT it returns. Values only: no pointer or handle is printed.
 * `invalid`: the calls the C cannot survive (see the suite). */
#include "dx_probe.h"
#include <objbase.h>
#include <dplay8.h>
#include <dpaddr.h>
#include <dplobby8.h>

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);

static GETCLASS get_class;
static int invalid;

static HRESULT WINAPI handler(void *ctx, DWORD type, void *msg)
{
    printf("  handler type=%08lx\n", (unsigned long)type);
    return S_OK;
}

static void *create(const CLSID *clsid, const IID *iid, const char *tag)
{
    IClassFactory *cf = NULL;
    void *obj = NULL;
    HRESULT hr = get_class(clsid, &IID_IClassFactory, (void **)&cf);
    printf("%s factory hr=%08lx\n", tag, (unsigned long)hr);
    if (FAILED(hr) || !cf)
        return NULL;
    HR("  lock", IClassFactory_LockServer(cf, TRUE));
    HR("  unlock", IClassFactory_LockServer(cf, FALSE));
    hr = IClassFactory_CreateInstance(cf, NULL, &IID_IClassFactory, &obj);
    printf("  create bad iid hr=%08lx null %d\n", (unsigned long)hr, obj == NULL);
    if (obj)
        IUnknown_Release((IUnknown *)obj);
    obj = NULL;
    hr = IClassFactory_CreateInstance(cf, NULL, iid, &obj);
    printf("  create hr=%08lx got %d\n", (unsigned long)hr, obj != NULL);
    printf("  factory release %lu\n", IClassFactory_Release(cf));
    return obj;
}

static void qi(const char *tag, IUnknown *obj, const IID *const *iids, size_t n)
{
    size_t i;
    for (i = 0; i < n; i++)
    {
        IUnknown *out = (IUnknown *)(ULONG_PTR)1;
        HRESULT hr = IUnknown_QueryInterface(obj, iids[i], (void **)&out);
        printf("%s qi[%u] hr=%08lx same %d\n", tag, (unsigned)i, (unsigned long)hr,
               SUCCEEDED(hr) ? out == obj : out == NULL ? 0 : 2);
        if (SUCCEEDED(hr) && out)
            IUnknown_Release(out);
    }
}

static const IID *const all_iids[] = {
    &IID_IUnknown, &IID_IDirectPlay8Client, &IID_IDirectPlay8Server, &IID_IDirectPlay8Peer,
    &IID_IDirectPlay8Address, &IID_IDirectPlay8AddressIP, &IID_IDirectPlay8LobbiedApplication,
    &IID_IDirectPlay8LobbyClient, &IID_IDirectPlay8ThreadPool, &IID_IClassFactory,
};
#define NIIDS (sizeof(all_iids) / sizeof(all_iids[0]))

static void wprint(const char *tag, const WCHAR *s)
{
    printf("%s \"", tag);
    for (; s && *s; s++)
        printf("%c", *s < 0x80 ? (char)*s : '?');
    printf("\"\n");
}

static void url(IDirectPlay8Address *a, const char *tag)
{
    WCHAR w[512];
    char s[512];
    DWORD len = 0;
    HRESULT hr = IDirectPlay8Address_GetURLW(a, NULL, &len);
    printf("%s urlw size hr=%08lx len=%lu\n", tag, (unsigned long)hr, len);
    len = 3;
    hr = IDirectPlay8Address_GetURLW(a, w, &len);
    printf("%s urlw short hr=%08lx len=%lu\n", tag, (unsigned long)hr, len);
    len = 512;
    hr = IDirectPlay8Address_GetURLW(a, w, &len);
    printf("%s urlw hr=%08lx len=%lu\n", tag, (unsigned long)hr, len);
    if (SUCCEEDED(hr))
        wprint("  ", w);
    len = 0;
    hr = IDirectPlay8Address_GetURLA(a, NULL, &len);
    printf("%s urla size hr=%08lx len=%lu\n", tag, (unsigned long)hr, len);
    len = sizeof(s);
    memset(s, 0, sizeof(s));
    hr = IDirectPlay8Address_GetURLA(a, s, &len);
    printf("%s urla hr=%08lx len=%lu \"%s\"\n", tag, (unsigned long)hr, len, SUCCEEDED(hr) ? s : "");
    HR("  urlw null len", IDirectPlay8Address_GetURLW(a, w, NULL));
    len = 5;
    HR("  urlw null buf", IDirectPlay8Address_GetURLW(a, NULL, &len));
}

static void components(IDirectPlay8Address *a, const char *tag)
{
    DWORD n = 0xdead, i;
    HR("num", IDirectPlay8Address_GetNumComponents(a, &n));
    printf("%s components %lu\n", tag, n);
    for (i = 0; i < n; i++)
    {
        WCHAR name[64];
        BYTE buf[256];
        DWORD namelen = 0, size = 0, type = 0;
        HRESULT hr = IDirectPlay8Address_GetComponentByIndex(a, i, NULL, &namelen, NULL, &size, &type);
        printf("  [%lu] probe hr=%08lx namelen=%lu size=%lu type=%lu\n", i, (unsigned long)hr,
               namelen, size, type);
        namelen = 64;
        size = sizeof(buf);
        memset(buf, 0, sizeof(buf));
        hr = IDirectPlay8Address_GetComponentByIndex(a, i, name, &namelen, buf, &size, &type);
        printf("  [%lu] hr=%08lx namelen=%lu size=%lu type=%lu hash=%08lx\n", i, (unsigned long)hr,
               namelen, size, type, dx_hash(buf, size <= sizeof(buf) ? size : 0));
        if (SUCCEEDED(hr))
            wprint("     name", name);
        namelen = 64;
        size = sizeof(buf);
        HR("  [i] null name", IDirectPlay8Address_GetComponentByIndex(a, i, NULL, &namelen, buf, &size, &type));
    }
}

static void address(void)
{
    static const GUID g = {0x12345678, 0x9abc, 0xdef0, {1, 2, 3, 4, 5, 6, 7, 8}};
    static const BYTE bin[5] = {9, 8, 7, 6, 5};
    IDirectPlay8Address *a, *dup = NULL;
    DWORD port = 2302, type, size;
    GUID sp;
    BYTE buf[64];

    a = create(&CLSID_DirectPlay8Address, &IID_IDirectPlay8Address, "address");
    if (!a)
        return;
    qi("address", (IUnknown *)a, all_iids, NIIDS);
    url(a, "empty");
    memset(&sp, 0xcc, sizeof(sp));
    HR("get sp empty", IDirectPlay8Address_GetSP(a, &sp));
    HR("set sp", IDirectPlay8Address_SetSP(a, &CLSID_DP8SP_TCPIP));
    memset(&sp, 0, sizeof(sp));
    HR("get sp", IDirectPlay8Address_GetSP(a, &sp));
    printf("  sp tcpip %d\n", IsEqualGUID(&sp, &CLSID_DP8SP_TCPIP));
    HR("add host", IDirectPlay8Address_AddComponent(a, DPNA_KEY_HOSTNAME, L"localhost",
                                                    sizeof(L"localhost"), DPNA_DATATYPE_STRING));
    HR("add host bad size", IDirectPlay8Address_AddComponent(a, DPNA_KEY_HOSTNAME, L"localhost",
                                                             4, DPNA_DATATYPE_STRING));
    HR("add port", IDirectPlay8Address_AddComponent(a, DPNA_KEY_PORT, &port, sizeof(port),
                                                    DPNA_DATATYPE_DWORD));
    HR("add port bad size", IDirectPlay8Address_AddComponent(a, DPNA_KEY_PORT, &port, 2,
                                                             DPNA_DATATYPE_DWORD));
    HR("add guid", IDirectPlay8Address_AddComponent(a, L"device", &g, sizeof(g), DPNA_DATATYPE_GUID));
    HR("add guid bad size", IDirectPlay8Address_AddComponent(a, L"device", &g, 8, DPNA_DATATYPE_GUID));
    HR("add ansi", IDirectPlay8Address_AddComponent(a, L"ansi", "text", 5, DPNA_DATATYPE_STRING_ANSI));
    HR("add ansi bad size", IDirectPlay8Address_AddComponent(a, L"ansi", "text", 9, DPNA_DATATYPE_STRING_ANSI));
    HR("add binary", IDirectPlay8Address_AddComponent(a, L"blob", bin, sizeof(bin), DPNA_DATATYPE_BINARY));
    HR("add null data", IDirectPlay8Address_AddComponent(a, L"x", NULL, 4, DPNA_DATATYPE_DWORD));
    HR("add bogus type", IDirectPlay8Address_AddComponent(a, L"odd", &port, sizeof(port), 77));
    components(a, "full");
    port = 47624;
    HR("replace port", IDirectPlay8Address_AddComponent(a, DPNA_KEY_PORT, &port, sizeof(port),
                                                        DPNA_DATATYPE_DWORD));
    HR("replace host ansi", IDirectPlay8Address_AddComponent(a, DPNA_KEY_HOSTNAME, "example", 8,
                                                             DPNA_DATATYPE_STRING_ANSI));
    components(a, "replaced");
    size = sizeof(buf);
    type = 0;
    memset(buf, 0, sizeof(buf));
    HR("by name port", IDirectPlay8Address_GetComponentByName(a, DPNA_KEY_PORT, buf, &size, &type));
    printf("  port %lu size %lu type %lu\n", *(DWORD *)buf, size, type);
    size = 1;
    HR("by name short", IDirectPlay8Address_GetComponentByName(a, L"blob", buf, &size, &type));
    printf("  need %lu\n", size);
    size = 0;
    HR("by name size", IDirectPlay8Address_GetComponentByName(a, L"device", NULL, &size, &type));
    printf("  need %lu\n", size);
    size = sizeof(buf);
    HR("by name missing", IDirectPlay8Address_GetComponentByName(a, L"nope", buf, &size, &type));
    HR("by name null", IDirectPlay8Address_GetComponentByName(a, NULL, buf, &size, &type));
    url(a, "full");
    HR("duplicate", IDirectPlay8Address_Duplicate(a, &dup));
    if (dup)
    {
        components(dup, "dup");
        url(dup, "dup");
        printf("dup release %lu\n", IDirectPlay8Address_Release(dup));
    }
    HR("duplicate null", IDirectPlay8Address_Duplicate(a, NULL));
    HR("set equal", IDirectPlay8Address_SetEqual(a, a));
    HR("is equal", IDirectPlay8Address_IsEqual(a, a));
    HR("get device", IDirectPlay8Address_GetDevice(a, &sp));
    HR("set device", IDirectPlay8Address_SetDevice(a, &g));
    HR("set user data", IDirectPlay8Address_SetUserData(a, bin, sizeof(bin)));
    size = sizeof(buf);
    HR("get user data", IDirectPlay8Address_GetUserData(a, buf, &size));
    HR("build url w", IDirectPlay8Address_BuildFromURLW(a, L"x-directplay:/hostname=a"));
    HR("build url a", IDirectPlay8Address_BuildFromURLA(a, "x-directplay:/hostname=a"));
    HR("build dp4", IDirectPlay8Address_BuildFromDirectPlay4Address(a, buf, 4));
    HR("clear", IDirectPlay8Address_Clear(a));
    components(a, "cleared");
    printf("address release %lu\n", IDirectPlay8Address_Release(a));
}

/* The shared enum_services_providers, through whichever object is passed. */
#define ENUM_SP(tag, obj, method)                                                            \
    do                                                                                       \
    {                                                                                        \
        BYTE spbuf[1024];                                                                    \
        DWORD size = 0, count = 0xdead, k;                                                   \
        DPN_SERVICE_PROVIDER_INFO *info = (DPN_SERVICE_PROVIDER_INFO *)spbuf;                \
        HRESULT hr = method(obj, NULL, NULL, NULL, &size, &count, 0);                        \
        printf("%s enum all size hr=%08lx size=%lu count=%lu\n", tag, (unsigned long)hr,     \
               size, count);                                                                 \
        size = sizeof(spbuf);                                                                \
        hr = method(obj, NULL, NULL, info, &size, &count, 0);                                \
        printf("%s enum all hr=%08lx count=%lu\n", tag, (unsigned long)hr, count);           \
        for (k = 0; SUCCEEDED(hr) && k < count; k++)                                         \
            wprint("  sp", info[k].pwszName);                                                \
        size = 0;                                                                            \
        hr = method(obj, &CLSID_DP8SP_TCPIP, NULL, NULL, &size, &count, 0);                  \
        printf("%s enum tcp size hr=%08lx size=%lu\n", tag, (unsigned long)hr, size);        \
        size = sizeof(spbuf);                                                                \
        hr = method(obj, &CLSID_DP8SP_TCPIP, NULL, info, &size, &count, 0);                  \
        printf("%s enum tcp hr=%08lx count=%lu\n", tag, (unsigned long)hr, count);           \
        if (SUCCEEDED(hr))                                                                   \
            wprint("  adapter", info->pwszName);                                             \
        HR("  enum ipx", method(obj, &CLSID_DP8SP_IPX, NULL, info, &size, &count, 0));       \
        HR("  enum null count", method(obj, NULL, NULL, info, &size, NULL, 0));              \
        HR("  enum flags", method(obj, &CLSID_DP8SP_TCPIP, &CLSID_DP8SP_IPX, info, &size,    \
                                  &count, DPNENUMSERVICEPROVIDERS_ALL));                     \
    } while (0)

static void peer(void)
{
    IDirectPlay8Peer *p;
    DPN_SP_CAPS caps;
    DPN_PLAYER_INFO info;
    DWORD data = 0x1234;

    p = create(&CLSID_DirectPlay8Peer, &IID_IDirectPlay8Peer, "peer");
    if (!p)
        return;
    qi("peer", (IUnknown *)p, all_iids, NIIDS);
    memset(&caps, 0, sizeof(caps));
    caps.dwSize = sizeof(caps);
    HR("peer spcaps uninit", IDirectPlay8Peer_GetSPCaps(p, &CLSID_DP8SP_TCPIP, &caps, 0));
    HR("peer init null", IDirectPlay8Peer_Initialize(p, NULL, NULL, 0));
    HR("peer init", IDirectPlay8Peer_Initialize(p, NULL, handler, 0));
    ENUM_SP("peer", p, IDirectPlay8Peer_EnumServiceProviders);
    caps.dwSize = sizeof(caps);
    HR("peer spcaps", IDirectPlay8Peer_GetSPCaps(p, &CLSID_DP8SP_TCPIP, &caps, 0));
    dx_words("  caps", &caps, sizeof(caps));
    caps.dwSize = 4;
    HR("peer spcaps bad size", IDirectPlay8Peer_GetSPCaps(p, &CLSID_DP8SP_TCPIP, &caps, 0));
    caps.dwSize = sizeof(caps);
    caps.dwSystemBufferSize = 4096;
    caps.dwNumThreads = 99;
    HR("peer set spcaps", IDirectPlay8Peer_SetSPCaps(p, &CLSID_DP8SP_TCPIP, &caps, 0));
    caps.dwSize = 4;
    HR("peer set spcaps bad size", IDirectPlay8Peer_SetSPCaps(p, &CLSID_DP8SP_TCPIP, &caps, 0));
    memset(&caps, 0, sizeof(caps));
    caps.dwSize = sizeof(caps);
    HR("peer spcaps again", IDirectPlay8Peer_GetSPCaps(p, &CLSID_DP8SP_TCPIP, &caps, 0));
    dx_words("  caps", &caps, sizeof(caps));
    memset(&info, 0, sizeof(info));
    info.dwSize = sizeof(info);
    info.dwInfoFlags = DPNINFO_NAME | DPNINFO_DATA;
    info.pwszName = L"player";
    info.pvData = &data;
    info.dwDataSize = sizeof(data);
    HR("peer set info", IDirectPlay8Peer_SetPeerInfo(p, &info, NULL, NULL, DPNSETPEERINFO_SYNC));
    info.pwszName = NULL;
    info.dwInfoFlags = DPNINFO_NAME;
    HR("peer clear name", IDirectPlay8Peer_SetPeerInfo(p, &info, NULL, NULL, DPNSETPEERINFO_SYNC));
    HR("peer set info null", IDirectPlay8Peer_SetPeerInfo(p, NULL, NULL, NULL, 0));
    {
        DWORD size = 0;
        DPN_CAPS dcaps;
        memset(&dcaps, 0, sizeof(dcaps));
        dcaps.dwSize = sizeof(dcaps);
        HR("peer get info", IDirectPlay8Peer_GetPeerInfo(p, 1, NULL, &size, 0));
        HR("peer caps", IDirectPlay8Peer_GetCaps(p, &dcaps, 0));
        HR("peer set caps", IDirectPlay8Peer_SetCaps(p, &dcaps, 0));
        HR("peer close", IDirectPlay8Peer_Close(p, 0));
        HR("peer cancel", IDirectPlay8Peer_CancelAsyncOperation(p, 0, DPNCANCEL_ALL_OPERATIONS));
        HR("peer destroy", IDirectPlay8Peer_DestroyPeer(p, 2, NULL, 0, 0));
        HR("peer return buffer", IDirectPlay8Peer_ReturnBuffer(p, 3, 0));
        HR("peer terminate", IDirectPlay8Peer_TerminateSession(p, NULL, 0, 0));
    }
    printf("peer release %lu\n", IDirectPlay8Peer_Release(p));
}

static void client(void)
{
    IDirectPlay8Client *c = create(&CLSID_DirectPlay8Client, &IID_IDirectPlay8Client, "client");
    DPN_SP_CAPS caps;
    if (!c)
        return;
    qi("client", (IUnknown *)c, all_iids, NIIDS);
    HR("client init null", IDirectPlay8Client_Initialize(c, NULL, NULL, 0));
    HR("client init", IDirectPlay8Client_Initialize(c, NULL, handler, 0));
    ENUM_SP("client", c, IDirectPlay8Client_EnumServiceProviders);
    memset(&caps, 0, sizeof(caps));
    caps.dwSize = sizeof(caps);
    HR("client spcaps", IDirectPlay8Client_GetSPCaps(c, &CLSID_DP8SP_TCPIP, &caps, 0));
    dx_words("  caps", &caps, sizeof(caps));
    caps.dwSystemBufferSize = 777;
    HR("client set spcaps", IDirectPlay8Client_SetSPCaps(c, &CLSID_DP8SP_TCPIP, &caps, 0));
    HR("client close", IDirectPlay8Client_Close(c, 0));
    printf("client release %lu\n", IDirectPlay8Client_Release(c));
}

static void server(void)
{
    IDirectPlay8Server *s = create(&CLSID_DirectPlay8Server, &IID_IDirectPlay8Server, "server");
    DPN_PLAYER_INFO info;
    if (!s)
        return;
    qi("server", (IUnknown *)s, all_iids, NIIDS);
    HR("server init null", IDirectPlay8Server_Initialize(s, NULL, NULL, 0));
    HR("server init", IDirectPlay8Server_Initialize(s, NULL, handler, 0));
    ENUM_SP("server", s, IDirectPlay8Server_EnumServiceProviders);
    memset(&info, 0, sizeof(info));
    info.dwSize = sizeof(info);
    info.dwInfoFlags = DPNINFO_NAME;
    info.pwszName = L"host";
    HR("server set info", IDirectPlay8Server_SetServerInfo(s, &info, NULL, NULL, DPNSETSERVERINFO_SYNC));
    HR("server set info null", IDirectPlay8Server_SetServerInfo(s, NULL, NULL, NULL, 0));
    HR("server close", IDirectPlay8Server_Close(s, 0));
    printf("server release %lu\n", IDirectPlay8Server_Release(s));
}

static void lobby(void)
{
    IDirectPlay8LobbiedApplication *app;
    IUnknown *lc;
    DPNHANDLE h = 0;
    app = create(&CLSID_DirectPlay8LobbiedApplication, &IID_IDirectPlay8LobbiedApplication, "lobbied");
    if (app)
    {
        qi("lobbied", (IUnknown *)app, all_iids, NIIDS);
        HR("lobbied init", IDirectPlay8LobbiedApplication_Initialize(app, NULL, (PFNDPNMESSAGEHANDLER)handler, &h, 0));
        HR("lobbied close", IDirectPlay8LobbiedApplication_Close(app, 0));
        printf("lobbied release %lu\n", IDirectPlay8LobbiedApplication_Release(app));
    }
    lc = create(&CLSID_DirectPlay8LobbyClient, &IID_IDirectPlay8LobbyClient, "lobbyclient");
    if (lc)
        printf("lobbyclient release %lu\n", IUnknown_Release(lc));
}

static void threadpool(void)
{
    IDirectPlay8ThreadPool *t, *t2;
    DWORD n = 0xdead;
    t = create(&CLSID_DirectPlay8ThreadPool, &IID_IDirectPlay8ThreadPool, "threadpool");
    if (!t)
        return;
    qi("threadpool", (IUnknown *)t, all_iids, NIIDS);
    HR("tp close uninit", IDirectPlay8ThreadPool_Close(t, 0));
    HR("tp init null", IDirectPlay8ThreadPool_Initialize(t, NULL, NULL, 0));
    HR("tp init", IDirectPlay8ThreadPool_Initialize(t, NULL, handler, 0));
    HR("tp init again", IDirectPlay8ThreadPool_Initialize(t, NULL, handler, 0));
    /* The handler is process-global in the C: a second object sees the first's. */
    t2 = create(&CLSID_DirectPlay8ThreadPool, &IID_IDirectPlay8ThreadPool, "threadpool2");
    if (t2)
    {
        HR("tp2 init", IDirectPlay8ThreadPool_Initialize(t2, NULL, handler, 0));
        printf("tp2 release %lu\n", IDirectPlay8ThreadPool_Release(t2));
    }
    HR("tp count", IDirectPlay8ThreadPool_GetThreadCount(t, (DWORD)-1, &n, 0));
    printf("  threads %lu\n", n);
    HR("tp set count", IDirectPlay8ThreadPool_SetThreadCount(t, (DWORD)-1, 4, 0));
    HR("tp work", IDirectPlay8ThreadPool_DoWork(t, 0, 0));
    HR("tp work again", IDirectPlay8ThreadPool_DoWork(t, 100, 0));
    HR("tp close", IDirectPlay8ThreadPool_Close(t, 0));
    HR("tp close again", IDirectPlay8ThreadPool_Close(t, 0));
    printf("threadpool release %lu\n", IDirectPlay8ThreadPool_Release(t));
}

/* What the C cannot survive: GetComponentByIndex accepts index == count (`>` where it needs
 * `>=`) and reads one past its component array; AddComponent with a NULL name; SetSPCaps and
 * GetSPCaps with a NULL caps pointer. */
static void invalid_calls(void)
{
    IDirectPlay8Address *a = create(&CLSID_DirectPlay8Address, &IID_IDirectPlay8Address, "inv address");
    IDirectPlay8Peer *p = create(&CLSID_DirectPlay8Peer, &IID_IDirectPlay8Peer, "inv peer");
    DWORD v = 1, namelen = 64, size = 64, type;
    WCHAR name[64];
    BYTE buf[64];
    if (a)
    {
        HR("inv add", IDirectPlay8Address_AddComponent(a, L"one", &v, sizeof(v), DPNA_DATATYPE_DWORD));
        HR("inv index == count", IDirectPlay8Address_GetComponentByIndex(a, 1, name, &namelen, buf, &size, &type));
        HR("inv index > count", IDirectPlay8Address_GetComponentByIndex(a, 7, name, &namelen, buf, &size, &type));
        HR("inv add null name", IDirectPlay8Address_AddComponent(a, NULL, &v, sizeof(v), DPNA_DATATYPE_DWORD));
        IDirectPlay8Address_Release(a);
    }
    if (p)
    {
        HR("inv init", IDirectPlay8Peer_Initialize(p, NULL, handler, 0));
        HR("inv set spcaps null", IDirectPlay8Peer_SetSPCaps(p, &CLSID_DP8SP_TCPIP, NULL, 0));
        HR("inv get spcaps null", IDirectPlay8Peer_GetSPCaps(p, &CLSID_DP8SP_TCPIP, NULL, 0));
        IDirectPlay8Peer_Release(p);
    }
}

int main(int argc, char **argv)
{
    CANUNLOAD can_unload;
    IClassFactory *cf = NULL;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dpnet");
    get_class = (GETCLASS)dx_proc("DllGetClassObject");
    can_unload = (CANUNLOAD)dx_proc("DllCanUnloadNow");
    HR("unknown clsid", get_class(&IID_IUnknown, &IID_IClassFactory, (void **)&cf));
    printf("  out null %d\n", cf == NULL);
    HR("bad iid", get_class(&CLSID_DirectPlay8Peer, &IID_IUnknown, (void **)&cf));
    if (cf && cf != (IClassFactory *)0)
        IClassFactory_Release(cf);
    if (invalid)
    {
        invalid_calls();
        return DONE();
    }
    address();
    peer();
    client();
    server();
    lobby();
    threadpool();
    HR("can unload", can_unload());
    return DONE();
}
