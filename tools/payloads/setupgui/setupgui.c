/* The GUI setup (reactos.exe) on a disk that already has an NTFS and a FAT partition, in that order, with files:
 * ENTER alone must not format the first, and the second is kept. Nothing is written before the summary page.
 * It stops there. The caller attaches the disk (tools/payloads/setupgui/disk.sh). */
#include <windows.h>
#include <commctrl.h>
#include <prsht.h>
#include <stdio.h>

/* base/setup/reactos/resource.h */
#define IDC_PARTITION 2041
#define IDC_PARTFORMAT 2044
#define IDC_FSTYPE 2096
#define IDC_DESTDRIVE 2054
#define WIZARD_NEXT 0x3024 /* comctl32's own number of the Next button */

static int failures;
static DWORD setup;

static void say(const char *format, ...)
{
    static HANDLE port;
    char line[600] = "[SETUPGUI] ";
    DWORD done;
    va_list args;
    va_start(args, format);
    vsnprintf(line + 11, sizeof line - 13, format, args);
    va_end(args);
    strcat(line, "\n");
    if (!port) port = CreateFileA("\\\\.\\COM1", GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (port != INVALID_HANDLE_VALUE) WriteFile(port, line, strlen(line), &done, NULL);
    OutputDebugStringA(line);
}

static int check(int good, const char *what)
{
    say("%s: %s", good ? "ok" : "WRONG", what);
    failures += !good;
    return good;
}

/* Setup's visible window that has a control with this number (or, for 0, a text with these words). */
static struct { int id; const char *words; HWND window; } wanted;

static BOOL CALLBACK has_words(HWND child, LPARAM found)
{
    char text[400];
    GetWindowTextA(child, text, sizeof text);
    if (!strstr(text, wanted.words)) return TRUE;
    *(BOOL *)found = TRUE;
    return FALSE;
}

static BOOL CALLBACK has_control(HWND child, LPARAM found)
{
    if (GetDlgCtrlID(child) != wanted.id || !IsWindowVisible(child)) return TRUE;
    *(BOOL *)found = TRUE;
    return FALSE;
}

static BOOL CALLBACK each_window(HWND window, LPARAM unused)
{
    DWORD process;
    BOOL found = FALSE;
    (void)unused;
    GetWindowThreadProcessId(window, &process);
    if (process != setup || !IsWindowVisible(window)) return TRUE;
    EnumChildWindows(window, wanted.id ? has_control : has_words, (LPARAM)&found);
    if (found) wanted.window = window;
    return !found;
}

/* What setup shows instead of the window that was looked for */
static BOOL CALLBACK tell_child(HWND child, LPARAM unused)
{
    char text[200];
    (void)unused;
    GetWindowTextA(child, text, sizeof text);
    if (text[0]) say("    %d: %s", GetDlgCtrlID(child), text);
    return TRUE;
}

static BOOL CALLBACK tell_window(HWND window, LPARAM unused)
{
    char kind[80], text[200];
    DWORD process;
    (void)unused;
    GetWindowThreadProcessId(window, &process);
    if (process != setup) return TRUE;
    GetClassNameA(window, kind, sizeof kind);
    GetWindowTextA(window, text, sizeof text);
    say("  window %s, %s: %s", kind, IsWindowVisible(window) ? "visible" : "hidden", text);
    EnumChildWindows(window, tell_child, 0);
    return TRUE;
}

static HWND find(int id, const char *words, int seconds)
{
    int i;
    wanted.id = id;
    wanted.words = words;
    for (i = 0; i <= seconds * 5; i++) {
        wanted.window = NULL;
        EnumWindows(each_window, 0);
        if (wanted.window) break;
        Sleep(200);
    }
    return wanted.window;
}

static HWND child;
static BOOL CALLBACK pick(HWND window, LPARAM id)
{
    if (GetDlgCtrlID(window) != id || !IsWindowVisible(window)) return TRUE;
    child = window;
    return FALSE;
}
static HWND control(HWND parent, int id)
{
    child = NULL;
    EnumChildWindows(parent, pick, id);
    return child;
}

/* ENTER, for the control of this window that has the focus. */
static void enter(HWND window)
{
    GUITHREADINFO info = {sizeof info};
    GetGUIThreadInfo(GetWindowThreadProcessId(window, NULL), &info);
    say("ENTER, the focus is on control %d", info.hwndFocus ? GetDlgCtrlID(info.hwndFocus) : -1);
    PostMessageA(info.hwndFocus ? info.hwndFocus : window, WM_KEYDOWN, VK_RETURN, 0x001c0001);
    PostMessageA(info.hwndFocus ? info.hwndFocus : window, WM_KEYUP, VK_RETURN, 0xc01c0001);
    Sleep(1500);
}

/* Down in the list to the next partition: an entry with a Format button. */
static int next_partition(HWND wizard, HWND tree)
{
    int i;
    for (i = 0; i < 12; i++) {
        HWND format;
        PostMessageA(tree, WM_KEYDOWN, VK_DOWN, 0x01500001);
        PostMessageA(tree, WM_KEYUP, VK_DOWN, 0xc1500001);
        Sleep(700);
        format = control(wizard, IDC_PARTFORMAT);
        if (format && IsWindowEnabled(format)) return 1;
    }
    return 0;
}

/* The table and the first 32 MB of both partitions. */
static DWORD sum(void)
{
    static const LONGLONG start[] = {0, 1LL << 20, 1025LL << 20};
    static BYTE block[65536];
    HANDLE disk = CreateFileA("\\\\.\\PhysicalDrive0", GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    DWORD total = 1, done, i, part, at;
    for (part = 0; part < 3; part++) {
        LARGE_INTEGER place;
        place.QuadPart = start[part];
        if (!SetFilePointerEx(disk, place, NULL, FILE_BEGIN)) return 0;
        for (at = 0; at < (part ? 512 : 1); at++) {
            if (!ReadFile(disk, block, sizeof block, &done, NULL) || done != sizeof block) return 0;
            for (i = 0; i < done; i++) total = total * 16777619 ^ block[i];
        }
    }
    CloseHandle(disk);
    return total;
}

/* Next, and OK to the note that the firmware doesn't name this disk: with UEFI it names none. */
static void next(HWND wizard)
{
    HWND note;
    PostMessageA(wizard, PSM_PRESSBUTTON, PSBTN_NEXT, 0);
    note = find(0, "so may not be bootable", 5);
    if (!note) return;
    say("the note about the firmware is there");
    PostMessageA(note, WM_COMMAND, IDOK, 0);
    Sleep(1000);
}

int main(void)
{
    char folder[MAX_PATH], path[MAX_PATH + 40];
    STARTUPINFOA start = {sizeof start};
    PROCESS_INFORMATION process;
    HWND wizard, tree = NULL, button, dialog, warning;
    DWORD before = sum();
    int i;
    check(before != 0, "the disk can be read");
    GetWindowsDirectoryA(folder, sizeof folder);
    snprintf(path, sizeof path, "%.3sSetupGui\\reactos.exe", folder);
    if (!check(CreateProcessA(path, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &start, &process), "setup starts")) goto end;
    setup = process.dwProcessId;
    wizard = find(WIZARD_NEXT, NULL, 120);
    if (!check(wizard != NULL, "its window comes")) goto end;
    for (i = 0; i < 8 && !(tree = control(wizard, IDC_PARTITION)); i++) {
        PostMessageA(wizard, PSM_PRESSBUTTON, PSBTN_NEXT, 0);
        Sleep(3000);
    }
    if (!check(tree != NULL, "the page with the partitions comes")) goto end;

    /* Setup itself selects the first partition, the one with NTFS. */
    Sleep(1000);
    button = control(wizard, IDC_PARTFORMAT);
    if (!check(button && IsWindowEnabled(button), "a partition is selected from the start")) goto end;
    next(wizard);
    dialog = find(IDC_FSTYPE, NULL, 20);
    if (!check(dialog != NULL, "NTFS: setup asks how to format it")) goto end;
    enter(dialog);
    warning = find(0, "All data on this partition will be lost", 20);
    if (check(warning != NULL, "ENTER brings the warning")) {
        check(LOWORD(SendMessageA(warning, DM_GETDEFID, 0, 0)) == IDCANCEL, "Cancel is its default");
        enter(warning);
        check(!find(0, "All data on this partition will be lost", 0), "ENTER closes the warning");
    }
    check(IsWindow(dialog) && IsWindowVisible(dialog), "the format dialog is still there");
    PostMessageA(dialog, WM_COMMAND, IDCANCEL, 0);
    Sleep(1500);
    check(control(wizard, IDC_PARTITION) != NULL, "Cancel leads back to the partitions");

    if (!check(next_partition(wizard, tree), "the second partition is selected")) goto end;
    next(wizard);
    Sleep(4000);
    check(!find(IDC_FSTYPE, NULL, 0), "FAT: no format dialog, the partition is kept");
    check(!control(wizard, IDC_PARTITION), "the next page comes");
end:
    if (setup && (button = control(wizard, IDC_DESTDRIVE))) {
        SendMessageA(button, WM_GETTEXT, sizeof path, (LPARAM)path);
        say("setup would install on: %s", path);
        /* The second partition is the one with FAT. */
        check(strstr(path, "artition 2") != NULL, "that is the partition with FAT");
    }
    if (setup) {
        DWORD code = 0;
        GetExitCodeProcess(process.hProcess, &code);
        say("  setup's exit code: %#lx", code); /* 0x103: still running */
        if (failures) EnumWindows(tell_window, 0);
        TerminateProcess(process.hProcess, 0);
        WaitForSingleObject(process.hProcess, 10000);
    }
    check(sum() == before, "the disk is as before");
    say("done VERDICT=%s (%d wrong)", failures ? "FAIL" : "PASS", failures);
    return failures;
}
