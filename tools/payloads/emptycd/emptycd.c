/*
 * emptycd -- a CD drive with no disc must say so. Opening a file, listing a directory or reading
 * the volume label on it fails with ERROR_NOT_READY (21), which is what Windows returns and what
 * programs test for before asking for a disc. The status takes the file systems' "user induced"
 * path through IoRaiseHardError, whose stub used to replace it with STATUS_NOT_IMPLEMENTED.
 *
 * payload.yaml adds a drive with no medium and one with a disc (arm64 does not boot from a CD
 * drive). They are told apart by asking the device itself (IOCTL_STORAGE_CHECK_VERIFY), not by
 * letter. A drive with a disc must still answer: its capacity has to hold the ISO 9660 volume on
 * it, the volume has to be readable to its end, and the lead-out in its TOC has to match that capacity.
 */
#include <windows.h>
#include <winioctl.h>
#include <ntddcdrm.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[EMPTYCD] " __VA_ARGS__)

static int failures;
#define CHECK(cond, ...) do { if (!(cond)) { SAY("FAIL " __VA_ARGS__); failures++; } } while (0)

static void expect_not_ready(const char *what, BOOL failed, DWORD err)
{
    if (failed && err == ERROR_NOT_READY)
    {
        SAY("ok %s: error 21\n", what);
        return;
    }
    SAY("FAIL %s: %s, error %lu, expected 21\n", what, failed ? "failed" : "succeeded", err);
    failures++;
}

static DWORD check_verify(WCHAR letter)
{
    WCHAR dev[] = L"\\\\.\\X:";
    DWORD got, err;
    HANDLE h;
    BOOL ok;

    dev[4] = letter;
    h = CreateFileW(dev, FILE_READ_ATTRIBUTES, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE)
    {
        SAY("drive %c: device open error %lu\n", letter, GetLastError());
        return ERROR_INVALID_HANDLE;
    }
    ok = DeviceIoControl(h, IOCTL_STORAGE_CHECK_VERIFY2, NULL, 0, NULL, 0, &got, NULL);
    err = ok ? 0 : GetLastError();
    CloseHandle(h);
    SAY("drive %c: check verify error %lu\n", letter, err);
    return err;
}

static void check_drive(WCHAR letter)
{
    WCHAR root[] = L"X:\\", file[] = L"X:\\nofile.txt", all[] = L"X:\\*";
    WIN32_FIND_DATAW fd;
    WCHAR label[64];
    HANDLE h;
    BOOL ok;

    root[0] = file[0] = all[0] = letter;

    h = CreateFileW(file, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    expect_not_ready("CreateFile", h == INVALID_HANDLE_VALUE, GetLastError());
    if (h != INVALID_HANDLE_VALUE)
        CloseHandle(h);

    h = FindFirstFileW(all, &fd);
    expect_not_ready("FindFirstFile", h == INVALID_HANDLE_VALUE, GetLastError());
    if (h != INVALID_HANDLE_VALUE)
        FindClose(h);

    ok = GetVolumeInformationW(root, label, 64, NULL, NULL, NULL, NULL, 0);
    expect_not_ready("GetVolumeInformation", !ok, GetLastError());
}

static BOOL read_sector(HANDLE h, ULONGLONG lba, BYTE *buf)
{
    LARGE_INTEGER pos;
    DWORD got;

    pos.QuadPart = lba * 2048;
    return SetFilePointerEx(h, pos, NULL, FILE_BEGIN) && ReadFile(h, buf, 2048, &got, NULL) && got == 2048;
}

static void check_disc(WCHAR letter)
{
    static BYTE raw[4096 + 4096];
    BYTE *buf = (BYTE *)(((ULONG_PTR)raw + 4095) & ~(ULONG_PTR)4095);
    WCHAR dev[] = L"\\\\.\\X:";
    DISK_GEOMETRY geo = {0};
    GET_LENGTH_INFORMATION len = {{{0}}};
    CDROM_TOC toc = {{0}};
    CDROM_TOC_SESSION_DATA ses = {{0}};
    ULONGLONG sectors, volume = 0, leadout;
    DWORD got;
    HANDLE h;

    dev[4] = letter;
    h = CreateFileW(dev, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE)
    {
        SAY("FAIL disc %c: open error %lu\n", letter, GetLastError());
        failures++;
        return;
    }
    CHECK(DeviceIoControl(h, IOCTL_STORAGE_CHECK_VERIFY, NULL, 0, NULL, 0, &got, NULL),
          "disc %c: check verify error %lu\n", letter, GetLastError());
    CHECK(DeviceIoControl(h, IOCTL_CDROM_GET_DRIVE_GEOMETRY, NULL, 0, &geo, sizeof(geo), &got, NULL),
          "disc %c: geometry error %lu\n", letter, GetLastError());
    CHECK(geo.BytesPerSector == 2048, "disc %c: %lu bytes per sector\n", letter, geo.BytesPerSector);
    CHECK(DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof(len), &got, NULL),
          "disc %c: length error %lu\n", letter, GetLastError());
    sectors = len.Length.QuadPart / 2048;

    /* The primary volume descriptor, sector 16: "CD001", and the volume's size at offset 80. */
    if (read_sector(h, 16, buf) && buf[1] == 'C' && buf[2] == 'D' && buf[3] == '0')
        volume = *(ULONG *)(buf + 80);
    CHECK(volume && sectors >= volume, "disc %c: %lu sectors, volume has %lu\n", letter, (ULONG)sectors, (ULONG)volume);
    /* cdfs ends the volume at the size in the descriptor; the medium may be longer (padding). */
    CHECK(volume && read_sector(h, volume - 1, buf), "disc %c: last sector unreadable, error %lu\n", letter, GetLastError());

    CHECK(DeviceIoControl(h, IOCTL_CDROM_READ_TOC, NULL, 0, &toc, sizeof(toc), &got, NULL),
          "disc %c: TOC error %lu\n", letter, GetLastError());
    CHECK(toc.FirstTrack == 1 && toc.LastTrack == 1 && toc.TrackData[0].TrackNumber == 1 &&
          (toc.TrackData[0].Control & 4) && toc.TrackData[1].TrackNumber == 0xAA,
          "disc %c: TOC tracks %u-%u, control %u, then %u\n", letter, toc.FirstTrack, toc.LastTrack,
          toc.TrackData[0].Control, toc.TrackData[1].TrackNumber);
    leadout = (toc.TrackData[1].Address[1] * 60 + toc.TrackData[1].Address[2]) * 75 + toc.TrackData[1].Address[3] - 150;
    CHECK(leadout == sectors, "disc %c: lead-out at %lu, capacity %lu\n", letter, (ULONG)leadout, (ULONG)sectors);
    CHECK(DeviceIoControl(h, IOCTL_CDROM_GET_LAST_SESSION, NULL, 0, &ses, sizeof(ses), &got, NULL) &&
          ses.FirstCompleteSession == 1 && ses.LastCompleteSession == 1,
          "disc %c: last session error %lu, sessions %u-%u\n", letter, GetLastError(),
          ses.FirstCompleteSession, ses.LastCompleteSession);
    SAY("disc %c: %lu sectors, volume %lu, lead-out %lu\n", letter, (ULONG)sectors, (ULONG)volume, (ULONG)leadout);
    CloseHandle(h);
}

int main(void)
{
    WCHAR root[] = L"X:\\", c;
    int empty = 0, discs = 0;
    DWORD err;

    SetErrorMode(SEM_FAILCRITICALERRORS); /* Windows would ask for a disc */
    for (c = 'A'; c <= 'Z'; c++)
    {
        root[0] = c;
        if (GetDriveTypeW(root) != DRIVE_CDROM)
            continue;
        err = check_verify(c);
        if (err == ERROR_NOT_READY)
        {
            empty++;
            check_drive(c);
        }
        else if (!err)
        {
            discs++;
            check_disc(c);
        }
    }
    CHECK(empty == 1, "%d empty CD drives, expected 1\n", empty);
    CHECK(discs, "no CD drive with a disc\n");
    SAY("done VERDICT=%s\n", failures ? "FAIL" : "PASS");
    return failures;
}
