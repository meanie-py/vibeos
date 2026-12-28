/* The scheduler starts jobs at their time (whole minutes): one job that runs once and is then gone from
 * the list, one for today's date that stays in it, and one for another day that doesn't start.
 * Each job is this program, which signals an event. Usage: schedjob run | schedjob fired <n> */
#define UNICODE
#define _UNICODE
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <lm.h>
#include <lmat.h>
#include <stdio.h>
#include <stdlib.h>
/* "<what>: ok", or why not */
static BOOL say(BOOL ok, const char *what, const char *f, ...)
{
    va_list a;
    printf("%s: ", what);
    if (ok) printf("ok\n");
    else { va_start(a, f); vprintf(f, a); va_end(a); printf("\n"); }
    fflush(stdout); return ok;
}
/* A semaphore, so that a job that starts twice is counted twice. */
static void counter_name(WCHAR *name, int n) { wsprintf(name, L"Global\\schedjob-%d", n); }
/* How often job n has started since the last call. */
static int starts(HANDLE h) { int n = 0; while (!WaitForSingleObject(h, 0)) n++; return n; }
static int listed(DWORD id)
{
    AT_ENUM *l = NULL; DWORD i, n = 0, t = 0, h = 0; int hit = 0;
    if (NetScheduleJobEnum(NULL, (BYTE **)&l, MAX_PREFERRED_LENGTH, &n, &t, &h)) return -1;
    for (i = 0; i < n; i++) hit |= l[i].JobId == id;
    if (l) NetApiBufferFree(l);
    return hit;
}
static void run(void)
{
    SECURITY_DESCRIPTOR sd; SECURITY_ATTRIBUTES sa = {sizeof(sa), &sd, FALSE}; SYSTEMTIME st; HANDLE h[3]; DWORD id[3], r, i, minute, late;
    WCHAR exe[MAX_PATH], cmd[MAX_PATH + 20], name[40]; char what[40]; int early, n[3];
    InitializeSecurityDescriptor(&sd, SECURITY_DESCRIPTOR_REVISION); SetSecurityDescriptorDacl(&sd, TRUE, NULL, FALSE);
    GetModuleFileName(NULL, exe, MAX_PATH);
    /* At least 15 seconds ahead, and on the same day. */
    for (;;) { GetLocalTime(&st); if (st.wHour * 60 + st.wMinute < 24 * 60 - 3) break; Sleep(1000); }
    minute = st.wHour * 60 + st.wMinute + (st.wSecond < 45 ? 1 : 2);
    for (i = 0; i < 3; i++) {
        AT_INFO in = {minute * 60000, 0, 0, JOB_NONINTERACTIVE, cmd};
        if (i == 1) { in.DaysOfMonth = 1u << (st.wDay - 1); in.Flags |= JOB_RUN_PERIODICALLY; }
        if (i == 2) in.DaysOfMonth = 1u << (st.wDay == 15 ? 19 : 14); /* the 15th, or the 20th */
        counter_name(name, i); h[i] = CreateSemaphore(&sa, 0, 9, name);
        wsprintf(cmd, L"%s fired %d", exe, i);
        r = NetScheduleJobAdd(NULL, (BYTE *)&in, &id[i]); sprintf(what, "add %lu", i); if (!say(h[i] && !r, what, "r=%lu", r)) return;
    }
    /* Until just before the minute nothing may start. */
    do { Sleep(200); GetLocalTime(&st); } while (st.wHour * 60 + st.wMinute < minute - 1 || (st.wHour * 60 + st.wMinute == minute - 1 && st.wSecond < 57));
    early = starts(h[0]) + starts(h[1]); say(!early, "not early", "%d", early);
    r = WaitForMultipleObjects(2, h, TRUE, 30000); GetLocalTime(&st); late = (st.wHour * 60 + st.wMinute - minute) * 60 + st.wSecond;
    say(!r, "started", "wait=%lu", r); printf("seconds after the minute: %lu\n", late);
    Sleep(5000);
    for (i = 0; i < 3; i++) n[i] = starts(h[i]);
    say(!n[0] && !n[1], "once", "%d %d more", n[0], n[1]); say(!n[2], "other day", "%d", n[2]);
    say(listed(id[0]) == 0, "single job gone", "%d", listed(id[0])); say(listed(id[1]) == 1 && listed(id[2]) == 1, "others kept", "%d %d", listed(id[1]), listed(id[2]));
    for (i = r = 0; i < 3; i++) NetScheduleJobDel(NULL, id[i], id[i]);
    say(!listed(id[1]) && !listed(id[2]), "deleted", "%d %d", listed(id[1]), listed(id[2]));
}
int main(int argc, char **argv)
{
    if (argc > 2 && !strcmp(argv[1], "fired")) {
        WCHAR name[40]; HANDLE h; counter_name(name, atoi(argv[2]));
        h = OpenSemaphore(SEMAPHORE_MODIFY_STATE, FALSE, name); return !h || !ReleaseSemaphore(h, 1, NULL);
    }
    if (argc > 1 && !strcmp(argv[1], "run")) run();
    printf("probe done\n"); return 0;
}
