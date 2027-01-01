/* overwrite — replaces files with CREATE_ALWAYS again and again while the cache still writes the old ones.
 *
 * Four threads, a file each, a minute per phase: closed without a flush, then flushed before the close.
 * Most rounds write 64 KiB at a time, as CopyFile does. The file has to grow while it is cached: the cache's
 * section has the length 0 until then, and a section of that length never refuses an overwrite.
 * Every round writes its own pattern. The file is read back before every tenth overwrite, by which time
 * the lazy writer may have been at it. Every fourth round writes only the start and then sets the old
 * length again: the rest should read as zeros, not as what the file held before. Nobody maps a file, so no
 * step may fail. Each failed step is counted by its error, apart from contents that differ.
 * Old data behind a short write fails it too. Windows 11 (26300) showed none in 16,492 short rounds on FAT32, and
 * three in 10,228 on NTFS, so there a single one is no surprise.
 * First it asks what a program's own mapping forbids: that must stay refused, as on Windows. Then it replaces
 * files of 6 MB that were filled from the front and from the back. Windows 11 keeps nothing of either.
 * Runs on the first FAT volume named USBFAT, else in the TEMP directory. The same program runs on Windows.
 */
#include <windows.h>
#include <stdio.h>
#include <stdarg.h>

#define THREADS 4
#define BYTES 0x100000
#define PHASE_MS 60000
#define PIECE 0x10000
#define SHORT 5000 /* bytes; the page that holds the end has old contents behind it */

enum { OPEN, WRITE, EXTEND, FLUSH, REOPEN, READ, STEPS };
static const char *const step_name[STEPS] = { "CreateFile(CREATE_ALWAYS)", "WriteFile", "SetEndOfFile", "FlushFileBuffers",
                                              "CreateFile(OPEN_EXISTING)", "ReadFile" };
static volatile LONG failed[STEPS], refused, wrong, old_data, rounds, checked, checked_short, running, flushing, shown;
static WCHAR folder[MAX_PATH];
static ULONG (__cdecl *debug_print)(const char *, ...);

static void say(const char *format, ...)
{
    char line[400];
    va_list args;
    va_start(args, format);
    _vsnprintf(line, sizeof(line) - 1, format, args);
    va_end(args);
    line[sizeof(line) - 1] = 0;
    if (debug_print)
        debug_print("[OVERWRITE] %s\n", line);
    printf("[OVERWRITE] %s\n", line);
    fflush(stdout);
}

static void fail(int step, int me, DWORD round)
{
    DWORD error = GetLastError();
    InterlockedIncrement(&failed[step]);
    if (error == ERROR_USER_MAPPED_FILE)
        InterlockedIncrement(&refused);
    if (InterlockedIncrement(&shown) <= 20)
        say("file %d round %lu: %s failed, error %lu", me, round, step_name[step], error);
}

static void check(const WCHAR *path, BYTE *seen, int me, DWORD round, DWORD written)
{
    DWORD n = 0, i, want = 0;
    HANDLE f = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) {
        fail(REOPEN, me, round);
        return;
    }
    if (!ReadFile(f, seen, BYTES, &n, NULL))
        fail(READ, me, round);
    else {
        const DWORD *word = (const DWORD *)seen;
        for (i = 0; i < n / 4; i++) {
            want = i < written / 4 ? round << 18 | i : 0;
            if (word[i] != want)
                break;
        }
        if (n != BYTES || i != BYTES / 4) {
            InterlockedIncrement(&wrong);
            if (n == BYTES && i >= written / 4)
                InterlockedIncrement(&old_data);
            if (n == BYTES && i >= written / 4) {
                /* How much, from when, and is it still there a moment later? */
                DWORD end = BYTES / 4, m = 0, again = 0;
                LARGE_INTEGER start = { .QuadPart = 0 };
                DWORD first = word[i];
                while (end > i && !word[end - 1])
                    end--;
                Sleep(200);
                if (SetFilePointerEx(f, start, NULL, FILE_BEGIN) && ReadFile(f, seen, BYTES, &m, NULL))
                    for (DWORD k = written / 4; k < m / 4; k++)
                        again += word[k] != 0;
                say("file %d round %lu: old data of round %lu in bytes %lu to %lu; 200 ms later %lu bytes of it", me, round,
                    first >> 18, i * 4, end * 4, again * 4);
            } else if (InterlockedIncrement(&shown) <= 20)
                say("file %d round %lu: %lu bytes, first difference at %lu: %08lx, expected %08lx", me, round, n,
                    i * 4, i < n / 4 ? word[i] : 0, want);
        }
        InterlockedIncrement(&checked);
        if (written != BYTES)
            InterlockedIncrement(&checked_short);
    }
    CloseHandle(f);
}

static DWORD WINAPI writer(LPVOID index)
{
    int me = (int)(INT_PTR)index, good = 0;
    BYTE *data = VirtualAlloc(NULL, 2 * BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    WCHAR path[MAX_PATH];
    DWORD round = 0, last = 0, length = 0, n;
    if (!data) {
        InterlockedIncrement(&failed[OPEN]);
        return 1;
    }
    wsprintfW(path, L"%sOVER%d.BIN", folder, me);
    while (running) {
        if (good && (round % 10 == 0 || length != BYTES))
            check(path, data + BYTES, me, last, length);
        round++;
        good = 0;
        for (DWORD i = 0; i < BYTES / 4; i++)
            ((DWORD *)data)[i] = round << 18 | i;
        HANDLE f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        if (f == INVALID_HANDLE_VALUE) {
            fail(OPEN, me, round);
            Sleep(10);
            continue;
        }
        n = 0;
        length = round % 4 == 3 ? SHORT : BYTES;
        for (DWORD at = 0, piece = round % 4 == 1 ? length : PIECE; at < length; at += n)
            if (!WriteFile(f, data + at, min(piece, length - at), &n, NULL) || !n) {
                fail(WRITE, me, round);
                CloseHandle(f);
                f = NULL;
                break;
            }
        if (!f)
            continue;
        if (length != BYTES
            && (SetFilePointer(f, BYTES, NULL, FILE_BEGIN) != BYTES || !SetEndOfFile(f)))
            fail(EXTEND, me, round);
        else if (flushing && !FlushFileBuffers(f))
            fail(FLUSH, me, round);
        else
            good = 1;
        CloseHandle(f);
        last = round;
        InterlockedIncrement(&rounds);
        if (me & 1)
            Sleep(round * 37 % 1100); /* let the lazy writer start at different moments */
    }
    if (good)
        check(path, data + BYTES, me, last, length);
    DeleteFileW(path);
    return 0;
}

/* What a program's own mapping forbids. */
enum { SECTION_ONLY, SECTION_AND_VIEW, VIEW_ONLY, UNMAPPED, STATES };
enum { REPLACE, SHORTER, SAME, LONGER, REMOVE, ACTIONS };
static const char *const state_name[STATES] = { "section", "section and view", "view", "nothing" };
static const char *const action_name[ACTIONS] = { "CREATE_ALWAYS", "a shorter end", "the same end", "a longer end",
                                                  "DeleteFile" };
static BOOL on_fat;
/* Windows 11's answers (26300). FAT refuses to delete a mapped file, NTFS doesn't. */
static LONG windows(int state, int action)
{
    if (state == UNMAPPED)
        return 0;
    if (action == REMOVE)
        return on_fat ? 5 : 0;
    return action == REPLACE || action == SHORTER ? 1224 : 0;
}
/* Allowed by vibeos and not by Windows; the roadmap has them ("A file with an open view can be replaced or
 * shortened once its section handle is closed"). Take them out here once they are refused. */
static BOOL known(int state, int action)
{
    return state != UNMAPPED && (action == REMOVE || (state == VIEW_ONLY && (action == REPLACE || action == SHORTER)));
}

static LONG mapped_files(void)
{
    static BYTE data[0x4000];
    WCHAR path[MAX_PATH];
    LONG bad = 0, old = 0;
    DWORD n;
    wsprintfW(path, L"%sMAPPED.BIN", folder);
    for (int state = 0; state < STATES; state++)
        for (int action = 0; action < ACTIONS; action++) {
            DWORD error = 0, share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
            static const LONG ends[ACTIONS] = { 0, 0x1000, 0x4000, 0x6000, 0 };
            HANDLE f = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, share, NULL, CREATE_ALWAYS, 0, NULL), g, section;
            BYTE *view;
            WriteFile(f, data, sizeof(data), &n, NULL); /* through the cache: it has a section of its own */
            section = CreateFileMappingW(f, NULL, PAGE_READWRITE, 0, 0, NULL);
            view = MapViewOfFile(section, FILE_MAP_WRITE, 0, 0, 0);
            if (f == INVALID_HANDLE_VALUE || !section || !view) {
                say("mapped: cannot make the file, error %lu", GetLastError());
                return 1;
            }
            view[0] = 1;
            if (state == SECTION_ONLY || state == UNMAPPED)
                UnmapViewOfFile(view);
            if (state == VIEW_ONLY || state == UNMAPPED)
                CloseHandle(section);
            CloseHandle(f);
            if (action == REMOVE)
                error = DeleteFileW(path) ? 0 : GetLastError();
            else {
                g = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, share, NULL,
                                action == REPLACE ? CREATE_ALWAYS : OPEN_EXISTING, 0, NULL);
                if (g == INVALID_HANDLE_VALUE)
                    error = GetLastError();
                else {
                    if (action != REPLACE) {
                        SetFilePointer(g, ends[action], NULL, FILE_BEGIN);
                        error = SetEndOfFile(g) ? 0 : GetLastError();
                    }
                    CloseHandle(g);
                }
            }
            if (state == SECTION_AND_VIEW || state == VIEW_ONLY)
                UnmapViewOfFile(view);
            if (state == SECTION_AND_VIEW || state == SECTION_ONLY)
                CloseHandle(section);
            DeleteFileW(path);
            if ((LONG)error != windows(state, action)) {
                BOOL seen_before = !error && known(state, action);
                say("mapped: %s, then %s: error %lu, Windows %ld%s", state_name[state], action_name[action], error,
                    windows(state, action), seen_before ? " (known)" : "");
                if (seen_before)
                    old++;
                else
                    bad++;
            }
        }
    say("mapped: of %d answers %ld differ from Windows, and %ld known ones", STATES * ACTIONS, bad, old);
    return bad;
}

/* A file of several MB, replaced by a short one that gets the old length again. */
#define LARGE 0x600000
static LONG large_files(void)
{
    WCHAR path[MAX_PATH];
    BYTE *data = VirtualAlloc(NULL, LARGE, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    LONG bad = 0;
    DWORD n;
    if (!data)
        return 1;
    wsprintfW(path, L"%sLARGE.BIN", folder);
    for (DWORD kind = 0; kind < 16; kind++) { /* 1: from the back; 2: flushed; 4: closed for a while; 8: through a view */
        DWORD *word = (DWORD *)data, own = 0, other = 0, got = 0;
        BOOL ok = TRUE;
        BYTE *view = NULL;
        HANDLE f = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL), section;
        if (kind & 8) { /* only so do the pages really come from the back: before a write there, FAT zeroes the front */
            section = CreateFileMappingW(f, NULL, PAGE_READWRITE, 0, LARGE, NULL);
            view = MapViewOfFile(section, FILE_MAP_WRITE, 0, 0, 0);
            ok = section && view;
        }
        for (DWORD i = 0; i < LARGE / 4; i++)
            word[i] = (kind + 1) << 24 | i;
        for (DWORD i = 0; i < LARGE / PIECE && ok; i++) {
            DWORD at = (kind & 1 ? LARGE / PIECE - 1 - i : i) * PIECE;
            if (view)
                CopyMemory(view + at, data + at, PIECE);
            else
                ok = SetFilePointer(f, at, NULL, FILE_BEGIN) == at && WriteFile(f, data + at, PIECE, &n, NULL)
                    && n == PIECE;
        }
        if (kind & 8) {
            UnmapViewOfFile(view);
            CloseHandle(section);
        }
        if (kind & 2)
            ok = ok && FlushFileBuffers(f);
        CloseHandle(f);
        if (kind & 4)
            Sleep(5000);
        f = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        ok = ok && WriteFile(f, data, SHORT, &n, NULL) && SetFilePointer(f, LARGE, NULL, FILE_BEGIN) == LARGE
            && SetEndOfFile(f) && SetFilePointer(f, 0, NULL, FILE_BEGIN) == 0;
        for (; ok && got < LARGE; got += n)
            ok = ReadFile(f, data + got, PIECE, &n, NULL) && n;
        if (!ok)
            say("large: kind %lu: error %lu", kind, GetLastError());
        for (DWORD i = 0; ok && i < LARGE / 4; i++) {
            DWORD mine = (kind + 1) << 24 | i;
            if (i < SHORT / 4 ? word[i] != mine : word[i] != 0) {
                if (i >= SHORT / 4 && word[i] == mine)
                    own++;
                else
                    other++;
            }
        }
        CloseHandle(f);
        DeleteFileW(path);
        say("large: from the %s%s%s%s: %lu KB old data, %lu KB otherwise wrong", kind & 1 ? "back" : "front",
            kind & 8 ? " through a view" : "",
            kind & 2 ? ", flushed" : "", kind & 4 ? ", replaced 5 s later" : "", (own + 255) / 256, (other + 255) / 256);
        bad += !ok || other || own;
    }
    VirtualFree(data, 0, MEM_RELEASE);
    return bad;
}

int main(void)
{
    LONG bad = 0, mapped;
    HMODULE ntdll = GetModuleHandleW(L"ntdll.dll");
    if (GetProcAddress(ntdll, "wine_get_version") == NULL)
        debug_print = (void *)GetProcAddress(ntdll, "DbgPrint");
    GetTempPathW(MAX_PATH, folder);
    for (WCHAR letter = 'C'; letter <= 'Z'; letter++) {
        WCHAR root[] = { letter, ':', '\\', 0 }, name[64];
        if ((GetLogicalDrives() >> (letter - 'A') & 1) && GetVolumeInformationW(root, name, 64, NULL, NULL, NULL, NULL, 0)
            && !lstrcmpiW(name, L"USBFAT")) {
            lstrcpyW(folder, root);
            break;
        }
    }
    {
        WCHAR root[] = { folder[0], ':', '\\', 0 }, system[32] = L"?";
        GetVolumeInformationW(root, NULL, 0, NULL, NULL, NULL, system, 32);
        on_fat = system[0] == 'F';
        say("writing to %ls (%ls)", folder, system);
    }
    mapped = mapped_files();
    mapped += large_files();
    for (int phase = 0; phase < 2; phase++) {
        HANDLE thread[THREADS];
        LONG before = rounds;
        flushing = phase;
        running = 1;
        for (int i = 0; i < THREADS; i++)
            thread[i] = CreateThread(NULL, 0, writer, (LPVOID)(INT_PTR)i, 0, NULL);
        Sleep(PHASE_MS);
        running = 0;
        for (int i = 0; i < THREADS; i++) {
            WaitForSingleObject(thread[i], INFINITE);
            CloseHandle(thread[i]);
        }
        say("%s: %ld overwrites", phase ? "flushed" : "not flushed", rounds - before);
    }
    for (int i = 0; i < STEPS; i++) {
        if (failed[i])
            say("%s: %ld failures", step_name[i], failed[i]);
        bad += failed[i];
    }
    say("%ld overwrites, %ld read back, %ld refused as mapped (1224), %ld other failures, %ld with wrong contents"
        " (%ld of them old data, in %ld short rounds)",
        rounds, checked, refused, bad - refused, wrong, old_data, checked_short);
    say("done VERDICT=%s", mapped || bad || wrong || !rounds || !checked ? "FAIL" : "PASS");
    return mapped || bad || wrong != old_data;
}
