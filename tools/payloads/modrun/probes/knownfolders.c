/* knownfolders: shell32's SHGetKnownFolderPath / SHGetFolderPathW, the folder table behind
 * them (shellpath.c's CSIDL_Data). Vista+ folders that have no classic CSIDL (Downloads,
 * SavedGames, Links, ...) are rows 0x3f.. of that table since the Wine-11.16 sync; an app
 * that asks for one (browsers, installers) gets ERROR_FILE_NOT_FOUND if the row is missing.
 * The classic rows are printed too: explorer's desktop and Start menu resolve through them.
 *
 * Prints `<name> <hr> <path>` with %USERPROFILE%, %PUBLIC%, %ALLUSERSPROFILE%, %ProgramData%
 * and %SystemRoot% folded back to their variable names, so the output is independent of the
 * user and the install drive. KF_FLAG_DONT_VERIFY: the question is which path the table
 * names, not whether this image has created the directory yet. */
#define _WIN32_WINNT 0x0601
#define WIN32_LEAN_AND_MEAN
#include <initguid.h>
#include <windows.h>
#include <knownfolders.h>
#include <shlobj.h>
#include <stdio.h>
#include <wchar.h>

static WCHAR vars[5][2][MAX_PATH];
static int nvars;

static void add_var(const WCHAR *name)
{
    WCHAR buf[MAX_PATH];
    DWORD n = GetEnvironmentVariableW(name, buf, MAX_PATH);
    if (!n || n >= MAX_PATH) return;
    wcscpy(vars[nvars][0], name);
    wcscpy(vars[nvars][1], buf);
    nvars++;
}

/* Longest match first, so %USERPROFILE% (under Documents and Settings) beats a shorter
 * variable that happens to prefix it. */
static void print_path(const char *name, HRESULT hr, const WCHAR *path)
{
    int i, best = -1;
    size_t best_len = 0;
    if (FAILED(hr) || !path) {
        printf("%s %08lx\n", name, (unsigned long)hr);
        return;
    }
    for (i = 0; i < nvars; i++) {
        size_t l = wcslen(vars[i][1]);
        if (l > best_len && !_wcsnicmp(path, vars[i][1], l) && (path[l] == 0 || path[l] == L'\\')) {
            best = i;
            best_len = l;
        }
    }
    if (best >= 0)
        printf("%s %08lx %%%ls%%%ls\n", name, (unsigned long)hr, vars[best][0], path + best_len);
    else
        printf("%s %08lx %ls\n", name, (unsigned long)hr, path);
}

static void known(const char *name, REFKNOWNFOLDERID id)
{
    WCHAR *path = NULL;
    HRESULT hr = SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, NULL, &path);
    print_path(name, hr, path);
    CoTaskMemFree(path);
}

static void csidl(const char *name, int folder)
{
    WCHAR path[MAX_PATH];
    HRESULT hr = SHGetFolderPathW(NULL, folder | CSIDL_FLAG_DONT_VERIFY, NULL, SHGFP_TYPE_CURRENT, path);
    print_path(name, hr, path);
}

int main(void)
{
    add_var(L"USERPROFILE");
    add_var(L"PUBLIC");
    add_var(L"ALLUSERSPROFILE");
    add_var(L"ProgramData");
    add_var(L"SystemRoot");

    /* classic rows, by CSIDL */
    csidl("csidl desktop", CSIDL_DESKTOPDIRECTORY);
    csidl("csidl personal", CSIDL_PERSONAL);
    csidl("csidl appdata", CSIDL_APPDATA);
    csidl("csidl local_appdata", CSIDL_LOCAL_APPDATA);
    csidl("csidl startmenu", CSIDL_STARTMENU);
    csidl("csidl programs", CSIDL_PROGRAMS);
    csidl("csidl common_startmenu", CSIDL_COMMON_STARTMENU);
    csidl("csidl common_appdata", CSIDL_COMMON_APPDATA);
    csidl("csidl common_documents", CSIDL_COMMON_DOCUMENTS);
    csidl("csidl program_files", CSIDL_PROGRAM_FILES);
    csidl("csidl fonts", CSIDL_FONTS);
    csidl("csidl system", CSIDL_SYSTEM);

    /* the same classic rows, by FOLDERID */
    known("known desktop", &FOLDERID_Desktop);
    known("known documents", &FOLDERID_Documents);
    known("known roamingappdata", &FOLDERID_RoamingAppData);
    known("known programdata", &FOLDERID_ProgramData);

    /* Vista+ rows with no classic CSIDL */
    known("known downloads", &FOLDERID_Downloads);
    known("known savedgames", &FOLDERID_SavedGames);
    known("known links", &FOLDERID_Links);
    known("known contacts", &FOLDERID_Contacts);
    known("known searches", &FOLDERID_SavedSearches);
    known("known localapplow", &FOLDERID_LocalAppDataLow);
    known("known public", &FOLDERID_Public);
    known("known publicdownloads", &FOLDERID_PublicDownloads);
    known("known userprofiles", &FOLDERID_UserProfiles);

    printf("probe done\n");
    return 0;
}
