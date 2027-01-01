/* modrun probe: what goes into the Recycle Bin comes out again, whatever goes wrong on the way.
 *
 *   binloss.exe [shell32.dll]
 *
 * Works under C:\mrbin and empties the drive's bin: ONLY RUN THIS IN A THROWAWAY GUEST. The argument
 * names another shell32 to test. Each case runs in a child process. `lost` counts the files that are
 * neither where they were nor in the bin; it has to be 0 everywhere. */
#define COBJMACROS
#include <windows.h>
#include <winioctl.h>
#include <initguid.h>
#include <shellapi.h>
#include <shlobj.h>
#include <shlwapi.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BASE L"C:\\mrbin"
#define TREE BASE L"\\tree"
#define DEST BASE L"\\dest"
#define QUIET (FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_NOCONFIRMMKDIR)

static HMODULE shell;

/* The child gets this program's output, also where that isn't a console. */
static STARTUPINFOA with_output(void)
{
    STARTUPINFOA si = { sizeof(si) };
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    si.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
    si.hStdError = GetStdHandle(STD_ERROR_HANDLE);
    return si;
}

static BOOL exists(const wchar_t *path) { return GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES; }
/* A file that says its own name. */
static BOOL touch(const wchar_t *path)
{
    DWORD wrote;
    const wchar_t *name = wcsrchr(path, L'\\') + 1;
    HANDLE file = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (file == INVALID_HANDLE_VALUE)
        return FALSE;
    WriteFile(file, name, wcslen(name) * sizeof(wchar_t), &wrote, NULL);
    CloseHandle(file);
    return TRUE;
}
/* Whether the file is there and says its own name. */
static BOOL right(const wchar_t *path)
{
    wchar_t text[64] = { 0 };
    DWORD got = 0;
    HANDLE file = CreateFileW(path, GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    if (file == INVALID_HANDLE_VALUE)
        return FALSE;
    ReadFile(file, text, sizeof(text) - sizeof(wchar_t), &got, NULL);
    CloseHandle(file);
    return !wcscmp(text, wcsrchr(path, L'\\') + 1);
}
/* The drive whose bin the test uses. Where the disk is NTFS, and so perhaps somebody's Windows, that
 * is the test folder under a letter of its own: the bin is then in the test folder as well. */
static wchar_t bin[4] = L"C:\\";
static const wchar_t *on_bin_drive(const wchar_t *path)
{
    static wchar_t moved[MAX_PATH];
    if (bin[0] == L'C')
        return path;
    _snwprintf(moved, MAX_PATH, L"%lc:%ls", bin[0], path + wcslen(BASE));
    return moved;
}
static void choose_bin_drive(void)
{
    DWORD flags = 0;
    if (GetVolumeInformationW(L"C:\\", NULL, 0, NULL, NULL, &flags, NULL, 0) && (flags & FILE_SUPPORTS_REPARSE_POINTS)) {
        DefineDosDeviceW(0, L"Q:", BASE);
        bin[0] = L'Q';
    }
}
/* The files under a folder. */
static int count(const wchar_t *folder)
{
    wchar_t *path = malloc(2000 * sizeof(wchar_t));
    WIN32_FIND_DATAW found;
    HANDLE find;
    int files = 0;
    _snwprintf(path, 2000, L"%ls\\*", folder);
    find = FindFirstFileW(path, &found);
    if (find != INVALID_HANDLE_VALUE) {
        do {
            if (!wcscmp(found.cFileName, L".") || !wcscmp(found.cFileName, L".."))
                continue;
            _snwprintf(path, 2000, L"%ls\\%ls", folder, found.cFileName);
            if (!(found.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY))
                files++;
            else if (!(found.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT))
                files += count(path);
        } while (FindNextFileW(find, &found));
        FindClose(find);
    }
    free(path);
    return files;
}
/* The test's own clean-up: no shell32 in it. */
static void wipe(const wchar_t *folder)
{
    wchar_t *path = malloc(2000 * sizeof(wchar_t));
    WIN32_FIND_DATAW found;
    HANDLE find;
    {
        _snwprintf(path, 2000, L"%ls\\*", folder);
        find = FindFirstFileW(path, &found);
        if (find != INVALID_HANDLE_VALUE) {
            do {
                if (!wcscmp(found.cFileName, L".") || !wcscmp(found.cFileName, L".."))
                    continue;
                _snwprintf(path, 2000, L"%ls\\%ls", folder, found.cFileName);
                if (found.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)
                    wipe(path);
                else
                    DeleteFileW(path);
            } while (FindNextFileW(find, &found));
            FindClose(find);
        }
    }
    RemoveDirectoryW(folder);
    free(path);
}

static BOOL aborted;
static int operate(UINT what, const wchar_t *from, const wchar_t *to, FILEOP_FLAGS flags)
{
    static wchar_t from0[MAX_PATH + 2], to0[MAX_PATH + 2];
    int (WINAPI *op)(LPSHFILEOPSTRUCTW) = (void *)GetProcAddress(shell, "SHFileOperationW");
    SHFILEOPSTRUCTW s = { 0 };
    int result;
    memset(from0, 0, sizeof(from0));
    memset(to0, 0, sizeof(to0));
    wcscpy(from0, from);
    if (to)
        wcscpy(to0, to);
    s.wFunc = what;
    s.pFrom = from0;
    s.pTo = to ? to0 : NULL;
    s.fFlags = flags;
    result = op(&s);
    aborted = s.fAnyOperationsAborted;
    return result;
}


static int throw_away(const wchar_t *path) { return operate(FO_DELETE, on_bin_drive(path), NULL, QUIET | FOF_ALLOWUNDO); }
static void empty_bin(void)
{
    HRESULT (WINAPI *empty)(HWND, LPCWSTR, DWORD) = (void *)GetProcAddress(shell, "SHEmptyRecycleBinW");
    empty(NULL, bin, SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND);
}

/* The bin's items whose original folder is in the test folder. With `restore`, also puts them back. */
static int bin_items(BOOL restore, BOOL print)
{
    HRESULT (WINAPI *get_desktop)(IShellFolder **) = (void *)GetProcAddress(shell, "SHGetDesktopFolder");
    HRESULT (WINAPI *location)(HWND, int, PIDLIST_ABSOLUTE *) = (void *)GetProcAddress(shell, "SHGetSpecialFolderLocation");
    IShellFolder *desktop, *folder;
    IShellFolder2 *folder2;
    PIDLIST_ABSOLUTE pidl;
    IEnumIDList *list = NULL;
    PITEMID_CHILD items[256];
    ULONG got;
    int n = 0, i, found = 0;
    if (FAILED(get_desktop(&desktop)) || FAILED(location(NULL, CSIDL_BITBUCKET, &pidl))
        || FAILED(IShellFolder_BindToObject(desktop, pidl, NULL, &IID_IShellFolder, (void **)&folder))
        || FAILED(IShellFolder_QueryInterface(folder, &IID_IShellFolder2, (void **)&folder2))) {
        printf("no bin ");
        return -1;
    }
    if (IShellFolder_EnumObjects(folder, NULL, SHCONTF_FOLDERS | SHCONTF_NONFOLDERS | SHCONTF_INCLUDEHIDDEN, &list) == S_OK) {
        while (n < 256 && IEnumIDList_Next(list, 1, &items[n], &got) == S_OK && got)
            n++;
        IEnumIDList_Release(list);
    }
    for (i = 0; i < n; i++) {
        SHELLDETAILS details;
        wchar_t from[MAX_PATH] = { 0 }, name[MAX_PATH] = { 0 };
        if (SUCCEEDED(IShellFolder2_GetDetailsOf(folder2, items[i], 1, &details)))
            StrRetToBufW(&details.str, items[i], from, MAX_PATH);
        if (SUCCEEDED(IShellFolder2_GetDetailsOf(folder2, items[i], 0, &details)))
            StrRetToBufW(&details.str, items[i], name, MAX_PATH);
        if (_wcsnicmp(from, on_bin_drive(TREE), wcslen(on_bin_drive(TREE))))
            continue;
        found++;
        if (print) {
            wchar_t *dot = wcsrchr(name, L'.');
            if (dot)
                *dot = 0;
            printf("%ls ", name);
        }
        if (restore) {
            IContextMenu *menu;
            PCUITEMID_CHILD item = items[i];
            HRESULT hr = IShellFolder_GetUIObjectOf(folder, NULL, 1, &item, &IID_IContextMenu, NULL, (void **)&menu);
            if (SUCCEEDED(hr)) {
                CMINVOKECOMMANDINFO info = { sizeof(info) };
                HMENU popup = CreatePopupMenu();
                info.fMask = CMIC_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC;
                info.lpVerb = "undelete";
                info.nShow = SW_SHOWNORMAL;
                IContextMenu_QueryContextMenu(menu, popup, 0, 1, 0x7fff, CMF_NORMAL);
                hr = IContextMenu_InvokeCommand(menu, &info);
                DestroyMenu(popup);
                IContextMenu_Release(menu);
            }
            if (FAILED(hr))
                printf("restore=0x%lx ", hr);
        }
    }
    IShellFolder2_Release(folder2);
    IShellFolder_Release(folder);
    IShellFolder_Release(desktop);
    return found;
}

static void missing_folder(void)
{
    int result;
    CreateDirectoryW(TREE L"\\gone", NULL);
    CreateDirectoryW(TREE L"\\gone\\too", NULL);
    touch(TREE L"\\gone\\too\\a.txt");
    result = throw_away(TREE L"\\gone\\too\\a.txt");
    RemoveDirectoryW(TREE L"\\gone\\too");
    RemoveDirectoryW(TREE L"\\gone");
    printf("result=%d inbin=%d ", result, bin_items(TRUE, FALSE));
    printf("back=%d left=%d", right(TREE L"\\gone\\too\\a.txt"), bin_items(FALSE, FALSE));
}

/* A file that is open can't be moved in. Nothing may be left of the attempt. */
static void busy_file(void)
{
    HANDLE file;
    int first, held, second;
    touch(TREE L"\\a.txt");
    touch(TREE L"\\held.txt");
    touch(TREE L"\\b.txt");
    first = throw_away(TREE L"\\a.txt");
    file = CreateFileW(TREE L"\\held.txt", GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    held = throw_away(TREE L"\\held.txt");
    CloseHandle(file);
    second = throw_away(TREE L"\\b.txt");
    printf("results=%d/%d/%d still=%d bin: ", first, held != 0, second, exists(TREE L"\\held.txt"));
    bin_items(TRUE, TRUE);
    printf("back=%d%d", right(TREE L"\\a.txt"), right(TREE L"\\b.txt"));
}

/* A folder goes into the bin whole or not at all, even with a file in it that is open. */
static void busy_folder(void)
{
    HANDLE file;
    int result, there;
    CreateDirectoryW(TREE L"\\sub", NULL);
    touch(TREE L"\\sub\\a.txt");
    touch(TREE L"\\sub\\held.txt");
    touch(TREE L"\\sub\\z.txt");
    file = CreateFileW(TREE L"\\sub\\held.txt", GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    result = throw_away(TREE L"\\sub");
    there = count(TREE);
    CloseHandle(file);
    printf("result=%d aborted=%d there=%d bin: ", result, aborted, there);
    bin_items(TRUE, TRUE);
    printf("after=%d", count(TREE));
}

/* Our INFO2 as older versions left it: an empty record, and one that gives a.txt's number to
 * another file. Windows' own bin has no INFO2. */
static BOOL find_info(wchar_t *path)
{
    static const wchar_t *const roots[] = { L"RECYCLED", L"RECYCLER" };
    int i;
    for (i = 0; i < 2; i++) {
        wchar_t pattern[MAX_PATH];
        WIN32_FIND_DATAW found;
        HANDLE find;
        _snwprintf(path, MAX_PATH, L"%ls%ls\\INFO2", bin, roots[i]);
        if (exists(path))
            return TRUE;
        _snwprintf(pattern, MAX_PATH, L"%ls%ls\\S-*", bin, roots[i]);
        find = FindFirstFileW(pattern, &found);
        if (find == INVALID_HANDLE_VALUE)
            continue;
        FindClose(find);
        _snwprintf(path, MAX_PATH, L"%ls%ls\\%ls\\INFO2", bin, roots[i], found.cFileName);
        if (exists(path))
            return TRUE;
    }
    return FALSE;
}
static void old_gaps(void)
{
    static const wchar_t *const names[] = { TREE L"\\a.txt", TREE L"\\b.txt", TREE L"\\c.txt" };
    struct { char ansi[260]; DWORD number, drive; FILETIME time; DWORD size; wchar_t name[260]; } record;
    wchar_t path[MAX_PATH];
    HANDLE file;
    DWORD got;
    int i;
    for (i = 0; i < 3; i++)
        touch(names[i]);
    throw_away(names[0]);
    throw_away(names[1]);
    if (!find_info(path)) {
        printf("no INFO2");
        return;
    }
    file = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, OPEN_EXISTING, 0, NULL);
    SetFilePointer(file, 20, NULL, FILE_BEGIN);
    ReadFile(file, &record, 800, &got, NULL);
    SetFilePointer(file, 0, NULL, FILE_END);
    wcscpy(record.name, on_bin_drive(TREE L"\\wrong.txt"));
    strcpy(record.ansi, "wrong.txt");
    WriteFile(file, &record, 800, &got, NULL);
    memset(&record, 0, sizeof(record));
    WriteFile(file, &record, 800, &got, NULL);
    CloseHandle(file);
    i = throw_away(names[2]);
    printf("third=%d bin: ", i);
    bin_items(TRUE, TRUE);
    printf("back=%d%d%d wrong=%d left=%d", right(names[0]), right(names[1]), right(names[2]),
           exists(TREE L"\\wrong.txt"), bin_items(FALSE, FALSE));
}

/* Too large for a 32-bit size. FAT can't hold it. */
static void over_4gb(void)
{
    LARGE_INTEGER size;
    HANDLE file;
    DWORD got;
    BOOL made;
    int big;
    touch(TREE L"\\a.txt");
    touch(TREE L"\\b.txt");
    throw_away(TREE L"\\a.txt");
    file = CreateFileW(TREE L"\\big.txt", GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    size.QuadPart = 5ll << 30;
    made = DeviceIoControl(file, FSCTL_SET_SPARSE, NULL, 0, NULL, 0, &got, NULL)
           && SetFilePointerEx(file, size, NULL, FILE_BEGIN) && SetEndOfFile(file);
    CloseHandle(file);
    if (!made) {
        printf("no large file");
        return;
    }
    big = throw_away(TREE L"\\big.txt");
    printf("big=%d there=%d ", big, exists(TREE L"\\big.txt"));
    throw_away(TREE L"\\b.txt");
    printf("bin: ");
    bin_items(TRUE, TRUE);
    printf("back=%d%d", right(TREE L"\\a.txt"), right(TREE L"\\b.txt"));
}

/* No room for another record: the files already in the bin stay in its list. */
static void full_disk(void)
{
    ULARGE_INTEGER room;
    LARGE_INTEGER size;
    wchar_t path[MAX_PATH];
    HANDLE file;
    int i, lost = 0, was = 0;
    for (i = 0; i < 24; i++) {
        _snwprintf(path, MAX_PATH, TREE L"\\f%d.txt", i);
        touch(path);
    }
    throw_away(TREE L"\\f0.txt");
    file = CreateFileW(BASE L"\\fill", GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    GetDiskFreeSpaceExW(L"C:\\", &room, NULL, NULL);
    /* By halves, down to the last cluster. */
    size.QuadPart = 0;
    while (room.QuadPart >= 512) {
        LARGE_INTEGER more = size;
        more.QuadPart += room.QuadPart;
        if (SetFilePointerEx(file, more, NULL, FILE_BEGIN) && SetEndOfFile(file))
            size = more;
        else
            room.QuadPart /= 2;
    }
    for (i = 1; i < 24; i++) {
        int before = bin_items(FALSE, FALSE);
        _snwprintf(path, MAX_PATH, TREE L"\\f%d.txt", i);
        throw_away(path);
        was += bin_items(FALSE, FALSE) == before;
    }
    CloseHandle(file);
    DeleteFileW(BASE L"\\fill");
    bin_items(TRUE, FALSE);
    for (i = 0; i < 24; i++) {
        _snwprintf(path, MAX_PATH, TREE L"\\f%d.txt", i);
        lost += !right(path); /* neither left where it was nor back from the bin */
    }
    printf("full=%d lost=%d", was > 0, lost);
}

/* Four programs delete at once. */
static void at_once(const char *self, const char *dll)
{
    PROCESS_INFORMATION pi[4];
    wchar_t path[MAX_PATH];
    char line[700];
    int i, there = 0, in, errors = 0;
    for (i = 0; i < 100; i++) {
        _snwprintf(path, MAX_PATH, TREE L"\\n%d.txt", i);
        touch(path);
    }
    for (i = 0; i < 4; i++) {
        STARTUPINFOA si = with_output();
        sprintf(line, "\"%s\" /part%d \"%s\"", self, i, dll);
        CreateProcessA(NULL, line, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi[i]);
    }
    for (i = 0; i < 4; i++) {
        DWORD code = 99;
        WaitForSingleObject(pi[i].hProcess, 100000);
        GetExitCodeProcess(pi[i].hProcess, &code);
        errors += code;
    }
    for (i = 0; i < 100; i++) {
        _snwprintf(path, MAX_PATH, TREE L"\\n%d.txt", i);
        there += exists(path);
    }
    in = bin_items(TRUE, FALSE);
    printf("lost=%d unreported=%d refused=%d ", 100 - there - in, there != errors, errors);
    for (there = 0, i = 0; i < 100; i++) {
        _snwprintf(path, MAX_PATH, TREE L"\\n%d.txt", i);
        there += right(path);
    }
    printf("back=%d", there);
}
static int part(int which)
{
    wchar_t path[MAX_PATH];
    int i, errors = 0;
    for (i = which; i < 100; i += 4) {
        _snwprintf(path, MAX_PATH, TREE L"\\n%d.txt", i);
        errors += throw_away(path) != 0;
    }
    return errors;
}

/* A file inside the folder that can't be read: the caller has to hear of it. */
static void held_inside(UINT what)
{
    HANDLE file;
    int result;
    CreateDirectoryW(TREE L"\\sub", NULL);
    CreateDirectoryW(DEST, NULL);
    touch(TREE L"\\a.txt");
    touch(TREE L"\\sub\\held.txt");
    touch(TREE L"\\z.txt");
    file = CreateFileW(TREE L"\\sub\\held.txt", GENERIC_READ, 0, NULL, OPEN_EXISTING, 0, NULL);
    result = operate(what, TREE, DEST, QUIET);
    CloseHandle(file);
    printf("result=%d aborted=%d source=%d arrived=%d", result, aborted, count(TREE), count(DEST));
}
/* Where a folder has to go there's a file. */
static void file_in_the_way(UINT what)
{
    int result;
    CreateDirectoryW(TREE L"\\sub", NULL);
    CreateDirectoryW(DEST, NULL);
    CreateDirectoryW(DEST L"\\tree", NULL);
    touch(DEST L"\\tree\\sub");
    touch(TREE L"\\sub\\a.txt");
    result = operate(what, TREE, DEST, QUIET);
    printf("result=%d aborted=%d source=%d arrived=%d", result, aborted, count(TREE), count(DEST));
}
static void missing_target(void)
{
    int result;
    touch(TREE L"\\a.txt");
    result = operate(FO_MOVE, TREE L"\\a.txt", DEST L"\\new\\a.txt", QUIET);
    printf("result=%d aborted=%d source=%d arrived=%d", result, aborted, count(TREE), count(DEST));
}

static const char *const cases[] = {
    "missing-folder", "busy-file", "busy-folder", "old-gaps", "over-4gb", "at-once", "held-copy", "held-move",
    "blocked-copy", "blocked-move", "missing-target", "full-disk",
};
static void one(const char *what, const char *self, const char *dll)
{
    printf("%s: ", what);
    empty_bin();
    if (!strcmp(what, "missing-folder")) missing_folder();
    else if (!strcmp(what, "busy-file")) busy_file();
    else if (!strcmp(what, "busy-folder")) busy_folder();
    else if (!strcmp(what, "old-gaps")) old_gaps();
    else if (!strcmp(what, "over-4gb")) over_4gb();
    else if (!strcmp(what, "at-once")) at_once(self, dll);
    else if (!strcmp(what, "held-copy")) held_inside(FO_COPY);
    else if (!strcmp(what, "held-move")) held_inside(FO_MOVE);
    else if (!strcmp(what, "blocked-copy")) file_in_the_way(FO_COPY);
    else if (!strcmp(what, "blocked-move")) file_in_the_way(FO_MOVE);
    else if (!strcmp(what, "missing-target")) missing_target();
    /* On an NTFS disk that would be somebody's Windows. */
    else if (bin[0] == L'C') full_disk();
    else printf("only on the guest's FAT disk");
    empty_bin();
    printf("\n");
}

int main(int argc, char **argv)
{
    int i;
    char line[700], self[300];
    setvbuf(stdout, NULL, _IONBF, 0);
    CoInitialize(NULL);
    GetModuleFileNameA(NULL, self, sizeof(self));
    if (argc > 1 && argv[1][0] == '/') {
        BOOL is_part = !strncmp(argv[1], "/part", 5);
        const char *dll = argv[argc - 1];
        shell = LoadLibraryA(dll);
        if (!shell) {
            printf("no shell32, err=%lu\n", GetLastError());
            return 1;
        }
        choose_bin_drive();
        if (is_part)
            return part(argv[1][5] - '0');
        one(argv[2], self, dll);
        if (bin[0] != L'C')
            DefineDosDeviceW(DDD_REMOVE_DEFINITION, L"Q:", NULL);
        return 0;
    }
    for (i = 0; i < (int)(sizeof(cases) / sizeof(cases[0])); i++) {
        STARTUPINFOA si = with_output();
        PROCESS_INFORMATION pi;
        DWORD code = 0;
        wipe(BASE);
        CreateDirectoryW(BASE, NULL);
        CreateDirectoryW(TREE, NULL);
        sprintf(line, "\"%s\" /case %s \"%s\"", self, cases[i], argc > 1 ? argv[1] : "shell32.dll");
        if (!CreateProcessA(NULL, line, NULL, NULL, TRUE, 0, NULL, "C:\\mrbin", &si, &pi)) {
            printf("%s: no child, err=%lu\n", cases[i], GetLastError());
            continue;
        }
        if (WaitForSingleObject(pi.hProcess, 120000) == WAIT_TIMEOUT)
            TerminateProcess(pi.hProcess, 99);
        WaitForSingleObject(pi.hProcess, 5000);
        GetExitCodeProcess(pi.hProcess, &code);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        if (code)
            printf("%s: exit=0x%lx\n", cases[i], code);
    }
    wipe(BASE);
    printf("probe done\n");
    return 0;
}
