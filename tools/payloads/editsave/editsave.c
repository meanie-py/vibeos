/* editsave: Notepad, WordPad and the registry editor save over an existing file, driven through their windows.
 *
 * Each program first saves normally. Then this program holds the file open in a way that lets others write but
 * not replace it: the editors must ask, leave the file alone after No, and save after Yes. A read-only file
 * and a full disk must give an error and leave the old file as it was. No temporary file may be left.
 * An import of a file that is cut off must say so.
 * The rich edit control must also read UTF-8 whose characters are split between two blocks.
 */
#include <windows.h>
#include <richedit.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[EDITSAVE] " __VA_ARGS__)

#define OLD "the old file\r\n"
#define KEY L"Software\\EditSave"
#define ID_IMPORT 32789 /* regedit/resource.h */
#define ID_EXPORT 32790

static WCHAR dir[MAX_PATH];
static int failed, skipped;

static void check(BOOL ok, const WCHAR *who, const char *what)
{
    SAY("%s %ls: %s\n", ok ? "ok  " : "FAIL", who, what);
    failed += !ok;
}

/* ---- files ---- */

static BOOL put(const WCHAR *path, const char *text)
{
    DWORD n = 0;
    HANDLE f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return FALSE;
    WriteFile(f, text, lstrlenA(text), &n, NULL);
    CloseHandle(f);
    return n == (DWORD)lstrlenA(text);
}

static char *contents(const WCHAR *path, DWORD *size)
{
    HANDLE f = CreateFileW(path, GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    char *data = NULL;
    *size = 0;
    if (f == INVALID_HANDLE_VALUE) return NULL;
    DWORD all = GetFileSize(f, NULL);
    if ((data = malloc(all + 1))) ReadFile(f, data, all, size, NULL);
    CloseHandle(f);
    return data;
}

static BOOL is_old(const WCHAR *path)
{
    DWORD n;
    char *now = contents(path, &n);
    BOOL same = now && n == lstrlenA(OLD) && !memcmp(now, OLD, n);
    if (!same) SAY("     %ls has %lu bytes now\n", path, now ? n : 0);
    free(now);
    return same;
}

/* The text stands in the file, one or two bytes a character. */
static BOOL has(const WCHAR *path, const char *text)
{
    DWORD n, len = lstrlenA(text);
    char *now = contents(path, &n);
    BOOL found = FALSE;
    for (DWORD step = 1; now && step <= 2; step++)
        for (DWORD at = 0; !found && at + len * step <= n; at++)
        {
            DWORD i = 0;
            while (i < len && now[at + i * step] == text[i]) i++;
            found = i == len;
        }
    if (!found) SAY("     %ls has %lu bytes, without the text\n", path, now ? n : 0);
    free(now);
    return found;
}

static BOOL starts(const WCHAR *path, const char *text)
{
    DWORD n;
    char *now = contents(path, &n);
    BOOL yes = now && n >= (DWORD)lstrlenA(text) && !memcmp(now, text, lstrlenA(text));
    free(now);
    return yes;
}

/* Fill the disk up to 8 KiB. FALSE if it is too big for that. */
static int fillers;
static void filler(WCHAR *path, int i) { wsprintfW(path, L"%s\\fill%d", dir, i); }
static BOOL allocate(const WCHAR *path, LONGLONG size)
{
    LARGE_INTEGER to = {.QuadPart = size};
    HANDLE f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return FALSE;
    BOOL ok = SetFilePointerEx(f, to, NULL, FILE_BEGIN) && SetEndOfFile(f);
    CloseHandle(f);
    if (!ok) DeleteFileW(path);
    return ok;
}
static BOOL fill(void)
{
    ULARGE_INTEGER avail = {0};
    WCHAR path[MAX_PATH], spare[MAX_PATH];
    GetDiskFreeSpaceExW(dir, &avail, NULL, NULL);
    if (!avail.QuadPart || avail.QuadPart > 4ull << 30)
    {
        SAY("     %lu MiB free\n", (ULONG)(avail.QuadPart >> 20));
        return FALSE;
    }
    wsprintfW(spare, L"%s\\spare", dir);
    allocate(spare, 8192);
    fillers = 0;
    for (LONGLONG size = 1 << 30; size >= 512 && fillers < 200;)
    {
        filler(path, fillers);
        if (allocate(path, size)) fillers++;
        else size /= 2;
    }
    DeleteFileW(spare);
    return TRUE;
}
static void drain(void)
{
    WCHAR path[MAX_PATH];
    while (fillers > 0)
    {
        filler(path, --fillers);
        DeleteFileW(path);
    }
}

/* ---- windows of the other program ---- */

static struct { DWORD pid; const WCHAR *name; HWND not, found; } search;
static BOOL CALLBACK look(HWND w, LPARAM unused)
{
    WCHAR name[32];
    DWORD pid = 0;
    (void)unused;
    GetWindowThreadProcessId(w, &pid);
    GetClassNameW(w, name, 32);
    if (pid != search.pid || w == search.not || !IsWindowVisible(w) || lstrcmpiW(name, search.name)) return TRUE;
    search.found = w;
    return FALSE;
}
static HWND window(DWORD pid, const WCHAR *name, HWND not, int ms)
{
    for (search.pid = pid, search.name = name, search.not = not;; ms -= 200)
    {
        search.found = NULL;
        EnumWindows(look, 0);
        if (search.found || ms <= 0) return search.found;
        Sleep(200);
    }
}
#define BOX L"#32770"

static HWND start(const WCHAR *exe, const WCHAR *path, const WCHAR *class, PROCESS_INFORMATION *pi)
{
    WCHAR line[2 * MAX_PATH];
    STARTUPINFOW si = {sizeof(si)};
    wsprintfW(line, path ? L"%s \"%s\"" : L"%s", exe, path);
    if (!CreateProcessW(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, pi)) return NULL;
    WaitForInputIdle(pi->hProcess, 60000);
    HWND w = window(pi->dwProcessId, class, NULL, 60000);
    Sleep(2000);
    return w;
}
static void finish(PROCESS_INFORMATION *pi)
{
    TerminateProcess(pi->hProcess, 1);
    WaitForSingleObject(pi->hProcess, 10000);
    CloseHandle(pi->hThread);
    CloseHandle(pi->hProcess);
}

/* Give a menu command. Returns the box that the program shows, or NULL once it is back in its loop. */
static HWND command(HWND main, DWORD pid, int id)
{
    DWORD_PTR r;
    PostMessageW(main, WM_COMMAND, id, 0);
    SendMessageTimeoutW(main, WM_NULL, 0, 0, SMTO_NORMAL, 30000, &r);
    return window(pid, BOX, NULL, 3000);
}
static void answer(HWND box, int id)
{
    WCHAR text[512];
    HWND label = NULL;
    while ((label = FindWindowExW(box, label, L"Static", NULL)))
        if (GetWindowTextW(label, text, 512)) SAY("     it says: %ls\n", text);
    if (GetDlgItem(box, id)) SendMessageW(box, WM_COMMAND, id, 0);
    else SendMessageW(box, WM_CLOSE, 0, 0);
    Sleep(1500);
}
static BOOL is_question(HWND box) { return box && GetDlgItem(box, IDYES) && GetDlgItem(box, IDNO); }

/* ---- Notepad and WordPad ---- */

static const struct { const WCHAR *exe, *class, *edit, *ext; int save; const char *old; } editors[] = {
    {L"notepad.exe", L"Notepad", L"Edit", L"txt", 0x103, OLD},
    {L"wordpad.exe", L"WORDPADTOP", L"RichEdit20W", L"txt", 1002, OLD},
    {L"wordpad.exe", L"WORDPADTOP", L"RichEdit20W", L"rtf", 1002, "{\\rtf1 the old file}"},
};

static void type(HWND edit, const WCHAR *text)
{
    SendMessageW(edit, WM_SETTEXT, 0, (LPARAM)text);
    SendMessageW(edit, EM_SETMODIFY, TRUE, 0);
}

static void editor(int k)
{
    WCHAR path[MAX_PATH], who[32];
    static WCHAR big[30001];
    PROCESS_INFORMATION pi;
    wsprintfW(path, L"%s\\%s%d.%s", dir, editors[k].class, k, editors[k].ext);
    wsprintfW(who, L"%s %s", editors[k].class, editors[k].ext);
    put(path, editors[k].old);
    HWND main = start(editors[k].exe, path, editors[k].class, &pi);
    HWND edit = main ? FindWindowExW(main, NULL, editors[k].edit, NULL) : NULL;
    if (!edit)
    {
        check(FALSE, who, "the window");
        if (main) finish(&pi);
        return;
    }

    type(edit, L"first change");
    HWND box = command(main, pi.dwProcessId, editors[k].save);
    if (box) answer(box, IDNO);
    check(!box && has(path, "first change"), who, "the text is in the file");
    check(lstrcmpW(editors[k].ext, L"rtf") || starts(path, "{\\rtf"), who, "the format stays");

    put(path, OLD);
    HANDLE hold = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    type(edit, L"second change");
    box = command(main, pi.dwProcessId, editors[k].save);
    check(is_question(box), who, "it asks when the file can't be replaced");
    if (box) answer(box, IDNO);
    check(is_old(path), who, "after No the file is as it was");
    check(SendMessageW(edit, EM_GETMODIFY, 0, 0) != 0, who, "after No the text still counts as changed");
    box = command(main, pi.dwProcessId, editors[k].save);
    if (box) answer(box, IDYES);
    check(box && has(path, "second change"), who, "after Yes the text is in the file");
    CloseHandle(hold);

    put(path, OLD);
    SetFileAttributesW(path, FILE_ATTRIBUTE_READONLY);
    type(edit, L"third change");
    box = command(main, pi.dwProcessId, editors[k].save);
    check(box && !is_question(box), who, "a read-only file is an error");
    if (box) answer(box, IDOK);
    check(is_old(path), who, "the read-only file is as it was");
    SetFileAttributesW(path, FILE_ATTRIBUTE_NORMAL);

    for (int i = 0; i < 30000; i++) big[i] = i % 60 == 58 ? '\r' : i % 60 == 59 ? '\n' : 'a' + i % 26;
    type(edit, big);
    int length = SendMessageW(edit, WM_GETTEXTLENGTH, 0, 0);
    if (length < 29000) SAY("     %d of 30000 characters arrived\n", length);
    check(length >= 29000, who, "a long text arrives");
    if (fill())
    {
        box = command(main, pi.dwProcessId, editors[k].save);
        BOOL same = is_old(path);
        drain();
        check(box && !is_question(box), who, "a full disk is an error");
        check(same, who, "on a full disk the old file stays");
        check(SendMessageW(edit, EM_GETMODIFY, 0, 0) != 0, who, "after the error the text still counts as changed");
        if (box) answer(box, IDOK);
    }
    else skipped++;

    box = command(main, pi.dwProcessId, editors[k].save);
    if (box) answer(box, IDNO);
    check(!box && has(path, "wxyz"), who, "with room again the text is in the file");

    PostMessageW(main, WM_CLOSE, 0, 0);
    check(WaitForSingleObject(pi.hProcess, 10000) == WAIT_OBJECT_0, who, "saved, it closes without a question");
    finish(&pi);
}

/* The second entry of WordPad's recent files is the file that was open before this one. */
static void recent(void)
{
    const WCHAR *who = L"WordPad recent file";
    WCHAR one[MAX_PATH], two[MAX_PATH], text[64] = L"";
    PROCESS_INFORMATION pi;
    wsprintfW(one, L"%s\\recent1.txt", dir);
    wsprintfW(two, L"%s\\recent2.txt", dir);
    put(one, "number one");
    put(two, "number two");
    HWND main = start(L"wordpad.exe", one, L"WORDPADTOP", &pi);
    if (main) finish(&pi);
    main = start(L"wordpad.exe", two, L"WORDPADTOP", &pi);
    HWND edit = main ? FindWindowExW(main, NULL, L"RichEdit20W", NULL) : NULL;
    if (!edit)
    {
        check(FALSE, who, "the window");
        return;
    }
    type(edit, L"not saved");
    HWND box = command(main, pi.dwProcessId, 1006);
    check(box != NULL, who, "it asks about unsaved changes");
    if (box) answer(box, IDCANCEL);
    SendMessageW(edit, WM_GETTEXT, 64, (LPARAM)text);
    check(!wcsncmp(text, L"not saved", 9), who, "after Cancel the text is still there");
    box = command(main, pi.dwProcessId, 1006);
    if (box) answer(box, IDNO);
    SendMessageW(edit, WM_GETTEXT, 64, (LPARAM)text);
    SAY("     the text now: %ls\n", text);
    check(!wcsncmp(text, L"number one", 10), who, "after No the other file opens");
    finish(&pi);
}

/* ---- the registry editor ---- */

static void make_key(void)
{
    static BYTE blob[40000];
    HKEY key;
    DWORD i;
    for (i = 0; i < sizeof(blob); i++) blob[i] = (BYTE)(i * 7);
    RegCreateKeyExW(HKEY_CURRENT_USER, KEY, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &key, NULL);
    RegSetValueExW(key, L"blob", 0, REG_BINARY, blob, sizeof(blob));
    RegSetValueExW(key, L"mark", 0, REG_SZ, (const BYTE *)L"exported", 18);
    RegCloseKey(key);
    /* The registry editor opens at the key it showed last. */
    WCHAR last[] = L"My Computer\\HKEY_CURRENT_USER\\" KEY;
    RegSetKeyValueW(HKEY_CURRENT_USER, L"Software\\Microsoft\\Windows\\CurrentVersion\\Applets\\Regedit", L"LastKey",
                    REG_SZ, last, sizeof(last));
}

static void export_line(const WCHAR *path)
{
    WCHAR line[2 * MAX_PATH];
    STARTUPINFOW si = {sizeof(si)};
    PROCESS_INFORMATION pi;
    wsprintfW(line, L"regedit.exe /e \"%s\" \"HKEY_CURRENT_USER\\%s\"", path, KEY);
    if (!CreateProcessW(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) return;
    /* An error is a box. */
    for (int i = 0; i < 600 && WaitForSingleObject(pi.hProcess, 200); i++)
    {
        HWND box = window(pi.dwProcessId, BOX, NULL, 0);
        if (box) answer(box, IDOK);
    }
    if (WaitForSingleObject(pi.hProcess, 0)) SAY("     regedit /e doesn't end\n");
    finish(&pi);
}

static void command_line(void)
{
    const WCHAR *who = L"regedit /e";
    WCHAR path[MAX_PATH];
    wsprintfW(path, L"%s\\line.reg", dir);
    put(path, OLD);
    export_line(path);
    check(has(path, "exported"), who, "the key is in the file");

    put(path, OLD);
    HANDLE hold = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    export_line(path);
    CloseHandle(hold);
    check(has(path, "exported"), who, "a file that can't be replaced is written over");

    put(path, OLD);
    SetFileAttributesW(path, FILE_ATTRIBUTE_READONLY);
    export_line(path);
    SetFileAttributesW(path, FILE_ATTRIBUTE_NORMAL);
    check(is_old(path), who, "a read-only file is as it was");

    if (!fill()) { skipped++; return; }
    export_line(path);
    BOOL same = is_old(path);
    drain();
    check(same, who, "on a full disk the old file stays");
}

/* The text that says which key the dialog exports is in a dialog within it. */
static BOOL CALLBACK selected(HWND w, LPARAM text)
{
    if (GetDlgCtrlID(w) != 2010) return TRUE;
    SendMessageW(w, WM_GETTEXT, MAX_PATH, text);
    return FALSE;
}

/* Export through the menu. Returns the box that is left at the end, or NULL. */
static HWND export_menu(HWND main, DWORD pid, const WCHAR *path, int type)
{
    HWND dialog = command(main, pid, ID_EXPORT);
    if (!dialog) dialog = window(pid, BOX, NULL, 15000);
    if (!dialog) return NULL;
    Sleep(1000);
    WCHAR key[MAX_PATH] = L"";
    EnumChildWindows(dialog, selected, (LPARAM)key);
    if (lstrcmpiW(key, L"HKEY_CURRENT_USER\\" KEY)) SAY("     the dialog exports \"%ls\"\n", key);
    HWND list = GetDlgItem(dialog, 0x470), name = GetDlgItem(dialog, 0x47C);
    if (!name) name = GetDlgItem(dialog, 0x480);
    if (!list || !name) SAY("     the dialog has no %s\n", list ? "name" : "list of types");
    SendMessageW(list, CB_SETCURSEL, type, 0);
    SendMessageW(dialog, WM_COMMAND, MAKEWPARAM(0x470, CBN_SELENDOK), (LPARAM)list); /* what the dialog goes by */
    SendMessageW(dialog, WM_COMMAND, MAKEWPARAM(0x470, CBN_SELCHANGE), (LPARAM)list);
    SendMessageW(name, WM_SETTEXT, 0, (LPARAM)path);
    PostMessageW(dialog, WM_COMMAND, IDOK, 0);
    HWND box = window(pid, BOX, dialog, 5000);
    if (box) answer(box, IDYES); /* the dialog's own question: replace the file? */
    for (int i = 0; i < 100 && IsWindow(dialog); i++) Sleep(200);
    /* It writes the file now, which may take a while. */
    DWORD_PTR r;
    SendMessageTimeoutW(main, WM_NULL, 0, 0, SMTO_NORMAL, 60000, &r);
    return window(pid, BOX, NULL, 3000);
}

static void menu(void)
{
    static const struct { const WCHAR *ext; int type; } kinds[] = {{L"reg", 0}, {L"hiv", 1}, {L"txt", 3}};
    PROCESS_INFORMATION pi;
    HWND main = start(L"regedit.exe", NULL, L"REGEDIT_FRAME", &pi);
    if (!main)
    {
        check(FALSE, L"regedit", "the window");
        return;
    }
    for (int k = 0; k < 3; k++)
    {
        WCHAR path[MAX_PATH], who[32];
        /* One that is registered: the dialog adds ".reg" to any other. */
        wsprintfW(path, L"%s\\menu.%s", dir, kinds[k].type == 3 ? L"txt" : L"reg");
        wsprintfW(who, L"regedit %s", kinds[k].ext);
        put(path, OLD);
        HWND box = export_menu(main, pi.dwProcessId, path, kinds[k].type);
        if (box) answer(box, IDOK);
        check(!box && has(path, "exported"), who, "the key is in the file");
        if (kinds[k].type == 1) check(starts(path, "regf"), who, "it is a hive file");

        put(path, OLD);
        HANDLE hold = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
        box = export_menu(main, pi.dwProcessId, path, kinds[k].type);
        check(box && is_question(box) == (kinds[k].type != 1), who,
              kinds[k].type == 1 ? "an error when the file can't be replaced" : "it asks when the file can't be replaced");
        if (box) answer(box, IDNO);
        CloseHandle(hold);
        check(is_old(path), who, "after that the file is as it was");

        if (!fill()) { skipped++; continue; }
        box = export_menu(main, pi.dwProcessId, path, kinds[k].type);
        BOOL same = is_old(path);
        drain();
        check(box && !is_question(box), who, "a full disk is an error");
        check(same, who, "on a full disk the old file stays");
        if (box) answer(box, IDOK);
        box = window(pi.dwProcessId, BOX, NULL, 2000);
        check(!box, who, "the error is shown once");
        if (box) answer(box, IDOK);
    }
    finish(&pi);
}

static void registry_text(const WCHAR *value, const WCHAR *want, DWORD size, const char *what)
{
    WCHAR got[64] = L"";
    DWORD n = sizeof(got) - 2;
    LONG st = RegGetValueW(HKEY_CURRENT_USER, KEY L"\\in", value, RRF_RT_ANY | RRF_NOEXPAND, NULL, got, &n);
    if (st) SAY("     %ls: error %ld\n", value, st);
    else SAY("     %ls: %lu bytes \"%ls\"\n", value, n, got);
    check(!st && n == size && !memcmp(got, want, size), L"import", what);
}

/* Import through the menu. The text of the box at the end is the result. */
static void import_menu(HWND main, DWORD pid, const char *data, WCHAR *result)
{
    WCHAR path[MAX_PATH];
    char part[1000];
    HWND label = NULL;
    result[0] = 0;
    lstrcpynA(part, data, sizeof(part));
    wsprintfW(path, L"%s\\import.reg", dir);
    put(path, part);
    HWND dialog = command(main, pid, ID_IMPORT);
    if (!dialog) dialog = window(pid, BOX, NULL, 15000);
    if (!dialog) return;
    Sleep(1000);
    HWND name = GetDlgItem(dialog, 0x47C);
    if (!name) name = GetDlgItem(dialog, 0x480);
    SendMessageW(name, WM_SETTEXT, 0, (LPARAM)path);
    PostMessageW(dialog, WM_COMMAND, IDOK, 0);
    for (int i = 0; i < 100 && IsWindow(dialog); i++) Sleep(200);
    HWND box = window(pid, BOX, NULL, 10000);
    while ((label = FindWindowExW(box, label, L"Static", NULL)))
    {
        WCHAR text[512] = L"";
        if (GetWindowTextW(label, text, 512)) lstrcpyW(result, text);
    }
    if (box) answer(box, IDOK);
}

/* regedit FILE: how many boxes come up. */
static int import_line(const char *data, const WCHAR *option)
{
    WCHAR path[MAX_PATH], line[2 * MAX_PATH];
    char all[1000];
    int boxes = 0;
    STARTUPINFOW si = {sizeof(si)};
    PROCESS_INFORMATION pi;
    lstrcpynA(all, data, sizeof(all));
    wsprintfW(path, L"%s\\import.reg", dir);
    put(path, all);
    wsprintfW(line, L"regedit.exe %s\"%s\"", option, path);
    if (!CreateProcessW(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) return -1;
    for (int i = 0; i < 300 && WaitForSingleObject(pi.hProcess, 200); i++)
    {
        HWND box = window(pi.dwProcessId, BOX, NULL, 0);
        if (!box) continue;
        answer(box, boxes++ ? IDOK : IDYES);
        for (int j = 0; j < 50 && IsWindow(box); j++) Sleep(100);
    }
    if (WaitForSingleObject(pi.hProcess, 0)) boxes = -1;
    finish(&pi);
    return boxes;
}

static void import(void)
{
#define HEAD "REGEDIT4\r\n\r\n[HKEY_CURRENT_USER\\Software\\EditSave\\in]\r\n"
    static const struct { const char *what, *text; } cuts[] = {
        {"a name that isn't finished", HEAD "\"na"},
        {"a text that isn't finished", HEAD "\"name\"=\"tex"},
        {"a name without a value", HEAD "\"name\""},
        {"a name with an empty value", HEAD "\"name\"="},
        {"a type that isn't finished", HEAD "\"name\"=dw"},
        {"a number that isn't there", HEAD "\"name\"=dword:"},
        {"a key that isn't finished", HEAD "[HKEY_CURRENT_USER\\Softw"},
        {"bytes that should go on", HEAD "\"name\"=hex:01,02,\\\r\n"},
    };
    WCHAR good[512], other[512];
    PROCESS_INFORMATION pi;
    HWND main = start(L"regedit.exe", NULL, L"REGEDIT_FRAME", &pi);
    if (!main)
    {
        check(FALSE, L"import", "the window");
        return;
    }
    import_menu(main, pi.dwProcessId,
                HEAD "\"nul\"=\"a\\0b\"\r\n\"after\"=\"here\"\r\n\"none\"=hex(1):\r\n\"one\"=hex(1):41\r\n"
                     "\"two\"=hex(2):41,42,00\r\n\"last\"=\"end\"", good);
    registry_text(L"after", L"here", 10, "a value after a text with \\0");
    registry_text(L"none", L"", 0, "string data of no bytes stays empty");
    registry_text(L"one", L"A", 4, "string data gets its terminator");
    registry_text(L"two", L"AB", 6, "string data with a terminator stays as it is");
    registry_text(L"last", L"end", 8, "the last line needs no line end");
    for (int i = 0; i < (int)ARRAYSIZE(cuts); i++)
    {
        import_menu(main, pi.dwProcessId, cuts[i].text, other);
        check(good[0] && other[0] && lstrcmpW(good, other), L"import reports", cuts[i].what);
    }
    finish(&pi);
    /* From the command line: the question, and another box only if something is wrong. */
    check(import_line(HEAD "\"line\"=\"all\"\r\n", L"") == 1, L"regedit file", "a complete file brings no message");
    registry_text(L"line", L"all", 8, "a file on the command line");
    check(import_line(HEAD "\"name\"=\"tex", L"") == 2, L"regedit file", "a file that is cut off is reported");
    check(import_line(HEAD "\"name\"=\"tex", L"/s ") == 0, L"regedit file", "/s is silent");
}

/* ---- the rich edit control reads UTF-8 ---- */

static struct { const char *data; DWORD left, block; } source;
static DWORD CALLBACK give(DWORD_PTR cookie, BYTE *to, LONG room, LONG *got)
{
    DWORD n = min(min((DWORD)room, source.left), source.block);
    (void)cookie;
    memcpy(to, source.data, n);
    source.data += n;
    source.left -= n;
    *got = n;
    return 0;
}

static struct { char *to; DWORD size, room; } target;
static DWORD CALLBACK take(DWORD_PTR cookie, BYTE *from, LONG size, LONG *done)
{
    (void)cookie;
    *done = min((DWORD)size, target.room - target.size);
    memcpy(target.to + target.size, from, *done);
    target.size += *done;
    return 0;
}

/* One long word of characters with two units each: the lines of a narrow window end inside some of them. */
static void wrapped(void)
{
    static WCHAR text[3001];
    static char want[12000], got[12000];
    HWND edit = CreateWindowW(L"RichEdit20W", NULL, WS_POPUP | WS_VISIBLE | ES_MULTILINE, 0, 0, 97, 300, NULL, NULL, NULL, NULL);
    check(edit != NULL, L"rich edit", "the narrow control");
    if (!edit) return;
    int n = 0;
    text[n++] = 'a';
    while (n < 2999) { text[n++] = 0xD834; text[n++] = 0xDD1E; }
    text[n] = 0;
    int size = WideCharToMultiByte(CP_UTF8, 0, text, n, want, sizeof(want), NULL, NULL);
    SendMessageW(edit, WM_SETTEXT, 0, (LPARAM)text);
    UpdateWindow(edit);
    int lines = SendMessageW(edit, EM_GETLINECOUNT, 0, 0);
    target.to = got;
    target.size = 0;
    target.room = sizeof(got);
    EDITSTREAM es = {0, 0, take};
    SendMessageW(edit, EM_STREAMOUT, SF_TEXT | SF_USECODEPAGE | (CP_UTF8 << 16), (LPARAM)&es);
    char what[90];
    sprintf(what, "UTF-8 written from %d lines: %lu of %d bytes", lines, target.size, size);
    check(lines > 10 && target.size >= (DWORD)size && !memcmp(want, got, size), L"rich edit", what);
    DestroyWindow(edit);
}

static void utf8(void)
{
    static const DWORD blocks[] = {1 << 20, 1000, 7, 3};
    static WCHAR text[24001], back[30001];
    static char bytes[100000];
    LoadLibraryW(L"riched20.dll");
    HWND edit = CreateWindowW(L"RichEdit20W", NULL, WS_POPUP | ES_MULTILINE, 0, 0, 500, 300, NULL, NULL, NULL, NULL);
    check(edit != NULL, L"rich edit", "the control");
    if (!edit) return;
    SendMessageW(edit, EM_EXLIMITTEXT, 0, 1 << 20);
    for (int shift = 0; shift < 4; shift++)
        for (int b = 0; b < (int)ARRAYSIZE(blocks); b++)
        {
            /* Lines of 60 with characters of 1, 2, 3 and 4 bytes. */
            static const WCHAR some[] = {0x00E9, 0x20AC, 0xD834, 0xDD1E, 'x', 0x0416, 0x65E5};
            int n = 0;
            char what[80];
            while (n < shift) text[n++] = 'a';
            for (int i = 0; n < 12000; i++)
                if (i % 9 == 8) { text[n++] = '\r'; text[n++] = '\n'; }
                else for (int j = 0; j < 7; j++) text[n++] = some[j];
            text[n] = 0;
            memcpy(bytes, "\xEF\xBB\xBF", 3);
            source.left = 2 + WideCharToMultiByte(CP_UTF8, 0, text, -1, bytes + 3, sizeof(bytes) - 3, NULL, NULL);
            source.data = bytes;
            source.block = blocks[b];
            EDITSTREAM es = {0, 0, give};
            SendMessageW(edit, EM_STREAMIN, SF_TEXT, (LPARAM)&es);
            GETTEXTEX ask = {sizeof(back), GT_USECRLF, 1200, NULL, NULL};
            int got = SendMessageW(edit, EM_GETTEXTEX, (WPARAM)&ask, (LPARAM)back), at = 0;
            while (at < n && at < got && back[at] == text[at]) at++;
            sprintf(what, "UTF-8 in blocks of %lu, shifted by %d: %d of %d characters, equal up to %d",
                    blocks[b], shift, got, n, at);
            check(got == n && at == n, L"rich edit", what);
        }
    /* A character of four bytes whose last one starts the second block, and nothing but letters after it. */
    for (int ends = 1; ends < 4; ends++)
    {
        static const char sign[] = "\xF0\x9D\x84\x9E";
        char what[80];
        memset(bytes, 'a', 14000);
        memcpy(bytes, "\xEF\xBB\xBF", 3);
        memcpy(bytes + 4096 - ends, sign, 4);
        source.data = bytes;
        source.left = 14000;
        source.block = 1 << 20;
        EDITSTREAM es = {0, 0, give};
        SendMessageW(edit, EM_STREAMIN, SF_TEXT, (LPARAM)&es);
        GETTEXTLENGTHEX ask = {GTL_NUMCHARS | GTL_PRECISE, 1200};
        int length = SendMessageW(edit, EM_GETTEXTLENGTHEX, (WPARAM)&ask, 0);
        sprintf(what, "a full block after %d bytes of a character: %d of 13995", ends, length);
        check(length == 13995, L"rich edit", what);
    }
    /* Not UTF-8 at all: only the program must go on. */
    memset(bytes, 0x80, sizeof(bytes));
    memcpy(bytes, "\xEF\xBB\xBF", 3);
    source.data = bytes;
    source.left = 20000;
    source.block = 1 << 20;
    EDITSTREAM es = {0, 0, give};
    SendMessageW(edit, EM_STREAMIN, SF_TEXT, (LPARAM)&es);
    check(!es.dwError && !source.left, L"rich edit", "other bytes after the mark are read to the end");
    DestroyWindow(edit);
}

/* On the live CD this starts beside the setup, which registers the classes the file dialogs need. */
static void wait_for_setup(void)
{
    for (int i = 0; i < 1200; i++, Sleep(500))
    {
        DWORD done = 0, size = sizeof(done);
        if (!RegGetValueW(HKEY_LOCAL_MACHINE, L"SYSTEM\\Setup", L"VibeosRegistrationDone", RRF_RT_REG_DWORD, NULL, &done, &size) && done) return;
    }
    SAY("the setup never finished\n");
}

/* %TEMP% is read-only on amd64's live CD; its scratch disk has an empty \TEMP. */
static void work_folder(const WCHAR *name)
{
    static const WCHAR *const scratch[] = {L"C:\\TEMP\\", L"D:\\TEMP\\", L"E:\\TEMP\\"};
    GetTempPathW(MAX_PATH - 50, dir);
    for (int i = 2; i >= 0; i--)
        if (GetFileAttributesW(scratch[i]) != INVALID_FILE_ATTRIBUTES) lstrcpyW(dir, scratch[i]);
    lstrcatW(dir, name);
    CreateDirectoryW(dir, NULL);
}

static BOOL ours(const WCHAR *name)
{
    static const WCHAR *const names[] = {L"Notepad0.txt", L"WORDPADTOP1.txt", L"WORDPADTOP2.rtf", L"recent1.txt",
                                         L"recent2.txt", L"line.reg", L"import.reg", L"menu.reg", L"menu.txt"};
    for (int i = 0; i < (int)ARRAYSIZE(names); i++)
        if (!lstrcmpiW(name, names[i])) return TRUE;
    return name[0] == '.';
}

int main(void)
{
    WIN32_FIND_DATAW found;
    WCHAR pattern[MAX_PATH];
    int others = 0;

    utf8();
    wrapped();
    wait_for_setup();
    work_folder(L"editsave");
    make_key();
    for (int k = 0; k < (int)ARRAYSIZE(editors); k++) editor(k);
    recent();
    command_line();
    menu();
    import();
    wsprintfW(pattern, L"%s\\*", dir);
    HANDLE f = FindFirstFileW(pattern, &found);
    if (f != INVALID_HANDLE_VALUE)
    {
        do
            if (!ours(found.cFileName))
            {
                SAY("     left over: %ls\n", found.cFileName);
                others++;
            }
        while (FindNextFileW(f, &found));
        FindClose(f);
    }
    check(!others, L"all", "no temporary file is left");
    RegDeleteTreeW(HKEY_CURRENT_USER, KEY);
    SAY("done VERDICT=%s (%d failed, %d full disks skipped)\n", failed ? "FAIL" : "PASS", failed, skipped);
    return failed != 0;
}
