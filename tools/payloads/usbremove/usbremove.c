/* usbremove: a USB disk is taken away in the ways usbunplug does not cover.
 *   idle    unplugged with no handle open on it (null disk, 256 MiB), three times
 *   eject   the PnP manager is asked to remove it (CM_Query_And_Remove_SubTreeW): refused while a
 *           handle is open, and the disk still reads. Without a handle it is refused too, which is
 *           known; the test fails when that changes
 *   fat     a disk with a FAT volume is unplugged, first while a file on it is read, then while no
 *           file is open: the volume goes away, comes back, and what was written to it is there
 * The host side is usbunplug's unplug.py, which acts on the "reading" and "gone" lines. */
#include <windows.h>
#include <winioctl.h>
#include <setupapi.h>
#include <cfgmgr32.h>
ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[UNPLUG] " __VA_ARGS__)
#define LIMIT_MS 180000
#define SMALL (256ull << 20)
#define FAT_LABEL L"USBFAT"
#define FILE_BYTES (4u << 20)

static int failures, cycle;
static WCHAR disk[MAX_PATH], volume[16];
static DEVINST node;
static volatile LONG reads, stop_reading, reader_done;
static DECLSPEC_ALIGN(4096) BYTE sector[4096];

#define CHECK(x, ...) do { if (!(x)) { failures++; SAY("FAIL " __VA_ARGS__); } } while (0)

/* the 256 MiB USB disk: its interface path and device node; 1 if it is there and can be opened */
static int find_disk(void)
{
    HDEVINFO set = SetupDiGetClassDevsW(&GUID_DEVINTERFACE_DISK, NULL, NULL, DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
    SP_DEVICE_INTERFACE_DATA itf = {sizeof itf};
    int found = 0;
    if (set == INVALID_HANDLE_VALUE) return 0;
    for (DWORD i = 0; !found && SetupDiEnumDeviceInterfaces(set, NULL, &GUID_DEVINTERFACE_DISK, i, &itf); i++) {
        DECLSPEC_ALIGN(8) BYTE raw[1024];
        SP_DEVICE_INTERFACE_DETAIL_DATA_W *d = (void *)raw;
        SP_DEVINFO_DATA dev = {sizeof dev};
        GET_LENGTH_INFORMATION len = {0};
        DWORD ret;
        d->cbSize = sizeof *d;
        if (!SetupDiGetDeviceInterfaceDetailW(set, &itf, d, sizeof raw, NULL, &dev)) continue;
        HANDLE h = CreateFileW(d->DevicePath, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
        if (h == INVALID_HANDLE_VALUE) continue;
        if (DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof len, &ret, NULL) &&
            (ULONGLONG)len.Length.QuadPart == SMALL) {
            lstrcpynW(disk, d->DevicePath, MAX_PATH);
            node = dev.DevInst;
            found = 1;
        }
        CloseHandle(h);
    }
    SetupDiDestroyDeviceInfoList(set);
    return found;
}

static int find_fat(void) /* the drive letter of the FAT volume */
{
    DWORD mask = GetLogicalDrives();
    for (int i = 2; i < 26; i++) {
        WCHAR root[] = L"A:\\", label[32] = L"";
        if (!(mask >> i & 1)) continue;
        root[0] += i;
        if (GetVolumeInformationW(root, label, 32, NULL, NULL, NULL, NULL, 0) && !lstrcmpiW(label, FAT_LABEL)) {
            lstrcpyW(volume, root);
            return 1;
        }
    }
    return 0;
}

static int wait_for(int (*there)(void), int want, const char *what)
{
    DWORD t0 = GetTickCount(), ms;
    for (;;) {
        ms = GetTickCount() - t0;
        if (there() == want) { SAY("cycle %d %s after %lu ms\n", cycle, what, ms); return 1; }
        if (ms > LIMIT_MS) { failures++; SAY("FAIL cycle %d: not %s after %lu ms\n", cycle, what, ms); return 0; }
        Sleep(200);
    }
}

/* the host unplugs dev, sees "gone", and plugs it in again */
static int unplug(int (*there)(void), const char *dev, const char *how)
{
    cycle++;
    SAY("cycle %d reading dev=%s (%s)\n", cycle, dev, how);
    DWORD t0 = GetTickCount();
    while (there() && GetTickCount() - t0 < LIMIT_MS) Sleep(200);
    if (there()) { failures++; SAY("FAIL cycle %d: %s is still there\n", cycle, dev); return 0; }
    stop_reading = 1;
    while (!reader_done && GetTickCount() - t0 < LIMIT_MS) Sleep(50);
    CHECK(reader_done, "cycle %d: a read never came back\n", cycle);
    SAY("cycle %d gone dev=%s after %lu ms, %ld reads\n", cycle, dev, GetTickCount() - t0, reads);
    return wait_for(there, 1, "back");
}

static BOOL read_disk(HANDLE h)
{
    DWORD got = 0;
    SetFilePointer(h, 0, NULL, FILE_BEGIN);
    return ReadFile(h, sector, sizeof sector, &got, NULL) && got == sizeof sector;
}

static void path_of(WCHAR *out, const WCHAR *name) { lstrcpyW(out, volume); lstrcatW(out, name); }

static int write_file(const WCHAR *name, BYTE seed)
{
    WCHAR p[64];
    DWORD done;
    path_of(p, name);
    HANDLE h = CreateFileW(p, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) return 0;
    int ok = 1;
    for (DWORD at = 0; ok && at < FILE_BYTES; at += sizeof sector) {
        FillMemory(sector, sizeof sector, (BYTE)(seed + (at >> 12)));
        ok = WriteFile(h, sector, sizeof sector, &done, NULL) && done == sizeof sector;
    }
    ok = FlushFileBuffers(h) && ok;
    CloseHandle(h);
    return ok;
}

static int check_file(const WCHAR *name, BYTE seed)
{
    WCHAR p[64];
    DWORD done;
    path_of(p, name);
    HANDLE h = CreateFileW(p, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    if (h == INVALID_HANDLE_VALUE) return 0;
    int ok = 1;
    for (DWORD at = 0; ok && at < FILE_BYTES; at += sizeof sector) {
        ok = ReadFile(h, sector, sizeof sector, &done, NULL) && done == sizeof sector;
        for (DWORD i = 0; ok && i < sizeof sector; i++) ok = sector[i] == (BYTE)(seed + (at >> 12));
    }
    CloseHandle(h);
    return ok;
}

static DWORD WINAPI file_reader(LPVOID arg)
{
    WCHAR p[64];
    BYTE *buf = VirtualAlloc(NULL, 0x10000, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    path_of(p, arg);
    HANDLE h = CreateFileW(p, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    while (buf && h != INVALID_HANDLE_VALUE) {
        DWORD got;
        if (!ReadFile(h, buf, 0x10000, &got, NULL)) break;
        if (!got) SetFilePointer(h, 0, NULL, FILE_BEGIN);
        InterlockedIncrement(&reads);
    }
    if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
    if (buf) VirtualFree(buf, 0, MEM_RELEASE);
    reader_done = 1;
    return 0;
}

static void eject(void)
{
    WCHAR name[MAX_PATH] = L"";
    PNP_VETO_TYPE veto = PNP_VetoTypeUnknown;
    HANDLE h = CreateFileW(disk, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    CHECK(h != INVALID_HANDLE_VALUE && read_disk(h), "eject: the disk cannot be read before it (%lu)\n", GetLastError());
    CONFIGRET cr = CM_Query_And_Remove_SubTreeW(node, &veto, name, MAX_PATH, 0);
    SAY("eject with an open handle: cr=0x%lx veto=%d %ls\n", cr, veto, name);
    CHECK(cr == CR_REMOVE_VETOED, "eject with an open handle was not refused\n");
    CHECK(read_disk(h), "eject: the disk cannot be read after it was refused (%lu)\n", GetLastError());
    CloseHandle(h);
    CHECK(find_disk(), "eject: the disk is gone although it was refused\n");
    veto = PNP_VetoTypeUnknown; name[0] = 0;
    cr = CM_Query_And_Remove_SubTreeW(node, &veto, name, MAX_PATH, 0);
    SAY("eject without a handle: cr=0x%lx veto=%d %ls\n", cr, veto, name);
    /* usbstor refuses every eject for now (roadmap: "A USB disk can't be ejected"). When that changes, this
     * fails: then ask for CR_SUCCESS and a disk that is gone, and close the entry. */
    if (cr == CR_REMOVE_VETOED) SAY("known: a disk that nobody has open is not ejected\n");
    CHECK(cr == CR_REMOVE_VETOED, "eject without a handle: no longer refused, 0x%lx; see the comment here\n", cr);
    CHECK(find_disk(), "eject: the disk is gone although it was refused\n");
}

int main(void)
{
    static const WCHAR name[] = L"DATA.BIN";
    if (!wait_for(find_disk, 1, "found the disk")) goto done;
    for (int i = 0; i < 3; i++) {
        reader_done = 1;
        if (!unplug(find_disk, "storm2", "idle")) goto done;
    }
    eject();
    reader_done = 1;
    if (!unplug(find_disk, "storm2", "ejected")) goto done;

    if (!wait_for(find_fat, 1, "found the FAT volume")) goto done;
    for (int i = 0; i < 4; i++) {
        int open = !(i & 1);
        CHECK(write_file(name, (BYTE)(i * 16)), "fat: writing failed (%lu)\n", GetLastError());
        reads = 0;
        reader_done = !open;
        if (open) {
            CloseHandle(CreateThread(NULL, 0, file_reader, (LPVOID)name, 0, NULL));
            while (reads < 100 && !reader_done) Sleep(50);
        }
        if (!unplug(find_fat, "fat", open ? "file open" : "no file open")) goto done;
        CHECK(check_file(name, (BYTE)(i * 16)), "fat: the file is not what was written (%lu)\n", GetLastError());
    }
done:
    SAY("done VERDICT=%s (%d failure(s))\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
