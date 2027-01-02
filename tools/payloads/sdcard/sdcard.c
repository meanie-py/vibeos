/* sdcard: raw reads, writes and verifies on an SD card. It writes only to a card of exactly
 * CARD_SIZE bytes whose first megabyte is all zero, the empty one that payload.yaml adds. */
#include <windows.h>
#include <winioctl.h>
#include <stdarg.h>
#include <stdio.h>

#define SECTOR 512
#define CARD_SIZE (4096ULL << 20)
#define LARGEST (1024 * 1024)

static int failures;

static void say(const char *format, ...)
{
    char line[300];
    va_list args;

    va_start(args, format);
    _vsnprintf(line, sizeof(line) - 1, format, args);
    va_end(args);
    line[sizeof(line) - 1] = 0;
    OutputDebugStringA(line);
    fputs(line, stdout);
}

static void check(int ok, const char *what)
{
    say("[SDCARD] %s %s\n", what, ok ? "ok" : "(FAIL)");
    failures += !ok;
}

static BOOL seek(HANDLE disk, ULONGLONG at)
{
    LARGE_INTEGER to;

    to.QuadPart = at;
    return SetFilePointerEx(disk, to, NULL, FILE_BEGIN);
}

static BOOL transfer(HANDLE disk, BOOL write, ULONGLONG at, void *data, DWORD size)
{
    DWORD done = 0;

    if (!seek(disk, at))
        return FALSE;
    if (write ? !WriteFile(disk, data, size, &done, NULL) : !ReadFile(disk, data, size, &done, NULL))
        return FALSE;
    return done == size;
}

static BOOL verify(HANDLE disk, ULONGLONG at, DWORD size)
{
    VERIFY_INFORMATION range;
    DWORD done;

    range.StartingOffset.QuadPart = at;
    range.Length = size;
    return DeviceIoControl(disk, IOCTL_DISK_VERIFY, &range, sizeof(range), NULL, 0, &done, NULL);
}

static HANDLE find_card(void)
{
    STORAGE_PROPERTY_QUERY query = {StorageDeviceProperty, PropertyStandardQuery};
    GET_LENGTH_INFORMATION length;
    union { STORAGE_DEVICE_DESCRIPTOR d; char bytes[1024]; } info;
    char name[40];
    HANDLE disk;
    DWORD done;
    int i;

    for (i = 0; i < 8; i++)
    {
        sprintf(name, "\\\\.\\PhysicalDrive%d", i);
        disk = CreateFileA(name, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                           OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
        if (disk == INVALID_HANDLE_VALUE)
            continue;
        memset(&info, 0, sizeof(info));
        length.Length.QuadPart = 0;
        if (DeviceIoControl(disk, IOCTL_STORAGE_QUERY_PROPERTY, &query, sizeof(query), &info, sizeof(info), &done, NULL)
            && info.d.BusType == BusTypeSd
            && DeviceIoControl(disk, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &length, sizeof(length), &done, NULL)
            && length.Length.QuadPart == CARD_SIZE)
        {
            say("[SDCARD] %s: '%s' serial '%s'\n", name,
                info.d.ProductIdOffset ? info.bytes + info.d.ProductIdOffset : "",
                info.d.SerialNumberOffset ? info.bytes + info.d.SerialNumberOffset : "");
            return disk;
        }
        CloseHandle(disk);
    }
    return INVALID_HANDLE_VALUE;
}

static void pattern(unsigned *words, DWORD size, unsigned seed)
{
    DWORD i;

    for (i = 0; i < size / 4; i++)
        words[i] = (i * 2654435761u) ^ seed;
}

int main(void)
{
    static const DWORD sizes[] = {SECTOR, 2 * SECTOR, 7 * SECTOR, 64 * 1024, 64 * 1024 + SECTOR, LARGEST};
    static const ULONGLONG places[] = {2ULL << 20, (1ULL << 31) - SECTOR, 3ULL << 30};
    unsigned char *data = VirtualAlloc(NULL, 2 * LARGEST, MEM_COMMIT, PAGE_READWRITE), *back = data + LARGEST;
    char what[100];
    HANDLE disk;
    DWORD i, p, start, size;
    int tries;

    for (tries = 0; (disk = find_card()) == INVALID_HANDLE_VALUE && tries < 60; tries++)
        Sleep(1000);
    check(disk != INVALID_HANDLE_VALUE, "the card is there");
    if (disk == INVALID_HANDLE_VALUE)
        goto done;
    check(transfer(disk, FALSE, 0, back, LARGEST), "reading the start");
    for (i = 0; i < LARGEST && !back[i]; i++)
        ;
    check(i == LARGEST, "the card is empty");
    if (failures)
        goto done; /* not the test's card */

    for (p = 0; p < 4; p++)
    {
        for (i = 0; i < sizeof(sizes) / sizeof(*sizes); i++)
        {
            ULONGLONG at = p == 3 ? CARD_SIZE - sizes[i] : places[p]; /* the last one ends with the card */

            size = sizes[i];
            pattern((unsigned *)data, size, i * 77 + p);
            memset(back, 0xEE, size);
            sprintf(what, "%lu bytes at %I64u: write", size, at);
            check(transfer(disk, TRUE, at, data, size), what);
            sprintf(what, "%lu bytes at %I64u: read back", size, at);
            check(transfer(disk, FALSE, at, back, size) && !memcmp(data, back, size), what);
            sprintf(what, "%lu bytes at %I64u: verify", size, at);
            check(verify(disk, at, size), what);
        }
    }
    check(!verify(disk, CARD_SIZE, SECTOR), "verifying past the end is refused");

    /* A verify that reads takes about as long as reading. */
    start = GetTickCount();
    for (i = 0; i < 8; i++)
        transfer(disk, FALSE, (ULONGLONG)i * LARGEST, back, LARGEST);
    size = GetTickCount() - start;
    start = GetTickCount();
    check(verify(disk, 0, 8 * LARGEST), "verifying 8 MB");
    start = GetTickCount() - start;
    say("[SDCARD] 8 MB: read in %lu ms, verified in %lu ms\n", size, start);
    check(start >= size / 4, "verifying really reads");
    CloseHandle(disk);
done:
    say("[SDCARD] done %s\n", failures ? "FAIL" : "PASS");
    return failures;
}
