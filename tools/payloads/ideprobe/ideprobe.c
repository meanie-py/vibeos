/* ideprobe — raw reads and writes on a SATA disk through uniata and scsiport.
 *
 *   size   both disks are there, exact to the sector (neither is a whole number of cylinders)
 *   read   sectors the host wrote hold what the host put there
 *   write  patterns written at several sizes come back in another buffer, and the
 *          sectors on either side are untouched
 *
 * The disk is opened raw and unbuffered, so no cache can answer for it.
 * Verdict: "[IDEPROBE] done VERDICT=PASS". */
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <winioctl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

#define SECTOR 512
#define DISK_BYTES (37ull << 20)
#define BIG_BYTES ((200ull << 30) + 5 * SECTOR)
#define HOST_SECTOR 2048
#define WRITE_SECTOR 16384
#define MAX_BYTES (256 * 1024)
#define GUARD 8 /* sectors checked on each side of a write */

static const ULONG sizes[] = {1, 7, 8, 9, 64, 127, 128, 200, 512}; /* sectors */

static BOOL transfer(HANDLE disk, BOOL write, ULONGLONG sector, void *buffer, ULONG sectors)
{
    LARGE_INTEGER offset;
    DWORD done = 0;
    BOOL ok;

    offset.QuadPart = (LONGLONG)sector * SECTOR;
    ok = SetFilePointerEx(disk, offset, NULL, FILE_BEGIN) &&
         (write ? WriteFile(disk, buffer, sectors * SECTOR, &done, NULL)
                : ReadFile(disk, buffer, sectors * SECTOR, &done, NULL));
    if (!ok || done != sectors * SECTOR)
    {
        DbgPrint("[IDEPROBE] %s of %lu sectors at %I64u: error %lu, %lu bytes\n", write ? "write" : "read",
                 sectors, sector, ok ? 0 : GetLastError(), done);
        return FALSE;
    }
    return TRUE;
}

/* The disk whose size is right to within a megabyte. */
static HANDLE find_disk(ULONGLONG bytes, BOOL *size_ok)
{
    char path[32];
    int i;

    for (i = 0; i < 16; i++)
    {
        GET_LENGTH_INFORMATION length = {{{0}}};
        LONGLONG off;
        DWORD ret;
        HANDLE disk;

        wsprintfA(path, "\\\\.\\PhysicalDrive%d", i);
        disk = CreateFileA(path, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                           OPEN_EXISTING, FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH, NULL);
        if (disk == INVALID_HANDLE_VALUE)
            continue;
        DeviceIoControl(disk, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &length, sizeof(length), &ret, NULL);
        off = length.Length.QuadPart - (LONGLONG)bytes;
        if (off > -(1 << 20) && off < 1 << 20)
        {
            DbgPrint("[IDEPROBE] %s: %I64u bytes, %I64d sectors off\n", path, length.Length.QuadPart, off / SECTOR);
            *size_ok = off == 0;
            return disk;
        }
        CloseHandle(disk);
    }
    DbgPrint("[IDEPROBE] no disk of %I64u bytes\n", bytes);
    return INVALID_HANDLE_VALUE;
}

int main(void)
{
    ULONG *out = VirtualAlloc(NULL, MAX_BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    ULONG *in = VirtualAlloc(NULL, MAX_BYTES + 2 * GUARD * SECTOR, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    BOOL small_ok = FALSE, big_ok = FALSE, size_ok, read_ok = TRUE, write_ok = TRUE;
    HANDLE disk = find_disk(DISK_BYTES, &small_ok), big = find_disk(BIG_BYTES, &big_ok);
    ULONG s, i;

    if (!out || !in || disk == INVALID_HANDLE_VALUE || big == INVALID_HANDLE_VALUE)
    {
        DbgPrint("[IDEPROBE] done VERDICT=FAIL\n");
        return 1;
    }
    size_ok = small_ok && big_ok && transfer(disk, FALSE, DISK_BYTES / SECTOR - 1, in, 1) &&
              transfer(big, FALSE, BIG_BYTES / SECTOR - 1, in, 1);
    CloseHandle(big);
    DbgPrint("[IDEPROBE] size %s\n", size_ok ? "PASS" : "FAIL");

    for (s = 0; s < ARRAYSIZE(sizes); s++)
    {
        ULONG sector = HOST_SECTOR + 3 * s, first = 3 * s * (SECTOR / 4), bad = 0;

        FillMemory(in, MAX_BYTES, 0xEE);
        if (!transfer(disk, FALSE, sector, in, sizes[s]))
            read_ok = FALSE;
        for (i = 0; i < sizes[s] * (SECTOR / 4); i++)
            bad += in[i] != first + i;
        if (bad)
        {
            DbgPrint("[IDEPROBE] read of %lu sectors: %lu wrong words, first word %08lx\n", sizes[s], bad, in[0]);
            read_ok = FALSE;
        }
    }
    DbgPrint("[IDEPROBE] read %s\n", read_ok ? "PASS" : "FAIL");

    for (s = 0; s < ARRAYSIZE(sizes); s++)
    {
        ULONG sector = WRITE_SECTOR + s * 1024, words = sizes[s] * (SECTOR / 4), guard = GUARD * (SECTOR / 4), bad = 0;

        for (i = 0; i < words; i++)
            out[i] = 0xA5000000 ^ (s << 20) ^ i;
        FillMemory(in, MAX_BYTES + 2 * GUARD * SECTOR, 0xEE);
        if (!transfer(disk, TRUE, sector, out, sizes[s]) ||
            !transfer(disk, FALSE, sector - GUARD, in, sizes[s] + 2 * GUARD))
            write_ok = FALSE;
        for (i = 0; i < words + 2 * guard; i++)
            bad += in[i] != (i < guard || i >= guard + words ? 0 : out[i - guard]);
        if (bad)
        {
            DbgPrint("[IDEPROBE] write of %lu sectors: %lu wrong words, first word %08lx\n", sizes[s], bad, in[guard]);
            write_ok = FALSE;
        }
    }
    DbgPrint("[IDEPROBE] write %s\n", write_ok ? "PASS" : "FAIL");
    CloseHandle(disk);
    DbgPrint("[IDEPROBE] done VERDICT=%s\n", size_ok && read_ok && write_ok ? "PASS" : "FAIL");
    return 0;
}
