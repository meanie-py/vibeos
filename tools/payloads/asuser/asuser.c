/* asuser: a CreateProcessAsUser that fails gives back everything: the caller has as many handles as before, and
 * PROCESS_INFORMATION is empty. The number of processes is only shown, since other programs start and end meanwhile.
 * Each kind of token, with each set of rights, gives the error that Windows 11 gives. */
#include <windows.h>
#include <psapi.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

#define STARTS 20

static void say(const char *fmt, ...)
{
    char b[400];
    va_list ap;
    int n = snprintf(b, sizeof b, "[ASUSER] ");
    va_start(ap, fmt);
    vsnprintf(b + n, sizeof b - n - 2, fmt, ap);
    va_end(ap);
    strcat(b, "\n");
    OutputDebugStringA(b);
    printf("%s", b);
    fflush(stdout);
}

static DWORD handles(const char *when)
{
    PERFORMANCE_INFORMATION p = {sizeof p};
    DWORD count = 0;
    GetProcessHandleCount(GetCurrentProcess(), &count);
    GetPerformanceInfo(&p, sizeof p);
    say("%s: %lu handles; paged pool %llu KB, nonpaged pool %llu KB, %lu processes", when, count,
        (unsigned long long)p.KernelPaged * 4, (unsigned long long)p.KernelNonpaged * 4, p.ProcessCount);
    return count;
}

static int empty = 1; /* a start that failed names no process */

/* Returns the error, 0 when the program was started */
static DWORD start(HANDLE token, int shown)
{
    STARTUPINFOA si = {sizeof si};
    PROCESS_INFORMATION pi;
    char line[] = "cmd.exe /c exit";
    DWORD error;
    memset(&pi, 0x55, sizeof pi);
    SetLastError(0xdead);
    if (!CreateProcessAsUserA(token, NULL, line, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) {
        error = GetLastError();
        if (pi.hProcess || pi.hThread || pi.dwProcessId || pi.dwThreadId) empty = 0;
        if (shown) say("error %lu, process %p, thread %p, ids %lx %lx", error, pi.hProcess, pi.hThread, pi.dwProcessId, pi.dwThreadId);
        return error ? error : ~0u;
    }
    WaitForSingleObject(pi.hProcess, 20000);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return 0;
}

#define Q TOKEN_QUERY
#define D TOKEN_DUPLICATE
#define A TOKEN_ASSIGN_PRIMARY
#define I TOKEN_IMPERSONATE
/* Level -1: a primary token. The errors are those of Windows 11. */
static const struct {
    const char *name;
    int level;
    DWORD access, expected;
} cases[] = {
    {"primary, all rights", -1, TOKEN_ALL_ACCESS, 0},
    {"primary, query duplicate assign", -1, Q | D | A, 0},
    {"primary, query duplicate", -1, Q | D, 5},
    {"primary, query assign", -1, Q | A, 0},
    {"primary, duplicate assign", -1, D | A, 5},
    {"primary, duplicate", -1, D, 5},
    {"primary, query", -1, Q, 5},
    {"impersonation, all rights", SecurityImpersonation, TOKEN_ALL_ACCESS, 0},
    {"impersonation, query duplicate assign", SecurityImpersonation, Q | D | A, 0},
    {"impersonation, query duplicate impersonate", SecurityImpersonation, Q | D | I, 5},
    {"impersonation, query assign", SecurityImpersonation, Q | A, 0},
    {"impersonation, duplicate assign", SecurityImpersonation, D | A, 5},
    {"delegation, all rights", SecurityDelegation, TOKEN_ALL_ACCESS, 0},
    {"identification, all rights", SecurityIdentification, TOKEN_ALL_ACCESS, ERROR_BAD_IMPERSONATION_LEVEL},
    {"identification, query", SecurityIdentification, Q, 5},
    {"anonymous, all rights", SecurityAnonymous, TOKEN_ALL_ACCESS, ERROR_BAD_IMPERSONATION_LEVEL},
};
#define CASES (int)(sizeof cases / sizeof cases[0])

int main(void)
{
    HANDLE own = NULL, primary = NULL, query = NULL;
    DWORD before, after, error;
    int i, failed = 0, right = 0;
    OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &own);
    DuplicateTokenEx(own, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenPrimary, &primary);
    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &query);
    for (i = 0; i < CASES; i++) {
        HANDLE token = NULL;
        if (cases[i].level < 0) DuplicateHandle(GetCurrentProcess(), primary, GetCurrentProcess(), &token, cases[i].access, FALSE, 0);
        else DuplicateTokenEx(own, cases[i].access, NULL, cases[i].level, TokenImpersonation, &token);
        if (!token) say("%s: no token, error %lu", cases[i].name, GetLastError());
        error = start(token, 1);
        right += error == cases[i].expected;
        say("%s: error %lu, expected %lu", cases[i].name, error, cases[i].expected);
        if (token) CloseHandle(token);
    }
    before = handles("before");
    for (i = 0; i < STARTS; i++) failed += start(query, 0) != 0;
    Sleep(2000);
    after = handles("after");
    say("%d of %d starts failed, %ld handles more", failed, STARTS, (long)(after - before));
    say("done VERDICT=%s", right == CASES && empty && failed == STARTS && after <= before ? "PASS" : "FAIL");
    return 0;
}
