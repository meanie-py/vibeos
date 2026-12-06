/* sptiprobe -- SCSI pass-through from a WoW64 (32-bit) process, against a native control.
 *
 * A 32-bit caller's SCSI_PASS_THROUGH is the *32 layout: DataBufferOffset / DataBuffer is a
 * 4-byte field at offset 20 and the CDB sits 8 bytes earlier than in the 64-bit struct. The
 * kernel tells the two apart with IoIs32bitProcess, which cdrom (its CDB filter), classpnp
 * and sptilib (the port drivers' pass-through parser) all ask. It was a stub answering FALSE,
 * and sptilib's Rust had dropped its WoW64 arms besides, so a 32-bit INQUIRY was parsed as
 * the 64-bit layout everywhere.
 *
 * Run as the i386 build (from the StartUp folder on amd64 media): it reports whether it is a
 * WoW64 process, launches the amd64 build of itself (ProgramData\sptiprobe\sptiprobe64.exe)
 * as the native control, then sends INQUIRY to \\.\CdRom0 through IOCTL_SCSI_PASS_THROUGH (buffered) and
 * IOCTL_SCSI_PASS_THROUGH_DIRECT. A pass is a successful ioctl, SCSI status 0, peripheral
 * type 5 (CD/DVD) and a printable vendor id, in BOTH processes.
 * Verdict: "[SPTIPROBE] done VERDICT=PASS|FAIL". */
#include <windows.h>
#include <winioctl.h>
#include <ntddscsi.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

#ifdef _WIN64
#define TAG "[SPTIPROBE:64] "
#else
#define TAG "[SPTIPROBE:32] "
#endif
#define SAY(...) DbgPrint(TAG __VA_ARGS__)

static LONG failures;
#define CHECK(cond, ...) do { if (!(cond)) { SAY("FAIL " __VA_ARGS__); failures++; } } while (0)

#define INQ_LEN 36

typedef struct {
    SCSI_PASS_THROUGH spt;
    UCHAR sense[32];
    UCHAR data[INQ_LEN];
} SPT_BUF;

typedef struct {
    SCSI_PASS_THROUGH_DIRECT sptd;
    UCHAR sense[32];
} SPTD_BUF;

static void inquiry_cdb(UCHAR *cdb)
{
    memset(cdb, 0, 16);
    cdb[0] = 0x12;   /* INQUIRY */
    cdb[4] = INQ_LEN;
}

static void judge(const char *how, BOOL ok, DWORD err, UCHAR status, const UCHAR *inq)
{
    char vendor[9];
    int i, printable = 1;
    if (!ok) {
        SAY("FAIL %s: DeviceIoControl error %lu\n", how, err);
        failures++;
        return;
    }
    memcpy(vendor, inq + 8, 8);
    vendor[8] = 0;
    for (i = 0; i < 8; i++)
        if (vendor[i] < 0x20 || vendor[i] > 0x7e) printable = 0;
    SAY("%s: scsi status %u, peripheral type %u, vendor '%s'\n", how, status, inq[0] & 0x1f,
        printable ? vendor : "?");
    CHECK(status == 0, "%s: scsi status %u\n", how, status);
    CHECK((inq[0] & 0x1f) == 5, "%s: peripheral type %u, want 5 (CD/DVD)\n", how, inq[0] & 0x1f);
    CHECK(printable && vendor[0] != ' ', "%s: vendor id not printable\n", how);
}

static void buffered(HANDLE h)
{
    SPT_BUF b;
    DWORD got = 0;
    BOOL ok;
    memset(&b, 0, sizeof(b));
    b.spt.Length = sizeof(SCSI_PASS_THROUGH);
    b.spt.CdbLength = 6;
    b.spt.SenseInfoLength = sizeof(b.sense);
    b.spt.DataIn = SCSI_IOCTL_DATA_IN;
    b.spt.DataTransferLength = INQ_LEN;
    b.spt.TimeOutValue = 10;
    b.spt.DataBufferOffset = FIELD_OFFSET(SPT_BUF, data);
    b.spt.SenseInfoOffset = FIELD_OFFSET(SPT_BUF, sense);
    inquiry_cdb(b.spt.Cdb);
    ok = DeviceIoControl(h, IOCTL_SCSI_PASS_THROUGH, &b, sizeof(b), &b, sizeof(b), &got, NULL);
    judge("buffered", ok, ok ? 0 : GetLastError(), b.spt.ScsiStatus, b.data);
}

static void direct(HANDLE h)
{
    SPTD_BUF b;
    UCHAR *data;
    DWORD got = 0;
    BOOL ok;
    /* A page-aligned buffer satisfies any AlignmentRequirement the port reports. */
    data = VirtualAlloc(NULL, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!data) {
        SAY("FAIL direct: VirtualAlloc %lu\n", GetLastError());
        failures++;
        return;
    }
    memset(&b, 0, sizeof(b));
    b.sptd.Length = sizeof(SCSI_PASS_THROUGH_DIRECT);
    b.sptd.CdbLength = 6;
    b.sptd.SenseInfoLength = sizeof(b.sense);
    b.sptd.DataIn = SCSI_IOCTL_DATA_IN;
    b.sptd.DataTransferLength = INQ_LEN;
    b.sptd.TimeOutValue = 10;
    b.sptd.DataBuffer = data;
    b.sptd.SenseInfoOffset = FIELD_OFFSET(SPTD_BUF, sense);
    inquiry_cdb(b.sptd.Cdb);
    ok = DeviceIoControl(h, IOCTL_SCSI_PASS_THROUGH_DIRECT, &b, sizeof(b), &b, sizeof(b), &got,
                         NULL);
    judge("direct", ok, ok ? 0 : GetLastError(), b.sptd.ScsiStatus, data);
    VirtualFree(data, 0, MEM_RELEASE);
}

static void probe(void)
{
    HANDLE h = CreateFileW(L"\\\\.\\CdRom0", GENERIC_READ | GENERIC_WRITE,
                           FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) {
        SAY("FAIL open \\\\.\\CdRom0: %lu\n", GetLastError());
        failures++;
        return;
    }
    buffered(h);
    direct(h);
    CloseHandle(h);
}

#ifndef _WIN64
/* The native control: the amd64 build, staged OUTSIDE the StartUp folder (anything in it
 * autostarts), at ProgramData\sptiprobe\sptiprobe64.exe on the same image root as this exe,
 * which runs from ProgramData\Microsoft\Windows\Start Menu\Programs\Startup. So strip the
 * file name and those five folders. Its exit code is its failure count. */
static void native_control(void)
{
    WCHAR exe[MAX_PATH];
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    DWORD code = 1;
    WCHAR *slash;
    int up;
    GetModuleFileNameW(NULL, exe, MAX_PATH);
    for (up = 0; up < 6; up++) {
        slash = wcsrchr(exe, L'\\');
        if (!slash) break;
        *slash = 0;
    }
    lstrcatW(exe, L"\\sptiprobe\\sptiprobe64.exe");
    SAY("native control %ls\n", exe);
    memset(&si, 0, sizeof(si));
    si.cb = sizeof(si);
    if (!CreateProcessW(exe, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        SAY("FAIL launching the native control: %lu\n", GetLastError());
        failures++;
        return;
    }
    WaitForSingleObject(pi.hProcess, 120000);
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    SAY("native control exited %lu\n", code);
    CHECK(code == 0, "the native control failed (%lu)\n", code);
}
#endif

int main(void)
{
    BOOL wow64 = FALSE;
    IsWow64Process(GetCurrentProcess(), &wow64);
    SAY("start, IsWow64Process=%d\n", wow64);
#ifndef _WIN64
    CHECK(wow64, "the i386 build is not running under WoW64\n");
    native_control();
#endif
    probe();
#ifdef _WIN64
    SAY("done failures=%ld\n", failures);
    return (int)failures;
#else
    DbgPrint("[SPTIPROBE] done VERDICT=%s failures=%ld\n", failures ? "FAIL" : "PASS", failures);
    return 0;
#endif
}
