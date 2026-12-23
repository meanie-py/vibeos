/*
 * emptycd -- a CD drive with no disc must say so. Opening a file, listing a directory or reading
 * the volume label on it fails with ERROR_NOT_READY (21), which is what Windows returns and what
 * programs test for before asking for a disc. The status takes the file systems' "user induced"
 * path through IoRaiseHardError, whose stub used to replace it with STATUS_NOT_IMPLEMENTED.
 *
 * payload.yaml adds a drive with no medium. The boot CD is a drive letter too, so the empty one is
 * found by asking the device itself (IOCTL_STORAGE_CHECK_VERIFY), not by its letter.
 */
#include <windows.h>
#include <winioctl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[EMPTYCD] " __VA_ARGS__)

static int failures;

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

static BOOL drive_is_empty(WCHAR letter)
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
        return FALSE;
    }
    ok = DeviceIoControl(h, IOCTL_STORAGE_CHECK_VERIFY2, NULL, 0, NULL, 0, &got, NULL);
    err = ok ? 0 : GetLastError();
    CloseHandle(h);
    SAY("drive %c: check verify error %lu\n", letter, err);
    return err == ERROR_NOT_READY;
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

int main(void)
{
    WCHAR root[] = L"X:\\", c;
    int empty = 0;

    SetErrorMode(SEM_FAILCRITICALERRORS); /* Windows would ask for a disc */
    for (c = 'A'; c <= 'Z'; c++)
    {
        root[0] = c;
        if (GetDriveTypeW(root) != DRIVE_CDROM || !drive_is_empty(c))
            continue;
        empty++;
        check_drive(c);
    }
    if (!empty)
    {
        SAY("FAIL no empty CD drive found\n");
        failures++;
    }
    SAY("done VERDICT=%s\n", failures ? "FAIL" : "PASS");
    return failures;
}
