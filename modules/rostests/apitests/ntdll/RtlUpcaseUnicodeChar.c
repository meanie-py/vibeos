/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     The system case table (l_intl.nls) outside Latin-1, and the file and key names
 *              that need it
 *
 * The table ReactOS shipped folded Cyrillic to the wrong letters: "и" with "А", "а" not with "А".
 */

#include "precomp.h"
#include <winreg.h>

WCHAR (NTAPI *pRtlUpcaseUnicodeChar)(WCHAR);
WCHAR (NTAPI *pRtlDowncaseUnicodeChar)(WCHAR);
WCHAR (__cdecl *ptowupper)(WCHAR);

static HANDLE Open(PCWSTR Dir, PCWSTR Name, DWORD Disposition)
{
    WCHAR Path[MAX_PATH];

    lstrcpyW(Path, Dir);
    lstrcatW(Path, Name);
    return CreateFileW(Path, GENERIC_READ | GENERIC_WRITE | DELETE,
                       FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, Disposition,
                       FILE_FLAG_DELETE_ON_CLOSE, NULL);
}

/* The registry finds a subkey by hash and by its place in a list sorted by this table */
static void TestKeys(void)
{
    HKEY Root, Key;
    DWORD How;
    LONG Error;
    WCHAR Name[2] = { 0 };
    WCHAR c;

    Error = RegCreateKeyExW(HKEY_CURRENT_USER, L"Software\\ReactOS case test", 0, NULL,
                            REG_OPTION_VOLATILE, KEY_ALL_ACCESS, NULL, &Root, NULL);
    ok(Error == ERROR_SUCCESS, "root key: error %ld\n", Error);
    if (Error) return;

    /* The 32 small letters of the Russian alphabet: each is a new key, and has its capital */
    for (c = 0x430; c <= 0x44F; c++)
    {
        Name[0] = c;
        How = 0;
        Error = RegCreateKeyExW(Root, Name, 0, NULL, REG_OPTION_VOLATILE, KEY_ALL_ACCESS, NULL, &Key, &How);
        ok(Error == ERROR_SUCCESS && How == REG_CREATED_NEW_KEY, "create %04x: error %ld, disposition %lu\n", c, Error, How);
        if (!Error) RegCloseKey(Key);
    }
    for (c = 0x410; c <= 0x42F; c++)
    {
        Name[0] = c;
        Error = RegOpenKeyExW(Root, Name, 0, KEY_READ, &Key);
        ok(Error == ERROR_SUCCESS, "open %04x: error %ld\n", c, Error);
        if (!Error) RegCloseKey(Key);
    }
    /* Ie with grave (U+0400) is a letter of its own */
    Error = RegOpenKeyExW(Root, L"\x0400", 0, KEY_READ, &Key);
    ok(Error == ERROR_FILE_NOT_FOUND, "open 0400: error %ld\n", Error);
    if (!Error) RegCloseKey(Key);
    for (c = 0x410; c <= 0x42F; c++)
    {
        Name[0] = c;
        Error = RegDeleteKeyW(Root, Name);
        ok(Error == ERROR_SUCCESS, "delete %04x: error %ld\n", c, Error);
    }
    RegDeleteKeyW(Root, L"");
    RegCloseKey(Root);
}

START_TEST(RtlUpcaseUnicodeChar)
{
    /* Capital, small: one range of each alphabet, with the distance between the two */
    static const struct { WCHAR First, Last, Distance; } Ranges[] =
    {
        { 'A', 'Z', 32 }, { 0xC0, 0xD6, 32 }, { 0x391, 0x3A1, 32 }, { 0x400, 0x40F, 80 },
        { 0x410, 0x42F, 32 }, { 0x531, 0x556, 48 }, { 0x24B6, 0x24CF, 26 }, { 0x2C00, 0x2C2E, 48 },
        { 0xFF21, 0xFF3A, 32 },
    };
    HMODULE Ntdll = GetModuleHandleW(L"ntdll.dll");
    WCHAR Dir[MAX_PATH];
    HANDLE First, Second;
    ULONG i;
    WCHAR c;

    pRtlUpcaseUnicodeChar = (PVOID)GetProcAddress(Ntdll, "RtlUpcaseUnicodeChar");
    pRtlDowncaseUnicodeChar = (PVOID)GetProcAddress(Ntdll, "RtlDowncaseUnicodeChar");
    ptowupper = (PVOID)GetProcAddress(Ntdll, "towupper");

    for (i = 0; i < RTL_NUMBER_OF(Ranges); i++)
    {
        for (c = Ranges[i].First; c <= Ranges[i].Last; c++)
        {
            WCHAR Small = c + Ranges[i].Distance;
            ok(pRtlUpcaseUnicodeChar(c) == c, "%04x: upper %04x\n", c, pRtlUpcaseUnicodeChar(c));
            ok(pRtlUpcaseUnicodeChar(Small) == c, "%04x: upper %04x\n", Small, pRtlUpcaseUnicodeChar(Small));
            ok(pRtlDowncaseUnicodeChar(c) == Small, "%04x: lower %04x\n", c, pRtlDowncaseUnicodeChar(c));
            ok(pRtlDowncaseUnicodeChar(Small) == Small, "%04x: lower %04x\n", Small, pRtlDowncaseUnicodeChar(Small));
        }
    }
    /* Not folded, though Unicode has an uppercase for each: micro sign, dotless i, long s */
    ok(pRtlUpcaseUnicodeChar(0xB5) == 0xB5, "%04x\n", pRtlUpcaseUnicodeChar(0xB5));
    ok(pRtlUpcaseUnicodeChar(0x131) == 0x131, "%04x\n", pRtlUpcaseUnicodeChar(0x131));
    ok(pRtlUpcaseUnicodeChar(0x17F) == 0x17F, "%04x\n", pRtlUpcaseUnicodeChar(0x17F));

    for (i = 0; i < 0x10000; i++)
    {
        if (ptowupper((WCHAR)i) != pRtlUpcaseUnicodeChar((WCHAR)i)) break;
    }
    ok(i == 0x10000, "towupper(%04lx) is %04x, RtlUpcaseUnicodeChar %04x\n", i, ptowupper((WCHAR)i),
       pRtlUpcaseUnicodeChar((WCHAR)i));

    /* Small a and capital A are one file; small i and capital A are two */
    GetTempPathW(RTL_NUMBER_OF(Dir), Dir);
    First = Open(Dir, L"\x0430.casetest", CREATE_NEW);
    ok(First != INVALID_HANDLE_VALUE, "create: error %lu\n", GetLastError());
    Second = Open(Dir, L"\x0410.casetest", OPEN_EXISTING);
    ok(Second != INVALID_HANDLE_VALUE, "other case not found: error %lu\n", GetLastError());
    if (Second != INVALID_HANDLE_VALUE) CloseHandle(Second);
    if (First != INVALID_HANDLE_VALUE) CloseHandle(First);

    First = Open(Dir, L"\x0438.casetest", CREATE_NEW);
    ok(First != INVALID_HANDLE_VALUE, "create: error %lu\n", GetLastError());
    Second = Open(Dir, L"\x0410.casetest", CREATE_NEW);
    ok(Second != INVALID_HANDLE_VALUE, "taken for another letter: error %lu\n", GetLastError());
    if (Second != INVALID_HANDLE_VALUE) CloseHandle(Second);
    if (First != INVALID_HANDLE_VALUE) CloseHandle(First);

    TestKeys();
}
