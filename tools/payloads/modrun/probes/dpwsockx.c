/* modrun probe: dpwsockx (dll/directx/wine/dpwsockx -> dpwsockx-rust) against its pre-flip C.
 *
 * dpwsockx is DirectPlay's TCP/IP service provider: one export, SPInit, which fills in a
 * callback table that dplayx then drives through an IDirectPlaySP it hands over. Here the
 * probe IS that dplayx: a small IDirectPlaySP keeps the SP and per-player data (copying
 * them, as dplayx does) and logs every call it receives. This grades SPInit, the callback
 * table, GetCaps, the stubs, Open (the listening sockets), players and groups -- the
 * connection-reference red-black trees, walked here and printed sorted -- and a real send:
 * the probe owns the UDP and TCP sockets a remote player "lives" on, receives what the SP
 * sends there, and prints the bytes.
 * Values only: the probe's own port prints as `probe`.
 * `invalid`: removing a group's last reference, which the C gets wrong (see the suite). */
#define INITGUID /* before winsock2.h pulls in guiddef.h: dplay.h defines the DPSPGUIDs */
#include <winsock2.h> /* before windows.h, which dx_probe.h includes */
#include "dx_probe.h"
#include <dplay.h>

#define DPSET_REMOTE_ 0
#define DPSET_LOCAL_ 1
#define DPLAYI_PLAYER_PLAYERLOCAL 0x00000008

/* wine/dplaysp.h, which mingw does not ship. */
typedef struct
{
    UINT len;
    UCHAR *pData;
} SGBUF;

typedef struct IDirectPlaySP IDirectPlaySP;
typedef struct
{
    void *QueryInterface, *AddRef, *Release, *AddMRUEntry, *CreateAddress, *EnumAddress,
        *EnumMRUEntries, *GetPlayerFlags;
    HRESULT(WINAPI *GetSPPlayerData)(IDirectPlaySP *, DPID, void **, DWORD *, DWORD);
    void *HandleMessage;
    HRESULT(WINAPI *SetSPPlayerData)(IDirectPlaySP *, DPID, void *, DWORD, DWORD);
    void *CreateCompoundAddress;
    HRESULT(WINAPI *GetSPData)(IDirectPlaySP *, void **, DWORD *, DWORD);
    HRESULT(WINAPI *SetSPData)(IDirectPlaySP *, void *, DWORD, DWORD);
    void *SendComplete;
} IDirectPlaySPVtbl;
struct IDirectPlaySP
{
    const IDirectPlaySPVtbl *lpVtbl;
};

typedef struct { DPID idPlayer, idGroup; IDirectPlaySP *lpISP; } GROUPDATA;
typedef struct { IDirectPlaySP *lpISP; } CLOSEDATA;
typedef struct { DPID id; DWORD dwFlags; void *lpSPMessageHeader; IDirectPlaySP *lpISP; } CREATEDATA;
typedef struct { DPID id; DWORD dwFlags; IDirectPlaySP *lpISP; } DELETEDATA;
typedef struct { DPID idPlayer; DWORD dwFlags; void *lpAddress; DWORD *lpdwAddressSize; IDirectPlaySP *lpISP; } GETADDRESSDATA;
typedef struct { void *lpAddress; DWORD *lpdwAddressSize; IDirectPlaySP *lpISP; } GETADDRESSCHOICESDATA;
typedef struct { DPID idPlayer; DPCAPS *lpCaps; DWORD dwFlags; IDirectPlaySP *lpISP; } GETCAPSDATA;
typedef struct { BOOL bCreate; void *lpSPMessageHeader; IDirectPlaySP *lpISP; BOOL bReturnStatus; DWORD dwOpenFlags, dwSessionFlags; } OPENDATA;
typedef struct { void *lpSPMessageHeader, *lpMessage; DWORD dwMessageSize; DPID idNameServer; IDirectPlaySP *lpISP; } REPLYDATA;
typedef struct { DWORD dwFlags; DPID idPlayerTo, idPlayerFrom; void *lpMessage; DWORD dwMessageSize; BOOL bSystemMessage; IDirectPlaySP *lpISP; } SENDDATA;
typedef struct { IDirectPlaySP *lpISP; DWORD dwFlags; DPID idPlayerTo, idPlayerFrom; SGBUF *lpSendBuffers; DWORD cBuffers, dwMessageSize, dwPriority, dwTimeout; void *lpDPContext; DWORD *lpdwSPMsgID; BOOL bSystemMessage; } SENDEXDATA;
typedef struct { IDirectPlaySP *lpISP; DWORD dwFlags; DPID idGroupTo, idPlayerFrom; SGBUF *lpSendBuffers; DWORD cBuffers, dwMessageSize, dwPriority, dwTimeout; void *lpDPContext; DWORD *lpdwSPMsgID; } SENDTOGROUPEXDATA;
typedef struct { IDirectPlaySP *lpISP; DWORD dwFlags; void *lprglpvSPMsgID; DWORD cSPMsgID, dwMinPriority, dwMaxPriority; } CANCELDATA;
typedef struct { IDirectPlaySP *lpISP; DWORD dwFlags; DPID idFrom, idTo; DWORD *lpdwNumMsgs, *lpdwNumBytes; } GETMESSAGEQUEUEDATA;

typedef HRESULT(WINAPI *CB)(void *);
typedef struct
{
    DWORD dwSize, dwVersion;
    CB EnumSessions, Reply, Send, AddPlayerToGroup, Close, CreateGroup, CreatePlayer, DeleteGroup,
        DeletePlayer, GetAddress, GetCaps, Open, RemovePlayerFromGroup, SendToGroup, Shutdown,
        CloseEx, ShutdownEx, GetAddressChoices, SendEx, SendToGroupEx, Cancel, GetMessageQueue;
} CALLBACKS;
#define NSLOTS 22

typedef struct
{
    CALLBACKS *lpCB;
    IDirectPlaySP *lpISP;
    WCHAR *lpszName;
    GUID *lpGuid;
    DWORD dwReserved1, dwReserved2, dwSPHeaderSize;
    void *lpAddress;
    DWORD dwAddressSize, dwSPVersion;
} SPINITDATA;

#pragma pack(push, 1)
typedef struct
{
    DWORD mixed;
    SOCKADDR_IN SockAddr;
} MSG_HEADER;
#pragma pack(pop)

/* dpwsockx_dll.h's player and connection records, for walking the trees. wine/rbtree.h. */
struct rb_entry
{
    struct rb_entry *parent, *left, *right;
    unsigned int flags;
};
struct rb_tree
{
    void *compare;
    struct rb_entry *root;
};
typedef struct
{
    struct rb_entry entry;
    SOCKADDR_IN addr;
    BOOL guaranteed;
} OUT_CONNECTION;
typedef struct
{
    struct rb_entry entry;
    ULONG ref;
    OUT_CONNECTION *connection;
} CONNECTION_REF;
typedef struct
{
    struct rb_entry entry;
    DPID id;
    struct rb_tree connectionRefs;
} PLAYER;
typedef struct
{
    SOCKADDR_IN tcpAddr, udpAddr;
} PLAYERDATA;

/* ---- the fake dplayx ---- */
static struct
{
    DPID id;
    DWORD flags;
    void *data;
    DWORD size;
} slots[32];
static void *sp_data;
static DWORD sp_size;
static int quiet;

static HRESULT WINAPI isp_get_player(IDirectPlaySP *sp, DPID id, void **data, DWORD *size, DWORD flags)
{
    int i;
    for (i = 0; i < 32; i++)
        if (slots[i].data && slots[i].id == id && slots[i].flags == flags)
        {
            *data = slots[i].data;
            *size = slots[i].size;
            if (!quiet)
                printf("  isp GetSPPlayerData id=%lu flags=%lu -> size %lu\n", id, flags, *size);
            return DP_OK;
        }
    printf("  isp GetSPPlayerData id=%lu flags=%lu -> none\n", id, flags);
    return DPERR_INVALIDPLAYER;
}

static HRESULT WINAPI isp_set_player(IDirectPlaySP *sp, DPID id, void *data, DWORD size, DWORD flags)
{
    int i, free_slot = -1;
    if (!quiet)
        printf("  isp SetSPPlayerData id=%lu size=%lu flags=%lu\n", id, size, flags);
    for (i = 0; i < 32; i++)
    {
        if (slots[i].data && slots[i].id == id && slots[i].flags == flags)
        {
            free(slots[i].data);
            slots[i].data = NULL;
        }
        if (!slots[i].data && free_slot < 0)
            free_slot = i;
    }
    slots[free_slot].id = id;
    slots[free_slot].flags = flags;
    slots[free_slot].size = size;
    slots[free_slot].data = malloc(size);
    memcpy(slots[free_slot].data, data, size);
    return DP_OK;
}

static HRESULT WINAPI isp_get(IDirectPlaySP *sp, void **data, DWORD *size, DWORD flags)
{
    *data = sp_data;
    *size = sp_size;
    return sp_data ? DP_OK : DPERR_GENERIC;
}

static HRESULT WINAPI isp_set(IDirectPlaySP *sp, void *data, DWORD size, DWORD flags)
{
    printf("  isp SetSPData size=%lu flags=%lu\n", size, flags);
    free(sp_data);
    sp_data = malloc(size);
    memcpy(sp_data, data, size);
    sp_size = size;
    return DP_OK;
}

static const IDirectPlaySPVtbl isp_vtbl = {
    .GetSPPlayerData = isp_get_player, .SetSPPlayerData = isp_set_player,
    .GetSPData = isp_get, .SetSPData = isp_set,
};
static IDirectPlaySP isp = {&isp_vtbl};

/* ---- trees ---- */
static USHORT probe_port;

static void print_addr(const SOCKADDR_IN *a)
{
    const unsigned char *b = (const unsigned char *)&a->sin_addr;
    if (ntohs(a->sin_port) == probe_port)
        printf("%u.%u.%u.%u:probe", b[0], b[1], b[2], b[3]);
    else
        printf("%u.%u.%u.%u:%u", b[0], b[1], b[2], b[3], ntohs(a->sin_port));
}

static void walk(struct rb_entry *e, unsigned *n, unsigned depth)
{
    CONNECTION_REF *ref = (CONNECTION_REF *)e;
    if (!e || depth > 64 || *n > 64)
        return;
    walk(e->left, n, depth + 1);
    ++*n;
    printf("    ref=%lu ", ref->ref);
    print_addr(&ref->connection->addr);
    printf(" guaranteed=%d\n", ref->connection->guaranteed);
    walk(e->right, n, depth + 1);
}

static void tree(const char *tag, DPID id)
{
    PLAYER *p;
    DWORD size;
    unsigned n = 0;
    quiet = 1;
    if (FAILED(isp_get_player(&isp, id, (void **)&p, &size, DPSET_LOCAL_)))
    {
        quiet = 0;
        return;
    }
    quiet = 0;
    printf("  %s tree (player size %lu):\n", tag, size);
    walk(p->connectionRefs.root, &n, 0);
    printf("  %s refs %u\n", tag, n);
}

/* ---- the probe ---- */
static CALLBACKS cb;

#define CALL(name, data) printf(#name " hr=%08lx\n", (unsigned long)(cb.name ? cb.name(data) : 0xdead))

static void player(DPID id, DWORD flags, void *header)
{
    CREATEDATA d = {id, flags, header, &isp};
    printf("player %lu flags=%lx header=%d\n", id, flags, header != NULL);
    CALL(CreatePlayer, &d);
}

static void group_op(int add, DPID p, DPID g)
{
    GROUPDATA d = {p, g, &isp};
    printf("%s %lu %s %lu\n", add ? "add" : "remove", p, add ? "to" : "from", g);
    if (add)
        CALL(AddPlayerToGroup, &d);
    else
        CALL(RemovePlayerFromGroup, &d);
}

static void hex(const char *tag, const unsigned char *b, int n)
{
    int i;
    printf("%s %d:", tag, n);
    for (i = 0; i < n; i++)
        printf(" %02x", b[i]);
    printf("\n");
}

int main(int argc, char **argv)
{
    HRESULT(WINAPI * spinit)(SPINITDATA *);
    SPINITDATA init;
    GUID other = DPSPGUID_IPX;
    WCHAR name[] = L"probe";
    DPCAPS caps;
    GETCAPSDATA gc = {0, &caps, 0, &isp};
    WSADATA wsa;
    SOCKET udp, listener, accepted;
    SOCKADDR_IN self = {0};
    int invalid = argc > 1 && !strcmp(argv[1], "invalid");
    unsigned i, mask;
    MSG_HEADER ns_header = {0};
    PLAYERDATA remote = {0};
    unsigned char payload[] = "hello dpwsockx", head[sizeof(MSG_HEADER)] = {0}, rx[256];
    SGBUF bufs[2];
    DWORD timeout = 5000;

    dx_load(L"dpwsockx");
    spinit = (void *)dx_proc("SPInit");
    WSAStartup(MAKEWORD(2, 0), &wsa);

    /* SPInit: only TCP/IP, and the callback table it fills. */
    memset(&init, 0, sizeof(init));
    cb.dwSize = sizeof(cb);
    init.lpCB = &cb;
    init.lpISP = &isp;
    init.lpszName = name;
    init.lpGuid = &other;
    printf("init ipx hr=%08lx\n", (unsigned long)spinit(&init));
    init.lpGuid = (GUID *)&DPSPGUID_TCPIP;
    printf("init tcpip hr=%08lx header size %lu\n", (unsigned long)spinit(&init),
           init.dwSPHeaderSize);
    for (i = 0, mask = 0; i < NSLOTS; i++)
        mask |= (((CB *)&cb.EnumSessions)[i] != NULL) << i;
    printf("callbacks %06x\n", mask);

    /* GetCaps, both ways, and the stubs. */
    memset(&caps, 0xcc, sizeof(caps));
    CALL(GetCaps, &gc);
    dx_words("  caps", &caps.dwFlags, sizeof(caps) - sizeof(DWORD));
    gc.dwFlags = DPGETCAPS_GUARANTEED;
    CALL(GetCaps, &gc);
    dx_words("  caps", &caps.dwFlags, sizeof(caps) - sizeof(DWORD));
    {
        DWORD size = 0;
        GETADDRESSDATA ga = {1, 0, NULL, &size, &isp};
        GETADDRESSCHOICESDATA gac = {NULL, &size, &isp};
        REPLYDATA rd = {NULL, NULL, 0, 0, &isp};
        SENDDATA sd = {0, 1, 2, NULL, 0, FALSE, &isp};
        CANCELDATA cd = {&isp, 0, NULL, 0, 0, 0};
        GETMESSAGEQUEUEDATA mq = {&isp, 0, 0, 0, NULL, NULL};
        SENDEXDATA sx = {&isp, DPSEND_ASYNC, 1, 2};
        SENDTOGROUPEXDATA sg = {&isp, DPSEND_ASYNC, 1, 2};
        OPENDATA od = {TRUE, NULL, &isp};
        CALL(GetAddress, &ga);
        CALL(GetAddressChoices, &gac);
        CALL(Reply, &rd);
        CALL(Send, &sd);
        CALL(Cancel, &cd);
        CALL(GetMessageQueue, &mq);
        CALL(SendEx, &sx);
        CALL(SendToGroupEx, &sg);
        CALL(Open, &od); /* session creation: unsupported */
    }

    /* The probe's own endpoints, where remote player 3 "lives". A FIXED port, outside the
     * SP's 2300-2400: the SP orders its trees by the raw network-order port, so an
     * ephemeral one -- different in each variant's process -- would reorder the trees. */
    udp = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    self.sin_family = AF_INET;
    self.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    self.sin_port = htons(2425);
    printf("probe udp bind %d\n", bind(udp, (SOCKADDR *)&self, sizeof(self)) == 0);
    probe_port = ntohs(self.sin_port);
    setsockopt(udp, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof(timeout));
    listener = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    printf("probe tcp bind %d\n", bind(listener, (SOCKADDR *)&self, sizeof(self)) == 0);
    listen(listener, 4);

    /* Open as a joining client: starts the SP's sockets and thread, and the name server's
     * connection. */
    {
        OPENDATA od = {FALSE, &ns_header, &isp};
        ns_header.SockAddr.sin_family = AF_INET;
        ns_header.SockAddr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
        ns_header.SockAddr.sin_port = htons(47624);
        CALL(Open, &od);
    }

    /* Players: 1 local, 2 remote with no header (the SP's own ports, on 0.0.0.0), 4 the
     * same again -- sharing 2's connections -- and 3 remote at the probe's address. */
    player(1, DPLAYI_PLAYER_PLAYERLOCAL, NULL);
    player(2, 0, NULL);
    player(4, 0, NULL);
    remote.tcpAddr = self;
    remote.udpAddr = self;
    isp_set_player(&isp, 3, &remote, sizeof(remote), DPSET_REMOTE_);
    player(3, 0, &ns_header);
    player(9, 0, &ns_header); /* no remote data preset: fails */
    tree("p1", 1);
    tree("p2", 2);
    tree("p3", 3);
    tree("p4", 4);

    /* Groups: 10 holds 2, 4 and 3; 11 holds only 3. */
    {
        CREATEDATA g = {10, 0, NULL, &isp};
        CALL(CreateGroup, &g);
        g.id = 11;
        CALL(CreateGroup, &g);
    }
    group_op(1, 2, 10);
    group_op(1, 4, 10);
    group_op(1, 3, 10);
    group_op(1, 1, 10);
    group_op(1, 3, 11);
    group_op(1, 7, 10); /* no such player */
    tree("g10", 10);
    group_op(0, 4, 10); /* 2 still holds the shared refs */
    tree("g10", 10);
    tree("p4", 4);
    if (invalid)
    {
        /* The shared refs' last holder: the ref drops to 0 and leaves the group's tree. */
        group_op(0, 2, 10);
        tree("g10", 10);
        tree("p2", 2);
    }

    /* Sends to player 3 and group 11: UDP and then TCP, at the probe's sockets. */
    {
        SENDEXDATA sx = {&isp, 0, 3, 1, bufs, 2, sizeof(head) + sizeof(payload)};
        SENDTOGROUPEXDATA sg = {&isp, 0, 11, 1, bufs, 2, sizeof(head) + sizeof(payload)};
        int n;
        bufs[0].len = sizeof(head);
        bufs[0].pData = head;
        bufs[1].len = sizeof(payload);
        bufs[1].pData = payload;
        memset(head, 0x5a, sizeof(head));
        CALL(SendEx, &sx);
        n = recv(udp, (char *)rx, sizeof(rx), 0);
        hex("  udp", rx, n);
        sx.bSystemMessage = TRUE; /* the SP writes the header */
        bufs[0].pData = head;
        CALL(SendEx, &sx);
        n = recv(udp, (char *)rx, sizeof(rx), 0);
        hex("  udp", rx, n);
        memset(head, 0x33, sizeof(head));
        bufs[0].pData = head;
        CALL(SendToGroupEx, &sg);
        n = recv(udp, (char *)rx, sizeof(rx), 0);
        hex("  udp", rx, n);
        sx.dwFlags = DPSEND_GUARANTEED;
        sx.bSystemMessage = FALSE;
        bufs[0].pData = head;
        CALL(SendEx, &sx);
        accepted = accept(listener, NULL, NULL);
        printf("  accepted %d\n", accepted != INVALID_SOCKET);
        setsockopt(accepted, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof(timeout));
        n = recv(accepted, (char *)rx, sizeof(rx), 0);
        hex("  tcp", rx, n);
        sx.idPlayerTo = 8; /* unknown player */
        CALL(SendEx, &sx);
        closesocket(accepted);
    }

    /* Teardown. */
    {
        DELETEDATA d = {10, 0, &isp};
        CLOSEDATA c = {&isp};
        CALL(DeleteGroup, &d);
        d.id = 11;
        CALL(DeleteGroup, &d);
        tree("g10", 10);
        for (d.id = 1; d.id <= 4; d.id++)
            CALL(DeletePlayer, &d);
        tree("p3", 3);
        d.id = 7;
        CALL(DeletePlayer, &d);
        CALL(CloseEx, &c);
        CALL(CloseEx, &c); /* already stopped */
        CALL(ShutdownEx, &c);
    }
    closesocket(udp);
    closesocket(listener);
    printf("probe done\n");
    return 0;
}
