/* Opportunistic locks between two programs, one line of results per case.
 *
 *   oplocks run <folder> [rounds]   the cases, then `rounds` rounds of two programs sharing a file
 *   oplocks open|use|rounds ...     the second program
 *
 * Each line is compared with expected.h, which holds the lines Windows 11 printed. */
#include <winsock2.h>
#include <windows.h>
#include <winioctl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct { union { LONG Status; void *Pointer; }; ULONG_PTR Information; } IOSB;
typedef struct { USHORT Length, MaximumLength; WCHAR *Buffer; } NAME;
typedef struct { ULONG Length; HANDLE Root; NAME *Name; ULONG Attributes; void *Security, *Quality; } OBJECT;
LONG WINAPI NtCreateFile(HANDLE *, ACCESS_MASK, OBJECT *, IOSB *, LARGE_INTEGER *, ULONG, ULONG, ULONG, ULONG, void *, ULONG);
LONG WINAPI NtFsControlFile(HANDLE, HANDLE, void *, void *, IOSB *, ULONG, void *, ULONG, void *, ULONG);
LONG WINAPI NtSetInformationFile(HANDLE, IOSB *, void *, ULONG, ULONG);
LONG WINAPI NtFlushBuffersFile(HANDLE, IOSB *);
LONG WINAPI NtWriteFile(HANDLE, HANDLE, void *, void *, IOSB *, void *, ULONG, LARGE_INTEGER *, ULONG *);
LONG WINAPI NtReadFile(HANDLE, HANDLE, void *, void *, IOSB *, void *, ULONG, LARGE_INTEGER *, ULONG *);
LONG WINAPI NtLockFile(HANDLE, HANDLE, void *, void *, IOSB *, LARGE_INTEGER *, LARGE_INTEGER *, ULONG, BOOLEAN, BOOLEAN);
ULONG __cdecl DbgPrint(const char *format, ...);

#define TAG "[OPLOCKS] "
#define PENDING 0x103
#define SHARE_ALL (FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
#define LEVEL_1 FSCTL_REQUEST_OPLOCK_LEVEL_1
#define LEVEL_2 FSCTL_REQUEST_OPLOCK_LEVEL_2
#define BATCH FSCTL_REQUEST_BATCH_OPLOCK
#define FILTER FSCTL_REQUEST_FILTER_OPLOCK
#define ACK FSCTL_OPLOCK_BREAK_ACKNOWLEDGE
#define ACK_NO_2 FSCTL_OPLOCK_BREAK_ACK_NO_2
#define ACK_CLOSE FSCTL_OPBATCH_ACK_CLOSE_PENDING
#define NOTIFY FSCTL_OPLOCK_BREAK_NOTIFY

static const char *expected[] = {
#include "expected.h"
    NULL
};
static int line_number, failures;
static char path[MAX_PATH], self[MAX_PATH];

static void result(const char *name, const char *got)
{
    char line[400];
    const char *want = line_number < (int)(sizeof(expected) / sizeof(*expected)) - 1 ? expected[line_number] : NULL;

    line_number++;
    snprintf(line, sizeof(line), "%s: %s", name, got);
    printf("%s\n", line);
    fflush(stdout);
    if (!want || strcmp(line, want))
    {
        failures++;
        DbgPrint(TAG "%s FAIL, Windows: %s\n", line, want ? want : "(no line)");
    }
    else DbgPrint(TAG "%s ok\n", line);
}

/* ---- both programs ---- */

static LONG open_file(HANDLE *file, ULONG access, ULONG share, ULONG disposition, ULONG options)
{
    WCHAR wide[MAX_PATH] = L"\\??\\";
    NAME name = { 0, sizeof(wide), wide };
    OBJECT object = { sizeof(object), NULL, &name, 0x40, NULL, NULL };
    IOSB io;

    MultiByteToWideChar(CP_ACP, 0, path, -1, wide + 4, MAX_PATH - 4);
    name.Length = (USHORT)(wcslen(wide) * sizeof(WCHAR));
    *file = NULL;
    return NtCreateFile(file, access, &object, &io, NULL, FILE_ATTRIBUTE_NORMAL, share, disposition, options, NULL, 0);
}

/* What the second program does with a file that is already open. */
static LONG use_file(HANDLE file, const char *what)
{
    LARGE_INTEGER at = { { 0 } }, length;
    IOSB io;
    char data[16] = "x";

    length.QuadPart = 1;
    if (!strcmp(what, "write")) return NtWriteFile(file, NULL, NULL, NULL, &io, data, 1, &at, NULL);
    if (!strcmp(what, "read")) return NtReadFile(file, NULL, NULL, NULL, &io, data, 1, &at, NULL);
    if (!strcmp(what, "lock")) return NtLockFile(file, NULL, NULL, NULL, &io, &at, &length, 0, TRUE, TRUE);
    if (!strcmp(what, "flush")) return NtFlushBuffersFile(file, &io);
    if (!strcmp(what, "size")) { at.QuadPart = 5; return NtSetInformationFile(file, &io, &at, sizeof(at), 20); }
    if (!strcmp(what, "space")) { at.QuadPart = 4096; return NtSetInformationFile(file, &io, &at, sizeof(at), 19); }
    if (!strcmp(what, "rename"))
    {
        struct { BOOLEAN replace; HANDLE root; ULONG length; WCHAR name[16]; } to = { TRUE, NULL, 22, L"oplocks.new" };
        return NtSetInformationFile(file, &io, &to, sizeof(to), 10);
    }
    return 0; /* close */
}

/* ---- the first program ---- */

typedef struct { HANDLE event; IOSB io; LONG first; } REQUEST;

static LONG control(HANDLE file, ULONG code, REQUEST *request)
{
    if (!request->event) request->event = CreateEventA(NULL, TRUE, FALSE, NULL);
    ResetEvent(request->event);
    memset(&request->io, 0xEE, sizeof(request->io));
    return request->first = NtFsControlFile(file, request->event, NULL, NULL, &request->io, code, NULL, 0, NULL, 0);
}

static HANDLE start(const char *arguments, HANDLE *tell)
{
    STARTUPINFOA si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    char command[2 * MAX_PATH + 100];
    (void)tell;

    snprintf(command, sizeof(command), "\"%s\" %s", self, arguments);
    if (!CreateProcessA(self, command, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) return NULL;
    CloseHandle(pi.hThread);
    return pi.hProcess;
}

static const char *ended(HANDLE process, DWORD wait)
{
    static char text[2][24];
    static int next;
    DWORD code;
    char *t = text[next++ & 1];

    if (WaitForSingleObject(process, wait)) return "waits";
    GetExitCodeProcess(process, &code);
    snprintf(t, 24, "0x%lx", code);
    return t;
}

static const char *broken(REQUEST *request, DWORD wait)
{
    static char text[2][24];
    static int next;
    char *t = text[next++ & 1];

    if (request->first != PENDING) return "not held";
    if (WaitForSingleObject(request->event, wait)) return "kept";
    if (request->io.Status) snprintf(t, 24, "0x%lx/%lu", request->io.Status, (ULONG)request->io.Information);
    else snprintf(t, 24, "to %lu", (ULONG)request->io.Information);
    return t;
}

/* Until the lock breaks or the second program ends; then a little longer for the other one. */
static void settle(REQUEST *request, HANDLE process)
{
    HANDLE both[2] = { process, request->event };
    if (request->first == PENDING) WaitForMultipleObjects(2, both, FALSE, 20000);
    else WaitForSingleObject(process, 20000);
    Sleep(200);
}

static HANDLE new_file(void)
{
    HANDLE file;
    IOSB io;
    LARGE_INTEGER at = { { 0 } };
    REQUEST write = { CreateEventA(NULL, TRUE, FALSE, NULL) };
    char other[MAX_PATH];

    strcpy(other, path);
    strcpy(strrchr(other, '\\') + 1, "oplocks.new");
    DeleteFileA(other);
    if (open_file(&file, GENERIC_READ | GENERIC_WRITE | DELETE | SYNCHRONIZE, SHARE_ALL, 5 /* overwrite or create */, 0)) return NULL;
    if (NtWriteFile(file, write.event, NULL, NULL, &io, "0123456789", 10, &at, NULL) == PENDING) WaitForSingleObject(write.event, 10000);
    CloseHandle(write.event);
    return file;
}

static const struct { const char *name; ULONG code; } locks[] = {
    { "exclusive", LEVEL_1 }, { "shared", LEVEL_2 }, { "batch", BATCH }, { "filter", FILTER },
};

/* An open by the second program while the first holds each kind of lock. */
static void opens(void)
{
    static const struct { const char *name; ULONG access, share, disposition, options; } how[] = {
        { "attributes", FILE_READ_ATTRIBUTES, SHARE_ALL, 1, 0 },
        { "write attributes", FILE_WRITE_ATTRIBUTES, SHARE_ALL, 1, 0 },
        { "read", FILE_READ_DATA, SHARE_ALL, 1, 0 },
        { "read, no write sharing", FILE_READ_DATA, FILE_SHARE_READ, 1, 0 },
        { "write", FILE_WRITE_DATA, SHARE_ALL, 1, 0 },
        { "append", FILE_APPEND_DATA, SHARE_ALL, 1, 0 },
        { "execute", FILE_EXECUTE, SHARE_ALL, 1, 0 },
        { "read ea", FILE_READ_EA, SHARE_ALL, 1, 0 },
        { "read control", READ_CONTROL, SHARE_ALL, 1, 0 },
        { "delete", DELETE, SHARE_ALL, 1, 0 },
        { "read and write", FILE_READ_DATA | FILE_WRITE_DATA, SHARE_ALL, 1, 0 },
        { "read, sharing nothing", FILE_READ_DATA, 0, 1, 0 },
        { "attributes, overwrite", FILE_READ_ATTRIBUTES, SHARE_ALL, 4, 0 },
        { "write, overwrite", FILE_WRITE_DATA, SHARE_ALL, 5, 0 },
        { "write, supersede", FILE_WRITE_DATA, SHARE_ALL, 0, 0 },
        { "read, not waiting", FILE_READ_DATA, SHARE_ALL, 1, 0x100 },
        { "write, not waiting", FILE_WRITE_DATA, SHARE_ALL, 1, 0x100 },
    };
    int l, h;

    for (l = 0; l < 4; l++) for (h = 0; h < (int)(sizeof(how) / sizeof(*how)); h++)
    {
        REQUEST lock = { 0 }, answer = { 0 };
        char arguments[MAX_PATH + 80], name[80], got[200];
        const char *lock_state, *open_state, *open_end, *next;
        LONG answered = 0;
        HANDLE file = new_file(), process;

        control(file, locks[l].code, &lock);
        snprintf(arguments, sizeof(arguments), "open %s %lx %lx %lx %lx", path, how[h].access, how[h].share, how[h].disposition, how[h].options);
        process = start(arguments, NULL);
        settle(&lock, process);
        lock_state = broken(&lock, 0);
        open_state = ended(process, 0);
        if (lock.first == PENDING && !WaitForSingleObject(lock.event, 0)) answered = control(file, ACK, &answer);
        open_end = ended(process, 20000);
        next = answered == PENDING ? broken(&answer, 200) : "none";
        snprintf(name, sizeof(name), "%s, open to %s", locks[l].name, how[h].name);
        snprintf(got, sizeof(got), "request 0x%lx, lock %s, open %s, answer 0x%lx, open %s, next lock %s",
                 lock.first, lock_state, open_state, answered, open_end, next);
        result(name, got);
        CloseHandle(file);
        CloseHandle(process);
        CloseHandle(lock.event);
        if (answer.event) CloseHandle(answer.event);
    }
}

/* The ways to answer a break that a second program's open is waiting for. */
static void answers(void)
{
    static const struct { const char *name; ULONG code; } how[] = {
        { "answer", ACK }, { "answer, no shared lock", ACK_NO_2 }, { "answer, about to close", ACK_CLOSE },
        { "ask to be told", NOTIFY }, { "a new request", LEVEL_1 }, { "close", 0 },
    };
    int l, h, empty;

    for (l = 0; l < 4; l++) for (h = 0; h < 6; h++) for (empty = 0; empty < 2; empty++)
    {
        REQUEST lock = { 0 }, answer = { 0 };
        char arguments[MAX_PATH + 80], name[80], got[200];
        const char *lock_state, *open_state;
        LONG answered = 0;
        HANDLE file = new_file(), process;

        if (l == 1) { CloseHandle(file); continue; } /* a shared lock's break waits for no answer */
        control(file, locks[l].code, &lock);
        snprintf(arguments, sizeof(arguments), "open %s %lx %x %x 0", path, (ULONG)FILE_WRITE_DATA, SHARE_ALL, empty ? 5 : 1);
        process = start(arguments, NULL);
        settle(&lock, process);
        lock_state = broken(&lock, 0);
        if (how[h].code) answered = control(file, how[h].code, &answer);
        else { CloseHandle(file); file = NULL; }
        open_state = ended(process, 1500);
        snprintf(name, sizeof(name), "%s broken by %s, %s", locks[l].name, empty ? "an overwrite" : "a write open", how[h].name);
        snprintf(got, sizeof(got), "lock %s, answer 0x%lx %s, open %s", lock_state, answered,
                 answered == PENDING ? broken(&answer, 200) : "done", open_state);
        if (file) CloseHandle(file);
        snprintf(got + strlen(got), sizeof(got) - strlen(got), ", at close %s, open %s",
                 answered == PENDING ? broken(&answer, 2000) : "done", ended(process, 20000));
        result(name, got);
        CloseHandle(process);
        CloseHandle(lock.event);
        if (answer.event) CloseHandle(answer.event);
    }
}

/* A file both programs have open: the second uses it while the first holds a shared lock. */
static void uses(void)
{
    static const char *const what[] = { "read", "write", "lock", "flush", "size", "space", "rename", "close" };
    int w, own;

    for (w = 0; w < 8; w++) for (own = 0; own < 2; own++)
    {
        REQUEST lock = { 0 };
        char arguments[MAX_PATH + 80], name[80], got[200];
        const char *used;
        HANDLE file = new_file(), opened, go, process = NULL;
        HANDLE told;
        SECURITY_ATTRIBUTES inherit = { sizeof(inherit), NULL, TRUE };

        opened = CreateEventA(&inherit, TRUE, FALSE, NULL);
        go = CreateEventA(&inherit, TRUE, FALSE, NULL);
        told = CreateEventA(NULL, TRUE, FALSE, NULL);
        if (!own)
        {
            snprintf(arguments, sizeof(arguments), "use %s %s %Ix %Ix", path, what[w], (ULONG_PTR)opened, (ULONG_PTR)go);
            process = start(arguments, NULL);
            WaitForSingleObject(opened, 20000);
        }
        control(file, LEVEL_2, &lock);
        if (own)
        {
            HANDLE same;
            char text[24];
            open_file(&same, GENERIC_READ | GENERIC_WRITE | DELETE | SYNCHRONIZE, SHARE_ALL, 1, 0x20);
            snprintf(text, sizeof(text), "0x%lx", use_file(same, what[w]));
            snprintf(got, sizeof(got), "request 0x%lx, %s, lock %s", lock.first, text, broken(&lock, 300));
            CloseHandle(same);
        }
        else
        {
            SetEvent(go);
            used = ended(process, 20000);
            snprintf(got, sizeof(got), "request 0x%lx, %s, lock %s", lock.first, used, broken(&lock, 300));
            CloseHandle(process);
        }
        snprintf(name, sizeof(name), "shared, %s by %s", what[w], own ? "the same program" : "the other program");
        result(name, got);
        CloseHandle(file);
        CloseHandle(lock.event); CloseHandle(opened); CloseHandle(go); CloseHandle(told);
    }
}

/* Requests on their own. */
static void requests(void)
{
    REQUEST a = { 0 }, b = { 0 };
    HANDLE file, second;
    char got[200];
    int l, c;
    IOSB io;

    for (l = 0; l < 4; l++) for (c = 0; c < 4; c++)
    {
        file = new_file();
        control(file, locks[l].code, &a);
        control(file, locks[c].code, &b);
        snprintf(got, sizeof(got), "0x%lx, then 0x%lx, first lock %s", a.first, b.first, broken(&a, 100));
        {
            char name[80];
            snprintf(name, sizeof(name), "%s, then %s", locks[l].name, locks[c].name);
            CloseHandle(file);
            snprintf(got + strlen(got), sizeof(got) - strlen(got), ", at close %s and %s", broken(&a, 2000), broken(&b, 2000));
            result(name, got);
        }
    }
    for (l = 0; l < 4; l++)
    {
        file = new_file();
        open_file(&second, GENERIC_READ | SYNCHRONIZE, SHARE_ALL, 1, 0x20);
        control(file, locks[l].code, &a);
        snprintf(got, sizeof(got), "0x%lx", a.first);
        control(second, locks[l].code, &b);
        snprintf(got + strlen(got), sizeof(got) - strlen(got), ", on a waiting handle 0x%lx", b.first);
        CloseHandle(second);
        CloseHandle(file);
        snprintf(got + strlen(got), sizeof(got) - strlen(got), ", at close %s", broken(&a, 2000));
        { char name[80]; snprintf(name, sizeof(name), "%s, file open twice", locks[l].name); result(name, got); }
    }
    for (l = 0; l < 4; l++)
    {
        file = new_file();
        control(file, locks[l].code, &a);
        CancelIo(file);
        snprintf(got, sizeof(got), "lock %s", broken(&a, 2000));
        control(file, locks[l].code, &b);
        snprintf(got + strlen(got), sizeof(got) - strlen(got), ", again 0x%lx", b.first);
        CloseHandle(file);
        snprintf(got + strlen(got), sizeof(got) - strlen(got), ", at close %s", broken(&b, 2000));
        { char name[80]; snprintf(name, sizeof(name), "%s, cancelled", locks[l].name); result(name, got); }
    }
    file = new_file();
    control(file, ACK, &a); control(file, ACK_NO_2, &b);
    snprintf(got, sizeof(got), "0x%lx and 0x%lx", a.first, b.first);
    control(file, ACK_CLOSE, &a); control(file, NOTIFY, &b);
    snprintf(got + strlen(got), sizeof(got) - strlen(got), ", 0x%lx and 0x%lx", a.first, b.first);
    result("answers with no lock", got);
    control(file, LEVEL_1, &a); control(file, ACK, &b);
    snprintf(got, sizeof(got), "0x%lx, 0x%lx, lock %s", a.first, b.first, broken(&a, 100));
    result("an answer with nothing broken", got);
    CloseHandle(file);
    (void)io;
}

/* Two programs count in one file: each open breaks the other's batch lock. */
static LONG count(int rounds)
{
    int n, value = -1;
    for (n = 0; n < rounds; n++)
    {
        REQUEST lock = { 0 }, answer = { 0 };
        LARGE_INTEGER at = { { 0 } };
        HANDLE file;
        IOSB io;
        LONG status;
        int tries = 0;

        /* No sharing for the counting itself: only one program has the file at a time. */
        while ((status = open_file(&file, GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE, 0, 3, 0x20)) == (LONG)0xC0000043 && tries++ < 20000) Sleep(1);
        if (status < 0) return status;
        value = 0;
        NtReadFile(file, NULL, NULL, NULL, &io, &value, sizeof(value), &at, NULL);
        value++;
        status = NtWriteFile(file, NULL, NULL, NULL, &io, &value, sizeof(value), &at, NULL);
        CloseHandle(file);
        if (status) return status;

        /* Then hold a lock that the other program's next open breaks. */
        status = open_file(&file, GENERIC_READ | SYNCHRONIZE, SHARE_ALL, 1, 0);
        if (status == (LONG)0xC0000043) continue;
        if (status < 0) return status;
        control(file, n & 1 ? BATCH : LEVEL_1, &lock);
        if (lock.first == PENDING && !WaitForSingleObject(lock.event, 2) && n % 3) control(file, n % 3 == 1 ? ACK : ACK_NO_2, &answer);
        CloseHandle(file);
        if (lock.first == PENDING && WaitForSingleObject(lock.event, 20000)) return 0x102;
        if (answer.event && answer.first == PENDING && WaitForSingleObject(answer.event, 20000)) return 0x102;
        CloseHandle(lock.event);
        if (answer.event) CloseHandle(answer.event);
    }
    return 0;
}

static void counting(int rounds)
{
    char arguments[MAX_PATH + 40], got[100];
    HANDLE process, file;
    int value = 0;
    DWORD size;
    LONG mine;
    const char *other;

    DeleteFileA(path);
    snprintf(arguments, sizeof(arguments), "rounds %s %d", path, rounds);
    process = start(arguments, NULL);
    mine = count(rounds);
    other = ended(process, 600000);
    file = CreateFileA(path, GENERIC_READ, SHARE_ALL, NULL, OPEN_EXISTING, 0, NULL);
    ReadFile(file, &value, sizeof(value), &size, NULL);
    CloseHandle(file);
    snprintf(got, sizeof(got), "0x%lx and %s, %s", mine, other, value == 2 * rounds ? "all counted" : "some lost");
    result("two programs counting in one file", got);
}

int main(int argc, char **argv)
{
    HANDLE file;
    LONG status;

    GetModuleFileNameA(NULL, self, sizeof(self));
    if (argc == 7 && !strcmp(argv[1], "open"))
    {
        strcpy(path, argv[2]);
        status = open_file(&file, strtoul(argv[3], NULL, 16) | SYNCHRONIZE, strtoul(argv[4], NULL, 16),
                           strtoul(argv[5], NULL, 16), strtoul(argv[6], NULL, 16) | 0x20);
        if (file) CloseHandle(file);
        return status;
    }
    if (argc == 6 && !strcmp(argv[1], "use"))
    {
        strcpy(path, argv[2]);
        status = open_file(&file, GENERIC_READ | GENERIC_WRITE | DELETE | SYNCHRONIZE, SHARE_ALL, 1, 0x20);
        SetEvent((HANDLE)(ULONG_PTR)_strtoui64(argv[4], NULL, 16));
        WaitForSingleObject((HANDLE)(ULONG_PTR)_strtoui64(argv[5], NULL, 16), 20000);
        if (!status) status = use_file(file, argv[3]);
        if (file) CloseHandle(file);
        return status;
    }
    if (argc == 4 && !strcmp(argv[1], "rounds")) { strcpy(path, argv[2]); return count(atoi(argv[3])); }

    if (argc >= 3 && !strcmp(argv[1], "run")) strcpy(path, argv[2]);
    else
    {
        /* The live CD's %TEMP% is read-only; the harness's scratch disk has an empty \TEMP. */
        char scratch[] = "C:\\TEMP\\";
        GetTempPathA(sizeof(path), path);
        for (; scratch[0] <= 'H'; scratch[0]++)
            if (GetFileAttributesA(scratch) != INVALID_FILE_ATTRIBUTES) { strcpy(path, scratch); break; }
    }
    strcat(path, "oplocks.dat");
    DbgPrint(TAG "start, %s\n", path);
    file = new_file();
    if (!file) { DbgPrint(TAG "no file to lock\n" TAG "done VERDICT=FAIL\n"); printf("no file\n"); return 1; }
    CloseHandle(file);
    requests();
    opens();
    answers();
    uses();
    counting(argc >= 4 ? atoi(argv[3]) : 500);
    DeleteFileA(path);
    DbgPrint(TAG "done VERDICT=%s (%d lines, %d failed)\n", failures ? "FAIL" : "PASS", line_number, failures);
    printf("done, %d lines, %d differ\n", line_number, failures);
    return failures != 0;
}
