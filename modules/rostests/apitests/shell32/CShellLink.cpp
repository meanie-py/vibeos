/*
 * PROJECT:         ReactOS api tests
 * LICENSE:         LGPLv2.1+ - See COPYING.LIB in the top level directory
 * PURPOSE:         Test for CShellLink
 * PROGRAMMER:      Andreas Maier
 */

#include "shelltest.h"

#define NDEBUG
#include <debug.h>
#include <stdio.h>
#include <shellapi.h>
#include <versionhelpers.h>
#include <shellutils.h>

/* Test IShellLink::SetPath with environment-variables, existing, non-existing, ...*/
typedef struct
{
    PCWSTR pathIn;
    HRESULT hrSetPath;

    /* Test 1 - hrGetPathX = IShellLink::GetPath(pathOutX, ... , flagsX); */
    PCWSTR pathOut1;
    DWORD flags1;
    HRESULT hrGetPath1;
    BOOL expandPathOut1;

    /* Test 2 */
    PCWSTR pathOut2;
    DWORD flags2;
    HRESULT hrGetPath2;
    BOOL expandPathOut2;
} TEST_SHELL_LINK_DEF;

static TEST_SHELL_LINK_DEF linkTestList_WS03[] =
{
    {
        L"%comspec%",                                                 S_OK,
        L"%comspec%",                                 SLGP_SHORTPATH, S_OK, TRUE,
        L"%comspec%",                                 SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"%anyvar%",                                                  E_INVALIDARG,
        L"",                                          SLGP_SHORTPATH, S_FALSE, FALSE,
        L"",                                          SLGP_RAWPATH,   S_FALSE, FALSE
    },
    {
        L"%anyvar%%comspec%",                                         S_OK,
        L"c:\\%anyvar%%comspec%",                     SLGP_SHORTPATH, S_OK, TRUE,
        L"%anyvar%%comspec%",                         SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"%temp%",                                                    S_OK,
        L"%temp%",                                    SLGP_SHORTPATH, S_OK, TRUE,
        L"%temp%",                                    SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"%shell%",                                                   S_OK,
        L"%systemroot%\\system32\\%shell%",           SLGP_SHORTPATH, S_OK, TRUE,
        L"%shell%",                                   SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"u:\\anypath\\%anyvar%",                                     S_OK,
        L"u:\\anypath\\%anyvar%",                     SLGP_SHORTPATH, S_OK, TRUE,
        L"u:\\anypath\\%anyvar%",                     SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"c:\\temp",                                                  S_OK,
        L"c:\\temp",                                  SLGP_SHORTPATH, S_OK, FALSE,
        L"c:\\temp",                                  SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"cmd.exe",                                                   S_OK,
        L"%comspec%",                                 SLGP_SHORTPATH, S_OK, TRUE,
        L"%comspec%",                                 SLGP_RAWPATH,   S_OK, TRUE
    },
    {
        L"%systemroot%\\non-existent-file",                           S_OK,
        L"%systemroot%\\non-existent-file",           SLGP_SHORTPATH, S_OK, TRUE,
        L"%systemroot%\\non-existent-file",           SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"c:\\non-existent-path\\non-existent-file",                  S_OK,
        L"c:\\non-existent-path\\non-existent-file",  SLGP_SHORTPATH, S_OK, FALSE,
        L"c:\\non-existent-path\\non-existent-file",  SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"non-existent-file",                                         E_INVALIDARG,
        L"",                                          SLGP_SHORTPATH, S_FALSE, FALSE,
        L"",                                          SLGP_RAWPATH,   S_FALSE, FALSE
    },
};

static TEST_SHELL_LINK_DEF linkTestList_Vista[] =
{
    {
        L"%comspec%",                                                 S_OK,
        L"%comspec%",                                 SLGP_SHORTPATH, S_OK, TRUE,
        L"%comspec%",                                 SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"%anyvar%",                                                  S_OK,
        L"%USERPROFILE%\\Desktop\\%anyvar%",          SLGP_SHORTPATH, S_OK, TRUE,
        L"%USERPROFILE%\\Desktop\\%anyvar%",          SLGP_RAWPATH,   S_OK, TRUE
    },
    {
        L"%anyvar%%comspec%",                                         E_INVALIDARG,
        L"",                                          SLGP_SHORTPATH, S_FALSE, TRUE,
        L"%anyvar%%comspec%",                         SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"%temp%",                                                    S_OK,
        L"%temp%",                                    SLGP_SHORTPATH, S_OK, TRUE,
        L"%temp%",                                    SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"%shell%",                                                   S_OK,
        L"%systemroot%\\system32\\%shell%",           SLGP_SHORTPATH, S_OK, TRUE,
        L"%shell%",                                   SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"u:\\anypath\\%anyvar%",                                     S_OK,
        L"u:\\anypath\\%anyvar%",                     SLGP_SHORTPATH, S_OK, TRUE,
        L"u:\\anypath\\%anyvar%",                     SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"c:\\temp",                                                  S_OK,
        L"c:\\temp",                                  SLGP_SHORTPATH, S_OK, FALSE,
        L"c:\\temp",                                  SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"cmd.exe",                                                   S_OK,
        L"%comspec%",                                 SLGP_SHORTPATH, S_OK,  TRUE,
        L"%comspec%",                                 SLGP_RAWPATH,   S_OK,  TRUE
    },
    {
        L"%systemroot%\\non-existent-file",                           S_OK,
        L"%systemroot%\\non-existent-file",           SLGP_SHORTPATH, S_OK, TRUE,
        L"%systemroot%\\non-existent-file",           SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"c:\\non-existent-path\\non-existent-file",                  S_OK,
        L"c:\\non-existent-path\\non-existent-file",  SLGP_SHORTPATH, S_OK, FALSE,
        L"c:\\non-existent-path\\non-existent-file",  SLGP_RAWPATH,   S_OK, FALSE
    },
    {
        L"non-existent-file",                                         S_OK,
        L"%USERPROFILE%\\Desktop\\non-existent-file", SLGP_SHORTPATH, S_OK, TRUE,
        L"%USERPROFILE%\\Desktop\\non-existent-file", SLGP_RAWPATH,   S_OK, TRUE
    },
};

static
VOID
test_checklinkpath(UINT i, TEST_SHELL_LINK_DEF* testDef)
{
static WCHAR evVar[MAX_PATH];

    HRESULT hr, expectedHr;
    WCHAR wPathOut[MAX_PATH];
    BOOL expandPathOut;
    PCWSTR expectedPathOut;
    CComPtr<IShellLinkW> psl;
    UINT i1;
    DWORD flags;

    hr = CoCreateInstance(CLSID_ShellLink,
                          NULL,
                          CLSCTX_INPROC_SERVER,
                          IID_PPV_ARG(IShellLinkW, &psl));
    ok(hr == S_OK, "CoCreateInstance, hr = 0x%lx\n", hr);
    if (FAILED(hr))
    {
        skip("Could not instantiate CShellLink\n");
        return;
    }

    hr = psl->SetPath(testDef->pathIn);
    ok(hr == testDef->hrSetPath, "IShellLink::SetPath(%d), got hr = 0x%lx, expected 0x%lx\n", i, hr, testDef->hrSetPath);

    expectedPathOut = NULL;
    for (i1 = 0; i1 <= 1; i1++)
    {
        if (i1 == 0) /* Usually SLGP_SHORTPATH */
        {
            flags = testDef->flags1;
            expandPathOut = testDef->expandPathOut1;
            expectedPathOut = testDef->pathOut1;
            expectedHr = testDef->hrGetPath1;
        }
        else // if (i1 == 1) /* Usually SLGP_RAWPATH */
        {
            flags = testDef->flags2;
            expandPathOut = testDef->expandPathOut2;
            expectedPathOut = testDef->pathOut2;
            expectedHr = testDef->hrGetPath2;
        }

        /* Patch some variables */
        if (expandPathOut)
        {
            ExpandEnvironmentStringsW(expectedPathOut, evVar, _countof(evVar));
            DPRINT("** %S **\n",evVar);
            expectedPathOut = evVar;
        }

        hr = psl->GetPath(wPathOut, _countof(wPathOut), NULL, flags);
        ok(hr == expectedHr,
           "IShellLink::GetPath(%d), flags 0x%lx, got hr = 0x%lx, expected 0x%lx\n",
            i, flags, hr, expectedHr);
        ok(_wcsicmp(wPathOut, expectedPathOut) == 0,
           "IShellLink::GetPath(%d), flags 0x%lx, in %S, got %S, expected %S\n",
           i, flags, testDef->pathIn, wPathOut, expectedPathOut);
    }
}

static
VOID
TestShellLink(void)
{
    UINT i, TestListCnt;
    TEST_SHELL_LINK_DEF* Test;

    /* Needed for test */
    SetEnvironmentVariableW(L"shell", L"cmd.exe");

    if (GetNTVersion() <= _WIN32_WINNT_WS03)
    {
        Test = linkTestList_WS03;
        TestListCnt = _countof(linkTestList_WS03);
    }
    else
    {
        Test = linkTestList_Vista;
        TestListCnt = _countof(linkTestList_Vista);
    }

    for (i = 0; i < TestListCnt; ++i)
    {
        DPRINT("IShellLink-Test(%d): %S\n", i, Test[i].pathIn);
        test_checklinkpath(i, &Test[i]);
    }

    SetEnvironmentVariableW(L"shell",NULL);
}

static
VOID
TestDescription(void)
{
    HRESULT hr;
    CComPtr<IShellLinkW> psl;
    WCHAR buffer[64];
    PCWSTR testDescription = L"This is a test description";

    /* Test SetDescription */
    hr = CoCreateInstance(CLSID_ShellLink,
                          NULL,
                          CLSCTX_INPROC_SERVER,
                          IID_PPV_ARG(IShellLinkW, &psl));
    ok(hr == S_OK, "CoCreateInstance, hr = 0x%lx\n", hr);
    if (FAILED(hr))
    {
        skip("Could not instantiate CShellLink\n");
        return;
    }

    memset(buffer, 0x55, sizeof(buffer));
    hr = psl->GetDescription(buffer, RTL_NUMBER_OF(buffer));
    ok(hr == S_OK, "IShellLink::GetDescription returned hr = 0x%lx\n", hr);
    ok(buffer[0] == 0, "buffer[0] = %x\n", buffer[0]);
    ok(buffer[1] == 0x5555, "buffer[1] = %x\n", buffer[1]);

    hr = psl->SetDescription(testDescription);
    ok(hr == S_OK, "IShellLink::SetDescription returned hr = 0x%lx\n", hr);

    memset(buffer, 0x55, sizeof(buffer));
    hr = psl->GetDescription(buffer, RTL_NUMBER_OF(buffer));
    ok(hr == S_OK, "IShellLink::GetDescription returned hr = 0x%lx\n", hr);
    ok(buffer[wcslen(testDescription)] == 0, "buffer[n] = %x\n", buffer[wcslen(testDescription)]);
    ok(buffer[wcslen(testDescription) + 1] == 0x5555, "buffer[n+1] = %x\n", buffer[wcslen(testDescription) + 1]);
    ok(!wcscmp(buffer, testDescription), "buffer = '%ls'\n", buffer);

    hr = psl->SetDescription(NULL);
    ok(hr == S_OK, "IShellLink::SetDescription returned hr = 0x%lx\n", hr);

    memset(buffer, 0x55, sizeof(buffer));
    hr = psl->GetDescription(buffer, RTL_NUMBER_OF(buffer));
    ok(hr == S_OK, "IShellLink::GetDescription returned hr = 0x%lx\n", hr);
    ok(buffer[0] == 0, "buffer[0] = %x\n", buffer[0]);
    ok(buffer[1] == 0x5555, "buffer[1] = %x\n", buffer[1]);
}


/* Test IShellLink::Get/SetIconLocation and IExtractIcon::GetIconLocation */
typedef struct
{
    PCWSTR FilePath;

    /* Expected results */
    HRESULT hrDefIcon;  // Return value for GIL_DEFAULTICON
    HRESULT hrForShrt;  // Return value for GIL_FORSHORTCUT
    /* Return values for GIL_FORSHELL */
    HRESULT hrForShell;
    PCWSTR  IconPath;
    UINT    Flags;
} TEST_SHELL_ICON;

static TEST_SHELL_ICON ShIconTests[] =
{
    /* Executable with icons */
    {L"%SystemRoot%\\system32\\cmd.exe", S_FALSE, E_INVALIDARG,
     S_OK, L"%SystemRoot%\\system32\\cmd.exe", GIL_NOTFILENAME | GIL_PERINSTANCE},

    /* Executable without icon */
    {L"%SystemRoot%\\system32\\autochk.exe", S_FALSE, E_INVALIDARG,
     S_OK, L"%SystemRoot%\\system32\\autochk.exe", GIL_NOTFILENAME | GIL_PERINSTANCE},

    /* Existing file */
    {L"%SystemRoot%\\system32\\shell32.dll", S_FALSE, E_INVALIDARG,
     S_OK, L"*", GIL_NOTFILENAME | GIL_PERCLASS},

    /* Non-existing files */
    {L"%SystemRoot%\\non-existent-file.sdf", S_FALSE, E_INVALIDARG,
     S_OK, L"*", GIL_NOTFILENAME | GIL_PERCLASS},
    {L"c:\\non-existent-path\\non-existent-file.sdf", S_FALSE, E_INVALIDARG,
     S_OK, L"*", GIL_NOTFILENAME | GIL_PERCLASS},
};

static
VOID
test_iconlocation(UINT i, TEST_SHELL_ICON* testDef)
{
    HRESULT hr;
    CComPtr<IShellLinkW> psl;
    CComPtr<IExtractIconW> pei;
    INT iIcon;
    UINT wFlags;
    PCWSTR pszExplorer = L"%SystemRoot%\\explorer.exe";
    WCHAR szPath[MAX_PATH];
    WCHAR szPath2[MAX_PATH];

    hr = CoCreateInstance(CLSID_ShellLink,
                          NULL,
                          CLSCTX_INPROC_SERVER,
                          IID_PPV_ARG(IShellLinkW, &psl));
    ok(hr == S_OK, "CoCreateInstance, hr = 0x%lx\n", hr);
    if (FAILED(hr))
    {
        skip("Could not instantiate CShellLink\n");
        return;
    }

    /* Set the path to a file */
    ExpandEnvironmentStringsW(testDef->FilePath, szPath, _countof(szPath));
    hr = psl->SetPath(szPath);
    ok(hr == S_OK, "IShellLink::SetPath failed, hr = 0x%lx\n", hr);

    /*
     * This test shows that this does not imply that the icon is automatically
     * set and be retrieved naively by a call to IShellLink::GetIconLocation.
     */
    iIcon = 0xdeadbeef;
    wcscpy(szPath, L"garbage");
    hr = psl->GetIconLocation(szPath, _countof(szPath), &iIcon);
    ok(hr == S_OK, "IShellLink::GetIconLocation(%d) failed, hr = 0x%lx\n", i, hr);
    ok(*szPath == L'\0', "IShellLink::GetIconLocation(%d) returned '%S'\n", i, szPath);
    ok(iIcon == 0, "IShellLink::GetIconLocation(%d) returned %d, expected %d\n", i, iIcon, 0);

    /* Try to grab the IExtractIconW interface */
    hr = psl->QueryInterface(IID_PPV_ARG(IExtractIconW, &pei));
    ok(hr == S_OK, "IShellLink::QueryInterface(IExtractIconW)(%d) failed, hr = 0x%lx\n", i, hr);
    if (!pei)
    {
        win_skip("No IExtractIconW interface\n");
        return;
    }

    iIcon = wFlags = 0xdeadbeef;
    wcscpy(szPath, L"garbage");
    hr = pei->GetIconLocation(GIL_DEFAULTICON, szPath, _countof(szPath), &iIcon, &wFlags);
    ok(hr == testDef->hrDefIcon, "IExtractIcon::GetIconLocation(%d) returned hr = 0x%lx, expected 0x%lx\n", i, hr, testDef->hrDefIcon);
    ok(*szPath == L'\0', "IExtractIcon::GetIconLocation(%d) returned '%S'\n", i, szPath);
    // ok(iIcon == 0, "IExtractIcon::GetIconLocation(%d) returned %d\n", i, iIcon);

    iIcon = wFlags = 0xdeadbeef;
    wcscpy(szPath, L"garbage");
    hr = pei->GetIconLocation(GIL_FORSHORTCUT, szPath, _countof(szPath), &iIcon, &wFlags);
    ok(hr == testDef->hrForShrt, "IExtractIcon::GetIconLocation(%d) returned hr = 0x%lx, expected 0x%lx\n", i, hr, testDef->hrForShrt);
    // Here, both szPath and iIcon are untouched...

    iIcon = wFlags = 0xdeadbeef;
    wcscpy(szPath, L"garbage");
    hr = pei->GetIconLocation(GIL_FORSHELL, szPath, _countof(szPath), &iIcon, &wFlags);
    ok(hr == testDef->hrForShell, "IExtractIcon::GetIconLocation(%d) returned hr = 0x%lx, expected 0x%lx\n", i, hr, testDef->hrForShell);
    ok(wFlags == testDef->Flags, "IExtractIcon::GetIconLocation(%d) returned wFlags = 0x%x, expected 0x%x\n", i, wFlags, testDef->Flags);
    /*
     * Actually, even if wFlags specifies GIL_NOTFILENAME, a correct file name is returned
     * for executables only (at least...), otherwise we can get an asterix '*'.
     */
    ExpandEnvironmentStringsW(testDef->IconPath, szPath2, _countof(szPath2));
    ok(_wcsicmp(szPath2, szPath) == 0, "IExtractIcon::GetIconLocation(%d) returned '%S', expected '%S'\n", i, szPath, szPath2);

    // ok(*szPath == L'\0', "IExtractIcon::GetIconLocation returned '%S'\n", szPath);
    // ok(iIcon == 0, "IExtractIcon::GetIconLocation returned %d\n", iIcon);
    // ok(FALSE, "hr = 0x%lx, szPath = '%S', iIcon = %d, wFlags = %d\n", hr, szPath, iIcon, wFlags);


    /*
     * Now we test what happens when we explicitly set an icon to the shortcut.
     * Note that actually, SetIconLocation() does not verify whether the file
     * really exists.
     */
    hr = psl->SetIconLocation(pszExplorer, 1);
    ok(hr == S_OK, "IShellLink::SetIconLocation(%d) failed, hr = 0x%lx\n", i, hr);

    /*
     * First, we call IShellLink::GetIconLocation. We retrieve
     * exactly what we specified with SetIconLocation.
     */
    iIcon = 0xdeadbeef;
    wcscpy(szPath, L"garbage");
    hr = psl->GetIconLocation(szPath, _countof(szPath), &iIcon);
    ok(hr == S_OK, "IShellLink::GetIconLocation(%d) failed, hr = 0x%lx\n", i, hr);
    ok(wcscmp(szPath, pszExplorer) == 0, "IShellLink::GetIconLocation(%d) returned '%S', expected '%S'\n", i, szPath, pszExplorer);
    ok(iIcon == 1, "IShellLink::GetIconLocation(%d) returned %d, expected %d\n", i, iIcon, 1);

    /*
     * Now we test what happens with IExtractIcon::GetIconLocation.
     * We see that it retrieves the icon of the shortcut's underlying file.
     */
    iIcon = wFlags = 0xdeadbeef;
    wcscpy(szPath, L"garbage");
    hr = pei->GetIconLocation(GIL_DEFAULTICON, szPath, _countof(szPath), &iIcon, &wFlags);
    ok(hr == testDef->hrDefIcon, "IExtractIcon::GetIconLocation(%d) returned hr = 0x%lx, expected 0x%lx\n", i, hr, testDef->hrDefIcon);
    ok(*szPath == L'\0', "IExtractIcon::GetIconLocation(%d) returned '%S'\n", i, szPath);
    // ok(iIcon == 0, "IExtractIcon::GetIconLocation(%d) returned %d\n", i, iIcon);

    iIcon = wFlags = 0xdeadbeef;
    wcscpy(szPath, L"garbage");
    hr = pei->GetIconLocation(GIL_FORSHORTCUT, szPath, _countof(szPath), &iIcon, &wFlags);
    ok(hr == testDef->hrForShrt, "IExtractIcon::GetIconLocation(%d) returned hr = 0x%lx, expected 0x%lx\n", i, hr, testDef->hrForShrt);
    // Here, both szPath and iIcon are untouched...

    iIcon = wFlags = 0xdeadbeef;
    wcscpy(szPath, L"garbage");
    hr = pei->GetIconLocation(GIL_FORSHELL, szPath, _countof(szPath), &iIcon, &wFlags);
    ok(hr == testDef->hrForShell, "IExtractIcon::GetIconLocation(%d) returned hr = 0x%lx, expected 0x%lx\n", i, hr, testDef->hrForShell);
    ok(wFlags == testDef->Flags, "IExtractIcon::GetIconLocation(%d) returned wFlags = 0x%x, expected 0x%x\n", i, wFlags, testDef->Flags);
    /*
     * Actually, even if wFlags specifies GIL_NOTFILENAME, a correct file name is returned
     * for executables only (at least...), otherwise we can get an asterix '*'.
     */
    ExpandEnvironmentStringsW(testDef->IconPath, szPath2, _countof(szPath2));
    ok(_wcsicmp(szPath2, szPath) == 0, "IExtractIcon::GetIconLocation(%d) returned '%S', expected '%S'\n", i, szPath, szPath2);

    // ok(*szPath == L'\0', "IExtractIcon::GetIconLocation returned '%S'\n", szPath);
    // ok(iIcon == 0, "IExtractIcon::GetIconLocation returned %d\n", iIcon);
    // ok(FALSE, "hr = 0x%lx, szPath = '%S', iIcon = %d, wFlags = %d\n", hr, szPath, iIcon, wFlags);
}

static
VOID
TestIconLocation(void)
{
    UINT i;

    for (i = 0; i < _countof(ShIconTests); ++i)
    {
        test_iconlocation(i, &ShIconTests[i]);
    }
}


/* IShellLink::GetPath with buffers that are too small, just large enough and larger (Windows 11) */
static
VOID
TestGetPathLength(void)
{
    static const PCWSTR Paths[] = { L"C:\\Windows\\System32\\cmd.exe", L"%SystemRoot%\\System32\\cmd.exe" };
    HRESULT hr;
    CComPtr<IShellLinkW> psl;
    CComPtr<IShellLinkA> pslA;
    WCHAR bufferW[2 * MAX_PATH], expected[MAX_PATH];
    CHAR bufferA[2 * MAX_PATH], expectedA[MAX_PATH];
    WIN32_FIND_DATAW fd;

    hr = CoCreateInstance(CLSID_ShellLink, NULL, CLSCTX_INPROC_SERVER, IID_PPV_ARG(IShellLinkW, &psl));
    ok(hr == S_OK, "CoCreateInstance, hr = 0x%lx\n", hr);
    if (FAILED(hr))
        return;
    hr = psl->QueryInterface(IID_PPV_ARG(IShellLinkA, &pslA));
    ok(hr == S_OK, "QueryInterface, hr = 0x%lx\n", hr);
    if (FAILED(hr))
        return;

    for (UINT i = 0; i < _countof(Paths); i++)
    {
        hr = psl->SetPath(Paths[i]);
        ok(hr == S_OK, "SetPath(%u), hr = 0x%lx\n", i, hr);

        for (UINT raw = 0; raw <= 1; raw++)
        {
            DWORD flags = raw ? SLGP_RAWPATH : 0;
            if (raw)
                lstrcpynW(expected, Paths[i], _countof(expected));
            else
                ExpandEnvironmentStringsW(Paths[i], expected, _countof(expected));
            WideCharToMultiByte(CP_ACP, 0, expected, -1, expectedA, _countof(expectedA), NULL, NULL);

            int len = lstrlenW(expected);
            const int sizes[] = { 0, 1, 5, len, len + 1, len + 2, MAX_PATH, MAX_PATH + 1, 2 * MAX_PATH };
            for (UINT k = 0; k < _countof(sizes); k++)
            {
                int cch = sizes[k];
                int copied = min(len, cch - 1);
                HRESULT hrExpected = cch == 0 ? E_INVALIDARG
                                   : cch <= len ? HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER) : S_OK;

                memset(bufferW, 0x55, sizeof(bufferW));
                memset(&fd, 0x55, sizeof(fd));
                hr = psl->GetPath(bufferW, cch, &fd, flags);
                ok(hr == hrExpected, "%u/%lu/%d: hr = 0x%lx, expected 0x%lx\n", i, flags, cch, hr, hrExpected);
                ok(!_wcsicmp(fd.cFileName, L"cmd.exe"), "%u/%lu/%d: cFileName '%ls'\n", i, flags, cch, fd.cFileName);
                if (cch)
                {
                    ok(!_wcsnicmp(bufferW, expected, copied) && !bufferW[copied],
                       "%u/%lu/%d: '%.40ls'\n", i, flags, cch, bufferW);
                }
                ok(bufferW[cch ? copied + 1 : 0] == 0x5555, "%u/%lu/%d: wrote past the end\n", i, flags, cch);

                memset(bufferA, 0x55, sizeof(bufferA));
                hr = pslA->GetPath(bufferA, cch, NULL, flags);
                ok(hr == S_OK, "%u/%lu/%d: ANSI hr = 0x%lx\n", i, flags, cch, hr);
                if (cch)
                {
                    ok(!_strnicmp(bufferA, expectedA, copied) && !bufferA[copied],
                       "%u/%lu/%d: ANSI '%.40s'\n", i, flags, cch, bufferA);
                }
                ok(bufferA[cch ? copied + 1 : 0] == 0x55, "%u/%lu/%d: ANSI wrote past the end\n", i, flags, cch);
            }
        }
    }
}

static
VOID
WriteLinkString(HANDLE hFile, PCWSTR psz)
{
    DWORD written;
    WORD len = (WORD)lstrlenW(psz);
    WriteFile(hFile, &len, sizeof(len), &written, NULL);
    WriteFile(hFile, psz, len * sizeof(WCHAR), &written, NULL);
}

/* Load a shortcut that names its target by a relative path only */
static
VOID
CheckRelativeLink(PCWSTR pszLink, PCWSTR pszRelative, PCWSTR pszWorkDir)
{
    BYTE header[76] = { 0 };
    DWORD written, terminator = 0;
    HRESULT hr;
    CComPtr<IPersistFile> ppf;
    CComPtr<IShellLinkW> psl;
    WCHAR buffer[MAX_PATH];
    SHFILEINFOW fi;
    int len = lstrlenW(pszRelative);

    *(DWORD*)header = sizeof(header);
    memcpy(header + 4, &CLSID_ShellLink, sizeof(CLSID));
    *(DWORD*)(header + 20) = SLDF_HAS_RELPATH | SLDF_UNICODE | (pszWorkDir ? SLDF_HAS_WORKINGDIR : 0);
    *(DWORD*)(header + 60) = SW_SHOWNORMAL;
    HANDLE hFile = CreateFileW(pszLink, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    ok(hFile != INVALID_HANDLE_VALUE, "CreateFileW, error %lu\n", GetLastError());
    if (hFile == INVALID_HANDLE_VALUE)
        return;
    WriteFile(hFile, header, sizeof(header), &written, NULL);
    WriteLinkString(hFile, pszRelative);
    if (pszWorkDir)
        WriteLinkString(hFile, pszWorkDir);
    WriteFile(hFile, &terminator, sizeof(terminator), &written, NULL);
    CloseHandle(hFile);

    hr = CoCreateInstance(CLSID_ShellLink, NULL, CLSCTX_INPROC_SERVER, IID_PPV_ARG(IPersistFile, &ppf));
    ok(hr == S_OK, "CoCreateInstance, hr = 0x%lx\n", hr);
    if (FAILED(hr))
        return;
    hr = ppf->Load(pszLink, STGM_READ);
    ok(hr == S_OK, "%.40ls (%d): Load, hr = 0x%lx\n", pszRelative, len, hr);
    hr = ppf->QueryInterface(IID_PPV_ARG(IShellLinkW, &psl));
    ok(hr == S_OK, "QueryInterface, hr = 0x%lx\n", hr);
    if (FAILED(hr))
        return;

    buffer[0] = L'x';
    hr = psl->GetPath(buffer, _countof(buffer), NULL, 0);
    ok(hr == S_FALSE && !buffer[0], "%.40ls (%d): GetPath, hr = 0x%lx, '%ls'\n", pszRelative, len, hr, buffer);
    /* Windows 11 reads at most MAX_PATH characters of the relative path and looks for the next string right there. */
    if (pszWorkDir && len <= MAX_PATH)
    {
        hr = psl->GetWorkingDirectory(buffer, _countof(buffer));
        ok(hr == S_OK && !lstrcmpiW(buffer, pszWorkDir), "GetWorkingDirectory, hr = 0x%lx, '%ls'\n", hr, buffer);
    }

    /* The shell shows the file with an icon, whatever it points to. */
    memset(&fi, 0, sizeof(fi));
    ok(SHGetFileInfoW(pszLink, 0, &fi, sizeof(fi), SHGFI_ICON) != 0 && fi.hIcon != NULL,
       "%.40ls (%d): no icon\n", pszRelative, len);
    if (fi.hIcon)
        DestroyIcon(fi.hIcon);
}

static
VOID
TestRelativeLinks(void)
{
    static const UINT Lengths[] = { 100, 259, 260, 300, 600, 5000 };
    WCHAR temp[MAX_PATH], dir[MAX_PATH], sub[MAX_PATH], link[MAX_PATH], target[MAX_PATH];
    static WCHAR path[5100];

    GetTempPathW(_countof(temp), temp);
    wsprintfW(dir, L"%slnktest", temp);
    wsprintfW(sub, L"%s\\sub", dir);
    wsprintfW(link, L"%s\\test.lnk", dir);
    wsprintfW(target, L"%s\\there.txt", sub);
    CreateDirectoryW(dir, NULL);
    CreateDirectoryW(sub, NULL);
    CloseHandle(CreateFileW(target, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL));

    CheckRelativeLink(link, L"sub\\there.txt", NULL);
    CheckRelativeLink(link, L".\\sub\\there.txt", NULL);
    CheckRelativeLink(link, L"..\\lnktest\\sub\\there.txt", NULL);
    CheckRelativeLink(link, L"there.txt", sub);
    CheckRelativeLink(link, L"sub\\gone.txt", NULL);
    CheckRelativeLink(link, L"gone.txt", sub);
    CheckRelativeLink(link, L"\\\\localhost\\none\\gone.txt", NULL);

    for (UINT i = 0; i < _countof(Lengths); i++)
    {
        path[0] = 0;
        while (lstrlenW(path) + 13u <= Lengths[i])
            lstrcatW(path, L"sub\\..\\");
        lstrcatW(path, L"sub\\there.txt");
        CheckRelativeLink(link, path, NULL);
        CheckRelativeLink(link, path, dir);
    }

    DeleteFileW(link);
    DeleteFileW(target);
    RemoveDirectoryW(sub);
    RemoveDirectoryW(dir);
}

/* A file name that is nearly all extension has an icon too */
static
VOID
TestLongExtension(void)
{
    static const UINT Lengths[] = { 10, 200, 235, 239, 240, 241, 250, 253 };
    WCHAR path[MAX_PATH] = L"C:\\a.";
    SHFILEINFOW fi;

    for (UINT i = 0; i < _countof(Lengths); i++)
    {
        for (UINT k = 0; k < Lengths[i]; k++)
            path[5 + k] = L'e';
        path[5 + Lengths[i]] = 0;
        HANDLE hFile = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        ok(hFile != INVALID_HANDLE_VALUE, "%u: CreateFileW, error %lu\n", Lengths[i], GetLastError());
        if (hFile == INVALID_HANDLE_VALUE)
            continue;
        CloseHandle(hFile);

        memset(&fi, 0, sizeof(fi));
        ok(SHGetFileInfoW(path, 0, &fi, sizeof(fi), SHGFI_ICON) != 0 && fi.hIcon != NULL, "%u: no icon\n", Lengths[i]);
        if (fi.hIcon)
            DestroyIcon(fi.hIcon);
        DeleteFileW(path);
    }
}

START_TEST(CShellLink)
{
    CCoInit ComInit;

    TestShellLink();
    TestDescription();
    TestIconLocation();
    TestGetPathLength();
    TestRelativeLinks();
    TestLongExtension();
}

START_TEST(SHGetNewLinkInfo)
{
    CCoInit ComInit;
    LPCWSTR DotUrlOn7 = IsReactOS() || GetNTVersion() >= _WIN32_WINNT_WIN7 ? L".url" : L".lnk";
    WCHAR FullTarget[MAX_PATH], Dir[MAX_PATH];

    SHGetSpecialFolderPathW(NULL, Dir, CSIDL_PROFILE, TRUE);

    GetModuleFileNameW(GetModuleHandleW(L"KERNEL32"), FullTarget, _countof(FullTarget));
    LPWSTR TargetFile = PathFindFileNameW(FullTarget);

    #define Test_SHGNLI(path, dir, rdir, rfile, rext, flags, ret, mustcopy) do \
    { \
        WCHAR Result[MAX_PATH], Buf[MAX_PATH]; \
        BOOL MustCopy, Success = SHGetNewLinkInfoW((path), (dir), lstrcpyW(Result, L"?"), &MustCopy, (flags)); \
        ok(Success == (ret), "Return (%#x)\n", UINT(flags)); \
        ok(MustCopy == (mustcopy), "MustCopy (%#x)\n", UINT(flags)); \
        lstrcpyW(Buf, (rdir)); \
        if (*Buf) PathAddBackslashW(Buf); \
        lstrcatW(Buf, (rfile)); \
        lstrcatW(Buf, (rext)); \
        ok((!(ret) && !Success) || !_wcsicmp(Result, Buf), "%ls should be %ls (%#x)\n", Result, Buf, UINT(flags)); \
    } while(0)

    Test_SHGNLI(FullTarget, Dir, Dir, TargetFile, L".lnk", 0, 1, 0);

    CComHeapPtr<ITEMIDLIST> pidl(SHELL_SimpleIDListFromPath(FullTarget));
    Test_SHGNLI((LPWSTR)(LPITEMIDLIST)pidl, Dir, Dir, TargetFile, L".lnk", SHGNLI_PIDL, 1, 0);

    Test_SHGNLI(FullTarget, Dir, L"", TargetFile, L".lnk", SHGNLI_NOUNIQUE, 1, 0);

    Test_SHGNLI(FullTarget, Dir, Dir, TargetFile, L"", SHGNLI_NOLNK, 1, 0);
    Test_SHGNLI(FullTarget, Dir, L"", TargetFile, L"", SHGNLI_NOLNK | SHGNLI_NOUNIQUE, 1, 0);
    Test_SHGNLI(FullTarget, Dir, Dir, TargetFile, L"", SHGNLI_NOLNK | SHGNLI_USEURLEXT, 1, 0);

    Test_SHGNLI(FullTarget, Dir, Dir, TargetFile, DotUrlOn7, SHGNLI_USEURLEXT, 1, 0);

    PathRemoveExtensionW(FullTarget);
    Test_SHGNLI(FullTarget, Dir, L"", L"", L"", 0, 0, 0); // Target does not exist

    #define SHGNLIFileName L"ROS_Test_Shell32"
    PathAppendW(lstrcpyW(FullTarget, Dir), SHGNLIFileName L".lnk");
    CloseHandle(CreateFileW(FullTarget, 0, 7, NULL, OPEN_ALWAYS, 0, NULL));
    Test_SHGNLI(FullTarget, Dir, Dir, SHGNLIFileName L" (2)", L".lnk", 0, 1, 1);
    Test_SHGNLI(FullTarget, Dir, L"", SHGNLIFileName, L".lnk", SHGNLI_NOUNIQUE, 1, 1);
    Test_SHGNLI(FullTarget, Dir, Dir, SHGNLIFileName L" (2)", L".lnk", SHGNLI_NOLNK, 1, 1); // SFGAO_LINK ignores SHGNLI_NOLNK
    DeleteFileW(FullTarget);
}
