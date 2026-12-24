/* modrun probe: the COM references shell32 keeps on objects that are not its own.
 *
 * `menu`: SHCreateDefaultContextMenu loads a shell extension that lives in this program (a class
 * object registered in-process, named under a scratch key), so the probe sees each AddRef and
 * Release. CDefaultContextMenu.cpp stores the extension in a CComPtr: it holds a reference until
 * the menu goes away, and gives back every one it took, also when Initialize fails.
 * `browse`: SHBrowseForFolder gives each tree item a CComPtr to its parent folder. The desktop
 * folder is one object per process, so its count must be what it was once the dialog has closed.
 *
 * `autocomplete`: SHAutoComplete's worker takes a copy of the suggestion list at each key
 * (CAutoComplete.cpp's DoThreadWork); the copy is deleted while the original stays in use.
 *
 * With no argument the probe turns page heap on for its own name and starts itself again, so a
 * use of a freed block faults at the use. */
#define COBJMACROS
#include <windows.h>
#include <stdio.h>
#include <shlobj.h>
#include <shlwapi.h>
#include <winternl.h>

static const GUID CLSID_Ext = {0x7c0f7f1a,0x2b8e,0x4f5e,{0x9d,0x11,0x52,0x65,0x66,0x73,0x00,0x01}};
static LONG refs, low;              /* the extension's count, and the lowest it had when called */
static BOOL fail_init;

static ULONG add(void) { return InterlockedIncrement(&refs); }
static ULONG rel(void) { return InterlockedDecrement(&refs); }
static void called(void) { if (refs < low) low = refs; }

static HRESULT ext_qi(REFIID iid, void **out);

static HRESULT STDMETHODCALLTYPE cm_qi(IContextMenu *t, REFIID i, void **o) { return ext_qi(i, o); }
static ULONG STDMETHODCALLTYPE cm_add(IContextMenu *t) { return add(); }
static ULONG STDMETHODCALLTYPE cm_rel(IContextMenu *t) { return rel(); }
static HRESULT STDMETHODCALLTYPE cm_query(IContextMenu *t, HMENU m, UINT at, UINT first, UINT last, UINT f)
{
    called();
    InsertMenuW(m, at, MF_BYPOSITION | MF_STRING, first, L"shellrefs");
    return MAKE_HRESULT(SEVERITY_SUCCESS, 0, 1);
}
static HRESULT STDMETHODCALLTYPE cm_invoke(IContextMenu *t, CMINVOKECOMMANDINFO *i) { called(); return S_OK; }
static HRESULT STDMETHODCALLTYPE cm_string(IContextMenu *t, UINT_PTR id, UINT u, UINT *r, LPSTR s, UINT n)
{
    called();
    return E_NOTIMPL;
}
static IContextMenuVtbl cm_vtbl = { cm_qi, cm_add, cm_rel, cm_query, cm_invoke, cm_string };
static IContextMenu ext_cm = { &cm_vtbl };

static HRESULT STDMETHODCALLTYPE in_qi(IShellExtInit *t, REFIID i, void **o) { return ext_qi(i, o); }
static ULONG STDMETHODCALLTYPE in_add(IShellExtInit *t) { return add(); }
static ULONG STDMETHODCALLTYPE in_rel(IShellExtInit *t) { return rel(); }
static HRESULT STDMETHODCALLTYPE in_init(IShellExtInit *t, PCIDLIST_ABSOLUTE p, IDataObject *d, HKEY k)
{
    called();
    return fail_init ? E_FAIL : S_OK;
}
static IShellExtInitVtbl in_vtbl = { in_qi, in_add, in_rel, in_init };
static IShellExtInit ext_in = { &in_vtbl };

static HRESULT ext_qi(REFIID iid, void **out)
{
    *out = NULL;
    if (IsEqualGUID(iid, &IID_IUnknown) || IsEqualGUID(iid, &IID_IContextMenu)) *out = &ext_cm;
    else if (IsEqualGUID(iid, &IID_IShellExtInit)) *out = &ext_in;
    else return E_NOINTERFACE;
    add();
    return S_OK;
}

static HRESULT STDMETHODCALLTYPE cf_qi(IClassFactory *t, REFIID iid, void **out)
{
    *out = NULL;
    if (!IsEqualGUID(iid, &IID_IUnknown) && !IsEqualGUID(iid, &IID_IClassFactory)) return E_NOINTERFACE;
    *out = t;
    return S_OK;
}
static ULONG STDMETHODCALLTYPE cf_ref(IClassFactory *t) { return 2; }
static HRESULT STDMETHODCALLTYPE cf_create(IClassFactory *t, IUnknown *o, REFIID iid, void **out) { return ext_qi(iid, out); }
static HRESULT STDMETHODCALLTYPE cf_lock(IClassFactory *t, BOOL l) { return S_OK; }
static IClassFactoryVtbl cf_vtbl = { cf_qi, cf_ref, cf_ref, cf_create, cf_lock };
static IClassFactory factory = { &cf_vtbl };

/* CDefaultContextMenu refuses to work without a callback; this one leaves everything to it. */
static HRESULT STDMETHODCALLTYPE cb_qi(IContextMenuCB *t, REFIID iid, void **out)
{
    *out = NULL;
    if (!IsEqualGUID(iid, &IID_IUnknown) && !IsEqualGUID(iid, &IID_IContextMenuCB)) return E_NOINTERFACE;
    *out = t;
    return S_OK;
}
static ULONG STDMETHODCALLTYPE cb_ref(IContextMenuCB *t) { return 2; }
static HRESULT STDMETHODCALLTYPE cb_call(IContextMenuCB *t, IShellFolder *f, HWND h, IDataObject *d, UINT m, WPARAM w, LPARAM l) { return E_NOTIMPL; }
static IContextMenuCBVtbl cb_vtbl = { cb_qi, cb_ref, cb_ref, cb_call };
static IContextMenuCB callback = { &cb_vtbl };

static void menu_case(const char *tag, IShellFolder *desk, HKEY key, BOOL fail)
{
    DEFCONTEXTMENU d;
    IContextMenu *cm = NULL;
    CMINVOKECOMMANDINFO ici;
    HMENU m = CreatePopupMenu();
    HRESULT hr;
    int items, i;

    fail_init = fail;
    refs = 0;
    low = 1000;
    ZeroMemory(&d, sizeof(d));
    d.psf = desk;
    d.pcmcb = &callback;
    d.cKeys = 1;
    d.aKeys = &key;
    hr = SHCreateDefaultContextMenu(&d, &IID_IContextMenu, (void **)&cm);
    printf("%s create hr=%08lx\n", tag, (unsigned long)hr);
    if (FAILED(hr)) return;
    /* Asked twice, as a double-click after a right-click does. */
    for (i = 0; i < 2; i++) {
        while (GetMenuItemCount(m) > 0) DeleteMenu(m, 0, MF_BYPOSITION);
        hr = IContextMenu_QueryContextMenu(cm, m, 0, 1, 0x7fff, CMF_NORMAL);
        items = GetMenuItemCount(m);
        printf("%s query ok %d items %d held %ld\n", tag, SUCCEEDED(hr), items, refs);
    }
    if (!fail) {
        ZeroMemory(&ici, sizeof(ici));
        ici.cbSize = sizeof(ici);
        ici.lpVerb = MAKEINTRESOURCEA(0);
        ici.nShow = SW_SHOWNORMAL;
        hr = IContextMenu_InvokeCommand(cm, &ici);
        printf("%s invoke hr=%08lx\n", tag, (unsigned long)hr);
    }
    IContextMenu_Release(cm);
    printf("%s lowest when called %ld left %ld\n", tag, low, refs);
    DestroyMenu(m);
}

static void menu(IShellFolder *desk)
{
    static const WCHAR path[] = L"Software\\shellrefs";
    WCHAR clsid[64], sub[160], cls[160];
    HKEY key, h;
    DWORD cookie;
    HRESULT hr = CoRegisterClassObject(&CLSID_Ext, (IUnknown *)&factory, CLSCTX_INPROC_SERVER,
                                       REGCLS_MULTIPLEUSE, &cookie);
    printf("menu register hr=%08lx\n", (unsigned long)hr);
    StringFromGUID2(&CLSID_Ext, clsid, 64);
    _snwprintf(sub, 160, L"%s\\shellex\\ContextMenuHandlers\\%s", path, clsid);
    if (RegCreateKeyExW(HKEY_CURRENT_USER, sub, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &h, NULL)) { printf("no key\n"); return; }
    RegCloseKey(h);
    RegOpenKeyExW(HKEY_CURRENT_USER, path, 0, KEY_ALL_ACCESS, &key);
    /* SHCoCreateInstance wants this key to exist before it asks OLE, which has the class object. */
    _snwprintf(cls, 160, L"CLSID\\%s\\InprocServer32", clsid);
    if (RegCreateKeyExW(HKEY_CLASSES_ROOT, cls, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &h, NULL)) { printf("no class key\n"); return; }
    RegCloseKey(h);
    menu_case("menu", desk, key, FALSE);
    menu_case("menu failed init", desk, key, TRUE);
    RegCloseKey(key);
    SHDeleteKeyW(HKEY_CURRENT_USER, path);
    _snwprintf(cls, 160, L"CLSID\\%s", clsid);
    SHDeleteKeyW(HKEY_CLASSES_ROOT, cls);
    CoRevokeClassObject(cookie);
}

/* The system's own extensions, on a file that exists everywhere. */
static void file_menu(void)
{
    WCHAR file[MAX_PATH];
    PIDLIST_ABSOLUTE pidl = NULL;
    PCUITEMID_CHILD child;
    IShellFolder *folder = NULL;
    IContextMenu *cm = NULL;
    HRESULT hr;
    int i;

    GetSystemDirectoryW(file, MAX_PATH);
    lstrcatW(file, L"\\cmd.exe");
    hr = SHParseDisplayName(file, NULL, &pidl, 0, NULL);
    if (SUCCEEDED(hr)) hr = SHBindToParent(pidl, &IID_IShellFolder, (void **)&folder, &child);
    if (SUCCEEDED(hr)) hr = IShellFolder_GetUIObjectOf(folder, NULL, 1, &child, &IID_IContextMenu, NULL, (void **)&cm);
    printf("file menu hr=%08lx\n", (unsigned long)hr);
    for (i = 0; cm && i < 2; i++) {
        HMENU m = CreatePopupMenu();
        hr = IContextMenu_QueryContextMenu(cm, m, 0, 1, 0x7fff, CMF_NORMAL);
        printf("file menu query ok %d filled %d\n", SUCCEEDED(hr), GetMenuItemCount(m) > 0);
        DestroyMenu(m);
    }
    if (cm) IContextMenu_Release(cm);
    if (folder) IShellFolder_Release(folder);
    ILFree(pidl);
}

static int CALLBACK browse_cb(HWND w, UINT msg, LPARAM l, LPARAM data)
{
    if (msg == BFFM_INITIALIZED) PostMessageW(w, WM_COMMAND, IDCANCEL, 0);
    return 0;
}

static ULONG count(IShellFolder *f) { IShellFolder_AddRef(f); return IShellFolder_Release(f); }

static void browse(IShellFolder *desk)
{
    BROWSEINFOW bi;
    ULONG before;
    int i;

    ZeroMemory(&bi, sizeof(bi));
    bi.lpszTitle = L"shellrefs";
    bi.ulFlags = BIF_RETURNONLYFSDIRS;
    bi.lpfn = browse_cb;
    ILFree(SHBrowseForFolderW(&bi));        /* caches made by the first one stay */
    before = count(desk);
    for (i = 0; i < 3; i++) ILFree(SHBrowseForFolderW(&bi));
    printf("browse 3 times: desktop folder references %+ld\n", (long)(count(desk) - before));
}

/* Types a path letter by letter, as the Run box gets it, with time for the worker in between. */
static void pump(DWORD ms)
{
    DWORD end = GetTickCount() + ms;
    MSG m;
    while ((LONG)(end - GetTickCount()) > 0) {
        while (PeekMessageW(&m, NULL, 0, 0, PM_REMOVE)) { TranslateMessage(&m); DispatchMessageW(&m); }
        MsgWaitForMultipleObjects(0, NULL, FALSE, 20, QS_ALLINPUT);
    }
}

static void autocomplete(void)
{
    WCHAR text[MAX_PATH], got[MAX_PATH];
    HWND w = CreateWindowExW(0, L"STATIC", L"shellrefs", WS_OVERLAPPEDWINDOW | WS_VISIBLE, 40, 40, 400, 120, NULL, NULL, NULL, NULL);
    HWND e = CreateWindowExW(0, L"EDIT", L"", WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL, 4, 4, 380, 24, w, NULL, NULL, NULL);
    HRESULT hr = SHAutoComplete(e, SHACF_FILESYSTEM | SHACF_URLALL | SHACF_AUTOSUGGEST_FORCE_ON);
    int round, i;

    printf("autocomplete hr=%08lx\n", (unsigned long)hr);
    GetSystemWindowsDirectoryW(text, MAX_PATH);
    lstrcatW(text, L"\\system32");
    SetFocus(e);
    for (round = 0; round < 3; round++) {
        SetWindowTextW(e, L"");
        for (i = 0; text[i]; i++) { SendMessageW(e, WM_CHAR, text[i], 1); pump(120); }
        GetWindowTextW(e, got, MAX_PATH);
        printf("autocomplete round %d typed %d\n", round, !lstrcmpiW(got, text));
    }
    DestroyWindow(w);
    pump(500);
}

static int child(void)
{
    IShellFolder *desk = NULL;
    HRESULT hr;

    setvbuf(stdout, NULL, _IONBF, 0);
    OleInitialize(NULL);
    hr = SHGetDesktopFolder(&desk);
    printf("desktop hr=%08lx page heap %d\n", (unsigned long)hr,
           (*(ULONG *)((BYTE *)NtCurrentTeb()->ProcessEnvironmentBlock +
                       (sizeof(void *) == 8 ? 0xbc : 0x68)) & 0x02000000) != 0);
    if (FAILED(hr)) return 1;
    menu(desk);
    file_menu();
    browse(desk);
    autocomplete();
    IShellFolder_Release(desk);
    printf("probe done\n");
    return 0;
}

int main(int argc, char **argv)
{
    static const WCHAR ifeo[] = L"Software\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\shellrefs.exe";
    WCHAR exe[MAX_PATH], cmd[MAX_PATH + 16];
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    DWORD on = 0x02000000, code = 0;
    HKEY k;

    if (argc > 1) return child();
    if (RegCreateKeyExW(HKEY_LOCAL_MACHINE, ifeo, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &k, NULL)) { printf("no IFEO key\n"); return 1; }
    RegSetValueExW(k, L"GlobalFlag", 0, REG_DWORD, (BYTE *)&on, sizeof(on));
    RegCloseKey(k);
    GetModuleFileNameW(NULL, exe, MAX_PATH);
    _snwprintf(cmd, MAX_PATH + 16, L"\"%s\" run", exe);
    ZeroMemory(&si, sizeof(si));
    si.cb = sizeof(si);
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    si.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
    si.hStdError = GetStdHandle(STD_ERROR_HANDLE);
    if (!CreateProcessW(exe, cmd, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) { printf("start failed %lu\n", GetLastError()); return 1; }
    if (WaitForSingleObject(pi.hProcess, 150000) == WAIT_TIMEOUT) TerminateProcess(pi.hProcess, 0x102);
    GetExitCodeProcess(pi.hProcess, &code);
    RegDeleteKeyW(HKEY_LOCAL_MACHINE, ifeo);
    printf("exit %08lx\n", code);
    return code != 0;
}
