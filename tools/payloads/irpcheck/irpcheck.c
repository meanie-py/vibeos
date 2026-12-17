/* Independent Win32 client of the leaf and queued IRP pilots. */
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <winternl.h>

ULONG __cdecl DbgPrint(const char *, ...);
static unsigned checks, failures;
#define CHECK(expr) do { ++checks; if (!(expr)) { ++failures; \
    DbgPrint("[IRPCHECK] line %d failed (%lu) %s\n", __LINE__, GetLastError(), #expr); \
} } while (0)

static void check_null(void)
{
    HANDLE file = CreateFileW(L"NUL", GENERIC_READ | GENERIC_WRITE,
                              FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                              OPEN_EXISTING, 0, NULL);
    CHECK(file != INVALID_HANDLE_VALUE);
    if (file == INVALID_HANDLE_VALUE) return;

    char buffer[19] = {0};
    DWORD length = 0;
    CHECK(WriteFile(file, buffer, sizeof(buffer), &length, NULL) && length == sizeof(buffer));
    CHECK(ReadFile(file, buffer, sizeof(buffer), &length, NULL) && length == 0);

    IO_STATUS_BLOCK iosb = {0};
    FILE_STANDARD_INFORMATION info;
    memset(&info, 0xa5, sizeof(info));
    NTSTATUS status = NtQueryInformationFile(file, &iosb, &info, sizeof(info), FileStandardInformation);
    CHECK(status == 0 && iosb.Information == sizeof(info));
    CHECK(info.NumberOfLinks == 1 && info.EndOfFile.QuadPart == 0 &&
          info.AllocationSize.QuadPart == 0 && !info.DeletePending && !info.Directory);
    CHECK(CloseHandle(file));
    DbgPrint("[IRPCHECK] Null status=%08lx checks=%u failures=%u\n", status, checks, failures);
}

static const WCHAR pipe_name[] = L"\\\\.\\pipe\\IrpCheck";
static HANDLE new_server(void)
{
    return CreateNamedPipeW(pipe_name, PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE | PIPE_WAIT,
                            2, 512, 512, 250, NULL);
}

static DWORD WINAPI wait_for_pipe(void *ready)
{
    SetEvent(ready);
    return WaitNamedPipeW(pipe_name, 12000) ? ERROR_SUCCESS : GetLastError();
}

static void check_waiters(void)
{
    HANDLE server = new_server();
    CHECK(server != INVALID_HANDLE_VALUE);
    if (server == INVALID_HANDLE_VALUE) return;
    HANDLE client = CreateFileW(pipe_name, GENERIC_READ | GENERIC_WRITE, 0,
                                NULL, OPEN_EXISTING, 0, NULL);
    CHECK(client != INVALID_HANDLE_VALUE);
    if (client == INVALID_HANDLE_VALUE) {
        CloseHandle(server);
        return;
    }
    CHECK(!WaitNamedPipeW(pipe_name, 60) && GetLastError() == ERROR_SEM_TIMEOUT);

    /* Hold the only pipe busy. Cancel one synchronous wait while its
       neighbors are live, then satisfy all survivors with one new instance. */
    enum { count = 4, victim = 1 };
    HANDLE threads[count] = {0};
    HANDLE ready = CreateEventW(NULL, FALSE, FALSE, NULL);
    CHECK(ready != NULL);
    if (ready) {
        for (int i = 0; i < count; ++i) {
            threads[i] = CreateThread(NULL, 0, wait_for_pipe, ready, 0, NULL);
            CHECK(threads[i] != NULL);
            if (!threads[i]) break;
            CHECK(WaitForSingleObject(ready, 3000) == WAIT_OBJECT_0);
        }
        /* The event only promises entry to the thread. Require observed
           cancellation before publishing a matching pipe. */
        BOOL cancelled = FALSE;
        for (int i = 0; threads[victim] && i < 60 && !cancelled; ++i) {
            Sleep(20);
            cancelled = CancelSynchronousIo(threads[victim]);
        }
        CHECK(cancelled);
        HANDLE match = new_server();
        CHECK(match != INVALID_HANDLE_VALUE);
        for (int i = 0; i < count; ++i) {
            if (!threads[i]) continue;
            DWORD result = STILL_ACTIVE;
            CHECK(WaitForSingleObject(threads[i], 15000) == WAIT_OBJECT_0);
            CHECK(GetExitCodeThread(threads[i], &result));
            DbgPrint("[IRPCHECK] waiter %d result=%lu\n", i, result);
            CHECK(result == (i == victim ? ERROR_OPERATION_ABORTED : ERROR_SUCCESS));
            CloseHandle(threads[i]);
        }
        if (match != INVALID_HANDLE_VALUE) CloseHandle(match);
        CloseHandle(ready);
    }
    CloseHandle(client);
    CloseHandle(server);
}

int main(void)
{
    check_null();
    check_waiters();
    DbgPrint("[IRPCHECK] done VERDICT=%s checks=%u failures=%u\n",
             failures ? "FAIL" : "PASS", checks, failures);
    return failures != 0;
}
