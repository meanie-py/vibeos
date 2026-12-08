/* modrun probe: dbghelp's logic, shipping Rust against the pre-flip C.
 *
 * The same probe is staged twice. Named dbghelp_c.exe it loads dbghelp_c.dll (the C oracle
 * c_oracle.cmake builds) from its own directory; under any other name it loads the system
 * dbghelp.dll (dbghelp-rust). Every export is bound by name and the probe does NOT import
 * dbghelp, so the oracle run never touches the shipping DLL. It prints VALUES only -- RVAs
 * rather than addresses, file names rather than paths, the probe exe and the dbghelp copy
 * under fixed tags -- so the two runs diff byte for byte.
 *
 * Wine's dbghelp suite is one file (live-target enumeration), so this covers what it cannot
 * reach: SymInitialize with and without invading the process (the PEB / module-list path),
 * SymLoadModuleEx on real guest images and the module info it reports, a digest of every
 * symbol SymEnumSymbols yields, SymFromName <-> SymFromAddr round-trips checked against
 * GetProcAddress, line lookup, the search path, UnDecorateSymbolName, StackWalk64 over a fixed
 * call chain on every arch (x86 frame walk, amd64 and arm64 unwind data), and a minidump of
 * the probe read back through MiniDumpReadDumpStream. The arm64 symbol-index truncation fixed
 * with dbghelp-rust (a pointer cut to 32 bits by an `__x86_64__ || __arm64__` test that
 * aarch64-mingw never satisfies) is the class the round-trips are here for.
 *
 * Writes only %TEMP%\mrdh.dmp, and removes it. */
#include <windows.h>
#include <dbghelp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>

static HMODULE dll;
static WCHAR probe_name[MAX_PATH], dll_name[MAX_PATH];

static FARPROC bind_fn(const char *name)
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
#define FN(type, name, args) typedef type(WINAPI *name##_t) args; static name##_t p##name;
#define BIND(name) p##name = (name##_t)bind_fn(#name)

FN(DWORD, SymSetOptions, (DWORD))
FN(DWORD, SymGetOptions, (void))
FN(BOOL, SymInitializeW, (HANDLE, PCWSTR, BOOL))
FN(BOOL, SymCleanup, (HANDLE))
FN(DWORD64, SymLoadModuleExW, (HANDLE, HANDLE, PCWSTR, PCWSTR, DWORD64, DWORD, PMODLOAD_DATA, DWORD))
FN(BOOL, SymUnloadModule64, (HANDLE, DWORD64))
FN(BOOL, SymGetModuleInfoW64, (HANDLE, DWORD64, PIMAGEHLP_MODULEW64))
FN(BOOL, SymEnumSymbolsW, (HANDLE, ULONG64, PCWSTR, PSYM_ENUMERATESYMBOLS_CALLBACKW, PVOID))
FN(BOOL, SymFromNameW, (HANDLE, PCWSTR, PSYMBOL_INFOW))
FN(BOOL, SymFromAddrW, (HANDLE, DWORD64, PDWORD64, PSYMBOL_INFOW))
FN(DWORD64, SymGetModuleBase64, (HANDLE, DWORD64))
FN(PVOID, SymFunctionTableAccess64, (HANDLE, DWORD64))
FN(BOOL, StackWalk64, (DWORD, HANDLE, HANDLE, LPSTACKFRAME64, PVOID, PREAD_PROCESS_MEMORY_ROUTINE64,
                       PFUNCTION_TABLE_ACCESS_ROUTINE64, PGET_MODULE_BASE_ROUTINE64,
                       PTRANSLATE_ADDRESS_ROUTINE64))
FN(BOOL, SymGetLineFromAddrW64, (HANDLE, DWORD64, PDWORD, PIMAGEHLP_LINEW64))
FN(BOOL, SymSetSearchPathW, (HANDLE, PCWSTR))
FN(BOOL, SymGetSearchPathW, (HANDLE, PWSTR, DWORD))
FN(BOOL, SymEnumerateModulesW64, (HANDLE, PSYM_ENUMMODULES_CALLBACKW64, PVOID))
FN(DWORD, UnDecorateSymbolName, (PCSTR, PSTR, DWORD, DWORD))
FN(BOOL, MiniDumpWriteDump, (HANDLE, DWORD, HANDLE, MINIDUMP_TYPE, PMINIDUMP_EXCEPTION_INFORMATION,
                             PMINIDUMP_USER_STREAM_INFORMATION, PMINIDUMP_CALLBACK_INFORMATION))
FN(BOOL, MiniDumpReadDumpStream, (PVOID, ULONG, PMINIDUMP_DIRECTORY *, PVOID *, ULONG *))

/* A module's file name as printed: the probe exe and this run's dbghelp copy under fixed
 * tags, every other name lower-cased with its directory dropped. */
static const char *tag(const WCHAR *path)
{
    static char out[4][MAX_PATH];
    static int slot;
    const WCHAR *base = wcsrchr(path, L'\\');
    char *o = out[slot++ & 3];
    base = base ? base + 1 : path;
    if (!lstrcmpiW(base, probe_name)) return "<probe>";
    if (!lstrcmpiW(base, dll_name)) return "<dbghelp>";
    WideCharToMultiByte(CP_ACP, 0, base, -1, o, MAX_PATH, NULL, NULL);
    CharLowerA(o);
    return o;
}

static const char *narrow(const WCHAR *s)
{
    static char out[4][1024];
    static int slot;
    char *o = out[slot++ & 3];
    WideCharToMultiByte(CP_ACP, 0, s, -1, o, 1024, NULL, NULL);
    return o;
}

static const char *module_of(DWORD64 addr)
{
    WCHAR path[MAX_PATH];
    DWORD64 base = pSymGetModuleBase64(GetCurrentProcess(), addr);
    if (!base) return "?";
    if (!GetModuleFileNameW((HMODULE)(ULONG_PTR)base, path, MAX_PATH)) return "?";
    return tag(path);
}

/* SYMBOL_INFOW with room for its name. */
typedef struct { SYMBOL_INFOW si; WCHAR more[512]; } SYM;
static SYMBOL_INFOW *sym_buf(SYM *s)
{
    memset(s, 0, sizeof(*s));
    s->si.SizeOfStruct = sizeof(SYMBOL_INFOW);
    s->si.MaxNameLen = 512;
    return &s->si;
}

static const char *symtype(SYM_TYPE t)
{
    static const char *names[] = {"SymNone", "SymCoff", "SymCv", "SymPdb", "SymExport",
                                  "SymDeferred", "SymSym", "SymDia", "SymVirtual"};
    return (unsigned)t < sizeof(names) / sizeof(names[0]) ? names[t] : "SymType?";
}

/* ---- enumeration digest: order-free, so the two walks need not visit in the same order */
struct digest { unsigned count, tags[32]; unsigned long long sum; DWORD64 base; };
static BOOL CALLBACK enum_cb(PSYMBOL_INFOW si, ULONG size, PVOID ctx)
{
    struct digest *d = ctx;
    unsigned long long h = 1469598103934665603ULL;
    const WCHAR *p;
    for (p = si->Name; *p; p++) h = (h ^ *p) * 1099511628211ULL;
    h = (h ^ (si->Address - d->base)) * 1099511628211ULL;
    h = (h ^ size) * 1099511628211ULL;
    d->sum += h;
    d->count++;
    d->tags[si->Tag < 31 ? si->Tag : 31]++;
    return TRUE;
}

static void module_report(HANDLE hp, const WCHAR *file, HMODULE mod)
{
    WCHAR path[MAX_PATH];
    IMAGEHLP_MODULEW64 mi;
    struct digest d;
    DWORD64 base;
    unsigned i;

    GetModuleFileNameW(mod, path, MAX_PATH);
    SetLastError(0xdeadbeef);
    base = pSymLoadModuleExW(hp, NULL, path, NULL, (DWORD64)(ULONG_PTR)mod, 0, NULL, 0);
    printf("load %s: %s (err %lu)\n", tag(file), base == (DWORD64)(ULONG_PTR)mod ? "at its base" :
           base ? "ELSEWHERE" : "failed", base ? 0 : GetLastError());
    if (!base) return;

    memset(&mi, 0, sizeof(mi));
    mi.SizeOfStruct = sizeof(mi);
    if (pSymGetModuleInfoW64(hp, base, &mi))
        printf("  info %s size %lu stamp %08lx sum %08lx type %s name %s image %s syms %lu"
               " flags types=%d lines=%d globals=%d publics=%d\n",
               tag(file), mi.ImageSize, mi.TimeDateStamp, mi.CheckSum, symtype(mi.SymType),
               narrow(mi.ModuleName), tag(mi.LoadedImageName[0] ? mi.LoadedImageName : mi.ImageName),
               mi.NumSyms, mi.TypeInfo, mi.LineNumbers, mi.GlobalSymbols, mi.Publics);
    else
        printf("  info %s failed %lu\n", tag(file), GetLastError());

    memset(&d, 0, sizeof(d));
    d.base = base;
    printf("  enum %s: %d", tag(file), pSymEnumSymbolsW(hp, base, L"*", enum_cb, &d));
    printf(" count %u digest %016llx tags", d.count, d.sum);
    for (i = 0; i < 32; i++)
        if (d.tags[i]) printf(" %u:%u", i, d.tags[i]);
    printf("\n");
}

/* name -> address -> name, against the loader's own answer. */
static void round_trip(HANDLE hp, const WCHAR *qualified, HMODULE mod, const char *export)
{
    SYM s, t;
    SYMBOL_INFOW *si = sym_buf(&s), *ti;
    FARPROC real = GetProcAddress(mod, export);
    DWORD64 disp = 0xdead;
    IMAGEHLP_LINEW64 line;
    DWORD ldisp = 0;

    if (!pSymFromNameW(hp, qualified, si))
    {
        printf("from-name %s: failed %lu\n", narrow(qualified), GetLastError());
        return;
    }
    printf("from-name %s: rva %llx size %lu tag %lu flags %lx matches-GetProcAddress %s\n",
           narrow(qualified), si->Address - si->ModBase, si->Size, si->Tag, si->Flags,
           real && si->Address == (DWORD64)(ULONG_PTR)real ? "yes" : "no");
    printf("  module-base %s\n", pSymGetModuleBase64(hp, si->Address) == si->ModBase ? "agrees" : "DISAGREES");

    ti = sym_buf(&t);
    if (pSymFromAddrW(hp, si->Address + 1, &disp, ti))
        printf("  from-addr +1: %s disp %llu same-start %s\n", narrow(ti->Name), disp,
               ti->Address == si->Address ? "yes" : "no");
    else
        printf("  from-addr +1: failed %lu\n", GetLastError());

    memset(&line, 0, sizeof(line));
    line.SizeOfStruct = sizeof(line);
    SetLastError(0xdeadbeef);
    if (pSymGetLineFromAddrW64(hp, si->Address, &ldisp, &line))
        printf("  line %s:%lu disp %lu\n", tag(line.FileName), line.LineNumber, ldisp);
    else
        printf("  line: none (%lu)\n", GetLastError());
}

/* ---- StackWalk64 over a fixed chain: wipe() first so no frame reads another call's residue */
static __attribute__((noinline)) void wipe(void)
{
    volatile char buf[32768];
    memset((char *)buf, 0, sizeof(buf));
}

static __attribute__((noinline)) int do_walk(int depth)
{
    HANDLE hp = GetCurrentProcess(), ht = GetCurrentThread();
    void (WINAPI *capture)(PCONTEXT) =
        (void *)GetProcAddress(GetModuleHandleW(L"ntdll.dll"), "RtlCaptureContext");
    STACKFRAME64 sf;
    CONTEXT ctx;
    DWORD machine;
    int n;

    memset(&ctx, 0, sizeof(ctx));
    ctx.ContextFlags = CONTEXT_FULL;
    capture(&ctx);
    memset(&sf, 0, sizeof(sf));
#if defined(__i386__)
    machine = IMAGE_FILE_MACHINE_I386;
    sf.AddrPC.Offset = ctx.Eip; sf.AddrFrame.Offset = ctx.Ebp; sf.AddrStack.Offset = ctx.Esp;
#elif defined(__x86_64__)
    machine = IMAGE_FILE_MACHINE_AMD64;
    sf.AddrPC.Offset = ctx.Rip; sf.AddrFrame.Offset = ctx.Rsp; sf.AddrStack.Offset = ctx.Rsp;
#else
    machine = IMAGE_FILE_MACHINE_ARM64;
    sf.AddrPC.Offset = ctx.Pc; sf.AddrFrame.Offset = ctx.Fp; sf.AddrStack.Offset = ctx.Sp;
#endif
    sf.AddrPC.Mode = sf.AddrFrame.Mode = sf.AddrStack.Mode = AddrModeFlat;

    for (n = 0; n < 16; n++)
    {
        SYM s;
        SYMBOL_INFOW *si = sym_buf(&s);
        DWORD64 disp = 0;
        if (!pStackWalk64(machine, hp, ht, &sf, &ctx, NULL, pSymFunctionTableAccess64,
                          pSymGetModuleBase64, NULL))
            break;
        if (!sf.AddrPC.Offset) break;
        if (pSymFromAddrW(hp, sf.AddrPC.Offset, &disp, si))
            printf("  frame %d %s!%s+%llx\n", n, module_of(sf.AddrPC.Offset), narrow(si->Name), disp);
        else
            printf("  frame %d %s!? (%lu)\n", n, module_of(sf.AddrPC.Offset), GetLastError());
    }
    printf("stack frames %d (depth %d)\n", n, depth);
    return n;
}
static __attribute__((noinline)) int walk_c(int d) { return do_walk(d + 1) + 1; }
static __attribute__((noinline)) int walk_b(int d) { return walk_c(d + 1) + 1; }
static __attribute__((noinline)) int walk_a(int d) { return walk_b(d + 1) + 1; }

/* ---- module enumeration: only names both runs share (the two dbghelps may import a different
 * set of DLLs, which is not a behaviour of the code under test) */
static const char *known[] = {"<probe>", "<dbghelp>", "kernel32.dll", "ntdll.dll", "msvcrt.dll"};
static BOOL CALLBACK mod_cb(PCWSTR name, DWORD64 base, PVOID ctx)
{
    unsigned *seen = ctx, i;
    WCHAR path[MAX_PATH];
    const char *t = GetModuleFileNameW((HMODULE)(ULONG_PTR)base, path, MAX_PATH) ? tag(path) : tag(name);
    for (i = 0; i < sizeof(known) / sizeof(known[0]); i++)
        if (!strcmp(t, known[i])) seen[i]++;
    return TRUE;
}

static void minidump(void)
{
    WCHAR path[MAX_PATH];
    HANDLE file, map;
    void *view;
    PMINIDUMP_DIRECTORY dir;
    void *stream;
    ULONG size;
    BOOL ok;

    GetTempPathW(MAX_PATH, path);
    lstrcatW(path, L"mrdh.dmp");
    file = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    ok = pMiniDumpWriteDump(GetCurrentProcess(), GetCurrentProcessId(), file, MiniDumpNormal,
                            NULL, NULL, NULL);
    printf("minidump write %d\n", ok);
    if (!ok) { CloseHandle(file); DeleteFileW(path); return; }
    map = CreateFileMappingW(file, NULL, PAGE_READONLY, 0, 0, NULL);
    view = map ? MapViewOfFile(map, FILE_MAP_READ, 0, 0, 0) : NULL;
    /* MiniDumpReadDumpStream reads the header unguarded, in Windows as in Wine, so a failed
     * map would crash BOTH variants identically and hide everything after it. Report it as a
     * value instead: it is an OS (section) failure, not a dbghelp one, and C and Rust print
     * the same line. */
    if (!view)
    {
        printf("  minidump map failed %lu (mapping %s)\n", GetLastError(), map ? "ok" : "failed");
        if (map) CloseHandle(map);
        CloseHandle(file);
        DeleteFileW(path);
        return;
    }

    if (pMiniDumpReadDumpStream(view, SystemInfoStream, &dir, &stream, &size))
    {
        MINIDUMP_SYSTEM_INFO *si = stream;
        printf("  sysinfo arch %u cpus %u platform %lu\n", si->ProcessorArchitecture,
               si->NumberOfProcessors, (unsigned long)si->PlatformId);
    }
    else
        printf("  sysinfo missing\n");
    if (pMiniDumpReadDumpStream(view, ThreadListStream, &dir, &stream, &size))
        printf("  threads %lu (self included %s)\n", (unsigned long)((MINIDUMP_THREAD_LIST *)stream)->NumberOfThreads,
               ((MINIDUMP_THREAD_LIST *)stream)->NumberOfThreads ? "yes" : "no");
    else
        printf("  threads missing\n");
    if (pMiniDumpReadDumpStream(view, ModuleListStream, &dir, &stream, &size))
    {
        MINIDUMP_MODULE_LIST *ml = stream;
        unsigned seen[sizeof(known) / sizeof(known[0])] = {0}, i, j;
        for (i = 0; i < ml->NumberOfModules; i++)
        {
            MINIDUMP_STRING *name = (MINIDUMP_STRING *)((char *)view + ml->Modules[i].ModuleNameRva);
            WCHAR buf[MAX_PATH];
            const char *t;
            lstrcpynW(buf, name->Buffer, min(MAX_PATH, name->Length / sizeof(WCHAR) + 1));
            t = tag(buf);
            for (j = 0; j < sizeof(known) / sizeof(known[0]); j++)
                if (!strcmp(t, known[j]))
                {
                    seen[j]++;
                    if (!strcmp(t, "kernel32.dll"))
                        printf("  kernel32 record size %lu stamp %08lx sum %08lx base-matches %s\n",
                               (unsigned long)ml->Modules[i].SizeOfImage,
                               (unsigned long)ml->Modules[i].TimeDateStamp,
                               (unsigned long)ml->Modules[i].CheckSum,
                               ml->Modules[i].BaseOfImage == (ULONG64)(ULONG_PTR)GetModuleHandleW(L"kernel32.dll")
                                   ? "yes" : "no");
                }
        }
        printf("  modules:");
        for (j = 0; j < sizeof(known) / sizeof(known[0]); j++) printf(" %s=%u", known[j], seen[j]);
        printf("\n");
    }
    else
        printf("  modules missing\n");
    if (pMiniDumpReadDumpStream(view, MemoryListStream, &dir, &stream, &size))
        printf("  memory ranges present %s\n", ((MINIDUMP_MEMORY_LIST *)stream)->NumberOfMemoryRanges ? "yes" : "no");
    else
        printf("  memory list missing\n");
    UnmapViewOfFile(view);
    CloseHandle(map);
    CloseHandle(file);
    DeleteFileW(path);
}

int main(void)
{
    WCHAR self[MAX_PATH], *slash, buf[512];
    HANDLE hp = GetCurrentProcess();
    HMODULE k32 = GetModuleHandleW(L"kernel32.dll"), nt = GetModuleHandleW(L"ntdll.dll");
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH);
    unsigned seen[sizeof(known) / sizeof(known[0])] = {0}, i;
    char und[256];

    lstrcpyW(probe_name, wcsrchr(self, L'\\') + 1);
    /* dbghelp_c.exe -> its sibling dbghelp_c.dll (the C oracle); anything else -> the system
     * dbghelp (what ships). */
    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        slash = wcsrchr(self, L'\\');
        lstrcpyW(slash + 1, L"dbghelp_c.dll");
        dll = LoadLibraryW(self);
        lstrcpyW(dll_name, L"dbghelp_c.dll");
    }
    else
    {
        dll = LoadLibraryW(L"dbghelp.dll");
        lstrcpyW(dll_name, L"dbghelp.dll");
    }
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    BIND(SymSetOptions); BIND(SymGetOptions); BIND(SymInitializeW); BIND(SymCleanup);
    BIND(SymLoadModuleExW); BIND(SymUnloadModule64); BIND(SymGetModuleInfoW64);
    BIND(SymEnumSymbolsW); BIND(SymFromNameW); BIND(SymFromAddrW); BIND(SymGetModuleBase64);
    BIND(SymFunctionTableAccess64); BIND(StackWalk64); BIND(SymGetLineFromAddrW64);
    BIND(SymSetSearchPathW); BIND(SymGetSearchPathW); BIND(SymEnumerateModulesW64);
    BIND(UnDecorateSymbolName); BIND(MiniDumpWriteDump); BIND(MiniDumpReadDumpStream);

    printf("options default %08lx\n", pSymGetOptions());
    printf("options set %08lx\n", pSymSetOptions(SYMOPT_UNDNAME | SYMOPT_LOAD_LINES));

    /* Not invading: modules come only from SymLoadModuleEx. */
    printf("init %d\n", pSymInitializeW(hp, NULL, FALSE));
    printf("init again %d\n", pSymInitializeW(hp, NULL, FALSE));
    printf("searchpath set %d", pSymSetSearchPathW(hp, L"C:\\mrdh-a;C:\\mrdh-b"));
    printf(" get %d", pSymGetSearchPathW(hp, buf, 512));
    printf(" = %s\n", narrow(buf));

    module_report(hp, L"kernel32.dll", k32);
    module_report(hp, L"ntdll.dll", nt);
    module_report(hp, probe_name, GetModuleHandleW(NULL));
    module_report(hp, L"msvcrt.dll", GetModuleHandleW(L"msvcrt.dll"));

    round_trip(hp, L"kernel32!GetProcAddress", k32, "GetProcAddress");
    round_trip(hp, L"kernel32!CreateFileW", k32, "CreateFileW");
    round_trip(hp, L"kernel32!HeapAlloc", k32, "HeapAlloc");      /* forwarded to ntdll */
    round_trip(hp, L"ntdll!RtlAllocateHeap", nt, "RtlAllocateHeap");
    round_trip(hp, L"ntdll!NtClose", nt, "NtClose");
    round_trip(hp, L"kernel32!NoSuchExportMrdh", k32, "NoSuchExportMrdh");

    wipe();
    walk_a(0);

    printf("unload kernel32 %d\n", pSymUnloadModule64(hp, (DWORD64)(ULONG_PTR)k32));
    printf("unload again %d\n", pSymUnloadModule64(hp, (DWORD64)(ULONG_PTR)k32));
    printf("cleanup %d\n", pSymCleanup(hp));
    printf("cleanup again %d\n", pSymCleanup(hp));

    /* Invading: the live-target path reads the PEB and the loader's module list. */
    printf("init invade %d\n", pSymInitializeW(hp, NULL, TRUE));
    printf("enum modules %d", pSymEnumerateModulesW64(hp, mod_cb, seen));
    for (i = 0; i < sizeof(known) / sizeof(known[0]); i++) printf(" %s=%u", known[i], seen[i]);
    printf("\n");
    round_trip(hp, L"kernel32!GetProcAddress", k32, "GetProcAddress");
    printf("cleanup %d\n", pSymCleanup(hp));

    und[0] = 0;
    printf("undecorate %lu", pUnDecorateSymbolName("?foo@@YAHH@Z", und, sizeof(und), UNDNAME_COMPLETE));
    printf(" = %s\n", und);
    und[0] = 0;
    printf("undecorate name-only %lu", pUnDecorateSymbolName("?bar@Baz@@QAEXXZ", und, sizeof(und), UNDNAME_NAME_ONLY));
    printf(" = %s\n", und);

    minidump();
    printf("probe done\n");
    return 0;
}
