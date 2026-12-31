/*
 * stickmix -- does anything of a removable medium end up on the one that takes its place?
 *
 * MIXA and MIXB are of the same size and layout: one FAT16 partition with a folder and some files, each
 * medium with its own contents. A file on MIXA is changed and not flushed, another one stays open, and the
 * host (usbunplug/unplug.py --save) changes the medium at a "[UNPLUG] cycle N disc" line. Then one small file is
 * written to the drive. The host keeps MIXB's image after each round ("save"), and check.py compares it with what
 * it should be.
 */
#include <windows.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[UNPLUG] " __VA_ARGS__)

static WCHAR drive;
static BYTE buf[65536];

static const WCHAR *on(const WCHAR *name)
{
    static WCHAR path[4][64];
    static int next;
    WCHAR *p = path[next++ & 3];
    lstrcpyW(p, L"A:\\");
    p[0] = drive;
    return lstrcatW(p, name);
}

static WCHAR find(const WCHAR *label)
{
    WCHAR root[] = L"A:\\", text[64];
    for (; root[0] <= 'Z'; root[0]++)
    {
        UINT type = GetDriveTypeW(root);
        if ((type == DRIVE_REMOVABLE || type == DRIVE_FIXED) &&
            GetVolumeInformationW(root, text, 64, NULL, NULL, NULL, NULL, 0) && !lstrcmpiW(text, label))
            return root[0];
    }
    return 0;
}

static BOOL wait_for(const WCHAR *label, DWORD limit)
{
    DWORD start = GetTickCount();
    WCHAR found;
    while (!(found = find(label)) && GetTickCount() - start < limit) Sleep(200);
    SAY("%ls: drive %c after %lu ms\n", label, found ? found : '-', GetTickCount() - start);
    if (found) drive = found;
    return found != 0;
}

static void put(HANDLE h, char c, DWORD size, const char *what)
{
    DWORD done = 0;
    BOOL ok;
    FillMemory(buf, sizeof(buf), c);
    SetLastError(0);
    ok = WriteFile(h, buf, size, &done, NULL);
    SAY("%s: %s, %lu bytes, error %lu\n", what, ok ? "written" : "refused", done, GetLastError());
}

static HANDLE create(const WCHAR *name, DWORD how)
{
    HANDLE h = CreateFileW(on(name), GENERIC_READ | GENERIC_WRITE, 7, NULL, how, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) SAY("%ls: not opened, error %lu\n", name, GetLastError());
    return h;
}

static void whose(const char *when)
{
    WCHAR text[64] = L"?";
    DWORD serial = 0, got = 0;
    HANDLE h;
    BOOL ok = GetVolumeInformationW(on(L""), text, 64, &serial, NULL, NULL, NULL, 0);
    SAY("%s: label %ls, serial %08lx, error %lu\n", when, ok ? text : L"-", serial, ok ? 0 : GetLastError());
    h = CreateFileW(on(L"OWNER.TXT"), GENERIC_READ, 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    buf[0] = '-';
    if (h != INVALID_HANDLE_VALUE) { ReadFile(h, buf, 4096, &got, NULL); CloseHandle(h); }
    SAY("%s: OWNER.TXT is of %c\n", when, buf[0]);
}

int main(void)
{
    int round, pause;

    SetErrorMode(SEM_FAILCRITICALERRORS);
    for (round = 0; round < 2; round++)
    {
        HANDLE change, kept, h;
        pause = round ? 4 : 0;
        if (!wait_for(L"MIXA", 90000)) break;
        whose("before");
        kept = create(L"KEPT.TXT", OPEN_EXISTING);
        put(kept, 'k', 4096, "KEPT.TXT");
        change = create(L"CHANGE.TXT", CREATE_ALWAYS);
        put(change, 'c', 60000, "CHANGE.TXT");
        CloseHandle(change);
        change = create(L"DIR\\MORE.TXT", CREATE_ALWAYS);
        put(change, 'm', 30000, "MORE.TXT");
        CloseHandle(change);
        if (pause) SAY("cycle %d disc dev=stick drive=mixb pause=%d\n", 2 * round + 1, pause);
        else SAY("cycle %d disc dev=stick drive=mixb\n", 2 * round + 1);
        /* The host looks every half second. */
        Sleep(3000 + 1000 * pause);
        whose("after the change");
        h = create(L"SMALL.TXT", CREATE_ALWAYS);
        if (h != INVALID_HANDLE_VALUE) { put(h, 's', 100, "SMALL.TXT"); CloseHandle(h); }
        if (kept != INVALID_HANDLE_VALUE)
        {
            put(kept, 'K', 4096, "KEPT.TXT, still open from MIXA");
            CloseHandle(kept);
        }
        /* The lazy writer has been round by then. */
        Sleep(15000);
        whose("15 seconds later");
        SAY("cycle %d save drive=mixb as=round%d\n", round + 1, round);
        SAY("cycle %d disc dev=stick drive=mixa pause=6\n", 2 * round + 2);
        Sleep(12000);
    }
    SAY("done VERDICT=%s\n", round == 2 ? "PASS" : "FAIL");
    return 0;
}
