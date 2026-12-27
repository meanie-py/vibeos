/* usbunplug: reads two USB disks with eight threads while the host unplugs the 256 MiB one (device_del)
 * and plugs it in again, CYCLES times. Passes if, every time, the disk goes away and comes back and can
 * be read. usbport's USBPORT_RemoveDevice waits for the device handle's reference count: a count that
 * never drops keeps the hub's worker thread, so the disk would not come back.
 * The host side is unplug.py, which acts on the "reading" and "gone" lines. */
#include <windows.h>
#include <winioctl.h>
ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[UNPLUG] " __VA_ARGS__)
#define CYCLES 8
#define LIMIT_MS 180000 /* a starved thread may need tens of seconds; a removal that hangs never ends */
#define BYTES 0x10000
#define SMALL (256ull << 20)

static volatile LONG live, good[2], bad[2];
static WCHAR paths[2][32];
static ULONGLONG sizes[2];

static ULONGLONG usb_size(const WCHAR *path) /* 0: absent, or not a readable USB disk */
{
    STORAGE_PROPERTY_QUERY q = {StorageDeviceProperty, PropertyStandardQuery};
    DECLSPEC_ALIGN(16) BYTE out[512] = {0};
    GET_LENGTH_INFORMATION len = {0};
    DWORD ret;
    ULONGLONG size = 0;
    HANDLE h = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) return 0;
    if (DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, &q, sizeof q, out, sizeof out, &ret, NULL) &&
        ((STORAGE_DEVICE_DESCRIPTOR *)out)->BusType == BusTypeUsb &&
        DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof len, &ret, NULL))
        size = (ULONGLONG)len.Length.QuadPart;
    CloseHandle(h);
    return size;
}

static int find(int small) /* fills paths[small]; 1 if found */
{
    for (int i = 0; i < 16; i++) {
        WCHAR p[32];
        wsprintfW(p, L"\\\\.\\PhysicalDrive%d", i);
        ULONGLONG s = usb_size(p);
        if (s && (s == SMALL) == small) { lstrcpyW(paths[small], p); sizes[small] = s; return 1; }
    }
    return 0;
}

static DWORD WINAPI reader(LPVOID arg)
{
    int d = (int)(ULONG_PTR)arg & 1;
    ULONG seed = 0x9E3779B9u * ((ULONG)(ULONG_PTR)arg + 3);
    BYTE *buf = VirtualAlloc(NULL, BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    HANDLE h = CreateFileW(paths[d], GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING,
                           FILE_FLAG_NO_BUFFERING, NULL);
    while (buf && h != INVALID_HANDLE_VALUE) {
        LARGE_INTEGER off;
        DWORD got;
        seed = seed * 1664525u + 1013904223u;
        off.QuadPart = (LONGLONG)((seed >> 4) % (ULONG)(sizes[d] / 512 - BYTES / 512)) * 512;
        if (!SetFilePointerEx(h, off, NULL, FILE_BEGIN) || !ReadFile(h, buf, BYTES, &got, NULL)) {
            InterlockedIncrement(&bad[d]);
            if (d) break; /* the disk was unplugged: close the handle, so that it can be removed */
            continue;
        }
        InterlockedIncrement(&good[d]);
    }
    if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
    if (buf) VirtualFree(buf, 0, MEM_RELEASE);
    if (d) InterlockedDecrement(&live);
    return 0;
}

static int wait_for(int back, DWORD *ms) /* until the small disk is there (back=1) or gone (back=0) */
{
    DWORD t0 = GetTickCount();
    for (;;) {
        *ms = GetTickCount() - t0;
        if (back ? find(1) : (!live && !usb_size(paths[1]))) return 1;
        if (*ms > LIMIT_MS) return 0;
        Sleep(100);
    }
}

int main(void)
{
    DWORD ms;
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    if (!find(0) || !find(1)) { SAY("done VERDICT=FAIL (two USB disks are needed)\n"); return 1; }
    for (int i = 0; i < 4; i++) CreateThread(NULL, 0, reader, (LPVOID)(ULONG_PTR)(i * 2), 0, NULL);
    for (int c = 1; c <= CYCLES; c++) {
        LONG before = good[1], first = good[0];
        live = 4;
        for (int i = 0; i < 4; i++) CloseHandle(CreateThread(NULL, 0, reader, (LPVOID)(ULONG_PTR)(i * 2 + 1), 0, NULL));
        DWORD t0 = GetTickCount();
        while (good[1] - before < 200 && GetTickCount() - t0 < LIMIT_MS) Sleep(100);
        if (good[1] - before < 200) { SAY("done VERDICT=FAIL (cycle %d: only %ld reads)\n", c, good[1] - before); return 1; }
        SAY("cycle %d reading %ls\n", c, paths[1]);
        if (!wait_for(0, &ms)) { SAY("done VERDICT=FAIL (cycle %d: not gone after %lu ms, %ld readers left)\n", c, ms, live); return 1; }
        SAY("cycle %d gone after %lu ms: %ld reads, other disk %ld reads, %ld errors\n", c, ms, good[1] - before,
            good[0] - first, bad[0]);
        if (!wait_for(1, &ms)) { SAY("done VERDICT=FAIL (cycle %d: not back after %lu ms)\n", c, ms); return 1; }
        SAY("cycle %d back after %lu ms as %ls\n", c, ms, paths[1]);
    }
    if (bad[0]) { SAY("done VERDICT=FAIL (%ld errors on the disk that stayed)\n", bad[0]); return 1; }
    SAY("done VERDICT=PASS (0 failure(s))\n");
    return 0;
}
