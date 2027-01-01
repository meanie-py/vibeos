/*
 * NtLockFile with an event: a handle that isn't an event is answered with an error, and the file can
 * be closed and deleted afterwards. With a real event the lock is taken. Prints the same lines on
 * Windows 11 (`vibeos-cli winref run`).
 */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>

NTSTATUS NTAPI NtLockFile(HANDLE, HANDLE, PIO_APC_ROUTINE, PVOID, PIO_STATUS_BLOCK, PLARGE_INTEGER,
                          PLARGE_INTEGER, ULONG, BOOLEAN, BOOLEAN);

static void try(const char *what, HANDLE event)
{
    wchar_t path[MAX_PATH];
    LARGE_INTEGER offset = { { 0 } }, length = { { 16 } };
    IO_STATUS_BLOCK iosb;
    HANDLE file;
    NTSTATUS status;
    BOOL closed, deleted;

    GetTempPathW(MAX_PATH, path);
    wcscat(path, L"lockevent.tmp");
    DeleteFileW(path);
    file = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    status = NtLockFile(file, event, NULL, NULL, &iosb, &offset, &length, 0, TRUE, TRUE);
    closed = CloseHandle(file);
    deleted = DeleteFileW(path);
    printf("%s: status=0x%lx closed=%d deleted=%d there=%d\n", what, (unsigned long)status, closed,
           deleted, GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES);
}
int main(void)
{
    HANDLE event = CreateEventW(NULL, TRUE, FALSE, NULL);
    setvbuf(stdout, NULL, _IONBF, 0);
    try("none", NULL);
    try("event", event);
    try("closed-handle", (HANDLE)(ULONG_PTR)0x7ff0);
    try("not-an-event", GetCurrentProcess());
    printf("probe done\n");
    return 0;
}
