/* cuttail — does a file keep its last bytes when it is closed after growing?
 *
 * Closing a file that was extended cuts its cache at the file's real size, which is rarely a
 * whole number of pages. The page holding the last bytes must survive that, also when it was
 * written through a mapped view that is already gone.
 * Verdict: "[CUTTAIL] done VERDICT=PASS". */
#define _WIN32_WINNT 0x0601
#include <windows.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

static const DWORD sizes[] = {5000, 4097, 8191, 8192, 20000, 300000};

/* Grow a file to `size`, fill its last page through a view, close it, and read it back. */
static BOOL keeps_tail(const char *path, DWORD size)
{
    DWORD first = (size - 1) & ~4095u, done, i, wrong = 0;
    static BYTE back[4096];
    BYTE head[16], *view;
    HANDLE file, map;

    file = CreateFileA(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (file == INVALID_HANDLE_VALUE)
        return FALSE;
    SetFilePointer(file, size, NULL, FILE_BEGIN);
    /* The small read gives the file a cache map; only its first page gets mapped there. */
    if (!SetEndOfFile(file) || SetFilePointer(file, 0, NULL, FILE_BEGIN) != 0 ||
        !ReadFile(file, head, sizeof(head), &done, NULL))
    {
        DbgPrint("[CUTTAIL] %lu: setup failed, error %lu\n", size, GetLastError());
        CloseHandle(file);
        return FALSE;
    }
    map = CreateFileMappingA(file, NULL, PAGE_READWRITE, 0, 0, NULL);
    view = map ? MapViewOfFile(map, FILE_MAP_WRITE, 0, 0, 0) : NULL;
    if (!view)
    {
        DbgPrint("[CUTTAIL] %lu: no view, error %lu\n", size, GetLastError());
        CloseHandle(file);
        return FALSE;
    }
    for (i = first; i < size; i++)
        view[i] = (BYTE)(i * 7 + 1);
    UnmapViewOfFile(view);
    CloseHandle(map);
    CloseHandle(file);

    file = CreateFileA(path, GENERIC_READ, 0, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    SetFilePointer(file, first, NULL, FILE_BEGIN);
    if (file == INVALID_HANDLE_VALUE || !ReadFile(file, back, size - first, &done, NULL) || done != size - first)
    {
        DbgPrint("[CUTTAIL] %lu: read back failed, error %lu\n", size, GetLastError());
        CloseHandle(file);
        return FALSE;
    }
    CloseHandle(file);
    for (i = first; i < size; i++)
        wrong += back[i - first] != (BYTE)(i * 7 + 1);
    DbgPrint("[CUTTAIL] %lu bytes: %lu of the last page's %lu are wrong\n", size, wrong, size - first);
    return wrong == 0;
}

/* A path for the test file on a disk that can be written: the amd64 live CD's Windows folder
 * can't, and there the harness's FAT disk is C:. GetTempFileName creates the file. */
static BOOL test_path(char *path)
{
    char dir[MAX_PATH];

    GetWindowsDirectoryA(dir, MAX_PATH);
    return GetTempFileNameA(dir, "tst", 0, path) || GetTempFileNameA("C:\\", "tst", 0, path);
}

int __cdecl main(void)
{
    char path[MAX_PATH];
    int i, failures = 0;

    if (!test_path(path))
    {
        DbgPrint("[CUTTAIL] done VERDICT=FAIL: no test file, error %lu\n", GetLastError());
        return 1;
    }
    DbgPrint("[CUTTAIL] file %s\n", path);
    for (i = 0; i < (int)(sizeof(sizes) / sizeof(sizes[0])); i++)
        failures += !keeps_tail(path, sizes[i]);
    DeleteFileA(path);
    DbgPrint("[CUTTAIL] done VERDICT=%s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures;
}
