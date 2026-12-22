/* vashim -- the user-mode DLLs whose C `...` entry points moved from a generated C
 * trampoline (rust_varargs_shim.c) to varargs-rust va_entry! thunks, called the way a C
 * program calls them, each checked against a known value.
 *
 * The thunk itself is proven once by tools/payloads/vaentry (all arches, every register/stack
 * boundary). What this proves per module is the generated wiring: the entry exists under its
 * C name, fixed argument i is the slot the `_v` twin receives, the `va_list` starts after the
 * last fixed argument, and the return value comes back. Entries a program cannot reach
 * (wined3d's shader text builders, msxml3's schema callbacks, dwrite's FreeType messages,
 * msi_build_directory_name, devmgr's resource formatters) or that open UI (ShellMessageBox*,
 * OleUIPromptUser*, AVISave*) are exercised by their callers, not here. explorer.exe exports
 * nothing, so its FormatMenuString is checked through the Start menu it writes.
 */
#define COBJMACROS
#include <windows.h>
#include <commctrl.h>
#include <oaidl.h>
#include <dbgeng.h>
#include <msiquery.h>
#include <stdio.h>
#include <string.h>
#include <wchar.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[VASHIM] " __VA_ARGS__)

static int g_fail, g_checks;
static void check(const char *what, int ok)
{
    g_checks++;
    if (!ok) {
        g_fail++;
        SAY("%s FAIL\n", what);
    }
}

typedef int(__cdecl *wnsprintfA_t)(char *, int, const char *, ...);
typedef int(__cdecl *wnsprintfW_t)(wchar_t *, int, const wchar_t *, ...);
typedef HRESULT(__cdecl *SHPackDispParams_t)(DISPPARAMS *, VARIANTARG *, UINT, ...);
typedef HRESULT(__cdecl *CPContainerInvoke_t)(IUnknown *, REFIID, DISPID, VARIANTARG *, DWORD, ...);
typedef int(__cdecl *ber_printf_t)(void *, char *, ...);
typedef int(__cdecl *ber_scanf_t)(void *, char *, ...);
typedef HRESULT(WINAPI *DebugCreate_t)(REFIID, void **);
/* dbgeng.h declares it; no import library defines it. */
static const IID IID_IDebugControl4_ = {0x94e60ce9, 0x9b41, 0x4b19, {0x9f, 0xc0, 0x6d, 0x9e, 0xb3, 0x52, 0x72, 0xb3}};

static void shlwapi(void)
{
    HMODULE h = LoadLibraryA("shlwapi.dll");
    wnsprintfA_t pA = (wnsprintfA_t)(void *)GetProcAddress(h, "wnsprintfA");
    wnsprintfW_t pW = (wnsprintfW_t)(void *)GetProcAddress(h, "wnsprintfW");
    SHPackDispParams_t pack = (SHPackDispParams_t)(void *)GetProcAddress(h, (LPCSTR)282);
    CPContainerInvoke_t cpi = (CPContainerInvoke_t)(void *)GetProcAddress(h, (LPCSTR)286);
    char a[64];
    wchar_t w[64];
    DISPPARAMS dp;
    VARIANTARG args[3];
    BSTR b = (BSTR)L"bstr";
    check("shlwapi exports", pA && pW && pack && cpi);
    if (!(pA && pW && pack && cpi))
        return;
    /* 3 fixed: on amd64 the first variadic shares the register spill with them. */
    check("wnsprintfA", pA(a, 64, "%d|%s|%x|%c|%u", -5, "ab", 0xbeef, 'Z', 7u) == 14
                            && !strcmp(a, "-5|ab|beef|Z|7"));
    check("wnsprintfW", pW(w, 64, L"%d|%s|%x", 42, L"wide", 0x10) == 10 && !wcscmp(w, L"42|wide|10"));
    /* (VARTYPE, value) pairs, packed from the LAST argument down. */
    memset(args, 0xcc, sizeof(args));
    check("SHPackDispParams rc",
          pack(&dp, args, 3, VT_I4, 42L, VT_BSTR, b, VT_BOOL, (int)VARIANT_TRUE) == S_OK);
    check("SHPackDispParams packing",
          dp.cArgs == 3 && dp.rgvarg == args && V_VT(&args[2]) == VT_I4 && V_I4(&args[2]) == 42
              && V_VT(&args[1]) == VT_BSTR && V_BSTR(&args[1]) == b && V_VT(&args[0]) == VT_BOOL
              && V_BOOL(&args[0]) == VARIANT_TRUE);
    /* 5 fixed (two of them on the stack on amd64): a NULL container returns before any pull. */
    check("IUnknown_CPContainerInvokeParam",
          cpi(NULL, &IID_IDispatch, 1, args, 1, VT_I4, 1L) == E_NOINTERFACE);
}

static void wldap32(void)
{
    HMODULE h = LoadLibraryA("wldap32.dll");
    ber_printf_t pp = (ber_printf_t)(void *)GetProcAddress(h, "ber_printf");
    ber_scanf_t ps = (ber_scanf_t)(void *)GetProcAddress(h, "ber_scanf");
    int i = 0;
    char *s = NULL;
    check("wldap32 exports", pp && ps);
    if (!(pp && ps))
        return;
    /* Built without an LDAP library, both answer LBER_ERROR -- the value only the twin knows. */
    check("ber_printf", pp(NULL, "{is}", 7, "hi") == -1);
    check("ber_scanf", ps(NULL, "{ia}", &i, &s) == -1 && i == 0 && s == NULL);
}

static void dbgeng(void)
{
    HMODULE h = LoadLibraryA("dbgeng.dll");
    DebugCreate_t create = h ? (DebugCreate_t)(void *)GetProcAddress(h, "DebugCreate") : NULL;
    IDebugControl4 *c = NULL;
    check("dbgeng DebugCreate", create && create(&IID_IDebugControl4_, (void **)&c) == S_OK && c);
    if (!c)
        return;
    /* The six `...` methods are stubs: E_NOTIMPL is the twin's answer, through the vtable. */
    check("Output", c->lpVtbl->Output(c, 1, "%d\n", 1) == E_NOTIMPL);
    check("OutputWide", c->lpVtbl->OutputWide(c, 1, L"%d\n", 1) == E_NOTIMPL);
    check("ControlledOutput", c->lpVtbl->ControlledOutput(c, 0, 1, "%s\n", "x") == E_NOTIMPL);
    check("ControlledOutputWide",
          c->lpVtbl->ControlledOutputWide(c, 0, 1, L"%s\n", L"x") == E_NOTIMPL);
    check("OutputPrompt", c->lpVtbl->OutputPrompt(c, 0, "%d", 2) == E_NOTIMPL);
    check("OutputPromptWide", c->lpVtbl->OutputPromptWide(c, 0, L"%d", 2) == E_NOTIMPL);
    c->lpVtbl->Release(c);
}

static void msi(void)
{
    /* MsiDatabaseGetPrimaryKeys runs MSI_OpenQuery(db, &q, "... WHERE `Table` = '%s'", table):
     * the one variadic carries the table name into the SQL. */
    /* x86 boots have %TEMP% on the read-only live CD; their scratch FAT disk carries an
     * empty \TEMP (tests/qemu/vm.py make_temp_disk). arm64's ramdisk %TEMP% is fastfat. */
    static const wchar_t *const scratch[] = {L"C:\\TEMP\\", L"D:\\TEMP\\", L"E:\\TEMP\\"};
    wchar_t path[MAX_PATH], dir[MAX_PATH] = L"", name[32];
    DWORD n = 32;
    MSIHANDLE db = 0, view = 0, rec = 0;
    for (int k = 0; k < 3 && !dir[0]; k++)
        if (GetFileAttributesW(scratch[k]) != INVALID_FILE_ATTRIBUTES)
            lstrcpyW(dir, scratch[k]);
    if (dir[0]) {
        /* A transacted docfile (every msi database) also creates an unnamed scratch docfile,
         * which ole32 puts in GetTempPath(): point TMP/TEMP at the writable disk too, or
         * StgCreateDocfile fails with STG_E_INSUFFICIENTMEMORY (storage32.c's choice for a
         * failed GetTempFileName) before msi starts. */
        SetEnvironmentVariableW(L"TMP", dir);
        SetEnvironmentVariableW(L"TEMP", dir);
    } else
        GetTempPathW(MAX_PATH, dir);
    wsprintfW(path, L"%svashim-%lu.msi", dir, GetCurrentProcessId());
    DeleteFileW(path);
    {
        UINT rc = MsiOpenDatabaseW(path, (LPCWSTR)MSIDBOPEN_CREATE, &db);
        if (rc != ERROR_SUCCESS) {
            /* MsiOpenDatabase is not a `...` call: say whether ole32 could create the docfile,
             * so a failure below names the layer it came from. */
            IStorage *stg = NULL;
            HRESULT hr = StgCreateDocfile(path, STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE
                                                    | STGM_TRANSACTED, 0, &stg);
            if (stg)
                IStorage_Release(stg);
            DeleteFileW(path);
            if (FAILED(hr))
                SAY("msi: StgCreateDocfile(%ls) = %#lx, so MsiOpenDatabase = %u\n", path, hr, rc);
        }
        check("MsiOpenDatabase", rc == ERROR_SUCCESS);
    }
    if (!db)
        return;
    check("CREATE TABLE",
          MsiDatabaseOpenViewW(db, L"CREATE TABLE `T` (`Key` CHAR(8) NOT NULL PRIMARY KEY `Key`)",
                               &view) == ERROR_SUCCESS
              && MsiViewExecute(view, 0) == ERROR_SUCCESS);
    MsiCloseHandle(view);
    check("MsiDatabaseGetPrimaryKeys",
          MsiDatabaseGetPrimaryKeysW(db, L"T", &rec) == ERROR_SUCCESS
              && MsiRecordGetFieldCount(rec) == 1
              && MsiRecordGetStringW(rec, 1, name, &n) == ERROR_SUCCESS && !wcscmp(name, L"Key"));
    MsiCloseHandle(rec);
    MsiCloseHandle(db);
    DeleteFileW(path);
}

/* explorer's FormatMenuString(menu, id, flags, ...) puts the user's name into the Start menu's
 * "Log Off %s...". The live CD's StartMenuLogoff policy (1) removes the item, and explorer builds
 * the menu once: force the item on (2), have explorer rebuild the menu as the taskbar's property
 * page does, open it, and read the item back from the menu band's toolbar. */
#define TWM_OPENSTARTMENU (WM_USER + 260) /* explorer's traywnd */
#define IDM_LOGOFF 402                    /* base/shell/explorer/resource.h */
struct logoff
{
    DWORD pid;
    HANDLE process;
    wchar_t *remote;
    wchar_t text[128];
    int toolbars; /* seen in explorer, so an empty text says whether there was a menu to read */
};

static BOOL CALLBACK logoff_child(HWND wnd, LPARAM lp)
{
    struct logoff *l = (struct logoff *)lp;
    wchar_t cls[32];
    DWORD_PTR len = 0;
    if (!GetClassNameW(wnd, cls, 32) || wcscmp(cls, TOOLBARCLASSNAMEW))
        return TRUE;
    l->toolbars++;
    /* The length first: a toolbar without the item answers -1. */
    if (!SendMessageTimeoutW(wnd, TB_GETBUTTONTEXTW, IDM_LOGOFF, 0, SMTO_ABORTIFHUNG, 5000, &len)
        || (int)len <= 0 || (int)len > 127)
        return TRUE;
    if (SendMessageTimeoutW(wnd, TB_GETBUTTONTEXTW, IDM_LOGOFF, (LPARAM)l->remote,
                            SMTO_ABORTIFHUNG, 5000, &len))
        ReadProcessMemory(l->process, l->remote, l->text, sizeof(l->text) - sizeof(wchar_t), NULL);
    return !l->text[0];
}

static BOOL CALLBACK logoff_top(HWND wnd, LPARAM lp)
{
    struct logoff *l = (struct logoff *)lp;
    DWORD pid = 0;
    GetWindowThreadProcessId(wnd, &pid);
    if (pid == l->pid)
        EnumChildWindows(wnd, logoff_child, lp);
    return !l->text[0];
}

static void explorer(void)
{
    static const wchar_t key[] = L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer";
    static const wchar_t policy[] =
        L"Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer";
    BOOL(WINAPI * SettingsChanged)(const void *, const wchar_t *) =
        (void *)GetProcAddress(LoadLibraryW(L"shell32"), MAKEINTRESOURCEA(244));
    struct logoff l = {0};
    wchar_t user[64] = L"", want[128];
    DWORD force = 2, old = 0, oldsize = sizeof(old), had, size = sizeof(user) - sizeof(wchar_t), n = 64;
    DWORD_PTR done;
    HWND tray = NULL;
    HKEY k;
    for (int i = 0; i < 60 && !(tray = FindWindowW(L"Shell_TrayWnd", NULL)); i++)
        Sleep(1000);
    check("Shell_TrayWnd", tray != NULL);
    if (!tray)
        return;
    /* The name as explorer's GetCurrentLoggedOnUserName finds it. */
    if (RegOpenKeyExW(HKEY_CURRENT_USER, key, 0, KEY_READ, &k) == ERROR_SUCCESS) {
        RegQueryValueExW(k, L"Logon User Name", NULL, NULL, (BYTE *)user, &size);
        RegCloseKey(k);
    }
    if (!user[0])
        GetUserNameW(user, &n);
    wsprintfW(want, L"&Log Off %s...", user);
    RegCreateKeyExW(HKEY_CURRENT_USER, policy, 0, NULL, 0, KEY_READ | KEY_WRITE, NULL, &k, NULL);
    had = !RegQueryValueExW(k, L"StartMenuLogoff", NULL, NULL, (BYTE *)&old, &oldsize);
    RegSetValueExW(k, L"StartMenuLogoff", 0, REG_DWORD, (BYTE *)&force, sizeof(force));
    if (SettingsChanged)
        SettingsChanged(NULL, L"Policy");
    SendMessageTimeoutW(tray, WM_SETTINGCHANGE, 0, (LPARAM)L"TraySettings", SMTO_ABORTIFHUNG,
                        30000, &done);
    GetWindowThreadProcessId(tray, &l.pid);
    l.process = OpenProcess(PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE, FALSE, l.pid);
    l.remote = VirtualAllocEx(l.process, NULL, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (l.remote) {
        PostMessageW(tray, TWM_OPENSTARTMENU, 0, 0);
        for (int i = 0; i < 30 && !l.text[0]; i++) {
            Sleep(1000);
            EnumWindows(logoff_top, (LPARAM)&l);
        }
        VirtualFreeEx(l.process, l.remote, 0, MEM_RELEASE);
    }
    SAY("explorer: the item reads '%ls', want '%ls' (policy was %lu, toolbars seen %d)\n", l.text,
        want, had ? old : ~0ul, l.toolbars);
    check("FormatMenuString", user[0] && !wcscmp(l.text, want));
    CloseHandle(l.process);
    if (had)
        RegSetValueExW(k, L"StartMenuLogoff", 0, REG_DWORD, (BYTE *)&old, sizeof(old));
    else
        RegDeleteValueW(k, L"StartMenuLogoff");
    if (SettingsChanged)
        SettingsChanged(NULL, L"Policy");
    RegCloseKey(k);
}

/* explorer waits for a Startup program before it enters its message loop, so the tray cannot
 * open the menu while this process runs: do the work in a second copy, and exit. */
static int relaunched(int argc)
{
    wchar_t self[MAX_PATH], cmd[MAX_PATH + 16];
    STARTUPINFOW si = {.cb = sizeof(si)};
    PROCESS_INFORMATION pi;
    if (argc > 1)
        return 0;
    GetModuleFileNameW(NULL, self, MAX_PATH);
    wsprintfW(cmd, L"\"%s\" run", self);
    if (!CreateProcessW(self, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        SAY("CreateProcess = %lu\n", GetLastError());
        check("relaunch", 0);
        return 0;
    }
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return 1;
}

int main(int argc, char **argv)
{
    (void)argv;
    if (relaunched(argc))
        return 0;
    SAY("start\n");
    CoInitialize(NULL);
    shlwapi();
    wldap32();
    dbgeng();
    msi();
    explorer();
    SAY("done %s (%d/%d)\n", g_fail ? "FAIL" : "PASS", g_checks - g_fail, g_checks);
    return g_fail != 0;
}
