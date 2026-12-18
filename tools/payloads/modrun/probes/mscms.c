/* modrun probe: mscms's profile enumeration, shipping Rust against the pre-flip C.
 *
 * Staged twice: named mscms_c.exe it loads mscms_c.dll (the C oracle) from its own directory,
 * under any other name the system mscms.dll (mscms-rust).
 *
 * This build has no lcms2, so OpenColorProfileW opens nothing and EnumColorProfiles matches no
 * profile. FindFirstFile still needs one *.icm in the color directory, so the probe drops a
 * dummy one there for the run. What is left is the size of the empty list, which is exactly the
 * terminator, and that is the point. EnumColorProfilesW's C counts the final WCHAR as ONE byte
 * (`totalsize++`) but writes two, so a buffer of the size it reports overflows by a byte. The
 * Rust counts it in bytes (master e3ea464a210; carried into the sealed re-buy by hand). A
 * re-translation that copies the C again shows up here as `size=1 past=00`. The A twin counts
 * CHARs, where +1 is right, and must agree on both sides.
 * Prints values only, so the two runs diff byte for byte outside the declared divergence. */
#include <windows.h>
#include <icm.h>
#include <stdio.h>
#include <string.h>

typedef BOOL(WINAPI *ENUMW)(PCWSTR, PENUMTYPEW, PBYTE, PDWORD, PDWORD);
typedef BOOL(WINAPI *ENUMA)(PCSTR, PENUMTYPEA, PBYTE, PDWORD, PDWORD);
typedef BOOL(WINAPI *COLORDIRW)(PCWSTR, PWSTR, PDWORD);

int main(void)
{
    WCHAR self[MAX_PATH], dir[MAX_PATH], dummy[MAX_PATH], *slash, *p;
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH), size, number;
    BYTE buf[16];
    HMODULE dll;
    ENUMW pEnumW;
    ENUMA pEnumA;
    COLORDIRW pDirW;
    ENUMTYPEW recW;
    ENUMTYPEA recA;
    HANDLE file;
    BOOL ret;

    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        slash = wcsrchr(self, L'\\');
        lstrcpyW(slash + 1, L"mscms_c.dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"mscms.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    pEnumW = (ENUMW)GetProcAddress(dll, "EnumColorProfilesW");
    pEnumA = (ENUMA)GetProcAddress(dll, "EnumColorProfilesA");
    pDirW = (COLORDIRW)GetProcAddress(dll, "GetColorDirectoryW");
    if (!pEnumW || !pEnumA || !pDirW)
    {
        printf("missing export\n");
        return 1;
    }

    size = sizeof(dir);
    if (!pDirW(NULL, dir, &size))
    {
        printf("colordir failed %lu\n", GetLastError());
        return 1;
    }
    /* The live media has no spool\drivers\color: create every component, as an installer
     * would (CreateDirectoryW makes only the last one). Each may already exist. */
    for (p = dir + 3; *p; p++)
    {
        if (*p != L'\\') continue;
        *p = 0;
        CreateDirectoryW(dir, NULL);
        *p = L'\\';
    }
    CreateDirectoryW(dir, NULL);
    lstrcpyW(dummy, dir);
    lstrcatW(dummy, L"\\modrun_probe.icm");
    file = CreateFileW(dummy, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (file == INVALID_HANDLE_VALUE)
    {
        printf("dummy profile failed %lu\n", GetLastError());
        return 1;
    }
    WriteFile(file, "not an icc profile", 18, &len, NULL);
    CloseHandle(file);

    memset(&recW, 0, sizeof(recW));
    recW.dwSize = sizeof(recW);
    recW.dwVersion = ENUM_TYPE_VERSION;

    /* Sizing call: no buffer. */
    size = 0;
    number = 0xdead;
    SetLastError(0);
    ret = pEnumW(NULL, &recW, NULL, &size, &number);
    printf("enumw-null ret=%d err=%lu number=%lu\n", ret, ret ? 0 : GetLastError(), number);
    printf("enumw-size size=%lu\n", size);

    /* A buffer of exactly the reported size; `past` is the first byte after it. */
    memset(buf, 0xcc, sizeof(buf));
    if (size < sizeof(buf) - 1)
    {
        ret = pEnumW(NULL, &recW, buf, &size, &number);
        printf("enumw-exact ret=%d size=%lu past=%02x\n", ret, size, buf[size]);
    }
    else
        printf("enumw-exact size=%lu too large\n", size);

    memset(&recA, 0, sizeof(recA));
    recA.dwSize = sizeof(recA);
    recA.dwVersion = ENUM_TYPE_VERSION;
    size = 0;
    ret = pEnumA(NULL, &recA, NULL, &size, &number);
    printf("enuma-null ret=%d size=%lu number=%lu\n", ret, size, number);
    memset(buf, 0xcc, sizeof(buf));
    if (size < sizeof(buf) - 1)
    {
        ret = pEnumA(NULL, &recA, buf, &size, &number);
        printf("enuma-exact ret=%d size=%lu past=%02x\n", ret, size, buf[size]);
    }
    DeleteFileW(dummy);
    printf("probe done\n");
    return 0;
}
