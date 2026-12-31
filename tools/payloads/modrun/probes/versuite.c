/* modrun probe: the product suite, in the shared page and as the version functions give it. */
#include <windows.h>
#include <stdio.h>

typedef LONG (WINAPI *RTL_GET_VERSION)(OSVERSIONINFOEXW *);
typedef BOOL (WINAPI *IS_OS)(DWORD);

int main(void)
{
    OSVERSIONINFOEXW info = { sizeof(info) };
    RTL_GET_VERSION get = (RTL_GET_VERSION)(void *)GetProcAddress(GetModuleHandleA("ntdll"), "RtlGetVersion");
    IS_OS is_os = (IS_OS)(void *)GetProcAddress(LoadLibraryA("shlwapi"), (char *)437);
    DWORD found = 0;
    int i;

    setvbuf(stdout, NULL, _IONBF, 0);
    printf("shared page: %lx\n", *(volatile DWORD *)(ULONG_PTR)0x7FFE02D0);
    get(&info);
    printf("RtlGetVersion: %x\n", info.wSuiteMask);
    memset(&info, 0, sizeof(info));
    info.dwOSVersionInfoSize = sizeof(info);
    GetVersionExW((OSVERSIONINFOW *)&info);
    printf("GetVersionEx: %x\n", info.wSuiteMask);
    for (i = 0; i < 16; i++) {
        OSVERSIONINFOEXW want = { sizeof(want) };
        want.wSuiteMask = 1 << i;
        if (VerifyVersionInfoW(&want, VER_SUITENAME, VerSetConditionMask(0, VER_SUITENAME, VER_AND)))
            found |= 1 << i;
    }
    printf("VerifyVersionInfo: %lx\n", found);
    /* OS_TERMINALSERVER, OS_PERSONALTERMINALSERVER, OS_ANYSERVER, OS_EMBEDDED */
    printf("IsOS: %d %d %d %d\n", is_os(14), is_os(25), is_os(29), is_os(13));
    printf("probe done\n");
    return 0;
}
