/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Extract: subfolders, and files that are already there
 * COPYRIGHT:   Copyright 2026 the VibeOS contributors
 */

#include <stdio.h>
#include <windows.h>
#include <fdi.h>
#include <wine/test.h>

#include "types_cab.h"

#define EXTRACT_FILLFILELIST 1
#define EXTRACT_EXTRACTFILES 2

struct FILELIST
{
    LPSTR FileName;
    struct FILELIST *next;
    BOOL DoExtract;
};

typedef struct
{
    INT FileSize;
    ERF Error;
    struct FILELIST *FileList;
    INT FileCount;
    INT Operation;
    CHAR Destination[MAX_PATH];
    CHAR CurrentFile[MAX_PATH];
    CHAR Reserved[MAX_PATH];
    struct FILELIST *FilterList;
} SESSION;

static HRESULT (WINAPI *pExtract)(SESSION *, LPCSTR);
static char folder[MAX_PATH], cab[MAX_PATH];

static void write_file(const char *name, const void *bytes, DWORD size)
{
    HANDLE file = CreateFileA(name, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    DWORD written = 0;

    ok(file != INVALID_HANDLE_VALUE, "%s: error %lu\n", name, GetLastError());
    WriteFile(file, bytes, size, &written, NULL);
    ok(written == size, "%s: %lu bytes\n", name, written);
    CloseHandle(file);
}

/* -1 if there is no such file */
static int read_file(const char *name, char *buffer, DWORD size)
{
    char path[MAX_PATH + 32];
    HANDLE file;
    DWORD bytes = 0;

    sprintf(path, "%s\\%s", folder, name);
    file = CreateFileA(path, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    if (file == INVALID_HANDLE_VALUE) return -1;
    ReadFile(file, buffer, size, &bytes, NULL);
    CloseHandle(file);
    return bytes;
}

static HRESULT extract(DWORD bytes, const char *first)
{
    static SESSION session;
    BYTE copy[sizeof(cabinet)];
    int i;

    memcpy(copy, cabinet, sizeof(cabinet));
    for (i = 0; memcmp(copy + i, "one.txt", 8); i++);
    memcpy(copy + i, first, 8);
    write_file(cab, copy, bytes);
    memset(&session, 0, sizeof(session));
    strcpy(session.Destination, folder);
    session.Operation = EXTRACT_FILLFILELIST | EXTRACT_EXTRACTFILES;
    return pExtract(&session, cab);
}

static int count_files(void)
{
    char pattern[MAX_PATH + 8];
    WIN32_FIND_DATAA data;
    HANDLE find;
    int n = 0;

    sprintf(pattern, "%s\\*", folder);
    find = FindFirstFileA(pattern, &data);
    if (find == INVALID_HANDLE_VALUE) return 0;
    do
    {
        if (!(data.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)) n++;
    } while (FindNextFileA(find, &data));
    FindClose(find);
    return n;
}

START_TEST(Extract)
{
    static const char *names[] = { "d\\a.txt", "two.txt", "three.txt", "four.txt", "one.txt" };
    char temp[MAX_PATH], path[MAX_PATH + 32], buffer[4096], old[4096];
    HRESULT hr;
    int i, size;

    pExtract = (void *)GetProcAddress(GetModuleHandleA("cabinet.dll"), "Extract");
    if (!pExtract)
    {
        skip("no Extract\n");
        return;
    }
    GetTempPathA(sizeof(temp), temp);
    GetTempFileNameA(temp, "ext", 0, cab);
    sprintf(folder, "%s.dir", cab);
    ok(CreateDirectoryA(folder, NULL), "error %lu\n", GetLastError());
    memset(old, 'o', sizeof(old));

    /* a subfolder, and a file that replaces a longer one */
    sprintf(path, "%s\\two.txt", folder);
    write_file(path, old, sizeof(old));
    hr = extract(sizeof(cabinet), "d\\a.txt");
    ok(hr == S_OK, "hr %#lx\n", hr);
    size = read_file("d\\a.txt", buffer, sizeof(buffer));
    ok(size == 630 && !memcmp(buffer, "line 0 of one\r\n", 15), "%d bytes\n", size);
    size = read_file("two.txt", buffer, sizeof(buffer));
    ok(size == 474 && !memcmp(buffer, "0 is two\r\n", 10), "%d bytes\n", size);
    ok(count_files() == 3, "%d files\n", count_files());

    /* the cabinet ends before the last file does: the old file stays. Windows 11 fails here, with an empty file */
    sprintf(path, "%s\\four.txt", folder);
    write_file(path, old, sizeof(old));
    hr = extract(sizeof(cabinet) - 20, "one.txt");
    ok(FAILED(hr), "hr %#lx\n", hr);
    size = read_file("four.txt", buffer, sizeof(buffer));
    ok(size == sizeof(old) && !memcmp(buffer, old, size), "%d bytes\n", size);
    ok(count_files() == 4, "%d files\n", count_files());

    /* a file that is read-only stays */
    SetFileAttributesA(path, FILE_ATTRIBUTE_READONLY);
    hr = extract(sizeof(cabinet), "one.txt");
    ok(hr == HRESULT_FROM_WIN32(ERROR_ACCESS_DENIED), "hr %#lx\n", hr);
    ok(read_file("four.txt", buffer, sizeof(buffer)) == size, "the file changed\n");
    ok(count_files() == 4, "%d files\n", count_files());
    SetFileAttributesA(path, FILE_ATTRIBUTE_NORMAL);

    for (i = 0; i < ARRAYSIZE(names); i++)
    {
        sprintf(path, "%s\\%s", folder, names[i]);
        DeleteFileA(path);
    }
    sprintf(path, "%s\\d", folder);
    RemoveDirectoryA(path);
    ok(RemoveDirectoryA(folder), "error %lu\n", GetLastError());
    DeleteFileA(cab);
}
