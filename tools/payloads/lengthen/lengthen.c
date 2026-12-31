/* lengthen — the new part of a lengthened file reads as zeros, and what was written into it stays.
 *
 * Every case runs on a file that held 1 MiB of 'P' and is replaced (CREATE_ALWAYS). A case is a line of steps:
 *   w<at>+<n>  write n bytes      e<size>  set the end (SetEndOfFile)     a<size>  set the allocation, then the end
 *   m<at>+<n>  write n bytes through a view of the whole file, made at the first m and left open
 *   |  close the file and open it again (a view stays open)
 *   x<at>+<n>  the same, and write n bytes past the cache in between
 *   u  close the view             !  the place where the flushing variants flush the file; ? is where they
 *   flush the view first. Every case runs without a flush, with FlushFileBuffers, and with FlushViewOfFile too.
 * The same steps are applied to a copy in memory. Compared: through the same handle and a second one before the
 * close, after the close (a view may still be open), after the view is gone, and past the cache at the end.
 * Runs on the first FAT volume named USBFAT, else in the TEMP directory. The same program runs on Windows:
 * 11 (26300) passes all 190 runs on NTFS and on FAT32.
 */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>

#define BYTES 0x100000

static const char *const cases[] = {
    /* nothing written, or only the start */
    "e1048576 !", "a1048576 !", "w0+5000 e1048576 !", "w0+5000 a1048576 !", "w0+5000 ! e1048576", "w0+5000 ! e1048576 !",
    "w0+4096 e1048576 !", "w0+300000 e1048576 !", "w0+262144 ! e1048576 !",
    /* a gap */
    "w0+5000 w600000+100 !", "w0+5000 ! w600000+100 !", "w600000+100 !", "w600000+100 ! e1048576 !",
    /* shorter and longer again on one handle */
    "w0+1048576 e5000 e1048576 !", "w0+1048576 ! e5000 e1048576 !", "w0+1048576 ! e5000 ! e1048576 !",
    "w0+1048576 e300000 e1048576 !", "w0+1048576 m5100+300000 u e5000 e1048576 !",
    /* and with the file closed in between */
    "w0+1048576 | e5000 e1048576 !", "w0+1048576 | e5000 ! | e1048576 !", "w0+5000 e1048576 | e6000 e1048576 !",
    "w0+5000 | e1048576 !", "e1048576 | e5000 | e1048576 !",
    /* the rest of the last sector, never in the cache */
    "x0+8192 e5000 | e1048576 !", "x0+8192 a5000 | e1048576 !", "x0+8192 e5000 | w20000+100 !", "x0+8192 e5000 | w8192+100 | w20000+100 !",
    /* the size first, the contents later, in any order */
    "e1048576 w0+5000 !", "e1048576 ! w600000+70000 ! w100000+70000 !", "e1048576 ! w1000000+48576 ! w0+5000 !",
    "a1048576 ! w300000+5000 ! w0+5000",
    /* through a mapping: what it wrote stays, the rest is zero; view closed first, or open at the close */
    "w0+5000 e1048576 m600000+100 ? u !", "w0+5000 e1048576 m600000+100 ? !", "w0+5000 e1048576 ! m600000+100 ? u",
    "w0+5000 e1048576 ! m600000+100", "e1048576 m8192+100 m600000+100 m1048000+576 ? u", "e1048576 m1048000+576 ? !",
    "e1048576 m600000+100 w0+5000 ! u", "w0+5000 e1048576 m8000+400 ? !", "w0+5000 e1048576 m300000+100 w500000+100 !",
    "w0+5000 e1048576 m600000+100 ? | w700000+100 !",
    "w0+5000 e1048576 m5010+50 ? !", "w0+5000 e1048576 m5010+50 ? | w20000+100 !",
};
enum { SAME_HANDLE, SECOND_HANDLE, CLOSED, UNMAPPED, NO_CACHE };
static const char *const place[] = { "the same handle", "a second handle", "after the close", "after the view", "past the cache" };
static BYTE *model, *seen;
static DWORD size;
static WCHAR folder[MAX_PATH];
static ULONG(__cdecl *debug_print)(const char *, ...);

static void say(const char *format, ...)
{
    char line[400];
    va_list args;
    va_start(args, format);
    _vsnprintf(line, sizeof(line) - 1, format, args);
    va_end(args);
    line[sizeof(line) - 1] = 0;
    if (debug_print)
        debug_print("[LENGTHEN] %s\n", line);
    printf("[LENGTHEN] %s\n", line);
    fflush(stdout);
}

/* 1 if the file differs from the copy in memory */
static int compare(HANDLE f, int where, const char *steps, int flush)
{
    DWORD n = 0, i, bad = 0, first = 0, last = 0, old = 0, lost = 0;
    LARGE_INTEGER start = { .QuadPart = 0 };
    memset(seen, 0xEE, BYTES);
    if (f == INVALID_HANDLE_VALUE || !SetFilePointerEx(f, start, NULL, FILE_BEGIN) || !ReadFile(f, seen, BYTES, &n, NULL)) {
        say("FAILED \"%s\" flush %d, %s: cannot read, error %lu", steps, flush, place[where], GetLastError());
        return 1;
    }
    if (n != size) {
        say("FAILED \"%s\" flush %d, %s: %lu bytes, not %lu", steps, flush, place[where], n, size);
        return 1;
    }
    for (i = 0; i < size; i++)
        if (seen[i] != model[i]) {
            if (!bad++)
                first = i;
            last = i;
            old += !model[i];
            lost += model[i] && !seen[i];
        }
    if (bad)
        say("FAILED \"%s\" flush %d, %s: %lu bytes differ, from %lu to %lu; %lu should be zero, %lu written ones are zero",
            steps, flush, place[where], bad, first, last, old, lost);
    return bad != 0;
}

static int run(const char *steps, int flush, DWORD number)
{
    const DWORD share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    WCHAR path[MAX_PATH];
    HANDLE f, g, section = NULL;
    BYTE *view = NULL, value = 0x11;
    const char *s = steps;
    int bad = 0, ok = 1;
    DWORD n;

    wsprintfW(path, L"%sLONG%lu.BIN", folder, number);
    f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    memset(seen, 'P', BYTES);
    ok = f != INVALID_HANDLE_VALUE && WriteFile(f, seen, BYTES, &n, NULL) && FlushFileBuffers(f);
    CloseHandle(f);
    f = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, share, NULL, CREATE_ALWAYS, 0, NULL);
    ok = ok && f != INVALID_HANDLE_VALUE;
    memset(model, 0, BYTES);
    size = 0;
    while (ok && *s) {
        char step = *s++;
        DWORD at = strtoul(s, (char **)&s, 10), length = *s == '+' ? strtoul(s + 1, (char **)&s, 10) : 0;
        if (step == 'w' || step == 'm') {
            memset(model + at, value, length);
            if (step == 'w') {
                ok = SetFilePointer(f, at, NULL, FILE_BEGIN) == at && WriteFile(f, model + at, length, &n, NULL) && n == length;
                size = max(size, at + length);
            } else {
                if (!view) {
                    section = CreateFileMappingW(f, NULL, PAGE_READWRITE, 0, 0, NULL);
                    view = section ? MapViewOfFile(section, FILE_MAP_WRITE, 0, 0, 0) : NULL;
                }
                ok = view != NULL;
                if (ok)
                    memcpy(view + at, model + at, length);
            }
            value += 0x11;
        } else if (step == 'e' || step == 'a') {
            FILE_ALLOCATION_INFO info = { .AllocationSize.QuadPart = at };
            if (step == 'a')
                ok = SetFileInformationByHandle(f, FileAllocationInfo, &info, sizeof(info));
            ok = ok && SetFilePointer(f, at, NULL, FILE_BEGIN) == at && SetEndOfFile(f);
            if (at < size)
                memset(model + at, 0, size - at);
            size = at;
        } else if (step == '|' || step == 'x') {
            CloseHandle(f);
            if (step == 'x') {
                f = CreateFileW(path, GENERIC_WRITE, share, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
                memset(model + at, value, length);
                memset(seen, value, length); /* on a page */
                ok = SetFilePointer(f, at, NULL, FILE_BEGIN) == at && WriteFile(f, seen, length, &n, NULL) && n == length;
                size = max(size, at + length);
                value += 0x11;
                CloseHandle(f);
            }
            f = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, share, NULL, OPEN_EXISTING, 0, NULL);
            ok = ok && f != INVALID_HANDLE_VALUE;
        } else if (step == '!' && flush)
            ok = FlushFileBuffers(f);
        else if (step == '?' && flush == 2)
            ok = FlushViewOfFile(view, 0);
        else if (step == 'u') {
            ok = UnmapViewOfFile(view) && CloseHandle(section);
            view = NULL;
        }
    }
    if (!ok) {
        say("FAILED \"%s\" flush %d: a step before \"%s\" failed, error %lu", steps, flush, s, GetLastError());
        bad = 1;
    } else {
        /* Half of the runs don't look before the close: a read brings pages into the cache. */
        if (number % 2) {
            bad |= compare(f, SAME_HANDLE, steps, flush);
            g = CreateFileW(path, GENERIC_READ, share, NULL, OPEN_EXISTING, 0, NULL);
            bad |= compare(g, SECOND_HANDLE, steps, flush);
            CloseHandle(g);
        }
    }
    CloseHandle(f);
    for (int where = CLOSED; ok && where <= NO_CACHE; where++) {
        if (where == UNMAPPED && view) {
            UnmapViewOfFile(view);
            CloseHandle(section);
            view = NULL;
        }
        g = CreateFileW(path, GENERIC_READ, share, NULL, OPEN_EXISTING, where == NO_CACHE ? FILE_FLAG_NO_BUFFERING : 0, NULL);
        bad |= compare(g, where, steps, flush);
        CloseHandle(g);
    }
    if (view) {
        UnmapViewOfFile(view);
        CloseHandle(section);
    }
    if (!DeleteFileW(path)) {
        say("FAILED \"%s\" flush %d: cannot delete, error %lu", steps, flush, GetLastError());
        bad = 1;
    }
    return bad;
}

int main(void)
{
    DWORD runs = 0, bad = 0;
    WCHAR name[64], system[32] = L"?";
    HMODULE ntdll = GetModuleHandleW(L"ntdll.dll");
    if (GetProcAddress(ntdll, "wine_get_version") == NULL)
        debug_print = (void *)GetProcAddress(ntdll, "DbgPrint");
    model = VirtualAlloc(NULL, BYTES, MEM_COMMIT, PAGE_READWRITE);
    seen = VirtualAlloc(NULL, BYTES, MEM_COMMIT, PAGE_READWRITE); /* on a page: read without the cache too */
    GetTempPathW(MAX_PATH, folder);
    for (WCHAR *c = folder + 3; *c; c++) /* the live system may not have made it yet */
        if (*c == '\\') {
            *c = 0;
            CreateDirectoryW(folder, NULL);
            *c = '\\';
        }
    for (WCHAR letter = 'C'; letter <= 'Z'; letter++) {
        WCHAR root[] = { letter, ':', '\\', 0 };
        if ((GetLogicalDrives() >> (letter - 'A') & 1) && GetVolumeInformationW(root, name, 64, NULL, NULL, NULL, NULL, 0)
            && !lstrcmpiW(name, L"USBFAT")) {
            lstrcpyW(folder, root);
            break;
        }
    }
    {
        WCHAR root[] = { folder[0], ':', '\\', 0 };
        GetVolumeInformationW(root, NULL, 0, NULL, NULL, NULL, system, 32);
    }
    say("writing to %ls (%ls)", folder, system);
    for (int look = 0; look < 2; look++)
        for (int i = 0; i < ARRAYSIZE(cases); i++)
            for (int flush = 0; flush < 3; flush++) {
                if (flush == 2 && !strchr(cases[i], '?'))
                    continue;
                bad += run(cases[i], flush, 2 * runs + look);
                runs++;
            }
    say("%lu runs, %lu with wrong contents or a failed step", runs, bad);
    say("done VERDICT=%s", bad ? "FAIL" : "PASS");
    return bad != 0;
}
