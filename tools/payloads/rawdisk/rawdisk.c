// rawdisk: who may open a raw disk, and what a disk does with a request that isn't inside it.
// Every disk-like device in \Device is opened by the user who runs this, by a new user, by a new
// administrator, and with a token without administrators. Then come reads at the disk's edges. It never
// writes to a disk. An unaligned request ends in the I/O manager: disk.sys never sees one from here.
// Windows 11: a user without administrators' rights opens the CD only. A partition without a file
// system refuses whatever isn't inside it as a whole, with c000000d; a mounted one shortens it.
//   rawdisk.exe          prints [RAWDISK] lines, the last one "[RAWDISK] done PASS|FAIL"
//   rawdisk.exe nouser   without the new user (for a reference machine)
#include <windows.h>
#include <winternl.h>
#include <winioctl.h>
#include <lm.h>
#include <stdio.h>
#include <stdarg.h>

#define USER L"rawdisktest"
#define PASS L"Rd-7413-test"

typedef struct { UNICODE_STRING Name, Type; } DIRINFO;
NTSTATUS NTAPI NtOpenDirectoryObject(PHANDLE, ACCESS_MASK, POBJECT_ATTRIBUTES);
NTSTATUS NTAPI NtQueryDirectoryObject(HANDLE, PVOID, ULONG, BOOLEAN, BOOLEAN, PULONG, PULONG);
NTSTATUS NTAPI NtReadFile(HANDLE, HANDLE, PIO_APC_ROUTINE, PVOID, PIO_STATUS_BLOCK, PVOID, ULONG, PLARGE_INTEGER, PULONG);

static WCHAR names[64][128];
static int count, bad;
static BOOL bus_open = TRUE;
static char user[128] = "?";

static void say(const char *f, ...)
{
    char t[600];
    int n = sprintf(t, "[RAWDISK] ");
    va_list a;
    DWORD got;
    va_start(a, f);
    n += _vsnprintf(t + n, sizeof t - n - 3, f, a);
    va_end(a);
    t[n++] = '\n';
    t[n] = 0;
    WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), t, n, &got, 0);
    OutputDebugStringA(t);
}

static void attributes(OBJECT_ATTRIBUTES *o, UNICODE_STRING *u, const WCHAR *path)
{
    RtlInitUnicodeString(u, path);
    InitializeObjectAttributes(o, u, OBJ_CASE_INSENSITIVE, 0, 0);
}

static void list(const WCHAR *dir, int depth)
{
    static const WCHAR *const wanted[] = { L"Harddisk", L"CdRom", L"Ramdisk", L"DR", L"DP(", L"Partition", L"Floppy", L"Volume" };
    OBJECT_ATTRIBUTES o;
    UNICODE_STRING u;
    HANDLE h;
    char buf[1024];
    ULONG ctx = 0, len;
    BOOLEAN first = TRUE;
    attributes(&o, &u, dir);
    if (NtOpenDirectoryObject(&h, 1 /* DIRECTORY_QUERY */, &o) < 0) return;
    while (NtQueryDirectoryObject(h, buf, sizeof buf, TRUE, first, &ctx, &len) >= 0) {
        DIRINFO *d = (DIRINFO *)buf;
        WCHAR path[128];
        first = FALSE;
        if (_snwprintf(path, 127, L"%ls\\%.*ls", dir, d->Name.Length / 2, d->Name.Buffer) < 0) continue;
        path[127] = 0;
        for (unsigned i = 0; i < sizeof wanted / sizeof *wanted; i++) {
            if (_wcsnicmp(d->Name.Buffer, wanted[i], wcslen(wanted[i]))) continue;
            if (!_wcsnicmp(d->Type.Buffer, L"Directory", 9)) { if (depth < 2) list(path, depth + 1); }
            else if (count < 64) wcscpy(names[count++], path);
            break;
        }
    }
    NtClose(h);
}

static NTSTATUS opened(const WCHAR *path, ACCESS_MASK access, HANDLE *h)
{
    OBJECT_ATTRIBUTES o;
    UNICODE_STRING u;
    IO_STATUS_BLOCK io;
    attributes(&o, &u, path);
    return NtOpenFile(h, access | SYNCHRONIZE, &o, &io, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                      FILE_SYNCHRONOUS_IO_NONALERT);
}

// The RAM disk driver's own device, which makes disks.
static BOOL bus(const WCHAR *name) { return !wcscmp(name, L"\\Device\\Ramdisk"); }

// Returns how many disks the current thread's user may read or write, and whether they may open
// the RAM disks' bus device at all. A CD is open to everyone.
static int access_as(const char *who)
{
    static char buf[4096] __attribute__((aligned(4096)));
    int reachable = 0;
    for (int i = 0; i < count; i++) {
        HANDLE h;
        IO_STATUS_BLOCK io = { 0 };
        LARGE_INTEGER zero = { 0 };
        NTSTATUS q, r, w, rd = 0;
        q = opened(names[i], FILE_READ_ATTRIBUTES, &h);
        if (q >= 0) NtClose(h);
        r = opened(names[i], FILE_READ_DATA, &h);
        if (r >= 0) {
            rd = NtReadFile(h, 0, 0, 0, &io, buf, sizeof buf, &zero, 0);
            NtClose(h);
        }
        w = opened(names[i], FILE_WRITE_DATA, &h);
        if (w >= 0) NtClose(h);
        say("%s: %ls: attributes %08lx, read %08lx, write %08lx%s%08lx", who, names[i], q, r, w,
            r >= 0 ? ", first 4 KB " : ", not read ", rd);
        reachable += (r >= 0 || w >= 0 || (q >= 0 && bus(names[i]))) && !wcsstr(names[i], L"\\CdRom");
        if (bus(names[i])) bus_open = r >= 0 && w >= 0;
    }
    say("%s: may open %d of %d devices, CDs not counted", who, reachable, count);
    return reachable;
}

static void as_token(const char *who, HANDLE t, BOOL closed)
{
    if (!ImpersonateLoggedOnUser(t)) { say("%s: no impersonation, error %lu", who, GetLastError()); bad++; return; }
    int n = access_as(who);
    RevertToSelf();
    if (n && closed) bad++;
}

static void new_user(BOOL administrator)
{
    const char *who = administrator ? "new administrator" : "new user";
    LOCALGROUP_MEMBERS_INFO_3 member = { (WCHAR *)USER };
    USER_INFO_1 ui = { 0 };
    HANDLE t;
    DWORD e;
    ui.usri1_name = (WCHAR *)USER;
    ui.usri1_password = (WCHAR *)PASS;
    ui.usri1_priv = USER_PRIV_USER;
    ui.usri1_flags = UF_SCRIPT | UF_DONT_EXPIRE_PASSWD;
    e = NetUserAdd(0, 1, (BYTE *)&ui, 0);
    if (e) { say("%s: NetUserAdd error %lu", who, e); bad++; return; }
    if (administrator && (e = NetLocalGroupAddMembers(0, L"Administrators", 3, (BYTE *)&member, 1))) { say("%s: group error %lu", who, e); bad++; }
    if (LogonUserW(USER, L".", PASS, LOGON32_LOGON_NETWORK, LOGON32_PROVIDER_DEFAULT, &t)
        || LogonUserW(USER, L".", PASS, LOGON32_LOGON_INTERACTIVE, LOGON32_PROVIDER_DEFAULT, &t)) {
        bus_open = TRUE;
        as_token(who, t, !administrator);
        if (administrator && !bus_open) { say("%s: may not open the bus device WRONG", who); bad++; }
        CloseHandle(t);
    } else { say("%s: LogonUser error %lu", who, GetLastError()); bad++; }
    NetUserDel(0, USER);
}

static void reduced(void)
{
    HANDLE t, r;
    BYTE sid[SECURITY_MAX_SID_SIZE];
    DWORD n = sizeof sid;
    SID_AND_ATTRIBUTES administrators = { sid, 0 };
    if (!CreateWellKnownSid(WinBuiltinAdministratorsSid, 0, sid, &n)) { say("reduced token: no SID, error %lu", GetLastError()); bad++; return; }
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &t)) return;
    if (CreateRestrictedToken(t, 0, 1, &administrators, 0, 0, 0, 0, &r)) {
        // SYSTEM, who runs the live CD, keeps its own rights without administrators.
        as_token("reduced token", r, _stricmp(user, "SYSTEM") != 0);
        CloseHandle(r);
    }
    else { say("reduced token: error %lu", GetLastError()); bad++; }
    CloseHandle(t);
}

static void edge(const WCHAR *name, HANDLE h, const char *what, LONGLONG at, ULONG n, BOOL inside)
{
    static char buf[65536] __attribute__((aligned(4096)));
    IO_STATUS_BLOCK io = { 0 };
    LARGE_INTEGER o;
    NTSTATUS s;
    o.QuadPart = at;
    s = NtReadFile(h, 0, 0, 0, &io, buf, n, &o, 0);
    // A file system may keep its volume's last sector to itself, as NTFS does on Windows 11.
    BOOL right = inside ? (s >= 0 && io.Information == n) || s == (NTSTATUS)0xc0000011
                        : s < 0 || io.Information < n;
    say("%ls: %s: %08lx, %lu of %lu%s", name, what, s, s >= 0 ? (ULONG)io.Information : 0, n, right ? "" : " WRONG");
    if (!right) bad++;
}

static void edges(void)
{
    for (int i = 0; i < count; i++) {
        HANDLE h;
        LONGLONG len;
        DWORD got;
        DISK_GEOMETRY g;
        if (opened(names[i], FILE_READ_DATA, &h) < 0) continue;
        if (!DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, 0, 0, &len, sizeof len, &got, 0)) {
            DWORD e = GetLastError();
            BOOL right = !bus(names[i]) || e == ERROR_INVALID_FUNCTION;
            say("%ls: no length, error %lu%s", names[i], e, right ? "" : " WRONG");
            bad += !right;
            NtClose(h);
            continue;
        }
        if (got != sizeof len) {
            say("%ls: success without a length WRONG", names[i]);
            bad++;
            NtClose(h);
            continue;
        }
        ULONG sector = DeviceIoControl(h, IOCTL_DISK_GET_DRIVE_GEOMETRY, 0, 0, &g, sizeof g, &got, 0) && g.BytesPerSector
                           ? g.BytesPerSector : 2048;
        say("%ls: length %I64d, sector %lu", names[i], len, sector);
        edge(names[i], h, "the last sector", len - sector, sector, TRUE);
        edge(names[i], h, "across the end", len - sector, 2 * sector, FALSE);
        edge(names[i], h, "at the end", len, sector, FALSE);
        edge(names[i], h, "a page behind the end", len + 4096, 4096, FALSE);
        edge(names[i], h, "before the start", -(LONGLONG)sector, sector, FALSE);
        edge(names[i], h, "wrapping", 0x7ffffffffffff000ll, 65536, FALSE);
        edge(names[i], h, "unaligned", 1, sector, FALSE);
        NtClose(h);
    }
}

int main(int argc, char **argv)
{
    DWORD n = sizeof user;
    (void)argv;
    if (argc < 2) Sleep(20000); // the devices and lsass are up before the desktop, the services after it
    GetUserNameA(user, &n);
    list(L"\\Device", 0);
    say("%d devices, run by %s", count, user);
    access_as("this user");
    if (argc < 2) { new_user(FALSE); new_user(TRUE); }
    reduced();
    edges();
    say("done %s", bad || !count ? "FAIL" : "PASS");
    return bad;
}
