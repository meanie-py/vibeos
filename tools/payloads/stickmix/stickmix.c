/*
 * stickmix -- does anything of a removable medium end up on the one that takes its place?
 *
 * MIXA and MIXB are of the same size and layout: one FAT16 partition with a folder and some files, each
 * medium with its own contents; MIXC is MIXB with MIXA's label and serial number. Files on MIXA are changed and not
 * flushed, one stays open, and the host (usbunplug/unplug.py --save) changes the medium at a "[UNPLUG] cycle N disc"
 * line. Then one small file is written to the drive. The host keeps the image of what came in after each round
 * ("save"), and check.py compares it with what it should be.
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

static const struct
{
    const char *what;
    BOOL dirty;       /* change files first, without flushing, and keep one open */
    int pause;        /* seconds without a medium; -1: a moment */
    const char *next; /* the medium that comes in */
    BOOL writing;     /* one write of 4 MiB after the other meanwhile, past the cache */
} rounds[] = {
    { "nothing changed", FALSE, 0, "mixb" },
    { "unflushed changes", TRUE, 0, "mixb" },
    { "unflushed changes, the drive empty for a while", TRUE, 4, "mixb" },
    { "unflushed changes, the same medium comes back", TRUE, 4, "mixa" },
    { "large writes under way", FALSE, 0, "mixb", TRUE },
    /* Its label and serial number are MIXA's, its files aren't. */
    { "unflushed changes, a clone", TRUE, 0, "mixc" },
    /* Without a pause QEMU puts the rest of a command that it has begun on the new medium. A real one can't be
     * changed within a command: it goes, the command fails, and another one comes. */
    { "large writes under way, the drive empty for a moment", FALSE, -1, "mixb", TRUE },
};
#define ROUNDS (sizeof(rounds) / sizeof(rounds[0]))

/* Over BIG.BIN's own clusters, until one is refused. */
static DWORD WINAPI write_on(void *unused)
{
    BYTE *big = VirtualAlloc(NULL, 4 << 20, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    HANDLE h = CreateFileW(on(L"BIG.BIN"), GENERIC_READ | GENERIC_WRITE, 7, NULL, OPEN_EXISTING,
                           FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH, NULL);
    DWORD done = 0, writes = 0, start = GetTickCount();
    FillMemory(big, 4 << 20, 'b');
    while (GetTickCount() - start < 20000 && !SetFilePointer(h, 0, NULL, FILE_BEGIN) && WriteFile(h, big, 4 << 20, &done, NULL))
        writes++;
    SAY("BIG.BIN: %lu writes went well, the next one: %lu bytes, error %lu\n", writes, done, GetLastError());
    CloseHandle(h);
    return 0;
}

static void medium(int cycle, const char *name, int pause)
{
    if (pause < 0) SAY("cycle %d disc dev=stick drive=%s pause=0.2\n", cycle, name);
    else if (pause) SAY("cycle %d disc dev=stick drive=%s pause=%d\n", cycle, name, pause);
    else SAY("cycle %d disc dev=stick drive=%s\n", cycle, name);
}

/* The drive reports a change, but the same medium is in it: what the cache holds still has to get there, by
 * itself and at the latest with the flush. The host copies the medium at both points ("copy"). grows: the medium
 * never leaves the drive, which reports another capacity. */
static BOOL same_again(BOOL grows)
{
    const char *what = grows ? "another capacity" : "the same medium again";
    HANDLE h;
    DWORD done, error = 0;
    int i, refused = 0;

    if (!wait_for(L"MIXA", 90000)) return FALSE;
    h = create(L"LOAD.BIN", CREATE_ALWAYS);
    if (h == INVALID_HANDLE_VALUE) return FALSE;
    FillMemory(buf, sizeof(buf), 'L');
    for (i = 0; i < 96; i++)
    {
        if (i == 32 && !grows) medium(201, "mixa", 0);
        if (i == 32 && grows) SAY("cycle 213 grow dev=stick drive=mixa\n");
        if (!WriteFile(h, buf, sizeof(buf), &done, NULL)) { error = GetLastError(); refused++; }
        Sleep(50);
    }
    SAY("%s: %d of 96 writes refused, error %lu\n", what, refused, error);
    Sleep(20000);
    SAY("cycle %d copy drive=mixa as=%s-idle\n", grows ? 214 : 202, grows ? "grown" : "again");
    Sleep(5000);
    error = FlushFileBuffers(h) ? 0 : GetLastError();
    SAY("%s: flush, error %lu\n", what, error);
    refused += error != 0;
    error = CloseHandle(h) ? 0 : GetLastError();
    SAY("%s: closed, error %lu\n", what, error);
    Sleep(5000);
    SAY("cycle %d copy drive=mixa as=%s-flushed\n", grows ? 215 : 203, grows ? "grown" : "again");
    Sleep(5000);
    return !refused;
}

/* New files while the drive reports a change with the same medium in it: the first one is made before and gets its
 * first bytes after, the others come one after the other. All stay open until the end. */
static BOOL new_files(void)
{
    HANDLE h[40];
    WCHAR name[] = L"N00.BIN";
    DWORD done;
    int i, refused = 0;

    for (i = 0; i < 40; i++)
    {
        name[1] = '0' + i / 10;
        name[2] = '0' + i % 10;
        h[i] = create(name, CREATE_ALWAYS);
        if (!i) { medium(204, "mixa", 0); continue; }
        FillMemory(buf, 3000, '1');
        if (!WriteFile(h[i], buf, 3000, &done, NULL)) refused++;
        Sleep(50);
    }
    Sleep(3000);
    for (i = 0; i < 40; i++)
    {
        FillMemory(buf, 3000, '1');
        if (!i && !WriteFile(h[i], buf, 3000, &done, NULL)) refused++;
        FillMemory(buf, 3000, '2');
        if (!WriteFile(h[i], buf, 3000, &done, NULL)) refused++;
        if (!FlushFileBuffers(h[i])) refused++;
        CloseHandle(h[i]);
    }
    Sleep(5000);
    SAY("new files, the same medium again: %d refusals\n", refused);
    SAY("cycle 205 copy drive=mixa as=new\n");
    Sleep(5000);
    return !refused;
}

static volatile LONG stop;

/* Files become longer, are emptied, made and deleted all the time, so that there is always a part of the FAT on its
 * way to the medium. */
static DWORD WINAPI churn(void *refused)
{
    static const WCHAR *const names[] = { L"W0.BIN", L"W1.BIN", L"W2.BIN", L"W3.BIN" };
    HANDLE h[4], t;
    WCHAR name[] = L"T0.BIN";
    BYTE text[5000];
    DWORD done, size[4] = { 0 };
    int i, n, errors = 0;

    FillMemory(text, sizeof(text), 'w');
    for (i = 0; i < 4; i++) h[i] = create(names[i], CREATE_ALWAYS);
    for (n = 0; !stop; n++)
    {
        for (i = 0; i < 4; i++)
        {
            if (size[i] > 1000000)
            {
                SetFilePointer(h[i], 0, NULL, FILE_BEGIN);
                if (!SetEndOfFile(h[i])) errors++;
                size[i] = 0;
            }
            if (WriteFile(h[i], text, 3000, &done, NULL)) size[i] += done;
            else if (!errors++) SAY("busy, the same medium: refused, error %lu\n", GetLastError());
        }
        name[1] = '0' + n % 8;
        t = create(name, CREATE_ALWAYS);
        if (t == INVALID_HANDLE_VALUE || !WriteFile(t, text, sizeof(text), &done, NULL)) errors++;
        if (t != INVALID_HANDLE_VALUE) CloseHandle(t);
        name[1] = '0' + (n + 4) % 8;
        if (n >= 4 && !DeleteFileW(on(name))) errors++;
        Sleep(5);
    }
    for (i = 0; i < 4; i++)
    {
        if (!FlushFileBuffers(h[i])) errors++;
        SAY("busy, the same medium: W%d.BIN has %lu bytes\n", i, size[i]);
        CloseHandle(h[i]);
    }
    SAY("busy, the same medium: %d times round, %d refusals\n", n, errors);
    *(int *)refused = errors;
    return 0;
}

/* The drive reports a change 24 times meanwhile, and the same medium is in it each time. */
static BOOL busy(void)
{
    WCHAR name[] = L"N00.BIN";
    HANDLE thread;
    int i, refused = -1;

    DeleteFileW(on(L"LOAD.BIN"));
    for (i = 0; i < 40; i++)
    {
        name[1] = '0' + i / 10;
        name[2] = '0' + i % 10;
        DeleteFileW(on(name));
    }
    SAY("busy, the same medium: begins\n");
    thread = CreateThread(NULL, 0, churn, &refused, 0, NULL);
    for (i = 0; i < 24; i++)
    {
        Sleep(900 + 37 * i);
        medium(700 + i, "mixa", 0);
    }
    Sleep(3000);
    stop = TRUE;
    WaitForSingleObject(thread, 120000);
    CloseHandle(thread);
    Sleep(5000);
    SAY("cycle 210 copy drive=mixa as=busy\n");
    Sleep(5000);
    return !refused;
}

/* Another computer makes a file longer that is only open for reading here, within its last cluster: the FAT stays as
 * it is, and the files that are being extended here go on. Then it makes one shorter that is being extended here.
 * From then on the FAT that we know is wrong, so it's another medium, and what is on it counts. */
static BOOL changed_elsewhere(void)
{
    HANDLE cut, grow, deep, h = CreateFileW(on(L"DIR\\READ.TXT"), GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    FILETIME time = { 0, 0x01D00000 };
    DWORD got = 0;
    BOOL ok = ReadFile(h, buf, 4096, &got, NULL), on_it, more;
    SAY("READ.TXT: read %lu bytes, error %lu\n", got, ok ? 0 : GetLastError());
    cut = create(L"DIR\\CUT.TXT", OPEN_EXISTING);
    SetFilePointer(cut, 0, NULL, FILE_END);
    put(cut, 'x', 10000, "CUT.TXT");
    grow = create(L"GROW.BIN", CREATE_ALWAYS);
    put(grow, '1', 3000, "GROW.BIN");
    /* Two folders down, and setting its time writes its size of that moment to the folder. */
    CreateDirectoryW(on(L"DIR\\SUB"), NULL);
    deep = create(L"DIR\\SUB\\DEEP.BIN", CREATE_ALWAYS);
    put(deep, '1', 3000, "DEEP.BIN");
    SAY("DEEP.BIN: time %s\n", SetFileTime(deep, NULL, NULL, &time) ? "set" : "refused");
    /* The lazy writer has been round by then. */
    Sleep(15000);
    put(grow, '1', 3000, "GROW.BIN");
    put(deep, '1', 3000, "DEEP.BIN");
    SAY("cycle 206 disc dev=stick drive=mixa pause=2 edit\n");
    Sleep(6000);
    whose("one longer elsewhere");
    FillMemory(buf, 3000, '1');
    SetLastError(0);
    on_it = WriteFile(grow, buf, 3000, &got, NULL) && FlushFileBuffers(grow);
    on_it &= WriteFile(deep, buf, 3000, &got, NULL) && FlushFileBuffers(deep);
    SAY("one longer elsewhere: the others %s, error %lu\n", on_it ? "go on" : "REFUSED", GetLastError());
    SAY("READ.TXT: read %s", ReadFile(h, buf, 4096, &got, NULL) ? "went well\n" : "refused\n");
    Sleep(15000);
    SAY("cycle 208 disc dev=stick drive=mixa pause=2 edit\n");
    Sleep(6000);
    whose("one shorter elsewhere");
    put(cut, 'X', 3000, "CUT.TXT, shortened elsewhere");
    FillMemory(buf, 3000, 'Z');
    more = WriteFile(grow, buf, 3000, &got, NULL) && FlushFileBuffers(grow);
    more |= WriteFile(deep, buf, 3000, &got, NULL) && FlushFileBuffers(deep);
    SAY("one shorter elsewhere: the others %s, error %lu\n", more ? "GO ON" : "are refused", GetLastError());
    CloseHandle(h);
    CloseHandle(cut);
    CloseHandle(grow);
    CloseHandle(deep);
    h = create(L"AFTER.BIN", CREATE_ALWAYS);
    put(h, '3', 3000, "AFTER.BIN, a new file");
    CloseHandle(h);
    Sleep(15000);
    SAY("cycle 207 copy drive=mixa as=edited\n");
    Sleep(5000);
    return on_it && !more;
}

/* Both write past the file system's cache, and closing their handle makes the drive be verified. */
static BOOL tools(void)
{
    static const char answers[] = "\r\nMIXA\r\nY\r\n\r\n\r\n";
    WCHAR line[] = L"cmd /c chkdsk A: /F <C:\\answers.txt >C:\\tool.txt";
    WCHAR format[] = L"cmd /c format A: /FS:FAT /Q /V:MIXA <C:\\answers.txt >C:\\tool.txt";
    WCHAR *const lines[] = { line, format };
    HANDLE h = CreateFileW(L"C:\\answers.txt", GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    DWORD done;
    BOOL good = TRUE;
    int i;

    WriteFile(h, answers, sizeof(answers) - 1, &done, NULL);
    CloseHandle(h);
    if (!wait_for(L"MIXA", 90000)) return FALSE;
    line[14] = format[14] = drive;
    for (i = 0; i < 2; i++)
    {
        STARTUPINFOW start = { sizeof(start) };
        PROCESS_INFORMATION process;
        DWORD code = ~0u;
        char *text = (char *)buf, *next;

        h = create(L"BEFORE.BIN", CREATE_ALWAYS);
        put(h, '5', 30000, "BEFORE.BIN");
        CloseHandle(h);
        if (!CreateProcessW(NULL, lines[i], NULL, NULL, FALSE, 0, NULL, NULL, &start, &process)) return FALSE;
        if (WaitForSingleObject(process.hProcess, 120000)) TerminateProcess(process.hProcess, 99);
        GetExitCodeProcess(process.hProcess, &code);
        CloseHandle(process.hProcess);
        CloseHandle(process.hThread);
        SAY("%ls: exit code %lu\n", lines[i], code);
        h = CreateFileW(L"C:\\tool.txt", GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
        done = 0;
        ReadFile(h, buf, 4000, &done, NULL);
        CloseHandle(h);
        buf[done] = 0;
        for (; *text; text = next)
        {
            for (next = text; *next && *next != '\r' && *next != '\n'; next++) ;
            if (*next) *next++ = 0;
            if (*text) SAY("  %.200s\n", text);
        }
        whose(i ? "formatted" : "checked");
        h = create(L"AFTER.BIN", CREATE_ALWAYS);
        put(h, '4', 30000, "AFTER.BIN");
        good &= h != INVALID_HANDLE_VALUE && FlushFileBuffers(h);
        CloseHandle(h);
        h = CreateFileW(on(L"BEFORE.BIN"), GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
        SAY("BEFORE.BIN is %s\n", h == INVALID_HANDLE_VALUE ? "gone" : "there");
        good &= (h == INVALID_HANDLE_VALUE) == (i == 1) && !code;
        if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
        Sleep(8000);
        SAY("cycle %d copy drive=mixa as=%s\n", 211 + i, i ? "formatted" : "checked");
        Sleep(5000);
    }
    return good;
}

/* The swap under a large write again and again, as its outcome depends on the moment. */
static BOOL storm(void)
{
    int i;
    for (i = 0; i < 24; i++)
    {
        HANDLE writer;
        if (!wait_for(L"MIXA", 90000)) return FALSE;
        writer = CreateThread(NULL, 0, write_on, NULL, 0, NULL);
        Sleep(300 + 7 * i);
        medium(1000 + i, "mixb", 0);
        WaitForSingleObject(writer, 60000);
        CloseHandle(writer);
        Sleep(2000);
        whose("storm");
        SAY("cycle %d save drive=mixb as=storm%02d\n", 300 + i, i);
        medium(600 + 2 * i, "mixa", 0);
        Sleep(2000);
    }
    return TRUE;
}

int main(void)
{
    BOOL good;
    int round;

    SetErrorMode(SEM_FAILCRITICALERRORS);
    for (round = 0; round < ROUNDS; round++)
    {
        HANDLE change, kept = INVALID_HANDLE_VALUE, h, writer = NULL;

        if (!wait_for(L"MIXA", 90000)) break;
        SAY("round %d: %s\n", round, rounds[round].what);
        whose("before");
        if (rounds[round].dirty)
        {
            kept = create(L"KEPT.TXT", OPEN_EXISTING);
            put(kept, 'k', 4096, "KEPT.TXT");
            change = create(L"CHANGE.TXT", CREATE_ALWAYS);
            put(change, 'c', 60000, "CHANGE.TXT");
            CloseHandle(change);
            change = create(L"DIR\\MORE.TXT", CREATE_ALWAYS);
            put(change, 'm', 30000, "MORE.TXT");
            CloseHandle(change);
        }
        if (rounds[round].writing) { writer = CreateThread(NULL, 0, write_on, NULL, 0, NULL); Sleep(500); }
        medium(2 * round + 1, rounds[round].next, rounds[round].pause);
        /* The host looks every half second. */
        Sleep(3000 + 1000 * rounds[round].pause);
        whose("after the change");
        h = create(L"SMALL.TXT", CREATE_ALWAYS);
        if (h != INVALID_HANDLE_VALUE) { put(h, 's', 100, "SMALL.TXT"); CloseHandle(h); }
        if (kept != INVALID_HANDLE_VALUE)
        {
            put(kept, 'K', 4096, "KEPT.TXT, still open");
            SAY("KEPT.TXT, still open: flush %s\n", FlushFileBuffers(kept) ? "done" : "refused");
            CloseHandle(kept);
        }
        if (writer) { WaitForSingleObject(writer, 60000); CloseHandle(writer); }
        /* The lazy writer has been round by then. */
        Sleep(15000);
        whose("15 seconds later");
        SAY("cycle %d save drive=%s as=round%d\n", round + 1, rounds[round].next, round);
        /* By way of MIXB, so that MIXA is always a new medium. */
        if (rounds[round].next[3] == 'a') { medium(100 + round, "mixb", 3); Sleep(8000); }
        medium(2 * round + 2, "mixa", 6);
        Sleep(12000);
    }
    good = round == ROUNDS && same_again(FALSE) && same_again(TRUE);
    if (good) good = new_files() & busy() & changed_elsewhere() & storm() & tools();
    SAY("done VERDICT=%s\n", good ? "PASS" : "FAIL");
    return 0;
}
