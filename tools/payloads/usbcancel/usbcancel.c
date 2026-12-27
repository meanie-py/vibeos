/* usbcancel: reads a USB disk while other requests on it are cancelled, their handles closed, or their
 * process ended. Nothing is unplugged. Passes if every request comes back, with its data or as cancelled,
 * and a plain reader on the same disk never sees an error or wrong data.
 * The disk reads as zeroes, so a request that succeeds must have cleared its buffer.
 * classpnp sends requests of its own to usbstor and does not pass a cancel on: this covers what programs
 * can do, not usbstor's own cancel routines (kmtest IoUsbStorCancel does those), and none of the requests
 * has to come back as cancelled. */
#include <windows.h>
#include <winioctl.h>
#include <stdlib.h>
ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[USBCANCEL] " __VA_ARGS__)
#define RUN_MS 60000
#define LIMIT_MS 180000 /* a starved thread may need tens of seconds; a request that is lost never ends */
#define DEPTH 8
#define BYTES 0x10000
#define SMALL (256ull << 20)

static WCHAR path[32];
static volatile LONG stop, ok, cancelled, closed, wrong, plain, lost;
static volatile LONG plain_longest;

static ULONGLONG usb_size(const WCHAR *p)
{
    STORAGE_PROPERTY_QUERY q = {StorageDeviceProperty, PropertyStandardQuery};
    DECLSPEC_ALIGN(16) BYTE out[512] = {0};
    GET_LENGTH_INFORMATION len = {0};
    DWORD ret;
    ULONGLONG size = 0;
    HANDLE h = CreateFileW(p, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) return 0;
    if (DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, &q, sizeof q, out, sizeof out, &ret, NULL) &&
        ((STORAGE_DEVICE_DESCRIPTOR *)out)->BusType == BusTypeUsb &&
        DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof len, &ret, NULL))
        size = (ULONGLONG)len.Length.QuadPart;
    CloseHandle(h);
    return size;
}

static ULONG next(ULONG *seed) { return *seed = *seed * 1664525u + 1013904223u; }
static HANDLE open_disk(DWORD flags)
{
    return CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING,
                       FILE_FLAG_NO_BUFFERING | flags, NULL);
}
static void aim(OVERLAPPED *o, ULONG *seed)
{
    ULONGLONG off = (ULONGLONG)((next(seed) >> 4) % (ULONG)((SMALL - BYTES) / 512)) * 512;
    o->Offset = (DWORD)off;
    o->OffsetHigh = (DWORD)(off >> 32);
}
static int zeroes(const BYTE *b)
{
    for (int i = 0; i < BYTES; i += 512) if (b[i] || b[i + 511]) return 0;
    return 1;
}

static DWORD WINAPI canceller(LPVOID arg)
{
    ULONG seed = 0x9E3779B9u * ((ULONG)(ULONG_PTR)arg + 3);
    BYTE *buf = VirtualAlloc(NULL, DEPTH * BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    HANDLE h = open_disk(FILE_FLAG_OVERLAPPED);
    OVERLAPPED o[DEPTH];
    HANDLE ev[DEPTH];
    if (!buf || h == INVALID_HANDLE_VALUE) { InterlockedIncrement(&wrong); return 0; }
    for (int i = 0; i < DEPTH; i++) ev[i] = CreateEventW(NULL, TRUE, FALSE, NULL);
    while (!stop) {
        int how = (next(&seed) >> 8) % 4;
        for (int i = 0; i < DEPTH; i++) {
            memset(&o[i], 0, sizeof o[i]);
            aim(&o[i], &seed);
            o[i].hEvent = ev[i];
            for (int k = 0; k < BYTES; k += 512) buf[i * BYTES + k] = buf[i * BYTES + k + 511] = 0xA5;
            if (!ReadFile(h, buf + i * BYTES, BYTES, NULL, &o[i]) && GetLastError() != ERROR_IO_PENDING) {
                SAY("read could not start: error %lu\n", GetLastError());
                InterlockedIncrement(&wrong);
                o[i].Internal = 0xC0000001;
                SetEvent(ev[i]);
            }
        }
        for (int spin = (next(&seed) >> 8) % 20000; spin; spin--) YieldProcessor();
        if (how == 0) CancelIo(h);
        if (how == 1) for (int i = 0; i < DEPTH; i += 2) CancelIoEx(h, &o[i]);
        if (how == 2) { CloseHandle(h); InterlockedIncrement(&closed); }
        if (WaitForMultipleObjects(DEPTH, ev, TRUE, LIMIT_MS) != WAIT_OBJECT_0) { InterlockedIncrement(&lost); return 0; }
        for (int i = 0; i < DEPTH; i++) {
            DWORD st = (DWORD)o[i].Internal;
            if (st == 0xC0000120) InterlockedIncrement(&cancelled); /* STATUS_CANCELLED */
            else if (st == 0 && zeroes(buf + i * BYTES)) InterlockedIncrement(&ok);
            else { if (InterlockedIncrement(&wrong) < 20) SAY("request ended with %lx, how %d\n", st, how); }
        }
        if (how == 2 && (h = open_disk(FILE_FLAG_OVERLAPPED)) == INVALID_HANDLE_VALUE) { InterlockedIncrement(&wrong); return 0; }
    }
    CloseHandle(h);
    return 0;
}

static DWORD WINAPI reader(LPVOID arg)
{
    ULONG seed = 12345;
    BYTE *buf = VirtualAlloc(NULL, BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    HANDLE h = open_disk(0);
    (void)arg;
    while (!stop) {
        OVERLAPPED o = {0};
        DWORD got = 0, t = GetTickCount();
        aim(&o, &seed);
        for (int k = 0; k < BYTES; k += 512) buf[k] = buf[k + 511] = 0xA5;
        if (!ReadFile(h, buf, BYTES, &got, &o) || got != BYTES || !zeroes(buf)) InterlockedIncrement(&wrong);
        t = GetTickCount() - t;
        if ((LONG)t > plain_longest) plain_longest = t;
        InterlockedIncrement(&plain);
    }
    CloseHandle(h);
    return 0;
}

int main(int argc, char **argv)
{
    HANDLE t[5];
    WCHAR self[MAX_PATH], cmd[MAX_PATH + 40];
    int child = argc > 1, killed = 0, fail = 0;
    ULONG seed = 777;
    if (child) MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, 32);
    else for (int i = 0; i < 16; i++) {
        wsprintfW(path, L"\\\\.\\PhysicalDrive%d", i);
        if (usb_size(path) == SMALL) break;
        path[0] = 0;
    }
    if (!path[0]) { SAY("done VERDICT=FAIL (no USB disk of 256 MiB)\n"); return 1; }
    for (int i = 0; i < 4; i++) t[i] = CreateThread(NULL, 0, canceller, (LPVOID)(ULONG_PTR)(i + (child ? 10 : 0)), 0, NULL);
    if (child) { Sleep(INFINITE); return 0; }
    t[4] = CreateThread(NULL, 0, reader, NULL, 0, NULL);
    GetModuleFileNameW(NULL, self, MAX_PATH);
    for (DWORD t0 = GetTickCount(); GetTickCount() - t0 < RUN_MS && !fail;) {
        STARTUPINFOW si = {sizeof si};
        PROCESS_INFORMATION pi;
        wsprintfW(cmd, L"\"%ls\" %ls", self, path);
        if (!CreateProcessW(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) { SAY("no child: error %lu\n", GetLastError()); fail = 1; break; }
        Sleep(500 + (next(&seed) >> 8) % 1000);
        TerminateProcess(pi.hProcess, 0);
        if (WaitForSingleObject(pi.hProcess, LIMIT_MS) != WAIT_OBJECT_0) { SAY("an ended process does not go away\n"); fail = 1; }
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        killed++;
    }
    stop = 1;
    if (WaitForMultipleObjects(5, t, TRUE, LIMIT_MS + 20000) != WAIT_OBJECT_0) { SAY("a thread is stuck\n"); fail = 1; }
    SAY("%ld read, %ld cancelled, %ld closes with requests under way, %d processes ended, %ld lost, %ld wrong\n", ok, cancelled, closed, killed, lost, wrong);
    SAY("plain reader: %ld reads, longest %ld ms\n", plain, plain_longest);
    if (fail || lost || wrong || !ok || !closed || !killed || !plain) SAY("done VERDICT=FAIL\n");
    else SAY("done VERDICT=PASS (0 failure(s))\n");
    return 0;
}
