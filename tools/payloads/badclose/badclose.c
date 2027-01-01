/* badclose: closes a handle twice, on purpose. With --tripwire "BADCLOSE=1" the kernel names this
 * program, the handle and the caller's stack; without the option nothing is printed. */
#include <windows.h>

int main(void)
{
    HANDLE event = CreateEventW(NULL, FALSE, FALSE, NULL);
    BOOL first = CloseHandle(event), second = CloseHandle(event);
    DWORD error = GetLastError();

    OutputDebugStringA(event && first && !second && error == ERROR_INVALID_HANDLE
        ? "[BADCLOSETEST] done: the second close was refused\n"
        : "[BADCLOSETEST] done: WRONG ANSWER\n");
    return 0;
}
