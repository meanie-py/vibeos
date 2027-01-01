/*
 * diskerr -- what a program gets from a disk that refuses requests.
 *
 * host.py serves the disk (48 MiB, with a mark in its last block, blank otherwise) and does the refusing: it acts on
 * each "[DISKERR] arm" line and answers on the disk's last sector, whose first bytes then hold the
 * case's number. What reached the disk is checked there too.
 */
#include <windows.h>
#include <winioctl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[DISKERR] " __VA_ARGS__)
#define DISK_SIZE (48ull << 20)
#define BLOCK 4096

static int failures, step;
static HANDLE disk, through;
static BYTE *buf;

static DWORD io(HANDLE h, BOOL write, ULONGLONG at)
{
    LARGE_INTEGER pos;
    DWORD got = 0;

    pos.QuadPart = at;
    if (!SetFilePointerEx(h, pos, NULL, FILE_BEGIN))
        return GetLastError();
    if (!(write ? WriteFile(h, buf, BLOCK, &got, NULL) : ReadFile(h, buf, BLOCK, &got, NULL)))
        return GetLastError();
    return got == BLOCK ? 0 : ERROR_HANDLE_EOF;
}

/* Have the host do `what` ("write 1": refuse one write, "write -1": all of them) and wait until it has. */
static void arm(const char *what)
{
    DWORD start = GetTickCount();

    SAY("arm %d %s\n", ++step, what);
    do
    {
        Sleep(100);
        if (!io(disk, FALSE, DISK_SIZE - BLOCK) && *(int *)buf == step)
            return;
    } while (GetTickCount() - start < 60000);
    SAY("FAIL %d: the host doesn't answer\n", step);
    failures++;
}

static void expect(const char *what, DWORD err, DWORD wanted, DWORD start)
{
    BOOL ok = err == wanted;

    SAY("%s %d %s: error %lu, expected %lu, %lu ms\n", ok ? "ok" : "FAIL", step, what, err, wanted, GetTickCount() - start);
    failures += !ok;
}

/* Block `step` of the disk, filled with the step's number. */
static void write_case(const char *what, const char *refuse, HANDLE h, DWORD wanted)
{
    DWORD start;

    arm(refuse);
    FillMemory(buf, BLOCK, step);
    start = GetTickCount();
    expect(what, io(h, TRUE, (ULONGLONG)step << 20), wanted, start);
}

static void read_case(const char *what, const char *refuse, DWORD wanted)
{
    DWORD start;

    arm(refuse);
    start = GetTickCount();
    expect(what, io(disk, FALSE, (ULONGLONG)step << 20), wanted, start);
}

static void verify_case(const char *what, const char *refuse, DWORD wanted)
{
    VERIFY_INFORMATION v;
    DWORD start, got;

    arm(refuse);
    v.StartingOffset.QuadPart = (ULONGLONG)step << 20;
    v.Length = 1 << 20;
    start = GetTickCount();
    expect(what, DeviceIoControl(disk, IOCTL_DISK_VERIFY, &v, sizeof(v), NULL, 0, &got, NULL) ? 0 : GetLastError(), wanted, start);
}

static void flush_case(const char *what, const char *refuse, DWORD wanted)
{
    DWORD start;

    arm(refuse);
    start = GetTickCount();
    expect(what, FlushFileBuffers(disk) ? 0 : GetLastError(), wanted, start);
}

int main(void)
{
    WCHAR name[] = L"\\\\.\\PhysicalDrive0";
    GET_LENGTH_INFORMATION len;
    DWORD got;

    buf = VirtualAlloc(NULL, BLOCK, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    for (; name[17] <= '9'; name[17]++)
    {
        disk = CreateFileW(name, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING,
                           FILE_FLAG_NO_BUFFERING, NULL);
        if (disk == INVALID_HANDLE_VALUE)
            continue;
        if (DeviceIoControl(disk, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof(len), &got, NULL) &&
            len.Length.QuadPart == DISK_SIZE && !io(disk, FALSE, DISK_SIZE - BLOCK) && !memcmp(buf + 4, "DISKERR", 8))
            break;
        CloseHandle(disk);
    }
    if (name[17] > '9')
    {
        SAY("FAIL the disk from host.py isn't there\n");
        failures++;
    }
    else
    {
        SAY("disk %c\n", name[17]);
        through = CreateFileW(name, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING,
                              FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH, NULL);
        write_case("a write", "none 0", disk, 0);
        write_case("a write refused once", "write 1", disk, 0);
        write_case("a write always refused", "write -1", disk, ERROR_CRC);
        read_case("a read refused once", "read 1", 0);
        read_case("a read always refused", "read -1", ERROR_CRC);
        flush_case("a flush", "none 0", 0);
        flush_case("a flush refused once", "flush 1", 0);
        flush_case("a flush always refused", "flush -1", ERROR_IO_DEVICE);
        write_case("a write-through", "none 0", through, 0);
        write_case("a write afterwards", "none 0", disk, 0);
        verify_case("a megabyte verified", "none 0", 0);
        verify_case("a megabyte that can't be read verified", "read -1", ERROR_CRC);
        arm("none 0");
    }
    SAY("done VERDICT=%s\n", failures ? "FAIL" : "PASS");
    return failures;
}
