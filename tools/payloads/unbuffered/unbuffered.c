/* Unbuffered writes to a file of 8192 bytes: inside, at the end, across it and beyond it, with and
 * without buffering, synchronous and overlapped. Each case is printed before it runs, so that a
 * crash names it. The files stay, so that the volume can be checked from outside: every file is
 * 'o' as it was, 'n' where it was written, and zero between the old end and a write beyond it.
 * With a USB stick (VIBEOS_QEMU_USB_DISK=1, and VIBEOS_QEMU_USB_STICK_FAT=32) the files go there, and VIBEOS_QEMU_USB_STICK_KEEP=<dir>
 * keeps its image: on_disk.py <image> <serial log> compares it with what was read here.
 *   unbuffered.exe [print]   "print" writes to the standard output, for Windows */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <string.h>
static NTSTATUS (NTAPI *nt_write)(HANDLE, HANDLE, void *, void *, IO_STATUS_BLOCK *, const void *, ULONG, LARGE_INTEGER *, ULONG *);
static BOOL print; static char all[30000];
static void say(const char *fmt, ...)
{
    char b[400]; DWORD n; va_list v; va_start(v, fmt); _vsnprintf(b, sizeof b - 1, fmt, v); va_end(v); b[sizeof b - 1] = 0;
    strcat(all, b); if (print) WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), b, strlen(b), &n, NULL); else OutputDebugStringA(b);
}
/* The file as runs of equal bytes, such as o8192 n4096. */
static void contents(const char *name)
{
    static char b[70000]; DWORD n = 0, i, from; char out[200] = ""; HANDLE h = CreateFileA(name, GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) { say(" cannot be read, error %lu\n", GetLastError()); return; }
    ReadFile(h, b, sizeof b, &n, NULL); CloseHandle(h);
    for (i = from = 0; i < n && strlen(out) < 150; i = from) {
        while (from < n && b[from] == b[i]) from++;
        sprintf(out + strlen(out), " %c%lu", b[i] ? b[i] : '0', from - i);
    }
    say("%s\n", out);
}
/* The stick's drive letter, or 0. By its label: QEMU's stick is a fixed disk. */
static char stick(void)
{
    char root[] = "A:\\", label[40]; SetErrorMode(SEM_FAILCRITICALERRORS); for (; *root <= 'Z'; ++*root)
        if (GetVolumeInformationA(root, label, sizeof label, NULL, NULL, NULL, NULL, 0) && !_stricmp(label, "VIBESTICK")) return *root;
    return 0;
}
/* Four files, one per mode, that grow in turn by 600 KB a write, so that each goes past many
 * clusters and FAT sectors and they lie in pieces between each other: growa.tmp to growd.tmp. */
#define PIECE 614400
static void grow(void)
{
    char *b = VirtualAlloc(NULL, PIECE, MEM_COMMIT, PAGE_READWRITE), name[] = "growa.tmp"; HANDLE h[4], e = CreateEventA(NULL, TRUE, FALSE, NULL); int k, i, bad = 0;
    for (k = 0; k < 4; k++) {
        name[4] = 'a' + k;
        h[k] = CreateFileA(name, GENERIC_WRITE, 7, NULL, CREATE_ALWAYS, (k & 1 ? FILE_FLAG_NO_BUFFERING : 0) | (k & 2 ? FILE_FLAG_OVERLAPPED : 0), NULL);
    }
    for (i = 0; i < 4; i++) for (k = 0; k < 4; k++) {
        IO_STATUS_BLOCK io = { { 0x12345678 } }; LARGE_INTEGER at; NTSTATUS s; at.QuadPart = -1; memset(b, '1' + i, PIECE);
        s = nt_write(h[k], e, NULL, NULL, &io, b, PIECE, &at, NULL);
        if (s == STATUS_PENDING) s = WaitForSingleObject(e, 60000) ? 0x7fffffff : io.Status;
        if (s || io.Information != PIECE) { char t[100]; bad++; sprintf(t, "[UNBUF] grow %c, write %d: %08lx, %lu\n", 'a' + k, i, s, (ULONG)io.Information); OutputDebugStringA(t); }
    }
    for (k = 0; k < 4; k++) CloseHandle(h[k]);
    CloseHandle(e); VirtualFree(b, 0, MEM_RELEASE); OutputDebugStringA(bad ? "[UNBUF] DIFF grow failed\n" : "[UNBUF] four files grown\n");
}
int main(int argc, char **argv)
{
    static const struct { const char *what; LONGLONG at; ULONG size; } w[] = {
        { "inside", 4096, 4096 }, { "the last sector", 7680, 512 }, { "at the end", 8192, 4096 }, { "one sector at the end", 8192, 512 },
        { "across the end", 4096, 8192 }, { "beyond the end", 16384, 4096 }, { "far beyond the end", 61440, 4096 },
        { "to the end (-1)", -1, 4096 }, { "at the position (-2)", -2, 4096 },
        { "unaligned offset", 100, 512 }, { "unaligned length", 8192, 100 }, { "nothing", 8192, 0 } };
    char temp[MAX_PATH], name[40]; char *page = VirtualAlloc(NULL, 8192, MEM_COMMIT, PAGE_READWRITE); int i, k; DWORD n; char on = 0;
    print = argc > 1 && !strcmp(argv[1], "print");
    if (print || !SetCurrentDirectoryA("C:\\TEMP")) { GetTempPathA(MAX_PATH, temp); SetCurrentDirectoryA(temp); }
    if (!print && (on = stick())) { char root[] = "A:\\"; *root = on; SetCurrentDirectoryA(root); sprintf(temp, "[UNBUF] files on %s\n", root); OutputDebugStringA(temp); }
    nt_write = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtWriteFile");
    for (k = 0; k < 4; k++) for (i = 0; i < (int)(sizeof w / sizeof *w); i++) {
        IO_STATUS_BLOCK io = { { 0x12345678 } }; LARGE_INTEGER at; NTSTATUS s; HANDLE h, e = CreateEventA(NULL, TRUE, FALSE, NULL);
        BOOL raw = k & 1, async = k & 2;
        sprintf(name, "unbuf%c%02d.tmp", 'a' + k, i);
        h = CreateFileA(name, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL); memset(page, 'o', 8192); WriteFile(h, page, 8192, &n, NULL); CloseHandle(h);
        say("[UNBUF] %s, %s, %s:", raw ? "unbuffered" : "buffered", async ? "overlapped" : "synchronous", w[i].what);
        h = CreateFileA(name, GENERIC_WRITE, 7, NULL, OPEN_EXISTING, (raw ? FILE_FLAG_NO_BUFFERING : 0) | (async ? FILE_FLAG_OVERLAPPED : 0), NULL);
        if (h == INVALID_HANDLE_VALUE) { say(" error %lu\n", GetLastError()); continue; }
        memset(page, 'n', 8192); at.QuadPart = w[i].at; s = nt_write(h, e, NULL, NULL, &io, page, w[i].size, &at, NULL);
        if (s == STATUS_PENDING) s = WaitForSingleObject(e, 10000) ? 0x7fffffff : io.Status; /* 7fffffff: it never finished */
        say(" %08lx", s); if (!s) say(" wrote %lu,", (ULONG)io.Information);
        CloseHandle(h); CloseHandle(e); contents(name);
    }
    if (on) { /* everything onto the stick, so that its image can be read from outside */
        char volume[] = "\\\\.\\A:"; HANDLE h; BOOL ok; volume[4] = on; grow();
        h = CreateFileA(volume, GENERIC_READ | GENERIC_WRITE, 7, NULL, OPEN_EXISTING, 0, NULL); ok = h != INVALID_HANDLE_VALUE && FlushFileBuffers(h);
        sprintf(temp, "[UNBUF] volume flushed: %d, error %lu\n", ok, ok ? 0 : GetLastError()); OutputDebugStringA(temp); if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
    }
    if (!print) { /* compare with Windows 11 */
        static char want[30000]; char p[MAX_PATH]; char *g = all, *x = want, *ge, *xe; DWORD got = 0; int lines = 0, bad = 0;
        HANDLE h; GetWindowsDirectoryA(p, MAX_PATH); strcpy(p + 3, "unbuffered\\windows11.txt");
        h = CreateFileA(p, GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL); if (h != INVALID_HANDLE_VALUE) { ReadFile(h, want, sizeof want - 1, &got, NULL); CloseHandle(h); }
        while (*g || *x) {
            ge = strchr(g, '\n'); xe = strchr(x, '\n'); if (ge) *ge = 0; if (xe) *xe = 0; lines++;
            if (strcmp(g, x)) { bad++; OutputDebugStringA("[UNBUF] DIFF got "); OutputDebugStringA(g); OutputDebugStringA("\n[UNBUF] DIFF want "); OutputDebugStringA(x); OutputDebugStringA("\n"); }
            g = ge ? ge + 1 : g + strlen(g); x = xe ? xe + 1 : x + strlen(x);
        }
        sprintf(p, "[UNBUF] %d lines, %d differ\n[UNBUF] done %s\n", lines, bad, bad || !got ? "FAIL" : "PASS"); OutputDebugStringA(p);
    }
    return 0;
}
