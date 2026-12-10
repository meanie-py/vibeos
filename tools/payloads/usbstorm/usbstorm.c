/* usbstorm — a sustained usbstor/usbport soak on two CPUs and TWO usb-storage disks behind ONE
 * controller, built to reproduce the -smp 2 transfer double-map (registry: "usbport: BUGCHECK
 * 0xA in USBPORT_EndpointHasQueuedTransfers under -smp 2"; root: USBPORT_FlushMapTransfers
 * popped MapTransferList without MapTransferSpinLock, fixed in 9bcec2014d8, made observable as
 * BUGCODE_USB_DRIVER P1=0xD0B1E by b919513f66c).
 *
 * Why two disks: the one-disk version PASSED its negative control (2026-12-09: lock removed,
 * 521,541 reads, 16.4 GiB, no 0xD0B1E). usbstor runs ONE SRB per device at a time
 * (FDODeviceExtension->ActiveSrb), so eight threads on one disk still feed usbport one transfer
 * at a time and MapTransferList never has two flushers. Two devices on the same controller
 * give usbport two independent transfer streams into the one MapTransferList, which is the
 * race. payload.yaml adds the second disk (a QEMU null-co device, zero-filled, no image file)
 * on the boot stick's own qemu-xhci controller; the payload storms every disk reporting
 * BusTypeUsb, splitting THREADS across them, and FAILS with fewer than two: one disk cannot
 * race, so a one-disk pass would be a negative control again, not evidence.
 *
 * A pass is the guest surviving DURATION_MS with zero read errors and reads on every disk; a
 * failure is a read error, a starved disk, or a bugcheck (0xD0B1E being the race itself).
 */
#include <windows.h>
#include <winioctl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[USBSTORM] " __VA_ARGS__)

#define THREADS 8
#define MAX_BYTES 0x10000 /* per read: usbstor's maximum transfer length */
#define SECTOR 512
#define DURATION_MS (8 * 60 * 1000)

#define MAX_DISKS 4
#define MIN_DISKS 2

static volatile LONG stop, reads, errors;
static volatile LONG64 bytes;
static struct {
    WCHAR path[32];
    ULONGLONG bytes;
    volatile LONG reads;
} disks[MAX_DISKS];
static int ndisks;

/* The target, and why: the rig attaches livecd.iso as `-drive format=raw` behind a
 * `usb-storage` device, and QEMU presents a raw usb-storage drive as a HARD DISK
 * (USBSTOR\Disk&Ven_QEMU&Prod_QEMU_HARDDISK), not a CD. So it is a \\.\PhysicalDriveN, found
 * below by asking each disk for its bus type, and read raw with FILE_FLAG_NO_BUFFERING: no
 * file system and no cache, so every ReadFile is disk class -> usbstor bulk-in -> usbport.
 * Wrong routes, recorded so they are not retried:
 *  - the system volume X: is the RAM disk the loader built from the ISO (ramdisk.sys), so
 *    22 GiB of reads per boot reached no USB transfer at all;
 *  - \\.\CdRom0 is NOT the stick: it is SCSI\CdRom&Ven_QEMU&Prod_QEMU_DVD-ROM, the machine's
 *    default IDE CD drive with no medium (sense 2/3A MEDIUM NOT PRESENT);
 *  - IOCTL_SCSI_PASS_THROUGH* would work since 5597f9eeac3 (classpnp carried the wrong
 *    access bits), but raw reads already cover the path and need no CDB plumbing. */

static ULONG rng(ULONG *s)
{
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    return *s;
}

static DWORD WINAPI reader(LPVOID p)
{
    ULONG id = (ULONG)(ULONG_PTR)p;
    int disk = (int)(id % ndisks); /* threads round-robin over the disks */
    ULONG seed = 0x9E3779B9u * id;
    ULONGLONG sectors = disks[disk].bytes / SECTOR;
    HANDLE h = CreateFileW(disks[disk].path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE,
                           NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    /* VirtualAlloc is page-aligned, which satisfies NO_BUFFERING's alignment rule. */
    BYTE *buf = VirtualAlloc(NULL, MAX_BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (h == INVALID_HANDLE_VALUE || !buf) {
        SAY("thread %lu: open %ls failed err=%lu\n", id, disks[disk].path, GetLastError());
        InterlockedIncrement(&errors);
        return 1;
    }
    while (!stop) {
        ULONG n = 1 + rng(&seed) % (MAX_BYTES / SECTOR);
        LARGE_INTEGER off;
        DWORD got;
        off.QuadPart = (LONGLONG)((rng(&seed) % (ULONG)(sectors - MAX_BYTES / SECTOR)) * SECTOR);
        if (!SetFilePointerEx(h, off, NULL, FILE_BEGIN) ||
            !ReadFile(h, buf, n * SECTOR, &got, NULL) || got != n * SECTOR) {
            if (InterlockedIncrement(&errors) <= 5)
                SAY("%ls: read off=%I64d len=%lu err=%lu\n", disks[disk].path, off.QuadPart,
                    n * SECTOR, GetLastError());
            continue;
        }
        InterlockedIncrement(&reads);
        InterlockedIncrement(&disks[disk].reads);
        InterlockedExchangeAdd64(&bytes, got);
    }
    CloseHandle(h);
    return 0;
}

/* Every PhysicalDrive whose adapter reports BusTypeUsb and answers its length. */
static void find_usb_disks(void)
{
    for (int i = 0; i < 16 && ndisks < MAX_DISKS; i++) {
        STORAGE_PROPERTY_QUERY q = {StorageDeviceProperty, PropertyStandardQuery};
        DECLSPEC_ALIGN(16) BYTE out[512];
        GET_LENGTH_INFORMATION len;
        WCHAR path[32];
        DWORD ret;
        HANDLE h;

        wsprintfW(path, L"\\\\.\\PhysicalDrive%d", i);
        h = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                        OPEN_EXISTING, 0, NULL);
        if (h == INVALID_HANDLE_VALUE)
            continue;
        ZeroMemory(out, sizeof out);
        BOOL ok = DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, &q, sizeof q, out, sizeof out,
                                  &ret, NULL);
        STORAGE_DEVICE_DESCRIPTOR *d = (STORAGE_DEVICE_DESCRIPTOR *)out;
        SAY("%ls: bus type %d%s\n", path, ok ? (int)d->BusType : -1, ok ? "" : " (query failed)");
        if (ok && d->BusType == BusTypeUsb) {
            if (!DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof len, &ret,
                                 NULL)) {
                SAY("%ls: IOCTL_DISK_GET_LENGTH_INFO failed err=%lu\n", path, GetLastError());
            } else if ((ULONGLONG)len.Length.QuadPart <= 4 * MAX_BYTES) {
                SAY("%ls: too small (%I64d bytes)\n", path, len.Length.QuadPart);
            } else {
                lstrcpyW(disks[ndisks].path, path);
                disks[ndisks].bytes = (ULONGLONG)len.Length.QuadPart;
                SAY("target %d: %ls, %I64u MiB, raw unbuffered reads\n", ndisks, path,
                    disks[ndisks].bytes >> 20);
                ndisks++;
            }
        }
        CloseHandle(h);
    }
}

int main(void)
{
    HANDLE th[THREADS];
    DWORD start, next = 30000;
    SYSTEM_INFO si;
    int starved = 0;

    GetSystemInfo(&si);
    find_usb_disks();
    if (ndisks < MIN_DISKS) {
        SAY("done VERDICT=FAIL (%d usb-storage disk(s); the race needs %d on one controller: "
            "is payload.yaml's second disk attached?)\n", ndisks, MIN_DISKS);
        return 1;
    }
    SAY("start: %d threads over %d disks on %lu CPUs, %d s\n", THREADS, ndisks,
        si.dwNumberOfProcessors, DURATION_MS / 1000);
    start = GetTickCount();
    for (int i = 0; i < THREADS; i++)
        th[i] = CreateThread(NULL, 0, reader, (LPVOID)(ULONG_PTR)(i + 1), 0, NULL);
    while (GetTickCount() - start < DURATION_MS) {
        Sleep(1000);
        if (GetTickCount() - start >= next) {
            SAY("t=%lus reads=%ld MiB=%I64d errors=%ld per-disk=%ld/%ld\n",
                (GetTickCount() - start) / 1000, reads, bytes >> 20, errors, disks[0].reads,
                disks[1].reads);
            next += 30000;
        }
    }
    stop = 1;
    WaitForMultipleObjects(THREADS, th, TRUE, 30000);
    SAY("reads=%ld MiB=%I64d errors=%ld cpus=%lu\n", reads, bytes >> 20, errors,
        si.dwNumberOfProcessors);
    /* Starved = under a tenth of the busiest disk's reads (and never under 1000). An absolute
     * floor alone passed a run whose second disk crawled at ~3 reads/s next to the first's
     * ~940: four threads each waiting ~1.5 s per read is a stall, not load, and it leaves
     * the two streams barely overlapping -- the race this payload exists to run. */
    LONG most = 0;
    for (int i = 0; i < ndisks; i++)
        most = disks[i].reads > most ? disks[i].reads : most;
    for (int i = 0; i < ndisks; i++) {
        SAY("  %ls: %ld reads\n", disks[i].path, disks[i].reads);
        starved += disks[i].reads < 1000 || disks[i].reads < most / 10;
    }
    if (reads < 1000) {
        SAY("done VERDICT=FAIL (only %ld reads: the storm never ran)\n", reads);
        return 1;
    }
    if (starved) {
        SAY("done VERDICT=FAIL (%d disk(s) starved, under 1000 reads or a tenth of the busiest: "
            "no real two-stream overlap)\n", starved);
        return 1;
    }
    if (errors) {
        SAY("done VERDICT=FAIL (%ld read error(s) on the usb disks)\n", errors);
        return 1;
    }
    SAY("done VERDICT=PASS (0 failure(s))\n");
    return 0;
}
