/* Functions that had one condition the wrong way round in the Rust (scan_condition_sense_vs_c,
 * 2026-12-31), each called the way that took the wrong branch. Prints only values that Windows 11
 * prints too.
 *   condsense api   gdiplus, gdi32, comctl32, msvfw32
 *   condsense mpr   with this program as a network provider (two keys under HKLM: needs an admin)
 *   condsense fltmc what the tool prints (the filters and volumes are the system's own)
 *   condsense msi   enumerates the machine's components (writes one key under HKLM: needs an admin)
 *   condsense net   TCP and UDP at once over loopback, WSACleanup, and all of it again */
#include <winsock2.h>
#include <windows.h>
#include <vfw.h>
#include <winnetwk.h>
#include <stdio.h>
#include <stdlib.h>

#define SAY(...) do { printf(__VA_ARGS__); fflush(stdout); } while (0)
#define FN(dll, name) ((name##_t)(void *)GetProcAddress(LoadLibraryA(dll), #name))

typedef struct { INT X, Y, Width, Height; } RectI;
typedef struct { UINT32 Version; void *Debug; BOOL NoThread, NoCodecs; } StartupInput;
typedef int(WINAPI *GdiplusStartup_t)(ULONG_PTR *, const StartupInput *, void *);
typedef int(WINAPI *GdipCreatePath_t)(int, void **);
typedef int(WINAPI *GdipAddPathRectanglesI_t)(void *, const RectI *, INT);
typedef int(WINAPI *GdipGetPointCount_t)(void *, INT *);

static void gdiplus(void)
{
    RectI rects[2] = {{1, 2, 3, 4}, {10, 20, 30, 40}};
    StartupInput in = {1};
    ULONG_PTR token;
    void *path = NULL;
    INT count = -1;
    int r = FN("gdiplus.dll", GdiplusStartup)(&token, &in, NULL);

    SAY("gdiplus: startup %d\n", r);
    FN("gdiplus.dll", GdipCreatePath)(0, &path);
    r = FN("gdiplus.dll", GdipAddPathRectanglesI)(path, rects, 2);
    FN("gdiplus.dll", GdipGetPointCount)(path, &count);
    SAY("gdiplus: two rectangles %d points %d\n", r, count);
    SAY("gdiplus: null %d", FN("gdiplus.dll", GdipAddPathRectanglesI)(path, NULL, 2));
    SAY(" none %d\n", FN("gdiplus.dll", GdipAddPathRectanglesI)(path, rects, 0));
}

static void metafile(void)
{
    HDC dc = GetDC(NULL), emf = CreateEnhMetaFileW(dc, NULL, NULL, NULL);
    HENHMETAFILE file;
    BYTE *bits;
    UINT size, i, found = 0, emfsize;

    Rectangle(emf, 10, 10, 50, 40);
    file = CloseEnhMetaFile(emf);
    emfsize = GetEnhMetaFileBits(file, 0, NULL);
    size = GetWinMetaFileBits(file, 0, NULL, MM_ANISOTROPIC, dc);
    bits = calloc(1, size + 4);
    size = GetWinMetaFileBits(file, size, bits, MM_ANISOTROPIC, dc);
    for (i = 0; i + 4 <= size; i++)
        found += !memcmp(bits + i, "WMFC", 4);
    SAY("gdi32: wmf holds the emf %d copies %u\n", size > emfsize, found);
}

#if defined(__x86_64__)
#define ARCH "amd64"
#elif defined(__aarch64__)
#define ARCH "arm64"
#else
#define ARCH "x86"
#endif
#define MANIFEST(own, wanted) \
    "<assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\">" \
    "<assemblyIdentity type=\"win32\" name=\"condsense\" version=\"1.0.0.0\"" own "/>" \
    "<dependency><dependentAssembly><assemblyIdentity type=\"win32\" " \
    "name=\"Microsoft.Windows.Common-Controls\" version=\"6.0.0.0\" processorArchitecture=\"" wanted "\" " \
    "publicKeyToken=\"6595b64144ccf1df\" language=\"*\"/></dependentAssembly></dependency></assembly>"

/* Activates the version 6 controls: a context from the first of three manifests that works */
static BOOL version6(void)
{
    static const struct { const char *what, *text; } manifests[] = {
        {"architecture named", MANIFEST(" processorArchitecture=\"" ARCH "\"", ARCH)},
        {"any architecture", MANIFEST(" processorArchitecture=\"*\"", "*")},
        {"none for the program", MANIFEST("", "*")},
    };
    char dir[MAX_PATH], path[MAX_PATH];
    ACTCTXA ctx = {sizeof(ctx)};
    HANDLE h, file, use = INVALID_HANDLE_VALUE;
    ULONG_PTR cookie;
    DWORD n, error;
    int i;

    for (i = 0; i < 3; i++)
    {
        GetTempPathA(sizeof dir, dir);
        CreateDirectoryA(dir, NULL);  /* the live CD has none yet */
        if (!GetTempFileNameA(dir, "cds", 0, path)) SAY("comctl32: no temp file %lu\n", GetLastError());
        file = CreateFileA(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        n = 0;
        WriteFile(file, manifests[i].text, strlen(manifests[i].text), &n, NULL);
        CloseHandle(file);
        ctx.lpSource = path;
        SetLastError(0);
        h = CreateActCtxA(&ctx);
        error = h == INVALID_HANDLE_VALUE ? GetLastError() : 0;
        SAY("comctl32: manifest, %s: written %d error %lu\n", manifests[i].what, n == strlen(manifests[i].text), error);
        if (use == INVALID_HANDLE_VALUE) use = h;
        DeleteFileA(path);
    }
    return use != INVALID_HANDLE_VALUE && ActivateActCtx(use, &cookie);
}

static void listbox(void)
{
    char module[MAX_PATH] = "";
    HWND list;
    int count;

    SAY("comctl32: active %d\n", version6());
    LoadLibraryA("comctl32.dll");
    list = CreateWindowA("ListBox", NULL, WS_POPUP | WS_VISIBLE | LBS_NOINTEGRALHEIGHT, 0, 0, 100, 100,
                         NULL, NULL, NULL, NULL);
    GetModuleFileNameA((HMODULE)GetClassLongPtrA(list, GCLP_HMODULE), module, sizeof module);
    SAY("comctl32: list %d its own class %d\n", list != NULL, strstr(CharLowerA(module), "comctl32") != NULL);
    for (count = 0; count < 3; count++)
    {
        LRESULT at = SendMessageA(list, LB_ITEMFROMPOINT, 0, MAKELPARAM(5, 5));
        SAY("comctl32: %d entries, at the first %d outside %d\n", count, (short)LOWORD(at), HIWORD(at));
        SendMessageA(list, WM_LBUTTONDOWN, 0, MAKELPARAM(5, 5));
        SendMessageA(list, WM_LBUTTONUP, 0, MAKELPARAM(5, 5));
        SAY("comctl32: %d entries, a click selects %d\n", count, (int)SendMessageA(list, LB_GETCURSEL, 0, 0));
        SendMessageA(list, LB_ADDSTRING, 0, (LPARAM)"entry");
        SendMessageA(list, LB_SETCURSEL, -1, 0);
    }
    DestroyWindow(list);
}

typedef HDRAWDIB(WINAPI *DrawDibOpen_t)(void);
typedef BOOL(WINAPI *DrawDibDraw_t)(HDRAWDIB, HDC, int, int, int, int, LPBITMAPINFOHEADER, LPVOID, int, int, int, int, UINT);

static void drawdib(void)
{
    BITMAPINFOHEADER bi = {sizeof bi, 4, 4, 1, 24, BI_RGB};
    BYTE bits[4 * 12];
    HDC screen = GetDC(NULL), dc = CreateCompatibleDC(screen);
    HDRAWDIB dib = FN("msvfw32.dll", DrawDibOpen)();
    int frame;

    SelectObject(dc, CreateCompatibleBitmap(screen, 8, 8));
    for (frame = 1; frame <= 3; frame++)
    {
        BOOL r;
        memset(bits, 0x40 * frame, sizeof bits);
        /* The first without DrawDibBegin: DrawDibDraw does that itself. */
        r = FN("msvfw32.dll", DrawDibDraw)(dib, dc, 0, 0, 4, 4, &bi, bits, 0, 0, 4, 4, 0);
        SAY("msvfw32: frame %d drawn %d pixel %06lx\n", frame, r != 0, GetPixel(dc, 1, 1));
    }
}

typedef DWORD(WINAPI *WNetGetResourceInformationA_t)(NETRESOURCEA *, void *, DWORD *, LPSTR *);

/* A network provider, for `mpr`: mpr.dll loads this very program for it. Nothing resolves the imports
 * of a program loaded that way, so these two call nothing. */
__declspec(dllexport) DWORD WINAPI NPGetCaps(DWORD index)
{
    switch (index)
    {
    case 1: return 0x00050001;        /* WNNC_SPEC_VERSION */
    case 2: return 0x00770000;        /* WNNC_NET_TYPE: a number nobody has */
    case 3: return 0x00010000;        /* WNNC_DRIVER_VERSION */
    case 8: return 0x00000800;        /* WNNC_DIALOG: WNNC_DLG_GETRESOURCEINFORMATION */
    case 11: return 1;                /* WNNC_ENUMERATION: Wine's mpr asks for the function below only then */
    case 12: return 1;                /* WNNC_START: it runs */
    }
    return 0;
}

__declspec(dllexport) DWORD WINAPI NPGetResourceInformation(NETRESOURCEW *res, void *buffer, DWORD *size, WCHAR **rest)
{
    static const WCHAR text[] = L"\\\\cds\\share\0condsense\0\\rest";
    volatile NETRESOURCEW *out = buffer;
    volatile WCHAR *to = (volatile WCHAR *)((char *)buffer + sizeof(NETRESOURCEW));
    unsigned i;

    /* \\cds\... is ours, \\cds-no\... too, but there is no such share */
    if (!res || !res->lpRemoteName || res->lpRemoteName[2] != 'c' || res->lpRemoteName[3] != 'd' || res->lpRemoteName[4] != 's')
        return 1200;                  /* ERROR_BAD_DEVICE: not ours */
    if (res->lpRemoteName[5] == '-') return 67; /* ERROR_BAD_NET_NAME */
    if (*size < sizeof(NETRESOURCEW) + sizeof text) { *size = sizeof(NETRESOURCEW) + sizeof text; return 234; }
    for (i = 0; i < sizeof text / sizeof *text; i++) to[i] = text[i];
    out->dwScope = 0, out->dwType = 1, out->dwDisplayType = 3, out->dwUsage = 1;
    out->lpLocalName = NULL, out->lpComment = NULL;
    out->lpRemoteName = (WCHAR *)to, out->lpProvider = (WCHAR *)to + 12;
    *rest = (WCHAR *)to + 22;
    return 0;
}

static void mpr_ask(const char *remote, DWORD size)
{
    char name[64], buffer[1024];
    NETRESOURCEA res = {0}, *out = (NETRESOURCEA *)buffer;
    LPSTR rest = NULL;
    DWORD r;

    memset(buffer, 0, sizeof buffer);
    res.dwType = RESOURCETYPE_DISK;
    res.lpRemoteName = lstrcpyA(name, remote);
    r = FN("mpr.dll", WNetGetResourceInformationA)(&res, buffer, &size, &rest);
    SAY("mpr: %s = %lu", remote, r);
    if (!r) SAY(" remote '%s' provider '%s' rest '%s'", out->lpRemoteName, out->lpProvider, rest);
    SAY("\n");
}

/* In a process of its own: mpr.dll reads the providers when it is loaded */
static void mpr_child(void)
{
    mpr_ask("\\\\cds\\share\\rest", 1024);
    mpr_ask("\\\\cds\\share\\rest", 40);
    mpr_ask("\\\\cds-no\\share", 1024);
}

static void mpr(void)
{
    static const char service[] = "System\\CurrentControlSet\\Services\\condsense";
    char self[MAX_PATH], command[MAX_PATH + 16], order[1024] = "", with[1100];
    STARTUPINFOA si = {sizeof si};
    PROCESS_INFORMATION pi;
    HKEY provider, list;
    DWORD size = sizeof order;
    LONG r;

    GetModuleFileNameA(NULL, self, sizeof self);
    r = RegCreateKeyA(HKEY_LOCAL_MACHINE, "System\\CurrentControlSet\\Services\\condsense\\NetworkProvider", &provider);
    RegSetValueExA(provider, "Name", 0, REG_SZ, (BYTE *)"condsense", 10);
    RegSetValueExA(provider, "ProviderPath", 0, REG_SZ, (BYTE *)self, strlen(self) + 1);
    RegCloseKey(provider);
    SAY("mpr: provider %ld", r);
    r = RegCreateKeyA(HKEY_LOCAL_MACHINE, "System\\CurrentControlSet\\Control\\NetworkProvider\\Order", &list);
    RegQueryValueExA(list, "ProviderOrder", NULL, NULL, (BYTE *)order, &size);
    sprintf(with, "condsense%s%s", *order ? "," : "", order);
    SAY(" order %ld\n", RegSetValueExA(list, "ProviderOrder", 0, REG_SZ, (BYTE *)with, strlen(with) + 1));
    sprintf(command, "\"%s\" mprchild", self);
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    si.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
    si.hStdError = GetStdHandle(STD_ERROR_HANDLE);
    if (CreateProcessA(NULL, command, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi))
    {
        DWORD code = 1;
        WaitForSingleObject(pi.hProcess, 60000);
        GetExitCodeProcess(pi.hProcess, &code);
        SAY("mpr: child ended with %lx\n", code);
    }
    RegSetValueExA(list, "ProviderOrder", 0, REG_SZ, (BYTE *)order, strlen(order) + 1);
    RegCloseKey(list);
    RegDeleteKeyA(HKEY_LOCAL_MACHINE, "System\\CurrentControlSet\\Services\\condsense\\NetworkProvider");
    RegDeleteKeyA(HKEY_LOCAL_MACHINE, service);
}

typedef UINT(WINAPI *MsiEnumComponentsExW_t)(LPCWSTR, DWORD, DWORD, WCHAR *, int *, LPWSTR, DWORD *);

static void msi(void)
{
    static const WCHAR key[] = L"Software\\Microsoft\\Windows\\CurrentVersion\\Installer\\UserData\\S-1-5-18"
                               L"\\Components\\0123456789ABCDEF0123456789ABCDEF";
    /* The same number as the key's name, unpacked */
    static const WCHAR want[] = L"{76543210-BA98-FEDC-1032-547698BADCFE}";
    WCHAR guid[39];
    int context, found = 0;
    DWORD i;
    UINT r;
    HKEY h;
    LONG made = RegCreateKeyExW(HKEY_LOCAL_MACHINE, key, 0, NULL, 0, KEY_ALL_ACCESS | KEY_WOW64_64KEY, NULL, &h, NULL);

    SAY("msi: key %ld\n", made);
    for (i = 0; i < 200000; i++)
    {
        r = FN("msi.dll", MsiEnumComponentsExW)(NULL, 4 /* machine */, i, guid, &context, NULL, NULL);
        if (r) break;
        found += !lstrcmpiW(guid, want);
    }
    SAY("msi: found it %d then %u\n", found, r);
    RegCloseKey(h);
    SAY("msi: deleted %ld\n", RegDeleteKeyExW(HKEY_LOCAL_MACHINE, key, KEY_WOW64_64KEY, 0));
}

static SOCKET bound(int type, struct sockaddr_in *at)
{
    SOCKET s = socket(AF_INET, type, 0);
    int len = sizeof *at, timeout = 10000;

    memset(at, 0, sizeof *at);
    at->sin_family = AF_INET;
    at->sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(s, (struct sockaddr *)at, sizeof *at)) SAY("net: bind %d\n", WSAGetLastError());
    getsockname(s, (struct sockaddr *)at, &len);
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
    return s;
}

static void net(int round)
{
    struct sockaddr_in tcp_at, udp_at, from_at;
    char out[512], in[512];
    int i, got, timeout = 10000;
    WSADATA data;
    SOCKET listener, client, server, u1, u2;

    SAY("net %d: startup %d\n", round, WSAStartup(MAKEWORD(2, 2), &data));
    for (i = 0; i < (int)sizeof out; i++) out[i] = (char)(i * 7 + round);
    listener = bound(SOCK_STREAM, &tcp_at);
    u1 = bound(SOCK_DGRAM, &udp_at);
    u2 = bound(SOCK_DGRAM, &from_at);
    SAY("net %d: listen %d\n", round, listen(listener, 1));
    client = socket(AF_INET, SOCK_STREAM, 0);
    i = connect(client, (struct sockaddr *)&tcp_at, sizeof tcp_at);
    SAY("net %d: connect %d error %d\n", round, i, i ? WSAGetLastError() : 0);
    server = i ? INVALID_SOCKET : accept(listener, NULL, NULL);
    setsockopt(server, SOL_SOCKET, SO_RCVTIMEO, (char *)&timeout, sizeof timeout);
    SAY("net %d: udp sent %d\n", round, sendto(u2, out, sizeof out, 0, (struct sockaddr *)&udp_at, sizeof udp_at));
    SAY("net %d: tcp sent %d\n", round, send(client, out, sizeof out, 0));
    memset(in, 0, sizeof in);
    for (got = 0; got < (int)sizeof in && (i = recv(server, in + got, sizeof in - got, 0)) > 0; got += i) ;
    SAY("net %d: tcp got %d same %d\n", round, got, !memcmp(in, out, sizeof out));
    memset(in, 0, sizeof in);
    got = recv(u1, in, sizeof in, 0);
    SAY("net %d: udp got %d same %d\n", round, got, !memcmp(in, out, sizeof out));
    closesocket(client), closesocket(server), closesocket(listener), closesocket(u1), closesocket(u2);
    i = WSACleanup();
    client = socket(AF_INET, SOCK_DGRAM, 0);
    SAY("net %d: cleanup %d then a socket %d error %d\n", round, i, client != INVALID_SOCKET, WSAGetLastError());
}

int main(int argc, char **argv)
{
    const char *what = argc > 1 ? argv[1] : "";

    if (!strcmp(what, "api")) gdiplus(), metafile(), listbox(), drawdib();
    if (!strcmp(what, "mpr")) mpr();
    if (!strcmp(what, "mprchild")) { mpr_child(); return 0; }
    if (!strcmp(what, "fltmc"))
    {
        static const char *const lines[] = {"fltmc", "fltmc filters", "fltmc volumes", "fltmc nonsense"};
        unsigned i;
        for (i = 0; i < 4; i++)
        {
            int r;
            SAY("run: %s\n", lines[i]);
            r = system(lines[i]);
            SAY("ended with %x\n", r);
        }
    }
    if (!strcmp(what, "msi")) msi();
    if (!strcmp(what, "net")) net(1), net(2), net(3);
    SAY("probe done\n");
    return 0;
}
