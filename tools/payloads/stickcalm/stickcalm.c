/*
 * stickcalm -- two removable media in normal use.
 *
 * Nothing may be refused, and no medium may count as changed, during long writes to both, after a quiet minute, and
 * around a request for sleep. Then the first drive reports a change, but the same medium is in it: no write may be
 * refused or lost, and the open file stays good. The same with the drive empty for a while, when writes may be refused, but
 * not afterwards. At last the first one is changed while the second is written to, which must go on as before.
 * The drive's own count of changes (IOCTL_STORAGE_CHECK_VERIFY) tells; the last steps show that it does count.
 * The host changes the medium and keeps the images (usbunplug/unplug.py --save); check.py looks at them.
 */
#include <windows.h>
#include <winioctl.h>
#include <powrprof.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
LONG NTAPI NtSetSystemPowerState(POWER_ACTION Action, SYSTEM_POWER_STATE State, ULONG Flags);
#define SAY(...) DbgPrint("[UNPLUG] " __VA_ARGS__)
#define BIG (4 << 20)    /* the start of BIG.BIN, past the cache */
#define CACHED (3 << 20) /* CACHED.BIN, through the cache in pieces */
#define PIECE 65536

struct stick
{
    const WCHAR *label;
    char letter;
    WCHAR drive;
    DWORD changes;
    HANDLE kept; /* open from the start to the end */
    BYTE *data, *back;
    LONG rounds, refused, wrong;
};
static struct stick sticks[2] = { { L"MIXA", 'p' }, { L"MIXB", 'q' } };
static volatile LONG stop;
static int failures;

static const WCHAR *path(struct stick *s, const WCHAR *name, WCHAR *out)
{
    lstrcpyW(out, L"A:\\");
    out[0] = s->drive;
    return lstrcatW(out, name);
}

static BOOL find(struct stick *s)
{
    WCHAR root[] = L"A:\\", text[64];
    DWORD start = GetTickCount();
    while (GetTickCount() - start < 90000)
    {
        for (root[0] = 'A'; root[0] <= 'Z'; root[0]++)
        {
            UINT type = GetDriveTypeW(root);
            if ((type == DRIVE_REMOVABLE || type == DRIVE_FIXED) &&
                GetVolumeInformationW(root, text, 64, NULL, NULL, NULL, NULL, 0) && !lstrcmpiW(text, s->label))
            {
                s->drive = root[0];
                return TRUE;
            }
        }
        Sleep(200);
    }
    return FALSE;
}

static DWORD changes(struct stick *s)
{
    WCHAR name[] = L"\\\\.\\A:";
    DWORD count = ~0u, got = 0;
    HANDLE h;
    name[4] = s->drive;
    h = CreateFileW(name, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE || !DeviceIoControl(h, IOCTL_STORAGE_CHECK_VERIFY, NULL, 0, &count, sizeof(count), &got, NULL))
        SAY("%ls: no count of changes, error %lu\n", s->label, GetLastError());
    if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
    return got == sizeof(count) ? count : ~0u;
}

static void refused(struct stick *s, const char *what)
{
    if (InterlockedIncrement(&s->refused) <= 5) SAY("%ls: %s, error %lu\n", s->label, what, GetLastError());
}

/* One file written and read back, past the cache both times or only for the reading. */
static void once(struct stick *s, const WCHAR *name, DWORD size, BOOL cached)
{
    WCHAR full[64];
    DWORD at, done, step = cached ? PIECE : size;
    HANDLE h = CreateFileW(path(s, name, full), GENERIC_READ | GENERIC_WRITE, 7, NULL, OPEN_ALWAYS,
                           cached ? 0 : FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH, NULL);
    if (h == INVALID_HANDLE_VALUE) { refused(s, "not opened"); return; }
    for (at = 0; at < size; at += step)
        if (!WriteFile(h, s->data, step, &done, NULL) || done != step) { refused(s, cached ? "cached write" : "write"); break; }
    if (cached && !FlushFileBuffers(h)) refused(s, "flush");
    CloseHandle(h);
    h = CreateFileW(full, GENERIC_READ, 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    if (h == INVALID_HANDLE_VALUE) { refused(s, "not opened for reading"); return; }
    ZeroMemory(s->back, size);
    if (!ReadFile(h, s->back, size, &done, NULL) || done != size) refused(s, "read");
    else for (at = 0; at < size; at++) if (s->back[at] != (BYTE)s->letter) { InterlockedIncrement(&s->wrong); break; }
    CloseHandle(h);
}

static DWORD WINAPI use(void *context)
{
    struct stick *s = context;
    while (!stop)
    {
        once(s, L"BIG.BIN", BIG, FALSE);
        once(s, L"CACHED.BIN", CACHED, TRUE);
        InterlockedIncrement(&s->rounds);
        Sleep(50);
    }
    return 0;
}

enum { SAME, REPORTED, EMPTY, ANOTHER }; /* what has happened to the medium */

static void check(struct stick *s, const char *when, int what)
{
    DWORD now = changes(s), done = 0;
    LARGE_INTEGER zero = { { 0 } };
    BOOL kept = SetFilePointerEx(s->kept, zero, NULL, FILE_BEGIN) && ReadFile(s->kept, s->back, 4096, &done, NULL) && done == 4096;
    BOOL good = now != ~0u && (now != s->changes) == (what != SAME) && kept == (what != ANOTHER) &&
                (!s->refused || what == EMPTY) && !s->wrong;
    SAY("%s %s, %ls: %ld rounds, %ld refused, %ld wrong, changes %lu, was %lu, the open file %s\n", good ? "ok  " : "FAIL", when,
        s->label, s->rounds, s->refused, s->wrong, now, s->changes, kept ? "works" : "doesn't");
    failures += !good;
    s->changes = now;
    s->rounds = s->refused = s->wrong = 0;
}

static void writing(struct stick *first, int count, DWORD before, void (*meanwhile)(void), DWORD after)
{
    HANDLE threads[2];
    int i;
    stop = 0;
    for (i = 0; i < count; i++) threads[i] = CreateThread(NULL, 0, use, first + i, 0, NULL);
    Sleep(before);
    if (meanwhile) meanwhile();
    Sleep(after);
    stop = 1;
    if (WaitForMultipleObjects(count, threads, TRUE, 120000) != WAIT_OBJECT_0) { SAY("FAIL the writers hang\n"); failures++; }
}

static void ask_for_sleep(void)
{
    TOKEN_PRIVILEGES tp = { 1 };
    HANDLE token;
    if (OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &token))
    {
        LookupPrivilegeValueW(NULL, L"SeShutdownPrivilege", &tp.Privileges[0].Luid);
        tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
        AdjustTokenPrivileges(token, FALSE, &tp, 0, NULL, NULL);
        CloseHandle(token);
    }
    SAY("sleep: status %08lx\n", NtSetSystemPowerState(PowerActionSleep, PowerSystemSleeping3, 0));
}

static void change_the_first(void)
{
    SAY("cycle 1 disc dev=stick drive=mixc\n");
}

static void same_medium(void)
{
    SAY("cycle 3 disc dev=stick drive=mixa\n");
}

static void same_medium_after_a_while(void)
{
    SAY("cycle 5 disc dev=stick drive=mixa pause=4\n");
}

int main(void)
{
    WCHAR full[64];
    DWORD done;
    int i;

    SetErrorMode(SEM_FAILCRITICALERRORS);
    for (i = 0; i < 2; i++)
    {
        struct stick *s = &sticks[i];
        if (!find(s)) { SAY("%ls isn't there\n", s->label); SAY("done VERDICT=FAIL\n"); return 1; }
        s->data = VirtualAlloc(NULL, BIG, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        s->back = VirtualAlloc(NULL, BIG, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        FillMemory(s->data, BIG, s->letter);
        s->changes = changes(s);
        /* Past the cache, so that a read has to ask the stick. */
        s->kept = CreateFileW(path(s, L"OWNER.TXT", full), GENERIC_READ, 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
        SAY("%ls: drive %c, changes %lu\n", s->label, s->drive, s->changes);
    }
    writing(sticks, 2, 90000, NULL, 0);
    for (i = 0; i < 2; i++) check(&sticks[i], "long writes to both", SAME);
    Sleep(60000);
    writing(sticks, 2, 5000, NULL, 0);
    for (i = 0; i < 2; i++) check(&sticks[i], "after a quiet minute", SAME);
    writing(sticks, 2, 5000, ask_for_sleep, 10000);
    for (i = 0; i < 2; i++) check(&sticks[i], "a request for sleep", SAME);
    writing(sticks, 2, 5000, same_medium, 15000);
    check(&sticks[0], "a change reported, the same medium", REPORTED);
    check(&sticks[1], "the other one meanwhile", SAME);
    writing(sticks, 2, 5000, same_medium_after_a_while, 20000);
    check(&sticks[0], "the drive empty, the same medium", EMPTY);
    check(&sticks[1], "the other one meanwhile", SAME);
    writing(sticks, 2, 5000, NULL, 0);
    for (i = 0; i < 2; i++) check(&sticks[i], "after that", SAME);
    /* The lazy writer has been round by then. */
    Sleep(10000);
    SAY("cycle 11 copy drive=mixa as=calm-a\n");
    Sleep(3000);
    writing(&sticks[1], 1, 5000, change_the_first, 15000);
    check(&sticks[0], "the first one changed", ANOTHER);
    check(&sticks[1], "the other one meanwhile", SAME);
    CloseHandle(sticks[0].kept);
    sticks[0].kept = CreateFileW(path(&sticks[0], L"OWNER.TXT", full), GENERIC_READ, 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    sticks[0].back[0] = '-';
    ReadFile(sticks[0].kept, sticks[0].back, 4096, &done, NULL);
    SAY("%s the new medium's file is of %c\n", sticks[0].back[0] == 'C' ? "ok  " : "FAIL", sticks[0].back[0]);
    failures += sticks[0].back[0] != 'C';
    Sleep(10000);
    SAY("cycle 12 copy drive=mixb as=calm-b\n");
    SAY("cycle 13 copy drive=mixc as=calm-c\n");
    Sleep(3000);
    SAY("done VERDICT=%s\n", failures ? "FAIL" : "PASS");
    return failures;
}
