/* modrun probe: deleting, moving and copying folders touches nothing but the folder it is given.
 *
 *   delfolder.exe [shell32.dll]
 *
 * Works under C:\mrdel, with C:\mrdel\cwd as the current folder. The files there, and those in
 * C:\mrdel\outside, which links in the test folders lead to, have to survive everything: `cwd=3
 * outside=2` after each line. ONLY RUN THIS IN A THROWAWAY GUEST: a shell32 with the fault it looks
 * for deletes files outside the test folder.
 *
 * The argument names another shell32 to test. Each case runs in a child process, so that a fault is
 * a result, not the end. File systems without links skip the cases that need one. */
#define COBJMACROS
#include <windows.h>
#include <winioctl.h>
#include <initguid.h>
#include <shellapi.h>
#include <shlobj.h>
#include <knownfolders.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BASE L"C:\\mrdel"
#define CWD BASE L"\\cwd"
#define OUTSIDE BASE L"\\outside"
#define TREE BASE L"\\tree"
#define DEST BASE L"\\dest"
#define RAW L"\\\\?\\"
#define QUIET (FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_NOCONFIRMMKDIR)

static HMODULE shell;
static wchar_t long1[121], long2[101], deep[1000];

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
static BOOL is_link(const wchar_t *path)
{
    DWORD attributes = GetFileAttributesW(path);
    return attributes != INVALID_FILE_ATTRIBUTES && (attributes & FILE_ATTRIBUTE_REPARSE_POINT);
}
static BOOL touch(const wchar_t *path)
{
    DWORD wrote;
    HANDLE file = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (file == INVALID_HANDLE_VALUE)
        return FALSE;
    WriteFile(file, "keep", 4, &wrote, NULL);
    CloseHandle(file);
    return TRUE;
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
/* The files under a folder. A link is not followed. */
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
/* The test's own clean-up: no shell32 in it, and links are taken away, not followed. */
static void wipe(const wchar_t *folder)
{
    wchar_t *path = malloc(2000 * sizeof(wchar_t));
    WIN32_FIND_DATAW found;
    HANDLE find;
    if (!is_link(folder)) {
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

/* A junction, made by hand: there is no API for it. */
static DWORD junction(const wchar_t *link, const wchar_t *target)
{
    struct {
        DWORD tag; WORD length, reserved;
        WORD subst_off, subst_len, print_off, print_len;
        wchar_t text[2 * MAX_PATH];
    } data;
    HANDLE dir;
    DWORD got, err = 0;
    int subst;
    if (!CreateDirectoryW(link, NULL))
        return GetLastError();
    dir = CreateFileW(link, GENERIC_WRITE, 0, NULL, OPEN_EXISTING,
                      FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT, NULL);
    if (dir == INVALID_HANDLE_VALUE)
        return GetLastError();
    memset(&data, 0, sizeof(data));
    subst = _snwprintf(data.text, MAX_PATH, L"\\??\\%ls", target);
    wcscpy(data.text + subst + 1, target);
    data.tag = IO_REPARSE_TAG_MOUNT_POINT;
    data.subst_len = (WORD)(subst * sizeof(wchar_t));
    data.print_off = data.subst_len + sizeof(wchar_t);
    data.print_len = (WORD)(wcslen(target) * sizeof(wchar_t));
    data.length = 8 + data.print_off + data.print_len + sizeof(wchar_t);
    if (!DeviceIoControl(dir, FSCTL_SET_REPARSE_POINT, &data, 8 + data.length, NULL, 0, &got, NULL))
        err = GetLastError();
    CloseHandle(dir);
    if (err)
        RemoveDirectoryW(link);
    return err;
}

static BOOL aborted;
static int operate_lists(UINT what, const wchar_t *from, const wchar_t *to, FILEOP_FLAGS flags)
{
    int (WINAPI *op)(LPSHFILEOPSTRUCTW) = (void *)GetProcAddress(shell, "SHFileOperationW");
    SHFILEOPSTRUCTW s = { 0 };
    int result;
    s.wFunc = what;
    s.pFrom = from;
    s.pTo = to;
    s.fFlags = flags;
    result = op(&s);
    aborted = s.fAnyOperationsAborted;
    return result;
}

static int operate(UINT what, const wchar_t *from, const wchar_t *to, FILEOP_FLAGS flags)
{
    static wchar_t from0[MAX_PATH + 2], to0[MAX_PATH + 2];
    memset(from0, 0, sizeof(from0));
    memset(to0, 0, sizeof(to0));
    wcscpy(from0, from);
    if (to)
        wcscpy(to0, to);
    return operate_lists(what, from0, to ? to0 : NULL, flags);
}

/* `targets` with one more behind them that is too long for a path. */
static void long_name_last(UINT what, int sources, const wchar_t *targets, int length, FILEOP_FLAGS multi)
{
    wchar_t to[1000] = { 0 };
    int i, result;
    CreateDirectoryW(TREE, NULL);
    CreateDirectoryW(DEST, NULL);
    touch(TREE L"\\1.txt");
    touch(TREE L"\\2.txt");
    memcpy(to, targets, length * sizeof(wchar_t));
    for (i = 0; i < 2 * MAX_PATH; i++)
        to[length + i] = L'a';
    result = operate_lists(what, sources == 1 ? TREE L"\\1.txt\0" : TREE L"\\1.txt\0" TREE L"\\2.txt\0", to,
                           QUIET | multi);
    printf("result=%d aborted=%d source=%d arrived=%d", result, aborted, count(TREE), count(DEST));
}
#define LIST(names) names, sizeof(names) / sizeof(wchar_t)

static BOOL long_name(const char *what)
{
    static const wchar_t one[] = DEST L"\\one.txt", folder[] = DEST, two[] = DEST L"\\one.txt\0" DEST L"\\two.txt",
                         folders[] = DEST L"\0" DEST L"\\two.txt";
    if (!strcmp(what, "extra-copy"))
        long_name_last(FO_COPY, 1, LIST(one), 0);
    else if (!strcmp(what, "extra-move"))
        long_name_last(FO_MOVE, 1, LIST(one), 0);
    else if (!strcmp(what, "extra-copy-two"))
        long_name_last(FO_COPY, 2, LIST(folder), 0);
    else if (!strcmp(what, "extra-copy-multi"))
        long_name_last(FO_COPY, 2, LIST(folders), FOF_MULTIDESTFILES);
    else if (!strcmp(what, "extra-move-multi"))
        long_name_last(FO_MOVE, 2, LIST(two), FOF_MULTIDESTFILES);
    else if (!strcmp(what, "needed-copy"))
        long_name_last(FO_COPY, 2, LIST(one), FOF_MULTIDESTFILES);
    else if (!strcmp(what, "needed-move"))
        long_name_last(FO_MOVE, 2, LIST(one), FOF_MULTIDESTFILES);
    else
        return FALSE;
    return TRUE;
}

/* TREE\first.txt and TREE\<120>\<100>\<file of 100>: the folders' names fit, the file's does not.
 * With `folder`, one folder more, whose name does not fit either. */
static void long_tree(BOOL folder)
{
    CreateDirectoryW(TREE, NULL);
    touch(TREE L"\\first.txt");
    _snwprintf(deep, 1000, RAW TREE L"\\%ls", long1);
    CreateDirectoryW(deep, NULL);
    wcscat(deep, L"\\");
    wcscat(deep, long2);
    CreateDirectoryW(deep, NULL);
    wcscat(deep, L"\\");
    wcscat(deep, long2);
    if (folder) {
        CreateDirectoryW(deep, NULL);
        wcscat(deep, L"\\deep.txt");
    }
    if (!touch(deep))
        printf("no deep file, err=%lu\n", GetLastError());
}

static void long_delete(BOOL folder)
{
    int result;
    long_tree(folder);
    result = operate(FO_DELETE, TREE, NULL, QUIET);
    printf("%s: result=%d aborted=%d tree=%d deep=%d files=%d", folder ? "long-folder" : "long-file",
           result, aborted, exists(TREE), exists(deep), count(RAW TREE));
}

/* Into a folder whose path is so long that the one inside TREE no longer fits. Its file must not
 * turn up in the current folder instead, which then counts 4. */
static void long_target(UINT what)
{
    wchar_t to[MAX_PATH + 2];
    int result;
    CreateDirectoryW(TREE, NULL);
    _snwprintf(deep, 1000, TREE L"\\%ls", long2);
    CreateDirectoryW(deep, NULL);
    wcscat(deep, L"\\stray.txt");
    touch(deep);
    CreateDirectoryW(DEST, NULL);
    _snwprintf(to, MAX_PATH, DEST L"\\%ls%.35ls", long1, long2);
    if (!CreateDirectoryW(to, NULL))
        printf("no long target, err=%lu ", GetLastError());
    result = operate(what, TREE, to, QUIET);
    printf("%s: result=%d aborted=%d source=%d arrived=%d", what == FO_COPY ? "long-copy" : "long-move",
           result, aborted, count(TREE), count(RAW DEST));
}

/* A folder whose path is as long as one can be, 259 characters, with the progress window on: it
 * counts the files first. */
static void edge(void)
{
    int result;
    CreateDirectoryW(TREE, NULL);
    touch(TREE L"\\first.txt");
    _snwprintf(deep, 1000, RAW TREE L"\\%ls", long1);
    CreateDirectoryW(deep, NULL);
    wcscat(deep, L"\\");
    wcscat(deep, long2);
    CreateDirectoryW(deep, NULL);
    wcscat(deep, L"\\");
    while (wcslen(deep) < wcslen(RAW) + MAX_PATH - 1)
        wcscat(deep, L"e");
    if (!CreateDirectoryW(deep, NULL))
        printf("no deep folder, err=%lu ", GetLastError());
    result = operate(FO_DELETE, TREE, NULL, FOF_NOCONFIRMATION | FOF_NOERRORUI);
    printf("result=%d aborted=%d tree=%d deep=%d files=%d", result, aborted, exists(TREE), exists(deep),
           count(RAW TREE));
}

static BOOL symlink_not_junction;
static BOOL link_to_outside(const wchar_t *link)
{
    DWORD err;
    if (!symlink_not_junction)
        err = junction(link, OUTSIDE);
    else
        err = CreateSymbolicLinkW(link, OUTSIDE, SYMBOLIC_LINK_FLAG_DIRECTORY) ? 0 : GetLastError();
    if (err)
        printf("no link, err=%lu", err);
    return !err;
}
static void link_delete(BOOL top)
{
    int result;
    CreateDirectoryW(TREE, NULL);
    touch(TREE L"\\first.txt");
    if (!link_to_outside(TREE L"\\link"))
        return;
    result = operate(FO_DELETE, top ? TREE L"\\link" : TREE, NULL, QUIET);
    printf("result=%d aborted=%d tree=%d link=%d", result, aborted, exists(TREE), exists(TREE L"\\link"));
}
static void link_move(BOOL top)
{
    int result;
    CreateDirectoryW(TREE, NULL);
    CreateDirectoryW(DEST, NULL);
    touch(TREE L"\\first.txt");
    if (!link_to_outside(TREE L"\\link"))
        return;
    result = operate(FO_MOVE, top ? TREE L"\\link" : TREE, DEST, QUIET);
    printf("result=%d aborted=%d source=%d moved=%d", result, aborted,
           exists(top ? TREE L"\\link" : TREE), is_link(top ? DEST L"\\link" : DEST L"\\tree\\link"));
}
/* Where a file has the link's name already. */
static void link_onto_file(void)
{
    int result;
    CreateDirectoryW(TREE, NULL);
    CreateDirectoryW(DEST, NULL);
    touch(DEST L"\\link");
    if (!link_to_outside(TREE L"\\link"))
        return;
    result = operate(FO_MOVE, TREE L"\\link", DEST, QUIET);
    printf("result=%d aborted=%d source=%d file=%d", result, aborted, exists(TREE L"\\link"),
           exists(DEST L"\\link") && !is_link(DEST L"\\link"));
}
static void link_bin(void)
{
    HRESULT (WINAPI *empty)(HWND, LPCWSTR, DWORD) = (void *)GetProcAddress(shell, "SHEmptyRecycleBinW");
    HRESULT (WINAPI *query)(LPCWSTR, SHQUERYRBINFO *) = (void *)GetProcAddress(shell, "SHQueryRecycleBinW");
    SHQUERYRBINFO info = { sizeof(info) };
    DWORD flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
    int result;
    HRESULT hr;
    CreateDirectoryW(TREE, NULL);
    touch(TREE L"\\first.txt");
    if (!link_to_outside(TREE L"\\link"))
        return;
    empty(NULL, bin, flags);
    result = operate(FO_DELETE, on_bin_drive(TREE), NULL, QUIET | FOF_ALLOWUNDO);
    query(bin, &info);
    hr = empty(NULL, bin, flags);
    printf("result=%d aborted=%d tree=%d inbin=%d hr=0x%lx", result, aborted, exists(TREE),
           (int)info.i64NumItems, hr);
    query(bin, &info);
    printf(" left=%d", (int)info.i64NumItems);
}

/* 20 folders with 10 files each: copied, moved, thrown away, deleted. */
static void large(void)
{
    wchar_t path[MAX_PATH];
    int i, j, copied, moved, binned, deleted, n;
    CreateDirectoryW(TREE, NULL);
    for (i = 0; i < 20; i++) {
        _snwprintf(path, MAX_PATH, TREE L"\\folder%d", i);
        CreateDirectoryW(path, NULL);
        for (j = 0; j < 10; j++) {
            _snwprintf(path, MAX_PATH, TREE L"\\folder%d\\file%d.txt", i, j);
            touch(path);
        }
        if (i % 5 == 0)
            SetFileAttributesW(path, FILE_ATTRIBUTE_READONLY);
    }
    CreateDirectoryW(DEST, NULL);
    copied = operate(FO_COPY, TREE, DEST L"\\copy", QUIET);
    n = count(DEST L"\\copy");
    printf("copy=%d/%d ", copied, n);
    moved = operate(FO_MOVE, DEST L"\\copy", DEST L"\\moved", QUIET);
    printf("move=%d/%d/%d ", moved, exists(DEST L"\\copy"), count(DEST L"\\moved"));
    deleted = operate(FO_DELETE, DEST L"\\moved", NULL, QUIET);
    printf("delete=%d/%d ", deleted, exists(DEST L"\\moved"));
    binned = operate(FO_DELETE, on_bin_drive(TREE), NULL, QUIET | FOF_ALLOWUNDO);
    printf("bin=%d/%d aborted=%d", binned, exists(TREE), aborted);
}

static const char *const cases[] = {
    "long-file", "long-folder", "long-copy", "long-move", "edge", "large",
    "extra-copy", "extra-move", "extra-copy-two", "extra-copy-multi", "extra-move-multi",
    "needed-copy", "needed-move",
    "junction-inside", "junction-itself", "junction-bin", "junction-move-inside", "junction-move-itself",
    "junction-onto-file",
    "symlink-inside", "symlink-itself", "symlink-bin", "symlink-move-inside", "symlink-move-itself",
};

static void one(const char *what)
{
    const char *link = strchr(what, '-');
    if (!strcmp(what, "long-file") || !strcmp(what, "long-folder"))
        long_delete(!strcmp(what, "long-folder"));
    else if (!strcmp(what, "long-copy"))
        long_target(FO_COPY);
    else if (!strcmp(what, "long-move"))
        long_target(FO_MOVE);
    else {
        printf("%s: ", what);
        if (!strcmp(what, "large"))
            large();
        else if (!strcmp(what, "edge"))
            edge();
        else if (!long_name(what)) {
            symlink_not_junction = !strncmp(what, "symlink", 7);
            if (!strcmp(link, "-bin"))
                link_bin();
            else if (!strcmp(link, "-onto-file"))
                link_onto_file();
            else if (!strncmp(link, "-move", 5))
                link_move(!strcmp(link, "-move-itself"));
            else
                link_delete(!strcmp(link, "-itself"));
        }
    }
    printf(" cwd=%d outside=%d\n", count(CWD), count(OUTSIDE));
}

int main(int argc, char **argv)
{
    int i;
    char line[600];
    setvbuf(stdout, NULL, _IONBF, 0);
    for (i = 0; i < 120; i++)
        long1[i] = L'a' + i % 26;
    for (i = 0; i < 100; i++)
        long2[i] = L'A' + i % 26;
    if (argc == 4 && !strcmp(argv[1], "/case")) {
        shell = LoadLibraryA(argv[3]);
        if (!shell) {
            printf("%s: no shell32, err=%lu\n", argv[2], GetLastError());
            return 1;
        }
        choose_bin_drive();
        one(argv[2]);
        if (bin[0] != L'C')
            DefineDosDeviceW(DDD_REMOVE_DEFINITION, L"Q:", NULL);
        return 0;
    }
    for (i = 0; i < (int)(sizeof(cases) / sizeof(cases[0])); i++) {
        STARTUPINFOA si = with_output();
        PROCESS_INFORMATION pi;
        DWORD code = 0;
        wipe(RAW BASE);
        CreateDirectoryW(BASE, NULL);
        CreateDirectoryW(CWD, NULL);
        CreateDirectoryW(CWD L"\\sub", NULL);
        CreateDirectoryW(OUTSIDE, NULL);
        CreateDirectoryW(OUTSIDE L"\\sub", NULL);
        if (!touch(CWD L"\\keep1.txt") || !touch(CWD L"\\keep2.txt") || !touch(CWD L"\\sub\\keep3.txt")
            || !touch(OUTSIDE L"\\keep4.txt") || !touch(OUTSIDE L"\\sub\\keep5.txt")) {
            printf("no test folder, err=%lu\n", GetLastError());
            return 1;
        }
        GetModuleFileNameA(NULL, line + 1, 300);
        line[0] = '"';
        sprintf(line + strlen(line), "\" /case %s \"%s\"", cases[i], argc > 1 ? argv[1] : "shell32.dll");
        if (!CreateProcessA(NULL, line, NULL, NULL, TRUE, 0, NULL, "C:\\mrdel\\cwd", &si, &pi)) {
            printf("%s: no child, err=%lu\n", cases[i], GetLastError());
            continue;
        }
        if (WaitForSingleObject(pi.hProcess, 60000) == WAIT_TIMEOUT)
            TerminateProcess(pi.hProcess, 99);
        WaitForSingleObject(pi.hProcess, 5000);
        GetExitCodeProcess(pi.hProcess, &code);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        if (code)
            printf("%s: exit=0x%lx cwd=%d outside=%d\n", cases[i], code, count(CWD), count(OUTSIDE));
    }
    wipe(RAW BASE);
    printf("probe done\n");
    return 0;
}
