/*
 * flushclose - a file is flushed while the last user of its cache goes away.
 *
 * Every thread writes a file and closes it at the moment the lazy writer is likely to be busy with it, opens it
 * again and flushes it without reading or writing, so that this open never has the file cached itself. Then it
 * makes the file shorter in the same way, and reads it back. The kernel must neither stop nor report an
 * assertion, and the contents must be right.
 *
 * Two more threads keep caching small files of their own, so that memory the cache has given back is soon used
 * for something else.
 *
 * On a volume of its own (USBFAT) it then locks and dismounts the volume right after such a flush, and reads the
 * file back from the volume mounted anew.
 *
 * Runs on the first FAT volume named USBFAT, else in the TEMP directory. "flushclose.exe <seconds>" sets the
 * length, 120 s otherwise.
 */
#include <windows.h>
#include <winioctl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>

#define THREADS 8
#define OTHERS 2
#define BYTES 0x80000
#define PIECE 0x10000
#define SHORTER 0x50000

static WCHAR folder[MAX_PATH];
static ULONG(__cdecl *debug_print)(const char *, ...);
static volatile LONG running = 1, rounds, bad;

static void say(const char *format, ...)
{
    char line[300];
    va_list args;
    va_start(args, format);
    _vsnprintf(line, sizeof(line) - 1, format, args);
    va_end(args);
    line[sizeof(line) - 1] = 0;
    if (debug_print)
        debug_print("[FLUSHCLOSE] %s\n", line);
    printf("[FLUSHCLOSE] %s\n", line);
    fflush(stdout);
}

static void failed(const char *step, int me, DWORD round, DWORD detail)
{
    if (InterlockedIncrement(&bad) <= 20)
        say("file %d round %lu: %s, %lu", me, round, step, detail);
}

static DWORD WINAPI worker(LPVOID index)
{
    int me = (int)(INT_PTR)index;
    DWORD *data = VirtualAlloc(NULL, 2 * BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    DWORD *seen = data + BYTES / 4, round = 0, n;
    WCHAR path[MAX_PATH];
    if (!data) {
        failed("no memory", me, 0, GetLastError());
        return 1;
    }
    wsprintfW(path, L"%sFLUSHCL%d.BIN", folder, me);
    while (running) {
        BOOL good = TRUE;
        HANDLE f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        round++;
        if (f == INVALID_HANDLE_VALUE) {
            failed("create", me, round, GetLastError());
            Sleep(10);
            continue;
        }
        for (DWORD i = 0; i < BYTES / 4; i++)
            data[i] = round << 17 | i;
        for (DWORD at = 0; good && at < BYTES; at += PIECE)
            good = WriteFile(f, (BYTE *)data + at, PIECE, &n, NULL) && n == PIECE;
        if (!good)
            failed("write", me, round, GetLastError());
        Sleep((round * 37 + me * 131) % 1100); /* the lazy writer starts once a second */
        CloseHandle(f);

        f = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, OPEN_EXISTING, 0, NULL);
        if (f == INVALID_HANDLE_VALUE) {
            failed("open", me, round, GetLastError());
            continue;
        }
        if (!FlushFileBuffers(f))
            failed("flush", me, round, GetLastError());
        if (SetFilePointer(f, SHORTER, NULL, FILE_BEGIN) != SHORTER || !SetEndOfFile(f))
            failed("shorten", me, round, GetLastError());
        SetFilePointer(f, 0, NULL, FILE_BEGIN);
        if (!ReadFile(f, seen, BYTES, &n, NULL) || n != SHORTER)
            failed("length", me, round, n);
        else if (good && memcmp(seen, data, SHORTER))
            failed("wrong contents", me, round, 0);
        CloseHandle(f);
        InterlockedIncrement(&rounds);
    }
    DeleteFileW(path);
    return 0;
}

static DWORD WINAPI other(LPVOID index)
{
    BYTE data[4096] = { 1 };
    WCHAR path[MAX_PATH];
    DWORD n;
    wsprintfW(path, L"%sOTHER%d.BIN", folder, (int)(INT_PTR)index);
    while (running) {
        HANDLE f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        if (f == INVALID_HANDLE_VALUE || !WriteFile(f, data, sizeof(data), &n, NULL))
            failed("other file", (int)(INT_PTR)index, 0, GetLastError());
        Sleep(20);
        CloseHandle(f);
    }
    DeleteFileW(path);
    return 0;
}

/* write, close, flush, lock at once, dismount, compare */
static void lock_volume(void)
{
    static DWORD data[0x10000], seen[0x10000];
    WCHAR path[MAX_PATH], device[] = L"\\\\.\\C:";
    DWORD n, refused = 0, never = 0, wrong = 0;
    int round;
    device[4] = folder[0];
    wsprintfW(path, L"%sFLUSHVOL.BIN", folder);
    for (round = 1; round <= 40; round++) {
        int tries;
        HANDLE v, f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        for (n = 0; n < 0x10000; n++)
            data[n] = round << 17 | n;
        if (!WriteFile(f, data, sizeof(data), &n, NULL))
            failed("write", -1, round, GetLastError());
        Sleep(round * 137 % 1100);
        CloseHandle(f);
        f = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, OPEN_EXISTING, 0, NULL);
        if (!FlushFileBuffers(f))
            failed("flush", -1, round, GetLastError());
        CloseHandle(f);

        v = CreateFileW(device, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                        OPEN_EXISTING, 0, NULL);
        for (tries = 0; tries < 20 && !DeviceIoControl(v, FSCTL_LOCK_VOLUME, NULL, 0, NULL, 0, &n, NULL); tries++)
            Sleep(100);
        refused += tries > 0;
        never += tries == 20;
        if (tries < 20) {
            if (!DeviceIoControl(v, FSCTL_DISMOUNT_VOLUME, NULL, 0, NULL, 0, &n, NULL))
                failed("dismount", -1, round, GetLastError());
            DeviceIoControl(v, FSCTL_UNLOCK_VOLUME, NULL, 0, NULL, 0, &n, NULL);
        }
        CloseHandle(v);

        f = CreateFileW(path, GENERIC_READ, 0, NULL, OPEN_EXISTING, 0, NULL);
        if (!ReadFile(f, seen, sizeof(seen), &n, NULL) || n != sizeof(seen) || memcmp(seen, data, sizeof(data)))
            wrong++;
        CloseHandle(f);
    }
    DeleteFileW(path);
    say("volume: %d rounds, lock refused at first in %lu, never granted in %lu, wrong contents in %lu", round - 1,
        refused, never, wrong);
    InterlockedExchangeAdd(&bad, never + wrong);
}

int main(int argc, char **argv)
{
    HANDLE thread[THREADS + OTHERS];
    WCHAR root[] = L"C:\\", name[MAX_PATH], system[32] = L"?";
    BOOL own = FALSE;
    DWORD seconds = argc > 1 ? atoi(argv[1]) : 120;
    debug_print = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "DbgPrint");
    GetTempPathW(MAX_PATH, folder);
    for (; root[0] <= L'Z'; root[0]++)
        if (GetVolumeInformationW(root, name, MAX_PATH, NULL, NULL, NULL, system, 32) && !lstrcmpiW(name, L"USBFAT")) {
            lstrcpyW(folder, root);
            own = TRUE;
            break;
        }
    say("%d files in %ls for %lu s", THREADS, folder, seconds);
    for (int i = 0; i < THREADS + OTHERS; i++)
        thread[i] = CreateThread(NULL, 0, i < THREADS ? worker : other, (LPVOID)(INT_PTR)i, 0, NULL);
    Sleep(seconds * 1000);
    running = 0;
    WaitForMultipleObjects(THREADS + OTHERS, thread, TRUE, INFINITE);
    if (own)
        lock_volume();
    say("%ld rounds, %ld failures", rounds, bad);
    say("done VERDICT=%s", bad || !rounds ? "FAIL" : "PASS");
    return bad || !rounds;
}
