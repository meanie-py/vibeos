/* modrun probe: CM_Free_Log_Conf through cfgmgr32 -> the PnP service's PNP_FreeLogConf.
 *
 * The service is the system's (the Rust umpnpmgr), so there is no C variant to diff against;
 * instead the probe builds, for each free, the blob base/services/umpnpmgr/rpcserver.c's
 * PNP_FreeLogConf leaves behind and compares the registry value byte for byte:
 *   - REG_RESOURCE_REQUIREMENTS_LIST (BasicConfigVector): the freed IO_RESOURCE_LIST is cut
 *     out, AlternativeLists--, ListSize = the new data size; one list left -> value deleted.
 *   - REG_RESOURCE_LIST (BootConfig): the freed CM_FULL_RESOURCE_DESCRIPTOR is cut out
 *     (a DeviceSpecific last partial carries its DataSize of trailing bytes), Count--.
 * The devnode is registry-only (Enum\Root\MODRUN_LOGCONF\0000): PNP_ValidateDeviceInstance
 * only opens the key, and the LogConf calls only check the ID's syntax.
 *
 * The resource types are not in mingw's headers; these mirror sdk/include/xdk (cmtypes.h's
 * pshpack4 partial descriptor, iotypes.h's naturally aligned IO descriptor), so the layout
 * is the one umpnpmgr was compiled with on each arch. */
#include <windows.h>
#include <cfgmgr32.h>
#include <stdio.h>
#include <string.h>

#pragma pack(push, 4)
typedef struct {
    UCHAR Type, ShareDisposition;
    USHORT Flags;
    union {
        struct { LARGE_INTEGER Start; ULONG Length; } Port;
        /* KAFFINITY is pointer-sized: this arm makes the descriptor 20 bytes on 64-bit. */
        struct { ULONG Level, Vector; ULONG_PTR Affinity; } Interrupt;
        struct { ULONG DataSize, Reserved1, Reserved2; } DeviceSpecificData;
    } u;
} PARTIAL;
#pragma pack(pop)
typedef struct { USHORT Version, Revision; ULONG Count; PARTIAL Partial[1]; } PARTIAL_LIST;
typedef struct { ULONG InterfaceType, BusNumber; PARTIAL_LIST List; } FULL;
typedef struct { ULONG Count; FULL List[1]; } RES_LIST;

typedef struct {
    UCHAR Option, Type, ShareDisposition, Spare1;
    USHORT Flags, Spare2;
    union {
        struct { ULONG Length, Alignment; LARGE_INTEGER Min, Max; } Port;
    } u;
} IO_DESC;
typedef struct { USHORT Version, Revision; ULONG Count; IO_DESC Desc[1]; } IO_LIST;
typedef struct {
    ULONG ListSize, InterfaceType, BusNumber, SlotNumber, Reserved[3], AlternativeLists;
    IO_LIST List[1];
} REQ_LIST;

/* The Windows ABI sizes: a drift here would grade a correct service MISMATCH. The partial
 * descriptor is 16 bytes on i386 and 20 on amd64/arm64 (its Interrupt arm's KAFFINITY);
 * the IO descriptor is 32 everywhere. */
#define PTR_EXTRA (sizeof(void *) == 8 ? 4 : 0)
_Static_assert(sizeof(PARTIAL) == 16 + PTR_EXTRA, "CM_PARTIAL_RESOURCE_DESCRIPTOR");
_Static_assert(sizeof(FULL) == 32 + PTR_EXTRA, "CM_FULL_RESOURCE_DESCRIPTOR");
_Static_assert(sizeof(IO_DESC) == 32, "IO_RESOURCE_DESCRIPTOR");
_Static_assert(sizeof(IO_LIST) == 40, "IO_RESOURCE_LIST");
_Static_assert(FIELD_OFFSET(REQ_LIST, List) == 32, "IO_RESOURCE_REQUIREMENTS_LIST.List");

#define TYPE_PORT 1
#define TYPE_DEVICE_SPECIFIC 5
#define DEVID L"Root\\MODRUN_LOGCONF\\0000"
#define ENUMKEY L"System\\CurrentControlSet\\Enum\\Root\\MODRUN_LOGCONF"

static BYTE got[4096];

/* ---- requirements lists: alternative a has a+1 descriptors, each marked 0x100*a+d ---- */
static ULONG io_list(BYTE *p, int a)
{
    IO_LIST *l = (IO_LIST *)p;
    ULONG n = a + 1, d;
    ULONG size = sizeof(IO_LIST) + (n - 1) * sizeof(IO_DESC);
    memset(p, 0, size);
    l->Version = 1;
    l->Revision = 1;
    l->Count = n;
    for (d = 0; d < n; d++) {
        l->Desc[d].Type = TYPE_PORT;
        l->Desc[d].u.Port.Length = 0x100 * a + d;
        l->Desc[d].u.Port.Min.QuadPart = 0x1000 * a + d;
    }
    return size;
}

static ULONG req_blob(BYTE *buf, const int *alts, int n)
{
    REQ_LIST *r = (REQ_LIST *)buf;
    ULONG off = FIELD_OFFSET(REQ_LIST, List);
    int i;
    memset(buf, 0, off);
    r->InterfaceType = 5; /* PCIBus */
    r->BusNumber = 2;
    r->SlotNumber = 7;
    r->AlternativeLists = n;
    for (i = 0; i < n; i++)
        off += io_list(buf + off, alts[i]);
    r->ListSize = off;
    return off;
}

/* ---- resource lists: descriptor f has f+1 partials; f == 1 ends in DeviceSpecific + 12 B ---- */
static ULONG full_desc(BYTE *p, int f)
{
    FULL *x = (FULL *)p;
    ULONG n = f + 1, i;
    ULONG size = sizeof(FULL) + (n - 1) * sizeof(PARTIAL);
    memset(p, 0, size);
    x->InterfaceType = 1; /* Isa */
    x->BusNumber = f;
    x->List.Version = 1;
    x->List.Revision = 1;
    x->List.Count = n;
    for (i = 0; i < n; i++) {
        x->List.Partial[i].Type = TYPE_PORT;
        x->List.Partial[i].u.Port.Start.QuadPart = 0x2000 * f + i;
        x->List.Partial[i].u.Port.Length = 8;
    }
    if (f == 1) {
        PARTIAL *last = &x->List.Partial[n - 1];
        memset(last, 0, sizeof(*last));
        last->Type = TYPE_DEVICE_SPECIFIC;
        last->u.DeviceSpecificData.DataSize = 12;
        for (i = 0; i < 12; i++)
            p[size + i] = (BYTE)(0xA0 + i);
        size += 12;
    }
    return size;
}

static ULONG res_blob(BYTE *buf, const int *descs, int n)
{
    RES_LIST *r = (RES_LIST *)buf;
    ULONG off = FIELD_OFFSET(RES_LIST, List);
    int i;
    r->Count = n;
    for (i = 0; i < n; i++)
        off += full_desc(buf + off, descs[i]);
    return off;
}

static HKEY open_logconf(void)
{
    HKEY k = NULL;
    LONG e = RegCreateKeyExW(HKEY_LOCAL_MACHINE, ENUMKEY L"\\0000\\LogConf", 0, NULL, 0,
                             KEY_ALL_ACCESS, NULL, &k, NULL);
    return e == ERROR_SUCCESS ? k : NULL;
}

/* Compare the value with the expected blob; a NULL expectation means "deleted". */
static void check(const char *what, const WCHAR *name, DWORD type, const BYTE *want, ULONG size)
{
    HKEY k = open_logconf();
    DWORD t = 0, n = sizeof(got);
    LONG e = RegQueryValueExW(k, name, NULL, &t, got, &n);
    RegCloseKey(k);
    if (want == NULL) {
        printf("%s: %s\n", what, e == ERROR_FILE_NOT_FOUND ? "value deleted" : "value KEPT");
        return;
    }
    if (e != ERROR_SUCCESS) {
        printf("%s: query error %ld\n", what, e);
        return;
    }
    printf("%s: type %s size %s bytes %s\n", what, t == type ? "ok" : "WRONG",
           n == size ? "ok" : "WRONG", n == size && memcmp(got, want, n) == 0 ? "match" : "MISMATCH");
}

/* Free the log conf at position `tag` of `type` (walking First/Next, as a caller would). */
static void free_at(DEVINST dn, ULONG type, int tag)
{
    LOG_CONF lc = 0, next = 0;
    CONFIGRET cr = CM_Get_First_Log_Conf(&lc, dn, type);
    int i;
    for (i = 0; i < tag && cr == CR_SUCCESS; i++) {
        cr = CM_Get_Next_Log_Conf(&next, lc, 0);
        CM_Free_Log_Conf_Handle(lc);
        lc = next;
    }
    if (cr != CR_SUCCESS) {
        printf("walk to %d: cr %lu\n", tag, (unsigned long)cr);
        return;
    }
    printf("free tag %d: cr %lu\n", tag, (unsigned long)CM_Free_Log_Conf(lc, 0));
    CM_Free_Log_Conf_Handle(lc);
}

int main(void)
{
    static BYTE blob[4096], want[4096];
    DEVINST dn = 0;
    HKEY k;
    ULONG n;
    CONFIGRET cr;

    RegDeleteTreeW(HKEY_LOCAL_MACHINE, ENUMKEY);
    if ((k = open_logconf()) == NULL) {
        printf("setup: cannot create the devnode key\n");
        return 1;
    }
    {
        const int a3[] = {0, 1, 2};
        const int f3[] = {0, 1, 2};
        n = req_blob(blob, a3, 3);
        RegSetValueExW(k, L"BasicConfigVector", 0, REG_RESOURCE_REQUIREMENTS_LIST, blob, n);
        n = res_blob(blob, f3, 3);
        RegSetValueExW(k, L"BootConfig", 0, REG_RESOURCE_LIST, blob, n);
    }
    RegCloseKey(k);

    cr = CM_Locate_DevNodeW(&dn, (DEVINSTID_W)DEVID, CM_LOCATE_DEVNODE_PHANTOM);
    printf("locate: cr %lu\n", (unsigned long)cr);
    if (cr != CR_SUCCESS)
        return 1;

    /* Requirements list: free the middle, then the (new) last, then the only one. */
    free_at(dn, BASIC_LOG_CONF, 1);
    { const int e[] = {0, 2}; n = req_blob(want, e, 2); }
    check("basic middle", L"BasicConfigVector", REG_RESOURCE_REQUIREMENTS_LIST, want, n);
    free_at(dn, BASIC_LOG_CONF, 1);
    { const int e[] = {0}; n = req_blob(want, e, 1); }
    check("basic last", L"BasicConfigVector", REG_RESOURCE_REQUIREMENTS_LIST, want, n);
    free_at(dn, BASIC_LOG_CONF, 0);
    check("basic only", L"BasicConfigVector", 0, NULL, 0);

    /* Resource list: the middle descriptor carries device-specific data. */
    free_at(dn, BOOT_LOG_CONF, 1);
    { const int e[] = {0, 2}; n = res_blob(want, e, 2); }
    check("boot middle", L"BootConfig", REG_RESOURCE_LIST, want, n);
    free_at(dn, BOOT_LOG_CONF, 1);
    { const int e[] = {0}; n = res_blob(want, e, 1); }
    check("boot last", L"BootConfig", REG_RESOURCE_LIST, want, n);
    free_at(dn, BOOT_LOG_CONF, 0);
    check("boot only", L"BootConfig", 0, NULL, 0);

    /* The device-specific descriptor in the middle of three, freed first: the walk to the
     * third must skip its 12 trailing bytes. */
    if ((k = open_logconf()) != NULL) {
        const int f3[] = {0, 1, 2};
        n = res_blob(blob, f3, 3);
        RegSetValueExW(k, L"BootConfig", 0, REG_RESOURCE_LIST, blob, n);
        RegCloseKey(k);
    }
    free_at(dn, BOOT_LOG_CONF, 2);
    { const int e[] = {0, 1}; n = res_blob(want, e, 2); }
    check("boot past devspecific", L"BootConfig", REG_RESOURCE_LIST, want, n);

    RegDeleteTreeW(HKEY_LOCAL_MACHINE, ENUMKEY);
    printf("probe done\n");
    return 0;
}
