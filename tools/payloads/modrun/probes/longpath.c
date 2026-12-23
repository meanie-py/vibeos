/* modrun probe: a delete given a path that is too long reports an error, and deletes nothing.
 * The folders are made under C:, the guest's scratch disk, through \\?\ names. Each call runs in
 * a child process, so that a fault is a result, not the end. */
#include <windows.h>
#include <shellapi.h>
#include <stdio.h>
#include <string.h>

#define BASE L"C:\\modrunlong"
static wchar_t part[121], deep[700], file[700];

static BOOL exists(const wchar_t *path) { return GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES; }

/* C:\modrunlong\<120>\<120>\<120>\keep.txt: each name is fine, the third folder's path is not. */
static BOOL make_tree(void)
{
    HANDLE h;
    int i;
    for (i = 0; i < 120; i++)
        part[i] = L'a' + i % 26;
    wcscpy(deep, L"\\\\?\\" BASE);
    CreateDirectoryW(deep, NULL);
    for (i = 0; i < 3; i++) {
        wcscat(deep, L"\\");
        wcscat(deep, part);
        if (!CreateDirectoryW(deep, NULL) && GetLastError() != ERROR_ALREADY_EXISTS)
            return FALSE;
    }
    wcscpy(file, deep);
    wcscat(file, L"\\keep.txt");
    h = CreateFileW(file, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (h == INVALID_HANDLE_VALUE)
        return FALSE;
    CloseHandle(h);
    return TRUE;
}

static void run(const char *what, const wchar_t *command)
{
    wchar_t line[1200];
    STARTUPINFOW si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    DWORD code = 0;
    wcscpy(line, command);
    if (!CreateProcessW(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        printf("%s: no child, err=%lu\n", what, GetLastError());
        return;
    }
    if (WaitForSingleObject(pi.hProcess, 60000) == WAIT_TIMEOUT)
        TerminateProcess(pi.hProcess, 99);
    WaitForSingleObject(pi.hProcess, 5000);
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    printf("%s: exit=0x%lx kept=%d\n", what, code, exists(file));
}

/* 1 = the call succeeded, 0 = it failed as it should. */
static int child(const wchar_t *what)
{
    static wchar_t text[4000];
    int i;
    if (!wcscmp(what, L"group")) {
        BOOL (WINAPI *create)(LPCWSTR, BOOL) =
            (void *)GetProcAddress(LoadLibraryW(L"userenv.dll"), MAKEINTRESOURCEA(102));
        for (i = 0; i < 2000; i++)
            text[i] = L'g';
        return create(text, FALSE) != 0;
    } else {
        HRESULT (WINAPI *del)(LPCWSTR, DWORD) =
            (void *)GetProcAddress(LoadLibraryW(L"advpack.dll"), "DelNodeW");
        if (!wcscmp(what, L"node-tree"))
            return del(BASE, 0) == S_OK;
        wcscpy(text, BASE L"\\");
        for (i = wcslen(text); i < 3000; i++)
            text[i] = L'n';
        return del(text, 0) == S_OK;
    }
}

int main(void)
{
    int argc;
    wchar_t **argv = CommandLineToArgvW(GetCommandLineW(), &argc);
    wchar_t self[MAX_PATH], line[MAX_PATH + 40];
    static const wchar_t *const what[] = { L"node-long", L"node-tree", L"group" };
    int i;

    setvbuf(stdout, NULL, _IONBF, 0);
    SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    if (argc == 3 && !wcscmp(argv[1], L"child"))
        return child(argv[2]);

    printf("tree=%d\n", make_tree());
    GetModuleFileNameW(NULL, self, MAX_PATH);
    for (i = 0; i < 3; i++) {
        char name[20];
        _snprintf(name, sizeof(name), "%ls", what[i]);
        _snwprintf(line, ARRAYSIZE(line), L"\"%ls\" child %ls", self, what[i]);
        run(name, line);
    }
    run("rd", L"cmd.exe /c rd /s /q " BASE);
    /* Not a length, but the same messages: a name is printed as it is, not as a format. */
    run("move-percent", L"cmd.exe /c move C:\\modrun%s%s%s%s%s%s C:\\modrunlong");
    printf("probe done\n");
    return 0;
}
