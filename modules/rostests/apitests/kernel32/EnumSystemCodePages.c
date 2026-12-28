/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     MIT (https://spdx.org/licenses/MIT)
 * PURPOSE:     Test for EnumSystemCodePages
 * COPYRIGHT:   Copyright 2026 Aliaksandr Lebiadzevich <bsalex2025@gmail.com>
 *              Copyright 2026 Stanislav Motylkov <x86corez@gmail.com>
 */

#include "precomp.h"

char* func = NULL;
ULONG cntInstalled, cntSupported, cntLast;

BOOL
CALLBACK
EnumCodePagesProcW(
    LPWSTR lpCodePageString)
{
    ULONG CodePage = 0;
    int ret = swscanf(lpCodePageString, L"%u", &CodePage);

    ok(ret == 1, "%s: '%S' is not a valid number\n", func, lpCodePageString);
    if (ret == 1)
        trace("%s: '%S' is a valid number (%lu)\n", func, lpCodePageString, CodePage);

    cntLast++;
    return TRUE;
}

BOOL
CALLBACK
EnumCodePagesProcA(
    LPSTR lpCodePageString)
{
    BOOL ret;
    int len = MultiByteToWideChar(CP_ACP, 0, lpCodePageString, -1, NULL, 0);
    WCHAR *str = HeapAlloc(GetProcessHeap(), 0, len * sizeof(WCHAR));
    if (!str)
        return FALSE;

    MultiByteToWideChar(CP_ACP, 0, lpCodePageString, -1, str, len);
    ret = EnumCodePagesProcW(str);
    HeapFree(GetProcessHeap(), 0, str);

    return ret;
}

typedef struct ENTRY
{
    DWORD dwFlags;
    BOOL bReturn;
    DWORD dwError;
} ENTRY;

VOID
RunEnumTests(
    BOOL Ansi)
{
    BOOL ret;
    int i;

    static const ENTRY Tests[] =
    {
        { /* 1 */ CP_INSTALLED, TRUE, 0xDEADF00D },
        { /* 2 */ CP_SUPPORTED, TRUE, 0xDEADF00D },
        { 0, TRUE, 0xDEADF00D }, /* Windows handles this as CP_SUPPORTED */
        { 3, FALSE, ERROR_INVALID_FLAGS },
        { (DWORD)-1, FALSE, ERROR_INVALID_FLAGS },
    };

    for (i = 0; i < _countof(Tests); i++)
    {
        cntLast = 0;
        SetLastError(Tests[0].dwError);
        func = Ansi
            ? "EnumSystemCodePagesA"
            : "EnumSystemCodePagesW";
        ret = Ansi
            ? EnumSystemCodePagesA(EnumCodePagesProcA, Tests[i].dwFlags)
            : EnumSystemCodePagesW(EnumCodePagesProcW, Tests[i].dwFlags);
        if (ret) trace("%s enumerated %u entries\n", func, cntLast);
        ok(Tests[i].bReturn == ret, "%s unexpected return: %u, expected %u\n", func, ret, Tests[i].bReturn);
        ok(Tests[i].dwError == GetLastError(), "%s unexpected error: %u, expected %u\n", func, GetLastError(), Tests[i].dwError);

        if (Tests[i].dwFlags == CP_INSTALLED)
        {
            cntInstalled = cntLast;
            ok(cntInstalled > 0, "No installed codepages enumerated\n");
        }
        else if (Tests[i].dwFlags == CP_SUPPORTED)
        {
            cntSupported = cntLast;
            ok(cntSupported > 0, "No supported codepages enumerated\n");
        }
        else if (Tests[i].dwFlags == 0)
            ok(cntLast == cntSupported, "Number of codepages expected: %u, got %u\n", cntSupported, cntLast);
    }
}

static const struct
{
    PCWSTR Name;
    BOOL bListed;
} ExtraNames[] =
{
    { L"12345", TRUE },    /* the longest name that is taken */
    { L"123456", FALSE },  /* one more: passed over, the names behind it still come */
    { L"1234567", FALSE },
    { L"ABC", FALSE },
    { L"x12", FALSE },
    { L"12x", TRUE },
};
static ULONG cntExtra[_countof(ExtraNames)];

static
BOOL
CALLBACK
ExtraNamesProc(
    LPWSTR lpCodePageString)
{
    int i;

    cntLast++;
    for (i = 0; i < _countof(ExtraNames); i++)
    {
        if (!wcscmp(lpCodePageString, ExtraNames[i].Name))
            cntExtra[i]++;
    }
    return TRUE;
}

static
VOID
Test_ExtraNames(VOID)
{
    static const WCHAR File[] = L"c_1252.nls";
    ULONG cntBefore;
    HKEY hKey;
    BOOL ret;
    int i;

    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE, L"SYSTEM\\CurrentControlSet\\Control\\Nls\\CodePage",
                      0, KEY_QUERY_VALUE | KEY_SET_VALUE, &hKey) != ERROR_SUCCESS)
    {
        skip("The code page key can't be written\n");
        return;
    }

    cntLast = 0;
    EnumSystemCodePagesW(ExtraNamesProc, CP_SUPPORTED);
    cntBefore = cntLast;

    for (i = 0; i < _countof(ExtraNames); i++)
        RegSetValueExW(hKey, ExtraNames[i].Name, 0, REG_SZ, (const BYTE *)File, sizeof(File));

    cntLast = 0;
    ret = EnumSystemCodePagesW(ExtraNamesProc, CP_SUPPORTED);
    ok(ret, "EnumSystemCodePagesW failed\n");
    ok(cntLast == cntBefore + 2, "%lu names, expected %lu\n", cntLast, cntBefore + 2);
    for (i = 0; i < _countof(ExtraNames); i++)
    {
        ok(cntExtra[i] == ExtraNames[i].bListed, "'%S' came %lu times, expected %d\n",
           ExtraNames[i].Name, cntExtra[i], ExtraNames[i].bListed);
        RegDeleteValueW(hKey, ExtraNames[i].Name);
    }
    RegCloseKey(hKey);
}

/* UTF-7 and UTF-8 have no value in the registry and come last; 38598 is Hebrew in logical order, with 28598's table */
static ULONG cp38598, cp65000, cp65001;

static
BOOL
CALLBACK
PositionProc(
    LPWSTR lpCodePageString)
{
    cntLast++;
    if (!wcscmp(lpCodePageString, L"38598")) cp38598 = cntLast;
    if (!wcscmp(lpCodePageString, L"65000")) cp65000 = cntLast;
    if (!wcscmp(lpCodePageString, L"65001")) cp65001 = cntLast;
    return TRUE;
}

static
BOOL
CALLBACK
StopProc(
    LPWSTR lpCodePageString)
{
    cntLast++;
    return FALSE;
}

static
VOID
Test_UnicodeAndHebrew(VOID)
{
    static const DWORD Flags[] = { CP_INSTALLED, CP_SUPPORTED, 0 };
    WCHAR Wide[2] = { 0 };
    CPINFO Info;
    BOOL ret;
    int i;

    for (i = 0; i < _countof(Flags); i++)
    {
        cntLast = cp38598 = cp65000 = cp65001 = 0;
        ret = EnumSystemCodePagesW(PositionProc, Flags[i]);
        ok(ret, "flags %lu: EnumSystemCodePagesW failed\n", Flags[i]);
        ok(cp38598 != 0, "flags %lu: 38598 is missing\n", Flags[i]);
        ok(cp65000 == cntLast - 1, "flags %lu: 65000 is number %lu of %lu\n", Flags[i], cp65000, cntLast);
        ok(cp65001 == cntLast, "flags %lu: 65001 is number %lu of %lu\n", Flags[i], cp65001, cntLast);
    }

    cntLast = 0;
    ret = EnumSystemCodePagesW(StopProc, CP_SUPPORTED);
    ok(ret, "EnumSystemCodePagesW failed\n");
    ok(cntLast == 1, "%lu calls after the first returned FALSE, expected 1\n", cntLast);

    ok(IsValidCodePage(38598), "38598 is not valid\n");
    ok(GetCPInfo(38598, &Info) && Info.MaxCharSize == 1, "GetCPInfo(38598) failed\n");
    ret = MultiByteToWideChar(38598, 0, "\xe0", 1, Wide, 1);
    ok(ret == 1 && Wide[0] == 0x05d0, "alef came as %x (%d)\n", Wide[0], ret);
}

START_TEST(EnumSystemCodePages)
{
    RunEnumTests(FALSE);
    RunEnumTests(TRUE);
    Test_ExtraNames();
    Test_UnicodeAndHebrew();
}
