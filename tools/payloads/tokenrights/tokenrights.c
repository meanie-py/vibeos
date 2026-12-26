/* What the generic rights on a token stand for, who asked for a logon, and who may act as the new user.
 * Every wanted value was read on Windows 11, where the program passes as an administrator (payload.yaml).
 *
 * Without arguments it runs as whoever is logged on: an administrator, or SYSTEM in a boot without a
 * logon. "child" is started by it as an ordinary user, and starts "wait" as another one.
 * Each writes down who asked for its logon: an administrator can't open their tokens here yet. */
#include <windows.h>
#include <lm.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#include <tlhelp32.h>
#include <winternl.h>

ULONG __cdecl DbgPrint(const char *, ...);
LONG WINAPI RtlAdjustPrivilege(ULONG, BOOLEAN, BOOLEAN, BOOLEAN *);
LONG WINAPI NtSetInformationToken(HANDLE, ULONG, void *, ULONG);

#define TAG "[TOKENRIGHTS] "
#define SHARED "C:\\Users\\Public\\tokenrights"
#define SE_DEBUG 20
#define SE_IMPERSONATE 29
#define NOT_HELD 0xC0000061 /* STATUS_PRIVILEGE_NOT_HELD */
#define SYSTEM_SESSION 0x3e7

static WCHAR first[] = L"tokenrights1", second[] = L"tokenrights2", password[] = L"Made-Up-4-Test!";
static const char *who = "main";
static int failures;

static void say(const char *format, ...)
{
    char text[400];
    va_list args;

    va_start(args, format);
    vsnprintf(text, sizeof text, format, args);
    va_end(args);
    printf(TAG "%s\n", text);
    fflush(stdout);
    DbgPrint(TAG "%s\n", text);
}

static void check(const char *what, ULONG got, ULONG want)
{
    say("%s %s: 0x%lx, want 0x%lx (%s)", who, what, got, want, got == want ? "PASS" : "FAIL");
    failures += got != want;
}

static ULONG session(HANDLE token)
{
    TOKEN_STATISTICS info = { 0 };
    DWORD size;

    GetTokenInformation(token, TokenStatistics, &info, sizeof info, &size);
    return info.AuthenticationId.LowPart;
}

static ULONG origin(HANDLE token)
{
    TOKEN_ORIGIN info = { { 0xffffffff, 0 } };
    DWORD size;

    GetTokenInformation(token, TokenOrigin, &info, sizeof info, &size);
    return info.OriginatingLogonSession.LowPart;
}

static ULONG set_origin(HANDLE token, ULONG value)
{
    TOKEN_ORIGIN info = { { value, 0 } };

    return NtSetInformationToken(token, TokenOrigin, &info, sizeof info);
}

/* The rights a handle was opened with; 0 if the process may not open the token that way. */
static ULONG opened(HANDLE process, ACCESS_MASK access)
{
    PUBLIC_OBJECT_BASIC_INFORMATION info = { 0 };
    HANDLE token;

    if (!OpenProcessToken(process, access, &token))
        return 0;
    NtQueryObject(token, ObjectBasicInformation, &info, sizeof info, NULL);
    CloseHandle(token);
    return info.GrantedAccess;
}

static HANDLE logon(WCHAR *user)
{
    HANDLE token = NULL;

    if (!LogonUserW(user, L".", password, LOGON32_LOGON_INTERACTIVE, LOGON32_PROVIDER_DEFAULT, &token))
        say("%s cannot log %ls on, error %lu", who, user, GetLastError());
    return token;
}

/* The level this thread gets when it acts with a token: 2 is full impersonation, 1 only says who the
 * user is, 99 is an error. */
static ULONG level(HANDLE token, BOOLEAN privilege)
{
    HANDLE copy, current;
    BOOLEAN was;
    DWORD got = 99, size;

    if (!DuplicateTokenEx(token, TOKEN_QUERY | TOKEN_IMPERSONATE, NULL, SecurityImpersonation,
                          TokenImpersonation, &copy))
        return 99;
    if (RtlAdjustPrivilege(SE_IMPERSONATE, privilege, FALSE, &was) < 0)
        say("%s cannot switch SeImpersonatePrivilege", who);
    if (SetThreadToken(NULL, copy) && OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, TRUE, &current))
    {
        GetTokenInformation(current, TokenImpersonationLevel, &got, sizeof got, &size);
        CloseHandle(current);
    }
    RevertToSelf();
    RtlAdjustPrivilege(SE_IMPERSONATE, TRUE, FALSE, &was);
    CloseHandle(copy);
    return got;
}

static HANDLE open_winlogon(void)
{
    PROCESSENTRY32 entry = { sizeof entry };
    HANDLE list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0), process = NULL;
    BOOL more;

    for (more = Process32First(list, &entry); more && !process; more = Process32Next(list, &entry))
        if (!_stricmp(entry.szExeFile, "winlogon.exe"))
            process = OpenProcess(PROCESS_QUERY_INFORMATION, FALSE, entry.th32ProcessID);
    CloseHandle(list);
    return process;
}

/* Starts this program as another user, without a profile: the live CD has no place to make one. */
static HANDLE start_as(WCHAR *user, const WCHAR *mode, DWORD *pid)
{
    STARTUPINFOW start = { sizeof start };
    PROCESS_INFORMATION info;
    WCHAR command[100];

    lstrcpyW(command, L"\"C:\\Users\\Public\\tokenrights.exe\" ");
    lstrcatW(command, mode);
    if (!CreateProcessWithLogonW(user, L".", password, 0, NULL, command, CREATE_NO_WINDOW, NULL,
                                 L"C:\\Users\\Public", &start, &info))
    {
        check("CreateProcessWithLogonW", GetLastError(), 0);
        return NULL;
    }
    *pid = info.dwProcessId;
    return info.hProcess;
}

/* For the process that started this one: the session that asked for this logon, this session, failures. */
static void report(const char *name, HANDLE me)
{
    char temporary[MAX_PATH];
    FILE *file;

    snprintf(temporary, sizeof temporary, "%s.tmp", name);
    file = fopen(temporary, "w");
    if (!file)
    {
        say("%s cannot write %s", who, temporary);
        return;
    }
    fprintf(file, "%lu %lu %d", origin(me), session(me), failures);
    fclose(file);
    rename(temporary, name);
}

static int reported(const char *name, ULONG *from, ULONG *session)
{
    int tries, failed = 1;
    FILE *file = NULL;

    for (tries = 0; tries < 150 && !(file = fopen(name, "r")); tries++)
        Sleep(200);
    if (!file || fscanf(file, "%lu %lu %d", from, session, &failed) != 3)
        failed = 1;
    if (file)
        fclose(file);
    return failed;
}

static int child(void)
{
    HANDLE me, winlogon, other;
    ULONG from = 0, theirs = 0;
    DWORD pid = 0;

    who = "child";
    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_ADJUST_DEFAULT, &me);
    winlogon = open_winlogon();
    check("reads the system's token", winlogon ? opened(winlogon, GENERIC_READ) : 0, 0);
    check("sets an origin", set_origin(me, SYSTEM_SESSION), NOT_HELD);
    other = start_as(second, L"wait", &pid);
    if (other)
    {
        check("the process it started reports, failures", reported(SHARED "2.txt", &from, &theirs), 0);
        check("the process it started, its origin", from, session(me));
        check("its handle is that process", GetProcessId(other), pid);
    }
    report(SHARED "1.txt", me);
    Sleep(30000); /* main takes the other process's token */
    return 0;
}

static void add_user(WCHAR *name)
{
    USER_INFO_1 user = { name, password, 0, USER_PRIV_USER, NULL, NULL, UF_SCRIPT | UF_DONT_EXPIRE_PASSWD, NULL };
    LOCALGROUP_MEMBERS_INFO_3 member = { name };
    DWORD added = NetUserAdd(NULL, 1, (BYTE *)&user, NULL);

    say("add %ls: %lu, to Users: %lu", name, added, NetLocalGroupAddMembers(NULL, L"Users", 3, (BYTE *)&member, 1));
}

/* Another session's logon: an ordinary user's process asks for it. */
static void others_logon(ULONG mine, int system)
{
    ULONG from = 0, theirs = 0;
    DWORD pid = 0;
    char path[MAX_PATH];
    HANDLE process, token;

    GetModuleFileNameA(NULL, path, sizeof path);
    CreateDirectoryA("C:\\Users", NULL);
    CreateDirectoryA("C:\\Users\\Public", NULL);
    if (!CopyFileA(path, SHARED ".exe", FALSE))
        say("cannot copy itself, error %lu", GetLastError());
    remove(SHARED "1.txt");
    remove(SHARED "2.txt");
    remove(SHARED "2.pid");
    process = start_as(first, L"child", &pid);
    if (!process)
        return;
    check("handle of the process it started", GetProcessId(process), pid);
    check("child's failures", reported(SHARED "1.txt", &from, &theirs), 0);
    check("process started as another user, its origin", from, mine);
    if (!system)
    {
        say("acting as another session's user: NOT RUN as this user, only in the boot without a logon");
        return;
    }
    /* What the third user's process wrote: its process id in place of an origin. */
    reported(SHARED "2.pid", &pid, &theirs);
    process = OpenProcess(PROCESS_QUERY_INFORMATION, FALSE, pid);
    if (OpenProcessToken(process, TOKEN_QUERY | TOKEN_DUPLICATE, &token))
    {
        check("acts as another session's user, with the privilege", level(token, TRUE), 2);
        check("acts as another session's user, without it", level(token, FALSE), 1);
    }
    else
        check("the third user's token, to copy", GetLastError(), 0);
}

int main(int argc, char **argv)
{
    HANDLE me, winlogon, token, inner, copy;
    BOOLEAN was;
    ULONG mine;
    int system;

    if (argc > 1 && !strcmp(argv[1], "child"))
        return child();
    OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &me);
    if (argc > 1) /* "wait" */
    {
        FILE *file = fopen(SHARED "2.pid", "w");

        who = "wait";
        if (file)
        {
            fprintf(file, "%lu 0 0", GetCurrentProcessId());
            fclose(file);
        }
        report(SHARED "2.txt", me);
        Sleep(30000);
        return 0;
    }
    mine = session(me);
    system = mine == SYSTEM_SESSION;
    say("start as %s, session 0x%lx", system ? "SYSTEM" : "a user", mine);

    check("own token, GENERIC_READ", opened(GetCurrentProcess(), GENERIC_READ), 0x2001A);
    check("own token, GENERIC_WRITE", opened(GetCurrentProcess(), GENERIC_WRITE), 0x201E0);
    check("own token, GENERIC_EXECUTE", opened(GetCurrentProcess(), GENERIC_EXECUTE), 0x20005);
    check("own token, GENERIC_ALL", opened(GetCurrentProcess(), GENERIC_ALL), 0xF01FF);

    winlogon = open_winlogon();
    if (!winlogon)
        check("open winlogon", GetLastError(), 0);
    /* The runner may have started this with the privilege on. */
    RtlAdjustPrivilege(SE_DEBUG, FALSE, FALSE, &was);
    check("winlogon's token, GENERIC_READ", opened(winlogon, GENERIC_READ), 0x2001A);
    check("winlogon's token, GENERIC_EXECUTE", opened(winlogon, GENERIC_EXECUTE), 0x20005);
    check("winlogon's token, GENERIC_WRITE", opened(winlogon, GENERIC_WRITE), system ? 0x201E0 : 0);
    check("winlogon's token, TOKEN_ADJUST_PRIVILEGES", opened(winlogon, TOKEN_ADJUST_PRIVILEGES),
          system ? TOKEN_ADJUST_PRIVILEGES : 0);

    if (OpenProcessToken(winlogon, TOKEN_DUPLICATE | TOKEN_QUERY, &token))
    {
        check("winlogon's token, origin", origin(token), 0);
        if (!system)
            check("acts as SYSTEM, without the privilege", level(token, FALSE), 1);
        if (DuplicateTokenEx(token, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenPrimary, &copy))
        {
            check("sets the copy's origin", set_origin(copy, 0x3e5), system ? 0 : NOT_HELD);
            check("the copy's origin", origin(copy), system ? 0x3e5 : 0);
            if (system)
            {
                check("sets it again", set_origin(copy, 0x3e4), 0);
                check("still the first", origin(copy), 0x3e5);
            }
        }
    }

    add_user(first);
    add_user(second);
    token = logon(first);
    if (token)
    {
        check("own logon, its origin", origin(token), mine);
        check("acts as its own logon's user, with the privilege", level(token, TRUE), 2);
        check("acts as its own logon's user, without it", level(token, FALSE), 2);
        if (DuplicateTokenEx(token, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenPrimary, &copy))
            check("a copy, its origin", origin(copy), mine);
        if (CreateRestrictedToken(token, DISABLE_MAX_PRIVILEGE, 0, NULL, 0, NULL, 0, NULL, &copy))
            check("a restricted copy, its origin", origin(copy), mine);
        ImpersonateLoggedOnUser(token);
        inner = logon(second);
        RevertToSelf();
        check("logon asked for while acting as the first user, its origin", origin(inner), session(token));
    }
    else
        failures++;

    RtlAdjustPrivilege(SE_DEBUG, TRUE, FALSE, &was); /* to open the other users' processes */
    others_logon(mine, system);
    NetUserDel(NULL, first);
    NetUserDel(NULL, second);
    say("done VERDICT=%s", failures ? "FAIL" : "PASS");
    return failures;
}
