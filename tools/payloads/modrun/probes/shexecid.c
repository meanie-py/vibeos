/*
 * ShellExecuteExW with SEE_MASK_INVOKEIDLIST and a name instead of an item: a web address (a
 * protocol of the test's own), a file with a registered type, one without, a missing one. Each with
 * and without the flag. Started programs are this one; they leave a file behind. Prints the same
 * lines on Windows 11 (`vibeos-cli winref run`).
 */
#define COBJMACROS
#include <windows.h>
#include <shellapi.h>
#include <shlobj.h>
#include <stdio.h>

static wchar_t dir[MAX_PATH], self[MAX_PATH], mark[MAX_PATH];

static void set(const wchar_t *key, const wchar_t *name, const wchar_t *value)
{
    wchar_t path[300];
    _snwprintf(path, 300, L"Software\\Classes\\%ls", key);
    LONG rc = RegSetKeyValueW(HKEY_CURRENT_USER, path, name, REG_SZ, value, (wcslen(value) + 1) * sizeof(wchar_t));
    if (rc)
        printf("registering %ls: %ld\n", key, rc);
}
static const wchar_t *file(const wchar_t *name, BOOL make)
{
    static wchar_t path[MAX_PATH];
    _snwprintf(path, MAX_PATH, L"%ls\\%ls", dir, name);
    if (make)
        CloseHandle(CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL));
    return path;
}
static void try(const char *what, const wchar_t *name, ULONG flag, const wchar_t *verb)
{
    SHELLEXECUTEINFOW info = { sizeof(info) };
    BOOL ok;
    DWORD error;
    int i;
    DeleteFileW(mark);
    info.fMask = SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC | flag;
    info.lpFile = name;
    info.lpVerb = verb;
    info.nShow = SW_HIDE;
    SetLastError(0);
    ok = ShellExecuteExW(&info);
    error = GetLastError();
    for (i = 0; i < 30 && GetFileAttributesW(mark) == INVALID_FILE_ATTRIBUTES; i++)
        Sleep(ok ? 100 : 20);
    printf("%s%s: ok=%d", what, flag ? "+id" : "", ok != 0);
    if (!ok)
        printf(" err=%lu", error);
    printf(" ran=%d\n", GetFileAttributesW(mark) != INVALID_FILE_ATTRIBUTES);
}
int main(int argc, char **argv)
{
    static const ULONG flags[] = { 0, SEE_MASK_INVOKEIDLIST };
    wchar_t command[2 * MAX_PATH];
    int i;
    setvbuf(stdout, NULL, _IONBF, 0);
    GetModuleFileNameW(NULL, self, MAX_PATH);
    /* Not the temp folder, which is on the live CD in our guest and can't be written to. */
    wcscpy(dir, L"C:\\modrun-shexecid");
    if (!CreateDirectoryW(dir, NULL) && GetLastError() != ERROR_ALREADY_EXISTS)
        return printf("no folder: %lu\n", GetLastError());
    _snwprintf(mark, MAX_PATH, L"%ls\\started", dir);
    if (argc > 1 && !strcmp(argv[1], "/mark")) {
        CloseHandle(CreateFileW(mark, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL));
        return 0;
    }
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    _snwprintf(command, 2 * MAX_PATH, L"\"%ls\" /mark \"%%1\"", self);
    set(L"shexecid", NULL, L"URL:shexecid");
    set(L"shexecid", L"URL Protocol", L"");
    set(L"shexecid\\shell\\open\\command", NULL, command);
    set(L".shexeck", NULL, L"shexecid.file");
    set(L"shexecid.file\\shell\\open\\command", NULL, command);
    for (i = 0; i < 2; i++) {
        try("address", L"shexecid:somewhere", flags[i], NULL);
        try("known", file(L"a.shexeck", TRUE), flags[i], NULL);
        try("known-open", file(L"a.shexeck", TRUE), flags[i], L"open");
        try("unknown", file(L"a.shexecu", TRUE), flags[i], NULL);
        try("missing", file(L"none.shexeck", FALSE), flags[i], NULL);
        try("no-verb", file(L"a.shexeck", TRUE), flags[i], L"shexecidnone");
    }
    RegDeleteTreeW(HKEY_CURRENT_USER, L"Software\\Classes\\shexecid");
    RegDeleteTreeW(HKEY_CURRENT_USER, L"Software\\Classes\\.shexeck");
    RegDeleteTreeW(HKEY_CURRENT_USER, L"Software\\Classes\\shexecid.file");
    printf("probe done\n");
    return 0;
}
