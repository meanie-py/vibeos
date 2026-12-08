/* modrun probe: dplayx (dll/directx/wine/dplayx -> dplayx-rust) against its pre-flip C.
 *
 * Grades the entry points (DirectPlayCreate, DirectPlayLobbyCreateA/W, DirectPlayEnumerateA/W,
 * the class factories), the lobby's DirectPlay ADDRESS layer -- CreateAddress,
 * CreateCompoundAddress and EnumAddress, dplayx's purest logic: byte layouts, size negotiation,
 * the ANSI/Unicode split -- the IDirectPlay4 state machine before a connection exists
 * (every call refused the same way), connection enumeration, and the lobby's
 * not-lobbied paths. Only values are printed -- HRESULTs, counts, sizes, hashes of the bytes
 * an API wrote -- never a pointer, so the C and Rust outputs diff byte for byte.
 * `invalid` (argv[1]) adds the NULL-argument calls. */
#include "dx_probe.h"
#include <objbase.h>
#include <dplay.h>
#include <dplobby.h>

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);
typedef HRESULT(WINAPI *DPCREATE)(GUID *, IDirectPlay **, IUnknown *);
typedef HRESULT(WINAPI *DPLCREATEA)(GUID *, IDirectPlayLobbyA **, IUnknown *, void *, DWORD);
typedef HRESULT(WINAPI *DPLCREATEW)(GUID *, IDirectPlayLobby **, IUnknown *, void *, DWORD);
typedef HRESULT(WINAPI *DPENUMA)(LPDPENUMDPCALLBACKA, void *);
typedef HRESULT(WINAPI *DPENUMW)(LPDPENUMDPCALLBACKW, void *);

static int invalid;
static const GUID null_guid;

static void guid(const char *tag, const GUID *g)
{
    printf("%s %08lx-%04x-%04x-%02x%02x\n", tag, g->Data1, g->Data2, g->Data3, g->Data4[0],
           g->Data4[1]);
}

static void bytes(const char *tag, const void *p, DWORD size)
{
    printf("%s size=%lu hash=%08lx\n", tag, (unsigned long)size, dx_hash(p, size));
}

/* CoCreateInstance would reach the REGISTERED dplayx -- the Rust one, under both variants.
 * The loaded module's own factory keeps the C variant on the C. */
static HRESULT create(REFCLSID clsid, REFIID iid, void **out)
{
    IClassFactory *cf = NULL;
    HRESULT hr = ((GETCLASS)dx_proc("DllGetClassObject"))(clsid, &IID_IClassFactory,
                                                           (void **)&cf);
    *out = NULL;
    if (FAILED(hr))
        return hr;
    hr = IClassFactory_CreateInstance(cf, NULL, iid, out);
    IClassFactory_Release(cf);
    return hr;
}

/* ---- entry points -------------------------------------------------------------------- */

static int enum_count;

static BOOL CALLBACK enum_dp_a(GUID *sp, char *name, DWORD major, DWORD minor, void *ctx)
{
    guid("  enumA sp", sp);
    printf("  enumA name=%s ver=%lu.%lu\n", name, (unsigned long)major, (unsigned long)minor);
    return ++enum_count < 16;
}

static BOOL CALLBACK enum_dp_w(GUID *sp, WCHAR *name, DWORD major, DWORD minor, void *ctx)
{
    guid("  enumW sp", sp);
    printf("  enumW name=%ls ver=%lu.%lu\n", name, (unsigned long)major, (unsigned long)minor);
    return ++enum_count < 16;
}

static void entry_points(void)
{
    static const GUID *iids[] = {&IID_IUnknown, &IID_IDirectPlay, &IID_IDirectPlay2,
                                 &IID_IDirectPlay2A, &IID_IDirectPlay3, &IID_IDirectPlay3A,
                                 &IID_IDirectPlay4, &IID_IDirectPlay4A, &IID_IDirectPlayLobby,
                                 &IID_IClassFactory};
    IClassFactory *cf = NULL;
    IUnknown *unk = NULL;
    IDirectPlay *dp = NULL;
    IDirectPlayLobbyA *dpla = NULL;
    IDirectPlayLobby *dplw = NULL;
    unsigned i;
    HRESULT hr;

    hr = ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectPlay, &IID_IClassFactory,
                                                    (void **)&cf);
    printf("dplay class object hr=%08lx\n", (unsigned long)hr);
    if (cf) {
        HR("dplay lock", IClassFactory_LockServer(cf, TRUE));
        HR("dplay unlock", IClassFactory_LockServer(cf, FALSE));
        HR("dplay aggregate", IClassFactory_CreateInstance(cf, (IUnknown *)cf, &IID_IUnknown,
                                                            (void **)&unk));
        for (i = 0; i < ARRAYSIZE(iids); i++) {
            unk = NULL;
            hr = IClassFactory_CreateInstance(cf, NULL, iids[i], (void **)&unk);
            guid("dplay create", iids[i]);
            printf("  hr=%08lx\n", (unsigned long)hr);
            if (unk)
                IUnknown_Release(unk);
        }
        IClassFactory_Release(cf);
    }
    cf = NULL;
    hr = ((GETCLASS)dx_proc("DllGetClassObject"))(&CLSID_DirectPlayLobby, &IID_IClassFactory,
                                                    (void **)&cf);
    printf("lobby class object hr=%08lx\n", (unsigned long)hr);
    if (cf)
        IClassFactory_Release(cf);
    hr = ((GETCLASS)dx_proc("DllGetClassObject"))(&IID_IUnknown, &IID_IClassFactory,
                                                    (void **)&cf);
    printf("bogus class object hr=%08lx\n", (unsigned long)hr);

    hr = ((DPCREATE)dx_proc("DirectPlayCreate"))((GUID *)&null_guid, &dp, NULL);
    printf("DirectPlayCreate null sp hr=%08lx\n", (unsigned long)hr);
    if (dp) {
        IDirectPlay *q = NULL;
        for (i = 0; i < ARRAYSIZE(iids); i++) {
            q = NULL;
            hr = IDirectPlay_QueryInterface(dp, iids[i], (void **)&q);
            guid("  qi", iids[i]);
            printf("    hr=%08lx\n", (unsigned long)hr);
            if (q)
                IDirectPlay_Release(q);
        }
        IDirectPlay_Release(dp);
    }
    dp = NULL;
    hr = ((DPCREATE)dx_proc("DirectPlayCreate"))((GUID *)&null_guid, &dp, (IUnknown *)1);
    printf("DirectPlayCreate outer hr=%08lx\n", (unsigned long)hr);

    hr = ((DPLCREATEA)dx_proc("DirectPlayLobbyCreateA"))(NULL, &dpla, NULL, NULL, 0);
    printf("DirectPlayLobbyCreateA hr=%08lx\n", (unsigned long)hr);
    if (dpla)
        IDirectPlayLobby_Release(dpla);
    hr = ((DPLCREATEW)dx_proc("DirectPlayLobbyCreateW"))(NULL, &dplw, NULL, NULL, 0);
    printf("DirectPlayLobbyCreateW hr=%08lx\n", (unsigned long)hr);
    if (dplw)
        IDirectPlayLobby_Release(dplw);
    dplw = NULL;
    hr = ((DPLCREATEW)dx_proc("DirectPlayLobbyCreateW"))(NULL, &dplw, NULL, (void *)1, 0);
    printf("DirectPlayLobbyCreateW data hr=%08lx\n", (unsigned long)hr);
    dplw = NULL;
    hr = ((DPLCREATEW)dx_proc("DirectPlayLobbyCreateW"))(NULL, &dplw, NULL, NULL, 4);
    printf("DirectPlayLobbyCreateW size hr=%08lx\n", (unsigned long)hr);

    enum_count = 0;
    HR("DirectPlayEnumerateA", ((DPENUMA)dx_proc("DirectPlayEnumerateA"))(enum_dp_a, NULL));
    printf("enumA count=%d\n", enum_count);
    enum_count = 0;
    HR("DirectPlayEnumerateW", ((DPENUMW)dx_proc("DirectPlayEnumerateW"))(enum_dp_w, NULL));
    printf("enumW count=%d\n", enum_count);
    if (invalid) {
        HR("DirectPlayEnumerateA null", ((DPENUMA)dx_proc("DirectPlayEnumerateA"))(NULL, NULL));
        HR("DirectPlayCreate null out",
           ((DPCREATE)dx_proc("DirectPlayCreate"))((GUID *)&null_guid, NULL, NULL));
    }
}

/* ---- the address layer --------------------------------------------------------------- */

static int addr_count;

static BOOL CALLBACK enum_addr(REFGUID type, DWORD size, const void *data, void *ctx)
{
    guid("  element", type);
    bytes("  data", data, size);
    return ++addr_count < 32;
}

static BOOL CALLBACK enum_addr_stop(REFGUID type, DWORD size, const void *data, void *ctx)
{
    guid("  first", type);
    return FALSE;
}

static void address(IDirectPlayLobby3A *la, IDirectPlayLobby3 *lw)
{
    static const char ip[] = "192.168.1.31";
    static const WCHAR ipw[] = L"192.168.1.31";
    static const WORD port = 2300;
    DPCOMPOUNDADDRESSELEMENT el[4];
    BYTE buf[512];
    DWORD size, need;
    HRESULT hr;

    /* Size negotiation: NULL buffer, then too small, then exact. */
    size = 0;
    hr = IDirectPlayLobby_CreateAddress(la, &DPSPGUID_TCPIP, &DPAID_INet, ip, sizeof(ip), NULL,
                                         &size);
    printf("create null buffer hr=%08lx size=%lu\n", (unsigned long)hr, (unsigned long)size);
    size = 8;
    hr = IDirectPlayLobby_CreateAddress(la, &DPSPGUID_TCPIP, &DPAID_INet, ip, sizeof(ip), buf,
                                         &size);
    printf("create small hr=%08lx size=%lu\n", (unsigned long)hr, (unsigned long)size);
    /* Exactly the negotiated size: on success the lobby leaves *size as passed, so a
     * larger buffer would hand EnumAddress the 0xcc filler past the address's end. */
    need = size;
    memset(buf, 0xcc, sizeof(buf));
    hr = IDirectPlayLobby_CreateAddress(la, &DPSPGUID_TCPIP, &DPAID_INet, ip, sizeof(ip), buf,
                                         &size);
    printf("create inet hr=%08lx size=%lu\n", (unsigned long)hr, (unsigned long)size);
    size = need;
    if (SUCCEEDED(hr)) {
        bytes("  address", buf, size);
        addr_count = 0;
        HR("  enum", IDirectPlayLobby_EnumAddress(la, enum_addr, buf, size, NULL));
        printf("  enum count=%d\n", addr_count);
        HR("  enum stop", IDirectPlayLobby_EnumAddress(la, enum_addr_stop, buf, size, NULL));
        addr_count = 0;
        HR("  enum short", IDirectPlayLobby_EnumAddress(la, enum_addr, buf, size - 4, NULL));
        printf("  enum short count=%d\n", addr_count);
    }
    size = sizeof(buf);
    hr = IDirectPlayLobby_CreateAddress(lw, &DPSPGUID_TCPIP, &DPAID_INetW, ipw, sizeof(ipw),
                                         buf, &size);
    printf("create inetW hr=%08lx\n", (unsigned long)hr);
    if (SUCCEEDED(hr))
        bytes("  address", buf, size);
    size = sizeof(buf);
    hr = IDirectPlayLobby_CreateAddress(la, &DPSPGUID_TCPIP, &DPAID_INetPort, &port,
                                         sizeof(port), buf, &size);
    printf("create port hr=%08lx\n", (unsigned long)hr);
    if (SUCCEEDED(hr))
        bytes("  address", buf, size);

    /* Compound: SP + INet + port, then the Unicode/ANSI pair the lobby converts between. */
    el[0].guidDataType = DPAID_ServiceProvider;
    el[0].dwDataSize = sizeof(GUID);
    el[0].lpData = (void *)&DPSPGUID_TCPIP;
    el[1].guidDataType = DPAID_INet;
    el[1].dwDataSize = sizeof(ip);
    el[1].lpData = (void *)ip;
    el[2].guidDataType = DPAID_INetPort;
    el[2].dwDataSize = sizeof(port);
    el[2].lpData = (void *)&port;
    el[3].guidDataType = DPAID_INetW;
    el[3].dwDataSize = sizeof(ipw);
    el[3].lpData = (void *)ipw;
    size = 0;
    hr = IDirectPlayLobby_CreateCompoundAddress(la, el, 3, NULL, &size);
    printf("compound null buffer hr=%08lx size=%lu\n", (unsigned long)hr, (unsigned long)size);
    need = size;
    memset(buf, 0xcc, sizeof(buf));
    hr = IDirectPlayLobby_CreateCompoundAddress(la, el, 3, buf, &size);
    printf("compound 3 hr=%08lx size=%lu\n", (unsigned long)hr, (unsigned long)size);
    size = need;
    if (SUCCEEDED(hr)) {
        bytes("  address", buf, size);
        addr_count = 0;
        HR("  enum", IDirectPlayLobby_EnumAddress(la, enum_addr, buf, size, NULL));
        printf("  enum count=%d\n", addr_count);
    }
    size = sizeof(buf);
    hr = IDirectPlayLobby_CreateCompoundAddress(lw, el, 4, buf, &size);
    printf("compound 4 hr=%08lx\n", (unsigned long)hr);
    if (SUCCEEDED(hr))
        bytes("  address", buf, size);
    size = sizeof(buf);
    hr = IDirectPlayLobby_CreateCompoundAddress(la, el + 1, 2, buf, &size);
    printf("compound no sp hr=%08lx\n", (unsigned long)hr);
    size = sizeof(buf);
    hr = IDirectPlayLobby_CreateCompoundAddress(la, el, 0, buf, &size);
    printf("compound empty hr=%08lx size=%lu\n", (unsigned long)hr, (unsigned long)size);

    /* A modem-style element the lobby does not special-case. */
    size = sizeof(buf);
    hr = IDirectPlayLobby_CreateAddress(la, &DPSPGUID_MODEM, &DPAID_Phone, "5551234", 8, buf,
                                         &size);
    printf("create phone hr=%08lx\n", (unsigned long)hr);
    if (SUCCEEDED(hr))
        bytes("  address", buf, size);

    if (invalid) {
        HR("create null size", IDirectPlayLobby_CreateAddress(la, &DPSPGUID_TCPIP, &DPAID_INet,
                                                              ip, sizeof(ip), buf, NULL));
        HR("compound null elements",
           IDirectPlayLobby_CreateCompoundAddress(la, NULL, 3, buf, &size));
        HR("enum null callback", IDirectPlayLobby_EnumAddress(la, NULL, buf, 16, NULL));
    }
}

/* ---- the lobby ----------------------------------------------------------------------- */

static int conn_count;

static BOOL CALLBACK enum_conn(const GUID *sp, void *conn, DWORD size, const DPNAME *name,
                               DWORD flags, void *ctx)
{
    guid("  connection sp", sp);
    printf("  connection size=%lu flags=%08lx\n", (unsigned long)size, (unsigned long)flags);
    return ++conn_count < 16;
}

static BOOL CALLBACK enum_apps(const DPLAPPINFO *info, void *ctx, DWORD flags)
{
    printf("  app\n");
    return TRUE;
}

static void lobby(void)
{
    IDirectPlayLobby3A *la = NULL;
    IDirectPlayLobby3 *lw = NULL;
    HRESULT hr;
    DWORD size;
    BYTE buf[256];

    hr = create(&CLSID_DirectPlayLobby, &IID_IDirectPlayLobby3A, (void **)&la);
    printf("lobby3A create hr=%08lx\n", (unsigned long)hr);
    hr = create(&CLSID_DirectPlayLobby, &IID_IDirectPlayLobby3, (void **)&lw);
    printf("lobby3 create hr=%08lx\n", (unsigned long)hr);
    if (!la || !lw)
        return;
    address(la, lw);

    size = sizeof(buf);
    hr = IDirectPlayLobby_GetConnectionSettings(la, 0, buf, &size);
    printf("connection settings hr=%08lx\n", (unsigned long)hr);
    HR("enum apps", IDirectPlayLobby_EnumLocalApplications(la, enum_apps, NULL, 0));
    HR("wait", IDirectPlayLobby_WaitForConnectionSettings(la, 0));
    HR("register bad", IDirectPlayLobby_RegisterApplication(la, 0, NULL));
    IDirectPlayLobby_Release(lw);
    IDirectPlayLobby_Release(la);
}

/* ---- IDirectPlay4 before a connection ------------------------------------------------ */

static void play(void)
{
    IDirectPlay4A *dp = NULL;
    DPSESSIONDESC2 sd;
    DPCAPS caps;
    DPID id = 0;
    DWORD size;
    BYTE buf[256];
    HRESULT hr;

    hr = create(&CLSID_DirectPlay, &IID_IDirectPlay4A, (void **)&dp);
    printf("dplay4A create hr=%08lx\n", (unsigned long)hr);
    if (!dp)
        return;
    memset(&caps, 0, sizeof(caps));
    caps.dwSize = sizeof(caps);
    HR("caps", IDirectPlayX_GetCaps(dp, &caps, 0));
    caps.dwSize = 4;
    HR("caps bad size", IDirectPlayX_GetCaps(dp, &caps, 0));
    memset(&sd, 0, sizeof(sd));
    sd.dwSize = sizeof(sd);
    HR("open", IDirectPlayX_Open(dp, &sd, DPOPEN_CREATE));
    HR("create player", IDirectPlayX_CreatePlayer(dp, &id, NULL, NULL, NULL, 0, 0));
    HR("create group", IDirectPlayX_CreateGroup(dp, &id, NULL, NULL, 0, 0));
    size = sizeof(buf);
    HR("session desc", IDirectPlayX_GetSessionDesc(dp, buf, &size));
    HR("set session desc", IDirectPlayX_SetSessionDesc(dp, &sd, 0));
    HR("close", IDirectPlayX_Close(dp));
    HR("destroy player", IDirectPlayX_DestroyPlayer(dp, 1));
    HR("send", IDirectPlayX_Send(dp, 1, 2, 0, buf, 4));
    size = sizeof(buf);
    HR("receive", IDirectPlayX_Receive(dp, &id, &id, DPRECEIVE_ALL, buf, &size));
    HR("message count", IDirectPlayX_GetMessageCount(dp, 1, &size));
    conn_count = 0;
    HR("enum connections", IDirectPlayX_EnumConnections(dp, NULL, enum_conn, NULL, 0));
    printf("connections=%d\n", conn_count);
    conn_count = 0;
    HR("enum connections dplay",
       IDirectPlayX_EnumConnections(dp, NULL, enum_conn, NULL, DPCONNECTION_DIRECTPLAY));
    printf("connections dplay=%d\n", conn_count);
    conn_count = 0;
    HR("enum connections lobby",
       IDirectPlayX_EnumConnections(dp, NULL, enum_conn, NULL, DPCONNECTION_DIRECTPLAYLOBBY));
    printf("connections lobby=%d\n", conn_count);
    HR("initialize connection bad", IDirectPlayX_InitializeConnection(dp, buf, 0));
    if (invalid) {
        HR("caps null", IDirectPlayX_GetCaps(dp, NULL, 0));
        HR("enum connections null", IDirectPlayX_EnumConnections(dp, NULL, NULL, NULL, 0));
    }
    IDirectPlayX_Release(dp);
}

int main(int argc, char **argv)
{
    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"dplayx");
    CoInitialize(NULL);
    entry_points();
    lobby();
    play();
    HR("DllCanUnloadNow", ((CANUNLOAD)dx_proc("DllCanUnloadNow"))());
    CoUninitialize();
    return DONE();
}
