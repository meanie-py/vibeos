/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Eras added to the registry, among values that are none
 */

#include "precomp.h"

static const WCHAR s_Key[] = L"SYSTEM\\CurrentControlSet\\Control\\Nls\\Calendars\\Japanese\\Eras";

static void CheckEra(WORD Year, const WCHAR *Era)
{
    SYSTEMTIME st = {0};
    WCHAR Text[64] = L"";
    int ret;

    st.wYear = Year;
    st.wMonth = 6;
    st.wDay = 15;
    ret = GetDateFormatW(MAKELCID(MAKELANGID(LANG_JAPANESE, SUBLANG_DEFAULT), SORT_DEFAULT),
                         DATE_USE_ALT_CALENDAR, &st, L"gg", Text, ARRAYSIZE(Text));
    ok(ret != 0, "%u: error %lu\n", Year, GetLastError());
    ok(lstrcmpW(Text, Era) == 0, "%u: got %s, expected %s\n", Year, wine_dbgstr_w(Text), wine_dbgstr_w(Era));
}

START_TEST(JapaneseEras)
{
    /* In this order: only the last one is an era, and it is older than those already there. */
    static const WCHAR *const Names[] = { L"1700 01 01", L"no era", L"1750 01", L"1800 01 01" };
    static const WCHAR Meiji[] = { 0x660E, 0x6CBB, 0 }, Reiwa[] = { 0x4EE4, 0x548C, 0 };
    WCHAR Long[300];
    const WCHAR *Data;
    HKEY hKey;
    LONG Error;
    UINT i;

    Error = RegOpenKeyExW(HKEY_LOCAL_MACHINE, s_Key, 0, KEY_READ | KEY_SET_VALUE, &hKey);
    if (Error != ERROR_SUCCESS)
    {
        skip("the key of the eras can't be written: %ld\n", Error);
        return;
    }

    for (i = 0; i < ARRAYSIZE(Long) - 1; i++)
        Long[i] = L'x';
    Long[i] = 0;
    for (i = 0; i < ARRAYSIZE(Names); i++)
    {
        Data = i == 0 ? Long : L"Kyu_K_Old_O";
        Error = RegSetValueExW(hKey, Names[i], 0, REG_SZ, (const BYTE *)Data, (lstrlenW(Data) + 1) * sizeof(WCHAR));
        ok(Error == ERROR_SUCCESS, "%u: error %ld\n", i, Error);
    }

    /* A process reads the eras once, when it first needs them: here. */
    CheckEra(1850, L"Kyu");
    CheckEra(1880, Meiji);
    CheckEra(2020, Reiwa);

    for (i = 0; i < ARRAYSIZE(Names); i++)
        RegDeleteValueW(hKey, Names[i]);
    RegCloseKey(hKey);
}
