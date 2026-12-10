/* usbstorm — a sustained usbstor/usbport soak on two CPUs, built to reproduce the -smp 2
 * transfer double-map (registry: "usbport: BUGCHECK 0xA in USBPORT_EndpointHasQueuedTransfers
 * under -smp 2"; root: USBPORT_FlushMapTransfers popped MapTransferList without
 * MapTransferSpinLock). IT DOES NOT REPRODUCE THAT RACE, and the negative control says why.
 *
 * On amd64-bios the boot ISO is a usb-storage device on qemu-xhci, so every read of it is a
 * usbstor bulk transfer through usbport. THREADS threads issue raw unbuffered reads of
 * 0.5..64 KiB at random offsets straight to the stick for DURATION_MS (see "The target" below
 * for the route): about 17 GiB, ~180x a bare boot's usbstor traffic. A pass is the guest
 * surviving with zero read errors; a failure is a read error or a bugcheck.
 *
 * Negative control (2026-12-09): the same run on a build with the MapTransferList lock removed
 * PASSED (521,541 reads, 16.4 GiB, no 0xD0B1E double-map). usbstor runs ONE SRB per device at a
 * time (FDODeviceExtension->ActiveSrb), so eight threads still feed usbport one transfer at a
 * time and MapTransferList never has two flushers racing. Reproducing the race needs
 * concurrent transfers on DIFFERENT endpoints or devices (a second usb-storage drive in the
 * rig, or storage plus an interrupt stream), which this payload cannot create from the guest.
 * So treat a pass as "usbstor/usbport survive a long SMP soak", not as evidence for that fix.
 */
#include <windows.h>
#include <winioctl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[USBSTORM] " __VA_ARGS__)

#define THREADS 8
#define MAX_BYTES 0x10000 /* per read: usbstor's maximum transfer length */
#define SECTOR 512
#define DURATION_MS (8 * 60 * 1000)

static volatile LONG stop, reads, errors;
static volatile LONG64 bytes;
static ULONGLONG disk_bytes;
static WCHAR target[32];
static BOOL on_usb; /* a PhysicalDrive reported BusTypeUsb and answered its length */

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
 *  - IOCTL_SCSI_PASS_THROUGH_DIRECT on the usb disk fails ERROR_INVALID_FUNCTION for every
 *    CDB, INQUIRY included, somewhere between partmgr and usbstor. That is an OS finding of
 *    its own, not this payload's business. */

static ULONG rng(ULONG *s)
{
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    return *s;
}

static DWORD WINAPI reader(LPVOID p)
{
    ULONG seed = 0x9E3779B9u * (ULONG)(ULONG_PTR)p;
    ULONGLONG sectors = disk_bytes / SECTOR;
    HANDLE h = CreateFileW(target, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                           OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    /* VirtualAlloc is page-aligned, which satisfies NO_BUFFERING's alignment rule. */
    BYTE *buf = VirtualAlloc(NULL, MAX_BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (h == INVALID_HANDLE_VALUE || !buf) {
        SAY("thread %lu: open failed err=%lu\n", (ULONG)(ULONG_PTR)p, GetLastError());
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
                SAY("read off=%I64d len=%lu err=%lu\n", off.QuadPart, n * SECTOR, GetLastError());
            continue;
        }
        InterlockedIncrement(&reads);
        InterlockedExchangeAdd64(&bytes, got);
    }
    CloseHandle(h);
    return 0;
}

/* The usb-storage disk: the PhysicalDrive whose adapter reports BusTypeUsb, and its length. */
static BOOL find_usb_disk(void)
{
    for (int i = 0; i < 16; i++) {
        STORAGE_PROPERTY_QUERY q = {StorageDeviceProperty, PropertyStandardQuery};
        DECLSPEC_ALIGN(16) BYTE out[512];
        GET_LENGTH_INFORMATION len;
        DWORD ret;
        HANDLE h;

        wsprintfW(target, L"\\\\.\\PhysicalDrive%d", i);
        h = CreateFileW(target, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                        OPEN_EXISTING, 0, NULL);
        if (h == INVALID_HANDLE_VALUE)
            continue;
        ZeroMemory(out, sizeof out);
        BOOL ok = DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, &q, sizeof q, out, sizeof out,
                                  &ret, NULL);
        STORAGE_DEVICE_DESCRIPTOR *d = (STORAGE_DEVICE_DESCRIPTOR *)out;
        SAY("%ls: bus type %d%s\n", target, ok ? (int)d->BusType : -1, ok ? "" : " (query failed)");
        if (ok && d->BusType == BusTypeUsb) {
            ok = DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof len, &ret,
                                 NULL);
            CloseHandle(h);
            if (!ok) {
                SAY("%ls: IOCTL_DISK_GET_LENGTH_INFO failed err=%lu\n", target, GetLastError());
                return FALSE;
            }
            disk_bytes = (ULONGLONG)len.Length.QuadPart;
            SAY("target: %ls, %I64u MiB, raw unbuffered reads\n", target, disk_bytes >> 20);
            on_usb = TRUE;
            return disk_bytes > 4 * MAX_BYTES;
        }
        CloseHandle(h);
    }
    SAY("no PhysicalDrive reports BusTypeUsb\n");
    return FALSE;
}

int main(void)
{
    HANDLE th[THREADS];
    DWORD start, next = 30000;
    SYSTEM_INFO si;

    GetSystemInfo(&si);
    if (!find_usb_disk()) {
        SAY("done VERDICT=FAIL (no usable usb-storage disk)\n");
        return 1;
    }
    SAY("start: %d threads on %lu CPUs, %d s\n", THREADS, si.dwNumberOfProcessors,
        DURATION_MS / 1000);
    start = GetTickCount();
    for (int i = 0; i < THREADS; i++)
        th[i] = CreateThread(NULL, 0, reader, (LPVOID)(ULONG_PTR)(i + 1), 0, NULL);
    while (GetTickCount() - start < DURATION_MS) {
        Sleep(1000);
        if (GetTickCount() - start >= next) {
            SAY("t=%lus reads=%ld MiB=%I64d errors=%ld\n", (GetTickCount() - start) / 1000,
                reads, bytes >> 20, errors);
            next += 30000;
        }
    }
    stop = 1;
    WaitForMultipleObjects(THREADS, th, TRUE, 30000);
    SAY("reads=%ld MiB=%I64d errors=%ld cpus=%lu\n", reads, bytes >> 20, errors,
        si.dwNumberOfProcessors);
    if (reads < 1000) {
        SAY("done VERDICT=FAIL (only %ld reads: the storm never ran)\n", reads);
        return 1;
    }
    if (!on_usb) {
        SAY("done VERDICT=FAIL (the target was not the usb-storage disk: usbport never ran)\n");
        return 1;
    }
    if (errors) {
        SAY("done VERDICT=FAIL (%ld read error(s) on the usb disk)\n", errors);
        return 1;
    }
    SAY("done VERDICT=PASS (0 failure(s))\n");
    return 0;
}
