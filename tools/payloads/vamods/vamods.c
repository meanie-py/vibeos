/* vamods -- msvcrt-homebrew's modules whose C `...` entry points moved from a generated C
 * trampoline (rust_varargs_shim.c) to varargs-rust va_entry! thunks, driven from a program
 * the way their callers drive them, each checked against a known value.
 *
 * The thunk itself is proven by tools/payloads/vashape (every fixed-slot count, all arches).
 * This checks the per-module wiring of the two entries a program can reach:
 *  - riched20 ME_StreamOutPrint (internal): every RTF header token EM_STREAMOUT SF_RTF writes
 *    goes through it, so the stream must start "{\rtf1\ansi" and carry the text.
 *  - rpcrt4 NdrMesProcEncodeDecode (exported, 3 fixed + `...`): the first variadic argument is
 *    the caller's argument block (StackTop); a one-[in]-long procedure must encode that long.
 *  - ntdll DbgPrint / DbgPrintEx / DbgPrintReturnControlC (rtl-diag, exported): each prints
 *    the same 9-argument line as vDbgPrintEx (the va_list twin, no thunk) so the serial log
 *    shows the pair side by side; the status must be STATUS_SUCCESS.
 *  - apphelp ShimDbgPrint (exported, 3 fixed + `...`): with SHIM_DEBUG_LEVEL set it formats
 *    "[Err ][vamods   ...] <fmt>" onto serial and returns TRUE.
 *  - the console tools whose own `...` helpers moved (batch 3): each is spawned with arguments
 *    that route its output through that helper with a variadic argument, and the captured
 *    stdout+stderr must carry the formatted value: cmd DirPrintf ("Directory of C:\"),
 *    taskkill taskkill_message_printfW ("99999"), mode UnderlinedResPrintf ("CON"), expand
 *    myprintf (argv[0]), xcopy XCOPY_wprintf ('zz'), eventcreate PrintParserError (through
 *    DoParse's function pointer, '/zz'), net PrintMessageStringV ("/FORCELOGOFF"), netsh
 *    PrintError (the unknown command), attrib ErrorMessage, reg output_message.
 * The rest are reached only by their callers (drwtsn32 xfprintf, mspaint ShowError, acppage
 * ACDBG_FN, shimlib SeiDbgPrint, vfatlib VfatPrint, getopt warnx, uniata _PrintNtConsole, and
 * the GUI, network and kernel-mode modules of batch 3; pcix is not loaded at boot). conutils'
 * six are graded by tools/payloads/conva.
 */
#include <windows.h>
#include <richedit.h>
#include <rpc.h>
#include <rpcndr.h>
#include <midles.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[VAMODS] " __VA_ARGS__)

static int g_fail, g_checks;
static void check(const char *what, int ok)
{
    g_checks++;
    if (!ok) {
        g_fail++;
        SAY("%s FAIL\n", what);
    }
}

struct sink { char buf[4096]; LONG len; };
static DWORD CALLBACK out_cb(DWORD_PTR cookie, LPBYTE b, LONG cb, LONG *done)
{
    struct sink *s = (struct sink *)cookie;
    LONG n = cb;
    if (n > (LONG)sizeof(s->buf) - 1 - s->len) n = (LONG)sizeof(s->buf) - 1 - s->len;
    memcpy(s->buf + s->len, b, n);
    s->len += n;
    s->buf[s->len] = 0;
    *done = cb;
    return 0;
}

static void riched20(void)
{
    static struct sink s;
    EDITSTREAM es = { (DWORD_PTR)&s, 0, out_cb };
    HWND w;
    LRESULT n;
    check("riched20 load", LoadLibraryA("riched20.dll") != NULL);
    w = CreateWindowExW(0, L"RichEdit20W", L"", WS_POPUP, 0, 0, 200, 100, NULL, NULL, NULL, NULL);
    check("RichEdit20W window", w != NULL);
    if (!w) return;
    SendMessageW(w, WM_SETTEXT, 0, (LPARAM)L"vamods42");
    n = SendMessageW(w, EM_STREAMOUT, SF_RTF, (LPARAM)&es);
    check("EM_STREAMOUT SF_RTF", n > 0 && s.len > 0);
    check("rtf header", !strncmp(s.buf, "{\\rtf1\\ansi", 11));
    check("rtf deff/fonttbl", strstr(s.buf, "\\deff0") && strstr(s.buf, "{\\fonttbl"));
    check("rtf text", strstr(s.buf, "vamods42") != NULL);
    if (g_fail) SAY("rtf: %.200s\n", s.buf);
    DestroyWindow(w);
}

static void *__RPC_USER ma(size_t n) { return HeapAlloc(GetProcessHeap(), 0, n); }
static void __RPC_USER mf(void *p) { HeapFree(GetProcessHeap(), 0, p); }

static void rpcrt4(void)
{
    static RPC_CLIENT_INTERFACE ci = {
        sizeof(RPC_CLIENT_INTERFACE),
        {{0x6b0f2c1a, 0x51d3, 0x4e0b, {0x9a, 0x51, 0x56, 0x41, 0x4d, 0x4f, 0x44, 0x53}}, {1, 0}},
        {{0x8a885d04, 0x1ceb, 0x11c9, {0x9f, 0xe8, 0x08, 0x00, 0x2b, 0x10, 0x48, 0x60}}, {2, 0}},
    };
    static const unsigned char types[] = { 0, 0 };
    static MIDL_STUB_DESC sd;
    /* NDR_PROC_HEADER: handle_type FC_BIND_PRIMITIVE (implicit: no handle descriptor
     * follows), Oi_flags 0, proc_num 7, stack_size = one slot; then one old-style
     * FC_IN_PARAM_BASETYPE FC_LONG at stack offset 0. */
    static const unsigned char fmt[] = { 0x32, 0x00, 0x07, 0x00, sizeof(void *), 0x00, 0x4e, 0x08, 0x5b, 0x5c };
    static unsigned char buf[256] __attribute__((aligned(8)));
    ULONG_PTR block[1] = { 0x5a17c3e9 };
    ULONG enc = 0;
    handle_t h = NULL;
    RPC_STATUS st;
    sd.RpcInterfaceInformation = &ci;
    sd.pfnAllocate = ma;
    sd.pfnFree = mf;
    sd.pFormatTypes = types;
    sd.Version = 0x50002;
    sd.MIDLVersion = 0x8000253;
    st = MesEncodeFixedBufferHandleCreate((char *)buf, sizeof(buf), &enc, &h);
    check("MesEncodeFixedBufferHandleCreate", st == RPC_S_OK && h);
    if (st != RPC_S_OK) return;
    NdrMesProcEncodeDecode(h, &sd, fmt, block);
    /* *pEncodedSize counts the parameter bytes only (ByteCount); the 56-byte proc header
     * (0x0101 0xcccc, transfer syntax, interface id, proc number, 1, ByteCount) precedes them. */
    check("encoded size", enc == 4);
    check("proc header", *(UNALIGNED USHORT *)buf == 0x0101 && *(UNALIGNED ULONG *)(buf + 44) == 7
                         && *(UNALIGNED ULONG *)(buf + 52) == 4);
    check("encoded long", *(UNALIGNED ULONG *)(buf + 56) == 0x5a17c3e9);
    if (g_fail) SAY("enc=%lu proc=%lu bytes=%lu long=%08lx\n", enc, *(UNALIGNED ULONG *)(buf + 44),
                    *(UNALIGNED ULONG *)(buf + 52), *(UNALIGNED ULONG *)(buf + 56));
    MesHandleFree(h);
}

typedef ULONG(__cdecl *DbgPrintEx_t)(ULONG, ULONG, const char *, ...);
typedef ULONG(__cdecl *DbgPrint_t)(const char *, ...);
typedef ULONG(NTAPI *vDbgPrintEx_t)(ULONG, ULONG, const char *, va_list);

static ULONG via_v(vDbgPrintEx_t v, const char *fmt, ...)
{
    va_list ap;
    ULONG r;
    va_start(ap, fmt);
    r = v(77 /* DPFLTR_IHVDRIVER_ID */, 0 /* DPFLTR_ERROR_LEVEL */, fmt, ap);
    va_end(ap);
    return r;
}

#define DPFMT "[VAMODS] dbgprint %s %d|%s|%x|%I64x|%c|%u|%s|%lx|%d\n"
#define DPARGS -7, "two", 0xbeef, 0x123456789abcdefULL, 'Q', 4000000000u, "seven", 0xcafeUL, 9

static void ntdll(void)
{
    HMODULE h = GetModuleHandleA("ntdll.dll");
    DbgPrintEx_t px = (DbgPrintEx_t)(void *)GetProcAddress(h, "DbgPrintEx");
    DbgPrint_t p = (DbgPrint_t)(void *)GetProcAddress(h, "DbgPrint");
    DbgPrint_t pc = (DbgPrint_t)(void *)GetProcAddress(h, "DbgPrintReturnControlC");
    vDbgPrintEx_t v = (vDbgPrintEx_t)(void *)GetProcAddress(h, "vDbgPrintEx");
    check("ntdll DbgPrint exports", px && p && pc && v);
    if (!(px && p && pc && v)) return;
    check("vDbgPrintEx", via_v(v, DPFMT, "v", DPARGS) == 0);
    check("DbgPrintEx", px(77, 0, DPFMT, "ex", DPARGS) == 0);
    check("DbgPrint", p(DPFMT, "plain", DPARGS) == 0);
    check("DbgPrintReturnControlC", pc(DPFMT, "ctrlc", DPARGS) == 0);
}

typedef BOOL(__cdecl *ShimDbgPrint_t)(int, const char *, const char *, ...);

static void apphelp(void)
{
    HMODULE h;
    ShimDbgPrint_t p;
    /* ApphelppInitDebugLevel reads it on the first ShimDbgPrint; 1 = SHIM_ERR. */
    SetEnvironmentVariableA("SHIM_DEBUG_LEVEL", "1");
    h = LoadLibraryA("apphelp.dll");
    p = h ? (ShimDbgPrint_t)(void *)GetProcAddress(h, "ShimDbgPrint") : NULL;
    check("apphelp ShimDbgPrint export", p != NULL);
    if (!p) return;
    check("ShimDbgPrint SHIM_ERR", p(1, "vamods", "[VAMODS] shim %s %d %08x %c\n", "ok", -42, 0xc0ffee, 'Z'));
    check("ShimDbgPrint above level", !p(3, "vamods", "[VAMODS] shim info must not print\n"));
}

/* Spawn `cmdline` with stdout+stderr on a pipe, wait, and return what it wrote. */
static char g_out[8192];
static int run(const char *cmdline)
{
    SECURITY_ATTRIBUTES sa = { sizeof(sa), NULL, TRUE };
    STARTUPINFOA si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    HANDLE r, w;
    DWORD n, avail, len = 0;
    char line[512];
    g_out[0] = 0;
    /* 64 KiB: the child never blocks on a full pipe, so waiting for its exit first is safe. */
    if (!CreatePipe(&r, &w, &sa, 65536)) return 0;
    SetHandleInformation(r, HANDLE_FLAG_INHERIT, 0);
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdInput = NULL;
    si.hStdOutput = si.hStdError = w;
    lstrcpynA(line, cmdline, sizeof(line));
    if (!CreateProcessA(NULL, line, NULL, NULL, TRUE, CREATE_NO_WINDOW, NULL, "C:\\", &si, &pi)) {
        CloseHandle(r);
        CloseHandle(w);
        SAY("%s: CreateProcess %lu\n", cmdline, GetLastError());
        return 0;
    }
    CloseHandle(w);
    /* Wait for the exit, then drain what is buffered: this pipe does not report EOF when the
     * child exits here (a blocking ReadFile hung after cmd.exe had exited), so never block. */
    if (WaitForSingleObject(pi.hProcess, 30000) != WAIT_OBJECT_0) {
        SAY("%s: still running after 30 s\n", cmdline);
        TerminateProcess(pi.hProcess, 1);
    }
    while (len < sizeof(g_out) - 1 && PeekNamedPipe(r, NULL, 0, NULL, &avail, NULL) && avail &&
           ReadFile(r, g_out + len, sizeof(g_out) - 1 - len, &n, NULL) && n)
        len += n;
    g_out[len] = 0;
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
    CloseHandle(r);
    return 1;
}

/* Case-insensitive: the tools upper-case some echoed switches. */
static int has(const char *needle)
{
    size_t n = strlen(needle);
    for (const char *p = g_out; *p; p++)
        if (!_strnicmp(p, needle, n)) return 1;
    return 0;
}

static void tool(const char *what, const char *cmdline, const char *want)
{
    int ok = run(cmdline) && has(want);
    check(what, ok);
    if (!ok) SAY("%s: want \"%s\" in: %.300s\n", cmdline, want, g_out);
}

static void tools(void)
{
    tool("cmd DirPrintf", "cmd.exe /c dir C:\\", "Directory of C:\\");
    tool("taskkill taskkill_message_printfW", "taskkill.exe /PID 99999", "\"99999\"");
    tool("mode UnderlinedResPrintf", "mode.com con", "Status for device CON:");
    tool("expand myprintf", "expand.exe", "expand.exe infile outfile");
    tool("xcopy XCOPY_wprintf", "xcopy.exe /zz", "Invalid parameter 'zz'"); /* xcopy drops the '/' */
    tool("eventcreate PrintParserError", "eventcreate.exe /zz", "Invalid switch - '/zz'");
    tool("net PrintMessageStringV", "net.exe accounts /forcelogoff:zz", "/FORCELOGOFF");
    /* Only the interactive loop prints an unknown command (`netsh zz` just returns 1): feed it,
     * then `exit` (it does not leave on end-of-input). */
    tool("netsh PrintError", "cmd.exe /c (echo zzvamods& echo exit)| netsh.exe", "command was not found: zzvamods");
    tool("attrib ErrorMessage", "attrib.exe C:\\vamods_nope", "vamods_nope");
    tool("reg output_message", "reg.exe query HKLM\\Software\\VamodsNope", "Unable to find");
}

int main(void)
{
    SAY("start\n");
    riched20();
    rpcrt4();
    ntdll();
    apphelp();
    tools();
    SAY("done %s (%d/%d)\n", g_fail ? "FAIL" : "PASS", g_checks - g_fail, g_checks);
    return g_fail != 0;
}
