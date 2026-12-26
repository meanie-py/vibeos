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
 * A pass is the guest surviving DURATION_MS with zero read errors, reads on every disk, and no
 * Sleep(1000) or single read over LATE_MS; a failure is a read error, a starved disk or
 * thread, a late timer or read, or a bugcheck (0xD0B1E being the race itself). A disk that
 * stops altogether keeps the payload from ending (STOPPED_MS).
 */
#include <windows.h>
#include <winioctl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[USBSTORM] " __VA_ARGS__)

#define THREADS 8
#define MAX_BYTES 0x10000 /* per read: usbstor's maximum transfer length */
#define SECTOR 512
#define DURATION_MS (8 * 60 * 1000)

/* The longest a Sleep(1000) of the main thread, or one read, may take. A CPU that never leaves
 * its DPC queue does not look at expired timers: a run on 2026-12-25 passed every other check
 * with a 42 s read, and in another one a Sleep(1000) had not returned after 740 s. A good run's
 * longest read was 93 ms (2026-12-10), so 5 s leaves room for a busy host. If this fails, look
 * at the kernel; do not raise it to get a pass. */
#define LATE_MS 5000

/* A disk that delivers nothing for this long has stopped, as opposed to being slow: on 2026-12-25
 * one stood still from t=309 s to the end while the other went on. The payload then never
 * ends, so the harness reaches its time limit and saves the guest's memory in that state. */
#define STOPPED_MS 60000

#define MAX_DISKS 4
#define MIN_DISKS 2

static volatile LONG stop, reads, errors;
static volatile LONG64 bytes;
static struct {
    WCHAR path[32];
    ULONGLONG bytes;
    volatile LONG reads;
    /* ReadFile wall time, ms: splits a slow I/O path (long reads) from threads that are
     * simply not running (short reads, few of them) when one disk falls behind. */
    volatile LONG64 read_ms;
    volatile LONG max_ms;
} disks[MAX_DISKS];
static int ndisks;
/* Per thread: reads, and the CPU it last ran a read on. A disk that falls behind is only
 * evidence about the disk if its threads are not all on one CPU. */
static volatile LONG thread_reads[THREADS + 1], thread_cpu[THREADS + 1];
static DWORD thread_tid[THREADS + 1];
/* Tick count at which a thread's current read began, 0 between reads: a read that has not come
 * back yet is in no maximum, and the one that never does is the one to report. */
static volatile LONG read_since[THREADS + 1];
DWORD WINAPI GetCurrentProcessorNumber(void);

/* Per-CPU time split, from NtQuerySystemInformation(SystemProcessorPerformanceInformation):
 * tells a CPU drowned in DPCs from one sitting IDLE while threads wait to run on it. */
typedef struct {
    LARGE_INTEGER IdleTime, KernelTime, UserTime, DpcTime, InterruptTime;
    ULONG InterruptCount;
} CPU_PERF;
typedef LONG(WINAPI *NTQSI)(ULONG, PVOID, ULONG, PULONG);
#define MAX_CPUS 8
static CPU_PERF perf_last[MAX_CPUS];

static void say_cpu_split(NTQSI q, DWORD ncpu)
{
    CPU_PERF now[MAX_CPUS];
    ULONG ret;
    if (!q || ncpu > MAX_CPUS || q(8 /* SystemProcessorPerformanceInformation */, now,
                                  ncpu * sizeof(CPU_PERF), &ret) < 0)
        return;
    for (DWORD c = 0; c < ncpu; c++) {
        /* KernelTime includes IdleTime; DPC and interrupt time are inside KernelTime too. */
        LONGLONG idle = now[c].IdleTime.QuadPart - perf_last[c].IdleTime.QuadPart;
        LONGLONG kern = now[c].KernelTime.QuadPart - perf_last[c].KernelTime.QuadPart;
        LONGLONG user = now[c].UserTime.QuadPart - perf_last[c].UserTime.QuadPart;
        LONGLONG dpc = now[c].DpcTime.QuadPart - perf_last[c].DpcTime.QuadPart;
        LONGLONG intr = now[c].InterruptTime.QuadPart - perf_last[c].InterruptTime.QuadPart;
        LONGLONG total = kern + user;
        if (total > 0)
            SAY("  cpu %lu: idle %I64d%% dpc %I64d%% intr %I64d%% kernel %I64d%% user %I64d%%\n",
                c, idle * 100 / total, dpc * 100 / total, intr * 100 / total,
                (kern - idle - dpc - intr) * 100 / total, user * 100 / total);
        perf_last[c] = now[c];
    }
}

static void note_max(volatile LONG *max, LONG ms)
{
    LONG seen;
    while (ms > (seen = *max) && InterlockedCompareExchange(max, ms, seen) != seen)
        ;
}

/* Pairs of threads round-robin over the disks: ids 1,2 -> disk 0, 3,4 -> disk 1, ...
 * Plain id % ndisks gave every disk-1 thread an odd id, and new threads take their ideal
 * processor round-robin, so a slow disk 1 could not be told from a slow CPU. */
static int disk_of(ULONG id)
{
    return (int)(((id - 1) / 2) % ndisks);
}

/* Counts the reads still under way into their disk's maximum. */
static void note_pending_reads(void)
{
    for (ULONG t = 1; t <= THREADS; t++) {
        LONG since = read_since[t];
        if (since)
            note_max(&disks[disk_of(t)].max_ms, (LONG)(GetTickCount() - (DWORD)since));
    }
}

/* Called every second. Returns nonzero once a disk has stopped, and from then on. */
static int watch_disks(DWORD start)
{
    static struct {
        LONG reads;
        DWORD since;
        int stopped;
    } seen[MAX_DISKS];
    static int any;
    DWORD now = GetTickCount();

    for (int d = 0; d < ndisks; d++) {
        LONG n = disks[d].reads;
        if (n != seen[d].reads || !seen[d].since) {
            if (seen[d].stopped)
                SAY("t=%lus disk %d MOVES AGAIN after %lu s\n", (now - start) / 1000, d,
                    (now - seen[d].since) / 1000);
            seen[d].reads = n;
            seen[d].since = now ? now : 1;
            seen[d].stopped = 0;
        } else if (!seen[d].stopped && now - seen[d].since >= STOPPED_MS) {
            SAY("t=%lus disk %d STOPPED: no read came back for %lu s, %ld reads; not ending, so "
                "that the harness saves the memory\n", (now - start) / 1000, d,
                (now - seen[d].since) / 1000, n);
            for (ULONG t = 1; t <= THREADS; t++)
                if (disk_of(t) == d) {
                    LONG begun = read_since[t];
                    SAY("  thread %lu: tid %lu, %ld reads, last on cpu %ld, current read %ld ms\n", t,
                        thread_tid[t], thread_reads[t], thread_cpu[t],
                        begun ? (LONG)(now - (DWORD)begun) : 0);
                }
            seen[d].stopped = 1;
            any = 1;
        }
    }
    return any;
}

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
    int disk = disk_of(id);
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
        DWORD t0 = GetTickCount();
        read_since[id] = (LONG)(t0 ? t0 : 1);
        if (!SetFilePointerEx(h, off, NULL, FILE_BEGIN) ||
            !ReadFile(h, buf, n * SECTOR, &got, NULL) || got != n * SECTOR) {
            if (InterlockedIncrement(&errors) <= 5)
                SAY("%ls: read off=%I64d len=%lu err=%lu\n", disks[disk].path, off.QuadPart,
                    n * SECTOR, GetLastError());
            read_since[id] = 0;
            continue;
        }
        read_since[id] = 0;
        InterlockedIncrement(&reads);
        InterlockedIncrement(&disks[disk].reads);
        InterlockedIncrement(&thread_reads[id]);
        thread_cpu[id] = (LONG)GetCurrentProcessorNumber();
        LONG ms = (LONG)(GetTickCount() - t0);
        InterlockedExchangeAdd64(&disks[disk].read_ms, ms);
        note_max(&disks[disk].max_ms, ms);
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
    int starved = 0, late = 0;
    volatile LONG max_sleep = 0;
    LARGE_INTEGER qpf, q0, q1;

    QueryPerformanceFrequency(&qpf);
    GetSystemInfo(&si);
    NTQSI ntqsi = (NTQSI)GetProcAddress(GetModuleHandleW(L"ntdll.dll"), "NtQuerySystemInformation");
    /* The observer must not starve with the readers it is reporting on: it printed twice in
     * 480 s at normal priority on a run where half the readers starved. */
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    find_usb_disks();
    if (ndisks < MIN_DISKS) {
        SAY("done VERDICT=FAIL (%d usb-storage disk(s); the race needs %d on one controller: "
            "is payload.yaml's second disk attached?)\n", ndisks, MIN_DISKS);
        return 1;
    }
    SAY("start: %d threads over %d disks on %lu CPUs, %d s\n", THREADS, ndisks,
        si.dwNumberOfProcessors, DURATION_MS / 1000);
    say_cpu_split(ntqsi, si.dwNumberOfProcessors); /* baseline, prints the boot-to-now split */
    start = GetTickCount();
    for (int i = 0; i < THREADS; i++)
        th[i] = CreateThread(NULL, 0, reader, (LPVOID)(ULONG_PTR)(i + 1), 0,
                             &thread_tid[i + 1]);
    while (GetTickCount() - start < DURATION_MS || watch_disks(start)) {
        QueryPerformanceCounter(&q0);
        Sleep(1000);
        QueryPerformanceCounter(&q1);
        note_max(&max_sleep, (LONG)((q1.QuadPart - q0.QuadPart) * 1000 / qpf.QuadPart));
        watch_disks(start);
        if (GetTickCount() - start >= next) {
            SAY("t=%lus reads=%ld MiB=%I64d errors=%ld per-disk=%ld/%ld\n",
                (GetTickCount() - start) / 1000, reads, bytes >> 20, errors, disks[0].reads,
                disks[1].reads);
            for (int t = 1; t <= THREADS; t++)
                SAY("  thread %d: disk %d, %ld reads, last on cpu %ld\n", t,
                    ((t - 1) / 2) % ndisks, thread_reads[t], thread_cpu[t]);
            say_cpu_split(ntqsi, si.dwNumberOfProcessors);
            SAY("  Sleep(1000): max %ld ms\n", max_sleep);
            note_pending_reads();
            for (int d = 0; d < ndisks; d++)
                SAY("  disk %d: ReadFile avg %I64d ms, max %ld ms\n", d,
                    disks[d].reads ? disks[d].read_ms / disks[d].reads : 0, disks[d].max_ms);
            next += 30000;
        }
    }
    stop = 1;
    WaitForMultipleObjects(THREADS, th, TRUE, 30000);
    note_pending_reads(); /* whatever has still not come back */
    SAY("reads=%ld MiB=%I64d errors=%ld cpus=%lu\n", reads, bytes >> 20, errors,
        si.dwNumberOfProcessors);
    /* Printed before any verdict, so a starved run shows them too. */
    SAY("  Sleep(1000): max %ld ms, limit %d%s\n", max_sleep, LATE_MS,
        max_sleep > LATE_MS ? ": LATE" : "");
    late += max_sleep > LATE_MS;
    for (int i = 0; i < ndisks; i++) {
        SAY("  disk %d: longest read %ld ms, limit %d%s\n", i, disks[i].max_ms, LATE_MS,
            disks[i].max_ms > LATE_MS ? ": LATE" : "");
        late += disks[i].max_ms > LATE_MS;
    }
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
    /* Starved THREAD: under a tenth of the busiest thread. Catches a scheduler that strands
     * ready threads on a CPU pinned at DISPATCH_LEVEL (KiIdleSchedule was a stub until
     * 2026-12-10): half the readers sat at 0-4 reads while the disk totals still balanced,
     * because each disk had one healthy pair of threads. */
    LONG most_thread = 0;
    int starved_threads = 0;
    for (int t = 1; t <= THREADS; t++)
        most_thread = thread_reads[t] > most_thread ? thread_reads[t] : most_thread;
    for (int t = 1; t <= THREADS; t++)
        if (thread_reads[t] < most_thread / 10) {
            SAY("  thread %d starved: %ld reads, busiest thread %ld\n", t, thread_reads[t],
                most_thread);
            starved_threads++;
        }
    if (starved_threads) {
        SAY("done VERDICT=FAIL (%d reader thread(s) starved, under a tenth of the busiest: "
            "ready threads stranded on a busy CPU?)\n", starved_threads);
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
    if (late) {
        SAY("done VERDICT=FAIL (%d of the longest sleep and the longest read per disk over %d ms: "
            "timers or threads waiting on a busy CPU?)\n", late, LATE_MS);
        return 1;
    }
    SAY("done VERDICT=PASS (0 failure(s))\n");
    return 0;
}
