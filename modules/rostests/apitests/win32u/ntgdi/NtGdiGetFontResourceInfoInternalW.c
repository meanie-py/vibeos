/*
 * PROJECT:         ReactOS api tests
 * LICENSE:         GPL - See COPYING in the top level directory
 * PURPOSE:         Test for NtGdiGetFontResourceInfoInternalW
 */

#include "../win32nt.h"

static WCHAR s_Name[0x8000];

/* Asks with these lengths; the answer goes into a buffer of 1024 bytes that is checked afterwards */
static void
TestLengths(int line, ULONG cwc, ULONG cFiles, UINT cjIn, DWORD dwBytes, DWORD dwType,
            BOOL Expected, DWORD ExpectedBytes, BOOL Written)
{
    BYTE Buffer[1024], Unchanged[1024];
    BOOL ret;

    memset(Buffer, 0xA5, sizeof(Buffer));
    memset(Unchanged, 0xA5, sizeof(Unchanged));
    SetLastError(0xBEEF);
    ret = NtGdiGetFontResourceInfoInternalW(s_Name, cwc, cFiles, cjIn, &dwBytes, Buffer, dwType);
    ok_(__FILE__, line)(ret == Expected, "ret is %d\n", ret);
    ok_(__FILE__, line)(GetLastError() == 0xBEEF, "error is %lu\n", GetLastError());
    ok_(__FILE__, line)(dwBytes == ExpectedBytes, "bytes are %lu, expected %lu\n", dwBytes, ExpectedBytes);
    ok_(__FILE__, line)((memcmp(Buffer, Unchanged, sizeof(Buffer)) != 0) == Written,
                        "the buffer %s\n", Written ? "didn't change" : "changed");
}
#define TEST_LENGTHS(...) TestLengths(__LINE__, __VA_ARGS__)

START_TEST(NtGdiGetFontResourceInfoInternalW)
{
    WCHAR szPath[MAX_PATH];
    UNICODE_STRING NtFileName;
    ULONG cwc;
    DWORD Bytes = 0;

    GetWindowsDirectoryW(szPath, _countof(szPath));
    lstrcatW(szPath, L"\\Fonts\\tahoma.ttf");
    ASSERT(RtlDosPathNameToNtPathName_U(szPath, &NtFileName, NULL, NULL));
    cwc = NtFileName.Length / sizeof(WCHAR) + 1;
    memcpy(s_Name, NtFileName.Buffer, cwc * sizeof(WCHAR));
    RtlFreeUnicodeString(&NtFileName);

    /* The size of the buffer: 0 asks for the size, and a buffer that is too small stays unchanged */
    TEST_LENGTHS(cwc, 1, 0, 0, 0, TRUE, 4, FALSE);
    TEST_LENGTHS(cwc, 1, 3, 3, 0, FALSE, 3, FALSE);
    TEST_LENGTHS(cwc, 1, 4, 4, 0, TRUE, 4, TRUE);
    TEST_LENGTHS(cwc, 1, 1024, 1024, 0, TRUE, 4, TRUE);
    TEST_LENGTHS(cwc, 1, 8, 8, 1, FALSE, 8, FALSE);
    TEST_LENGTHS(cwc, 1, 64, 64, 2, FALSE, 64, FALSE);
    TEST_LENGTHS(cwc, 1, 1024, 1024, 2, TRUE, sizeof(LOGFONTW), TRUE);

    /* Only the size that is passed by value counts */
    TEST_LENGTHS(cwc, 1, 0, 1024, 0, TRUE, 4, FALSE);
    TEST_LENGTHS(cwc, 1, 4, 1024, 0, TRUE, 4, TRUE);
    TEST_LENGTHS(cwc, 1, 4, 1024, 2, FALSE, 1024, FALSE);
    TEST_LENGTHS(cwc, 1, 1024, 4, 2, TRUE, sizeof(LOGFONTW), TRUE);

    /* The length of the name, and the number of names */
    TEST_LENGTHS(0, 1, 4, 4, 0, FALSE, 4, FALSE);
    TEST_LENGTHS(0, 1, 4, 4, 5, FALSE, 4, FALSE);
    TEST_LENGTHS(0x8000, 1, 4, 4, 0, FALSE, 4, FALSE);
    TEST_LENGTHS(cwc + 0x10000, 1, 4, 4, 0, FALSE, 4, FALSE);
    TEST_LENGTHS(cwc + 0x80000000, 1, 4, 4, 0, FALSE, 4, FALSE);
    TEST_LENGTHS(0xFFFFFFFF, 1, 4, 4, 0, FALSE, 4, FALSE);
    TEST_LENGTHS(cwc, 0, 4, 4, 0, FALSE, 4, FALSE);
    TEST_LENGTHS(cwc, 2, 4, 4, 0, FALSE, 4, FALSE);

    /* An unknown question */
    SetLastError(0xBEEF);
    ok_int(NtGdiGetFontResourceInfoInternalW(s_Name, cwc, 1, 0, &Bytes, NULL, 6), FALSE);
    ok_err(ERROR_INVALID_PARAMETER);
}
