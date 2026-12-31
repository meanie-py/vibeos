/* flushgrow — a file grows by exactly 1 MB between two flushes, or between two cuts.
 *
 * After a flush every changed page is on the disk, which is read underneath the file system. After a
 * cut a file that grows again reads as zeros. Every page starts with a tag that names it.
 * "flushgrow <folder>" runs the cuts alone in that folder.
 * Verdict: "[FLUSHGROW] done VERDICT=PASS". */
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <winioctl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

#define MB 0x100000u
#define PAGE 4096u
#define SIZE_MB 6
#define DISK_MB 64
typedef struct { char name[8]; ULONG file, page, turn, check; } TAG;

/* How many of the file's pages from `first`, `count` of them, are on the disk as of `turn`. */
static ULONG on_disk(ULONG file, ULONG first, ULONG count, ULONG turn)
{
    static BYTE seen[SIZE_MB * MB / PAGE];
    BYTE *buf = VirtualAlloc(NULL, MB, MEM_COMMIT, PAGE_READWRITE);
    ULONG n = 0, at, i, drive;
    char path[] = "\\\\.\\PhysicalDrive0";

    ZeroMemory(seen, sizeof(seen));
    for (drive = 0; drive < 4; drive++)
    {
        HANDLE disk;
        DWORD got;

        path[17] = '0' + drive;
        disk = CreateFileA(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
        if (disk == INVALID_HANDLE_VALUE)
            continue;
        for (at = 0; at < DISK_MB && ReadFile(disk, buf, MB, &got, NULL) && got; at++)
            for (i = 0; i + sizeof(TAG) <= got; i += 512)
            {
                TAG *t = (TAG *)(buf + i);
                if (!memcmp(t->name, "FLUSHGRW", 8) && t->file == file && t->turn == turn && t->page < sizeof(seen) &&
                    t->check == (t->file ^ t->page * 31 ^ t->turn))
                    seen[t->page] = 1;
            }
        CloseHandle(disk);
    }
    VirtualFree(buf, 0, MEM_RELEASE);
    for (i = first; i < first + count; i++)
        n += seen[i];
    return n;
}

/* The file's first `mbs` megabytes through a view. */
static BYTE *view_of(HANDLE h, ULONG mbs)
{
    HANDLE map = CreateFileMappingA(h, NULL, PAGE_READWRITE, 0, mbs * MB, NULL);
    BYTE *view = map ? MapViewOfFile(map, FILE_MAP_WRITE, 0, 0, 0) : NULL;

    if (!view)
        DbgPrint("[FLUSHGROW] no view of %lu MB, error %lu\n", mbs, GetLastError());
    if (map)
        CloseHandle(map);
    return view;
}

/* Tag every page of one megabyte. */
static BOOL change(HANDLE h, ULONG mbs, ULONG file, ULONG mb, ULONG turn)
{
    BYTE *view = view_of(h, mbs);
    ULONG page;

    if (!view)
        return FALSE;
    for (page = mb * MB / PAGE; page < (mb + 1) * MB / PAGE; page++)
    {
        TAG t = {{'F', 'L', 'U', 'S', 'H', 'G', 'R', 'W'}, file, page, turn, file ^ page * 31 ^ turn};
        CopyMemory(view + page * PAGE, &t, sizeof(t));
    }
    return UnmapViewOfFile(view);
}

static HANDLE new_file(const char *root, ULONG file, char *path)
{
    HANDLE h;

    wsprintfA(path, "%sgrow%lu.bin", root, file);
    h = CreateFileA(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (h == INVALID_HANDLE_VALUE)
        DbgPrint("[FLUSHGROW] can't create %s, error %lu\n", path, GetLastError());
    return h;
}

/* Change and flush one megabyte after the other. Returns the pages missing on the disk. */
static ULONG flushes(const char *root, ULONG file, BOOL backwards)
{
    char path[MAX_PATH];
    ULONG step, missing = 0;
    HANDLE h = new_file(root, file, path);

    if (h == INVALID_HANDLE_VALUE)
        return 1;
    for (step = 0; step < SIZE_MB; step++)
    {
        ULONG mb = backwards ? SIZE_MB - 1 - step : step, found;
        BOOL ok = change(h, SIZE_MB, file, mb, 1) && FlushFileBuffers(h);

        found = on_disk(file, mb * MB / PAGE, MB / PAGE, 1);
        DbgPrint("[FLUSHGROW] file %lu, MB %lu changed, flush %d: %lu of its %u pages are on the disk\n", file, mb, ok, found, MB / PAGE);
        missing += MB / PAGE - found + !ok;
    }
    CloseHandle(h);
    DeleteFileA(path);
    return missing;
}

static BOOL set_size(HANDLE h, ULONG size)
{
    if (SetFilePointer(h, size, NULL, FILE_BEGIN) == size && SetEndOfFile(h))
        return TRUE;
    DbgPrint("[FLUSHGROW] can't set the size %lu, error %lu\n", size, GetLastError());
    return FALSE;
}

/* The pages of the file's first `mbs` megabytes past its first page that aren't zero; all of them without a view. */
static ULONG not_zero(HANDLE h, ULONG mbs)
{
    BYTE *view = view_of(h, mbs);
    ULONG page, i, n = 0;

    if (!view)
        return mbs * MB / PAGE;
    for (page = 1; page < mbs * MB / PAGE; page++)
    {
        for (i = 0; i < PAGE && !view[page * PAGE + i]; i++)
            ;
        n += i < PAGE;
    }
    UnmapViewOfFile(view);
    return n;
}

/* A new file changed from its last megabyte to its first, then cut and grown again. */
static ULONG cut_from_the_back(const char *root, ULONG file, BOOL cached)
{
    char path[MAX_PATH];
    HANDLE h = new_file(root, file, path);
    ULONG mb, old = SIZE_MB * MB / PAGE;
    BYTE byte;
    DWORD done;
    BOOL ok = h != INVALID_HANDLE_VALUE && set_size(h, SIZE_MB * MB);

    for (mb = SIZE_MB; ok && mb-- > 0;)
        ok = change(h, SIZE_MB, file, mb, 1);
    if (ok && cached)
        ok = SetFilePointer(h, 0, NULL, FILE_BEGIN) == 0 && ReadFile(h, &byte, 1, &done, NULL);
    if (ok && set_size(h, PAGE) && set_size(h, SIZE_MB * MB))
        old = not_zero(h, SIZE_MB);
    DbgPrint("[FLUSHGROW] file %lu%s, changed from the back, cut to a page and grown again: %lu pages aren't zero\n",
             file, cached ? " (cached)" : "", old);
    if (h != INVALID_HANDLE_VALUE)
        CloseHandle(h);
    DeleteFileA(path);
    return old;
}

/* The file is 1 MB longer each time, all of it changed, then cut to one page and grown again. With
 * `cached` it also has a cache map. Returns the pages past the cut that aren't zero. */
static ULONG cuts(const char *root, ULONG file, BOOL cached)
{
    char path[MAX_PATH];
    ULONG mbs, wrong = 0;
    HANDLE h = new_file(root, file, path);

    if (h == INVALID_HANDLE_VALUE)
        return 1;
    for (mbs = 1; mbs <= SIZE_MB; mbs++)
    {
        ULONG mb, old;
        BYTE byte;
        DWORD done;

        if (!set_size(h, mbs * MB))
            return wrong + 1;
        if (cached && (SetFilePointer(h, 0, NULL, FILE_BEGIN) || !ReadFile(h, &byte, 1, &done, NULL)))
            return wrong + 1;
        for (mb = 0; mb < mbs; mb++)
            if (!change(h, mbs, file, mb, mbs))
                return wrong + 1;
        if (!set_size(h, PAGE) || !set_size(h, mbs * MB))
            return wrong + 1;
        old = not_zero(h, mbs);
        DbgPrint("[FLUSHGROW] file %lu%s, %lu MB cut to a page and grown again: %lu pages aren't zero\n", file,
                 cached ? " (cached)" : "", mbs, old);
        wrong += old;
    }
    CloseHandle(h);
    DeleteFileA(path);
    return wrong;
}

int __cdecl main(int argc, char **argv)
{
    char root[MAX_PATH] = "C:\\", label[MAX_PATH];
    ULONG missing = 0, wrong, back = 0;

    if (argc > 1)
        lstrcpynA(root, argv[1], MAX_PATH);
    else
        for (; root[0] <= 'Z'; root[0]++)
            if (GetVolumeInformationA(root, label, MAX_PATH, NULL, NULL, NULL, NULL, 0) && !lstrcmpiA(label, "FLUSHGROW"))
                break;
    if (root[0] > 'Z')
    {
        DbgPrint("[FLUSHGROW] done VERDICT=FAIL: no volume FLUSHGROW\n");
        return 1;
    }
    if (argc < 2)
        missing = flushes(root, 1, FALSE) + flushes(root, 2, TRUE);
    wrong = cuts(root, 3, FALSE);
    wrong += cuts(root, 4, TRUE);
    back |= cut_from_the_back(root, 5, FALSE);
    back |= cut_from_the_back(root, 6, TRUE);
    DbgPrint("[FLUSHGROW] from the back: %s (for information)\n", back ? "not all zero" : "all zero");
    DbgPrint("[FLUSHGROW] done VERDICT=%s missing=%lu notzero=%lu\n", missing || wrong ? "FAIL" : "PASS", missing, wrong);
    return missing || wrong;
}
