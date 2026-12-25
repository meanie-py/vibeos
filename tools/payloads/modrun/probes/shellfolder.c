/* modrun probe: shell32's Shell.Application Folder / FolderItem(s) (CFolder.cpp,
 * CFolderItems.cpp -> shell32-rust CFolder.rs / CFolderItem.rs / CFolderItems.rs).
 *
 * Upstream #9173 (c891aefdcff) and #9235 (a5f51269c88) implemented these methods in the C++
 * after the Rust was cut; the Rust had them E_NOTIMPL. No oracle (shell32 is the system's), so
 * the suite states what the C++ computes. Everything works in a scratch directory under
 * %TEMP% that the probe creates and removes, so no output depends on the image's contents. */
#define COBJMACROS
#include <windows.h>
#include <stdio.h>
#include <shlobj.h>
#include <shldisp.h>
#include <exdisp.h>

static IShellDispatch *shell;
static WCHAR root[MAX_PATH];

static HRESULT last_ns_hr;

static Folder *ns(const WCHAR *path)
{
    VARIANT v;
    Folder *f = NULL;
    V_VT(&v) = VT_BSTR;
    V_BSTR(&v) = SysAllocString(path);
    last_ns_hr = IShellDispatch_NameSpace(shell, v, &f);
    VariantClear(&v);
    return f;
}

static void title(const char *tag, Folder *f)
{
    BSTR t = NULL;
    HRESULT hr = Folder_get_Title(f, &t);
    printf("%s title hr=%08lx '%ls'\n", tag, (unsigned long)hr, t ? t : L"(null)");
    SysFreeString(t);
}

static BOOL exists(const WCHAR *rel, BOOL dir)
{
    WCHAR p[MAX_PATH];
    _snwprintf(p, MAX_PATH, L"%s\\%s", root, rel);
    DWORD a = GetFileAttributesW(p);
    return a != INVALID_FILE_ATTRIBUTES && (!dir || (a & FILE_ATTRIBUTE_DIRECTORY));
}

/* CDesktopFolder and CDrivesFolder are DECLARE_CENTRAL_INSTANCE_NOT_AGGREGATABLE: every
 * request in a process gets the same object (apitest CShellDesktop checks the Desktop). The
 * last line asks again after everything here was released: the instance has to outlive that. */
static void shared(const char *tag, REFCLSID clsid, IShellFolder *also)
{
    IShellFolder *a = NULL, *b = NULL;
    HRESULT ha = CoCreateInstance(clsid, NULL, CLSCTX_INPROC_SERVER, &IID_IShellFolder, (void **)&a);
    HRESULT hb = CoCreateInstance(clsid, NULL, CLSCTX_INPROC_SERVER, &IID_IShellFolder, (void **)&b);
    printf("%s create hr=%08lx %08lx same %d\n", tag, (unsigned long)ha, (unsigned long)hb, a && a == b);
    if (also)
        printf("%s SHGetDesktopFolder same %d\n", tag, a == also);
    if (a) IShellFolder_Release(a);
    if (b) IShellFolder_Release(b);
}

static void shared_folders(void)
{
    IShellFolder *desk = NULL;
    IEnumIDList *items = NULL;
    HRESULT hr = SHGetDesktopFolder(&desk);
    printf("SHGetDesktopFolder hr=%08lx\n", (unsigned long)hr);
    shared("desktop", &CLSID_ShellDesktop, desk);
    shared("computer", &CLSID_MyComputer, NULL);
    if (desk) IShellFolder_Release(desk);
    desk = NULL;
    hr = SHGetDesktopFolder(&desk);
    if (SUCCEEDED(hr)) {
        hr = IShellFolder_EnumObjects(desk, NULL, SHCONTF_FOLDERS, &items);
        if (items) IEnumIDList_Release(items);
        IShellFolder_Release(desk);
    }
    printf("desktop reused hr=%08lx\n", (unsigned long)hr);
}

int main(void)
{
    HRESULT hr;
    CoInitialize(NULL);
    shared_folders();
    hr = CoCreateInstance(&CLSID_Shell, NULL, CLSCTX_INPROC_SERVER, &IID_IShellDispatch,
                          (void **)&shell);
    printf("shell hr=%08lx\n", (unsigned long)hr);
    if (FAILED(hr))
        return 1;

    /* The live CD's TEMP and profile can be read-only (ERROR_ACCESS_DENIED), so take the
     * first candidate that accepts a directory, as probes/droptarget.c does. */
    WCHAR cands[4][MAX_PATH] = {{0}};
    GetTempPathW(MAX_PATH, cands[0]);
    lstrcpyW(cands[1], L"C:\\");
    SHGetSpecialFolderPathW(NULL, cands[2], CSIDL_DESKTOPDIRECTORY, FALSE);
    SHGetSpecialFolderPathW(NULL, cands[3], CSIDL_PERSONAL, FALSE);
    BOOL made = FALSE;
    for (int c = 0; c < 4 && !made; c++) {
        size_t n = lstrlenW(cands[c]);
        if (!n)
            continue;
        _snwprintf(root, MAX_PATH, L"%s%smrfolder", cands[c],
                   cands[c][n - 1] == L'\\' ? L"" : L"\\");
        made = CreateDirectoryW(root, NULL) || GetLastError() == ERROR_ALREADY_EXISTS;
    }
    printf("scratch made %d\n", made);
    /* Control: a directory every image has. Its title is the leaf name. */
    WCHAR sysroot[MAX_PATH];
    GetWindowsDirectoryW(sysroot, MAX_PATH);
    Folder *ctl = ns(sysroot);
    printf("namespace systemroot hr=%08lx ok %d\n", (unsigned long)last_ns_hr, ctl != NULL);
    if (ctl) Folder_Release(ctl);
    {
        WCHAR p[MAX_PATH];
        _snwprintf(p, MAX_PATH, L"%s\\a.txt", root);
        HANDLE h = CreateFileW(p, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        DWORD n;
        WriteFile(h, "hello", 5, &n, NULL);
        CloseHandle(h);
    }

    Folder *f = ns(root);
    printf("namespace hr=%08lx ok %d\n", (unsigned long)last_ns_hr, f != NULL);
    if (!f)
        printf("scratch '%ls'\n", root);
    if (!f)
        return 1;
    title("root", f);

    /* NewFolder: IStorage first, else the filesystem; an existing dir is S_OK too. */
    BSTR sub = SysAllocString(L"sub");
    VARIANT none;
    V_VT(&none) = VT_EMPTY;
    hr = Folder_NewFolder(f, sub, none);
    printf("newfolder hr=%08lx exists %d\n", (unsigned long)hr, exists(L"sub", TRUE));
    hr = Folder_NewFolder(f, sub, none);
    printf("newfolder again hr=%08lx\n", (unsigned long)hr);

    /* ParseName: the item's Folder is its real parent (this directory). */
    FolderItem *fi = NULL;
    hr = Folder_ParseName(f, sub, &fi);
    printf("parsename hr=%08lx item %d\n", (unsigned long)hr, fi != NULL);
    if (fi) {
        BSTR name = NULL;
        VARIANT_BOOL isdir = 0;
        FolderItem_get_Name(fi, &name);
        FolderItem_get_IsFolder(fi, &isdir);
        printf("item name '%ls' isfolder %d\n", name ? name : L"(null)", isdir == VARIANT_TRUE);
        SysFreeString(name);
        IDispatch *pd = NULL;
        hr = FolderItem_get_Parent(fi, &pd);
        Folder *pf = NULL;
        if (pd) IDispatch_QueryInterface(pd, &IID_Folder, (void **)&pf);
        printf("item parent hr=%08lx folder %d\n", (unsigned long)hr, pf != NULL);
        if (pf) { title("item parent", pf); Folder_Release(pf); }
        if (pd) IDispatch_Release(pd);
        FolderItem2 *fi2 = NULL;
        hr = FolderItem_QueryInterface(fi, &IID_FolderItem2, (void **)&fi2);
        printf("folderitem2 hr=%08lx\n", (unsigned long)hr);
        if (fi2) FolderItem2_Release(fi2);
        FolderItem_Release(fi);
    }

    /* GetDetailsOf column 0 is the name; ParseName of a missing name is S_FALSE. */
    FolderItem *fa = NULL;
    BSTR an = SysAllocString(L"a.txt");
    Folder_ParseName(f, an, &fa);
    if (fa) {
        VARIANT vi;
        V_VT(&vi) = VT_DISPATCH;
        V_DISPATCH(&vi) = (IDispatch *)fa;
        BSTR d = NULL;
        hr = Folder_GetDetailsOf(f, vi, 0, &d);
        printf("details col0 hr=%08lx '%ls'\n", (unsigned long)hr, d ? d : L"(null)");
        SysFreeString(d);
        VARIANT_BOOL isdir = 1;
        FolderItem_get_IsFolder(fa, &isdir);
        LONG size = -1;
        FolderItem_get_Size(fa, &size);
        printf("a.txt isfolder %d size %ld\n", isdir == VARIANT_TRUE, size);
    }
    BSTR nope = SysAllocString(L"nope.bin");
    FolderItem *fn = (FolderItem *)1;
    hr = Folder_ParseName(f, nope, &fn);
    printf("parsename missing hr=%08lx cleared %d\n", (unsigned long)hr, fn == NULL);

    /* Items: count, FolderItems3 reachable (the C++ COM map listed FolderItems 3x). */
    FolderItems *items = NULL;
    hr = Folder_Items(f, &items);
    LONG count = -1;
    if (items) FolderItems_get_Count(items, &count);
    printf("items hr=%08lx count %ld\n", (unsigned long)hr, count);
    if (items) {
        FolderItems3 *i3 = NULL;
        hr = FolderItems_QueryInterface(items, &IID_FolderItems3, (void **)&i3);
        printf("folderitems3 hr=%08lx\n", (unsigned long)hr);
        if (i3) FolderItems3_Release(i3);
        FolderItems_Release(items);
    }

    /* CopyHere: copy a.txt into sub, silently. */
    Folder *fs = NULL;
    {
        WCHAR p[MAX_PATH];
        _snwprintf(p, MAX_PATH, L"%s\\sub", root);
        fs = ns(p);
    }
    if (fs && fa) {
        VARIANT vi, vo;
        V_VT(&vi) = VT_DISPATCH;
        V_DISPATCH(&vi) = (IDispatch *)fa;
        V_VT(&vo) = VT_I4;
        V_I4(&vo) = FOF_SILENT | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_NOCONFIRMMKDIR;
        /* A lone FolderItem is neither a path/ID (VariantToIdlist) nor a FolderItems
         * (VariantQueryInterface), so the C++'s GetUIObjectFromVariant keeps E_NOTIMPL. */
        hr = Folder_CopyHere(fs, vi, vo);
        printf("copyhere item hr=%08lx copied %d\n", (unsigned long)hr,
               exists(L"sub\\a.txt", FALSE));
        /* A path is what the C++ takes: copied, and the source stays. */
        WCHAR p[MAX_PATH];
        _snwprintf(p, MAX_PATH, L"%s\\a.txt", root);
        V_VT(&vi) = VT_BSTR;
        V_BSTR(&vi) = SysAllocString(p);
        hr = Folder_CopyHere(fs, vi, vo);
        printf("copyhere path hr=%08lx copied %d source-kept %d\n", (unsigned long)hr,
               exists(L"sub\\a.txt", FALSE), exists(L"a.txt", FALSE));
        VariantClear(&vi);
    }

    /* ParentFolder: the scratch dir's parent is %TEMP%; the desktop has none (S_FALSE). */
    Folder *parent = NULL;
    hr = Folder_get_ParentFolder(f, &parent);
    printf("parentfolder hr=%08lx folder %d\n", (unsigned long)hr, parent != NULL);
    if (parent) Folder_Release(parent);
    VARIANT vd;
    V_VT(&vd) = VT_I4;
    V_I4(&vd) = ssfDESKTOP;
    Folder *desk = NULL;
    IShellDispatch_NameSpace(shell, vd, &desk);
    if (desk) {
        Folder *dp = (Folder *)1;
        hr = Folder_get_ParentFolder(desk, &dp);
        printf("desktop parentfolder hr=%08lx cleared %d\n", (unsigned long)hr, dp == NULL);
        Folder_Release(desk);
    }

    if (fa) FolderItem_Release(fa);
    if (fs) Folder_Release(fs);
    Folder_Release(f);
    {
        WCHAR p[MAX_PATH];
        _snwprintf(p, MAX_PATH, L"%s\\sub\\a.txt", root); DeleteFileW(p);
        _snwprintf(p, MAX_PATH, L"%s\\a.txt", root); DeleteFileW(p);
        _snwprintf(p, MAX_PATH, L"%s\\sub", root); RemoveDirectoryW(p);
        RemoveDirectoryW(root);
    }
    IShellDispatch_Release(shell);
    CoUninitialize();
    printf("probe done\n");
    return 0;
}
