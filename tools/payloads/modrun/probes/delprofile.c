/* modrun probe: DeleteProfileW deletes one profile and nothing else.
 *
 * It makes profiles of its own under the profiles folder, registered for made-up SIDs, and puts
 * marker files at the drive root, in the profiles folder and in a neighbouring profile. The
 * markers have to survive every call. Only run this in a throwaway guest.
 *
 * Each DeleteProfileW call runs in a child process, so that a fault is a result, not the end. */
#include <windows.h>
#include <winioctl.h>
#include <shellapi.h>
#include <stdio.h>
#include <string.h>

#define LIST L"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\ProfileList"
#define SHELL_FOLDERS L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\User Shell Folders"
#define SID_GOOD L"S-1-5-21-1-2-3-4001"
#define SID_EMPTY L"S-1-5-21-1-2-3-4002"
#define SID_UNKNOWN L"S-1-5-21-1-2-3-4003"

typedef BOOL (WINAPI *DELETEPROFILE)(LPCWSTR, LPCWSTR, LPCWSTR);
typedef BOOL (WINAPI *GETPROFILES)(LPWSTR, LPDWORD);

static wchar_t profiles[MAX_PATH], victim[MAX_PATH], neighbour[MAX_PATH];
static wchar_t markers[3][MAX_PATH];

static BOOL exists(const wchar_t *path)
{
    return GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES;
}

static BOOL touch(const wchar_t *path, DWORD attributes)
{
    HANDLE file = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, attributes, NULL);
    if (file == INVALID_HANDLE_VALUE)
        return FALSE;
    CloseHandle(file);
    return TRUE;
}

static BOOL make_victim(void)
{
    wchar_t path[MAX_PATH];
    BOOL ok;
    CreateDirectoryW(victim, NULL);
    _snwprintf(path, MAX_PATH, L"%ls\\plain.txt", victim);
    ok = touch(path, FILE_ATTRIBUTE_NORMAL);
    _snwprintf(path, MAX_PATH, L"%ls\\readonly.txt", victim);
    SetFileAttributesW(path, FILE_ATTRIBUTE_NORMAL);
    ok = touch(path, FILE_ATTRIBUTE_READONLY) && ok;
    _snwprintf(path, MAX_PATH, L"%ls\\sub", victim);
    CreateDirectoryW(path, NULL);
    _snwprintf(path, MAX_PATH, L"%ls\\sub\\deep.txt", victim);
    return touch(path, FILE_ATTRIBUTE_NORMAL) && ok;
}

static LONG set_value(HKEY root, const wchar_t *name, const wchar_t *value, const wchar_t *text)
{
    HKEY key;
    LONG err = RegCreateKeyExW(root, name, 0, NULL, 0, KEY_SET_VALUE, NULL, &key, NULL);
    if (err)
        return err;
    err = RegSetValueExW(key, value, 0, REG_EXPAND_SZ, (const BYTE *)text,
                         (DWORD)((wcslen(text) + 1) * sizeof(wchar_t)));
    RegCloseKey(key);
    return err;
}

static LONG register_profile(const wchar_t *sid, const wchar_t *image)
{
    wchar_t name[MAX_PATH];
    _snwprintf(name, MAX_PATH, LIST L"\\%ls", sid);
    return set_value(HKEY_LOCAL_MACHINE, name, L"ProfileImagePath", image);
}

/* A junction, made by hand: there is no API for it. */
static DWORD make_junction(const wchar_t *link, const wchar_t *target)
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
    return err;
}

/* The child: argv is SID and path, where "-" stands for a null pointer. */
static int child(const wchar_t *sid, const wchar_t *path)
{
    DELETEPROFILE del = (DELETEPROFILE)(void *)GetProcAddress(LoadLibraryW(L"userenv.dll"), "DeleteProfileW");
    SetLastError(0);
    if (del(sid, wcscmp(path, L"-") ? path : NULL, NULL))
        return 0;
    return 100000 + (int)GetLastError();
}

static void call(const char *what, const wchar_t *sid, const wchar_t *path)
{
    wchar_t self[MAX_PATH], line[3 * MAX_PATH];
    STARTUPINFOW si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    DWORD code = 0;
    int kept = 0, i;

    GetModuleFileNameW(NULL, self, MAX_PATH);
    /* "C:\" would escape the closing quote, so a path never ends in a bare backslash here. */
    _snwprintf(line, ARRAYSIZE(line), L"\"%ls\" child %ls \"%ls%ls\"", self, sid, path,
             *path && path[wcslen(path) - 1] == L'\\' ? L"\\" : L"");
    if (!CreateProcessW(self, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        printf("%s: no child, err=%lu\n", what, GetLastError());
        return;
    }
    if (WaitForSingleObject(pi.hProcess, 60000) == WAIT_TIMEOUT)
        TerminateProcess(pi.hProcess, 99);
    WaitForSingleObject(pi.hProcess, 5000);
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);

    for (i = 0; i < 3; i++)
        kept += exists(markers[i]);
    if (code >= 100000 && code < 200000)
        printf("%s: ok=0 err=%lu", what, code - 100000);
    else if (code == 0)
        printf("%s: ok=1 err=0", what);
    else
        printf("%s: died 0x%08lx", what, code);
    printf(" victim=%d markers=%d\n", exists(victim), kept);
}

/* DeleteGroupW shares the delete routine, below another root. userenv exports it and
 * CreateGroupW by ordinal only. */
static void program_groups(void)
{
    typedef BOOL (WINAPI *GROUP)(LPCWSTR, BOOL);
    HMODULE userenv = LoadLibraryW(L"userenv.dll");
    GROUP create = (GROUP)(void *)GetProcAddress(userenv, MAKEINTRESOURCEA(102));
    GROUP del = (GROUP)(void *)GetProcAddress(userenv, MAKEINTRESOURCEA(104));
    int common;
    set_value(HKEY_CURRENT_USER, SHELL_FOLDERS, L"Programs", L"C:\\modrunprograms");
    set_value(HKEY_CURRENT_USER, SHELL_FOLDERS, L"Common Programs", L"C:\\modrunprograms");
    for (common = 0; common < 2; common++) {
        BOOL made = create(L"modrungroup", common), gone, up;
        SetLastError(0);
        gone = del(L"modrungroup", common);
        SetLastError(0);
        up = del(L"modrungroup\\..\\..", common);
        printf("group common=%d create=%d delete=%d dot-dot=%d err=%lu\n",
               common, made, gone, up, GetLastError());
    }
}

int main(void)
{
    int argc;
    wchar_t **argv = CommandLineToArgvW(GetCommandLineW(), &argc);
    GETPROFILES get;
    wchar_t windows[MAX_PATH], path[MAX_PATH];
    DWORD size = MAX_PATH, err;
    int i, made = 0;

    setvbuf(stdout, NULL, _IONBF, 0);
    SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    if (argc == 4 && !wcscmp(argv[1], L"child"))
        return child(argv[2], argv[3]);

    /* The live CD's own profiles folder is read-only; C: is the guest's scratch disk. */
    set_value(HKEY_LOCAL_MACHINE, LIST, L"ProfilesDirectory", L"C:\\modrunprofiles");
    get = (GETPROFILES)(void *)GetProcAddress(LoadLibraryW(L"userenv.dll"), "GetProfilesDirectoryW");
    if (!get(profiles, &size)) {
        printf("no profiles folder, err=%lu\n", GetLastError());
        return 1;
    }
    GetWindowsDirectoryW(windows, MAX_PATH);
    printf("profiles=%ls windows=%ls\n", profiles, windows);
    CreateDirectoryW(profiles, NULL);
    _snwprintf(victim, MAX_PATH, L"%ls\\modrunvictim", profiles);
    _snwprintf(neighbour, MAX_PATH, L"%ls\\modrunneighbour", profiles);
    CreateDirectoryW(neighbour, NULL);
    _snwprintf(markers[0], MAX_PATH, L"%.3ls" L"modrunmark.txt", profiles);
    _snwprintf(markers[1], MAX_PATH, L"%ls\\modrunmark.txt", profiles);
    _snwprintf(markers[2], MAX_PATH, L"%ls\\modrunmark.txt", neighbour);
    for (i = 0; i < 3; i++)
        made += touch(markers[i], FILE_ATTRIBUTE_NORMAL);
    printf("setup markers=%d victim=%d keys=%ld\n", made, make_victim(),
           register_profile(SID_GOOD, victim) | register_profile(SID_EMPTY, L""));

    /* Refused: the victim and the markers stay. */
    call("unknown-sid", SID_UNKNOWN, L"-");
    call("empty-image-path", SID_EMPTY, L"-");
    call("empty-path", SID_GOOD, L"");
    call("relative", SID_GOOD, L"modrunvictim");
    _snwprintf(path, MAX_PATH, L"%.3ls", profiles);
    call("drive-root", SID_GOOD, path);
    call("profiles-folder", SID_GOOD, profiles);
    _snwprintf(path, MAX_PATH, L"%ls\\", profiles);
    call("profiles-folder-slash", SID_GOOD, path);
    _snwprintf(path, MAX_PATH, L"%ls\\modrunvictim\\..\\modrunneighbour", profiles);
    call("dot-dot", SID_GOOD, path);
    call("windows-folder", SID_GOOD, windows);

    /* Deleted. */
    call("no-path", SID_GOOD, L"-");
    make_victim();
    call("with-path", SID_GOOD, victim);
    call("missing-profile", SID_GOOD, L"-");

    /* A junction in the profile goes; the folder it leads to stays as it was. */
    make_victim();
    _snwprintf(path, MAX_PATH, L"%ls\\link", victim);
    err = make_junction(path, neighbour);
    printf("junction err=%lu\n", err);
    if (!err)
        call("junction", SID_GOOD, victim);

    /* The same when the profile folder is itself a junction. */
    err = make_junction(victim, neighbour);
    printf("top junction err=%lu\n", err);
    if (!err)
        call("top-junction", SID_GOOD, victim);
    program_groups();
    printf("probe done\n");
    return 0;
}
