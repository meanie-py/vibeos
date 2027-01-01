/*
 * NtLockFile with an event: whatever the handle is, the file can be closed and deleted afterwards.
 * The lines are the same on Windows 11 (`vibeos-cli winref run`), except for the notes: it takes a
 * lock that needs no waiting without looking at the event, so a wrong handle is no error there.
 */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>

NTSTATUS NTAPI NtLockFile(HANDLE, HANDLE, PIO_APC_ROUTINE, PVOID, PIO_STATUS_BLOCK, PLARGE_INTEGER,
                          PLARGE_INTEGER, ULONG, BOOLEAN, BOOLEAN);

static void try(const char *what, HANDLE event)
{
    /* Not %TEMP%: on the live CD that is read-only. */
    static const wchar_t path[] = L"C:\\lockevent.tmp";
    LARGE_INTEGER offset = { { 0 } }, length = { { 16 } };
    IO_STATUS_BLOCK iosb;
    HANDLE file;
    NTSTATUS status;
    BOOL closed, deleted;

    DeleteFileW(path);
    file = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (file == INVALID_HANDLE_VALUE) {
        printf("%s: no file, err=%lu\n", what, GetLastError());
        return;
    }
    status = NtLockFile(file, event, NULL, NULL, &iosb, &offset, &length, 0, TRUE, TRUE);
    closed = CloseHandle(file);
    deleted = DeleteFileW(path);
    printf("note: %s status=0x%lx\n", what, (unsigned long)status);
    printf("%s: closed=%d deleted=%d there=%d\n", what, closed, deleted,
           GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES);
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
