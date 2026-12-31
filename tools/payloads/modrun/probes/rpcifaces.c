/* The RPC interfaces with pointer-sized integers (32 bits on the wire on every machine), called through
 * the public API: svcctl, atsvc, pnp, seclogon, winspool. rpcifaces32 is the same as a 32-bit program,
 * which talks to 64-bit services. Usage: rpcifaces services|jobs|devices|logon|printers|settings|printjob */
#define UNICODE
#define _UNICODE
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <winspool.h>
#include <winsvc.h>
#include <setupapi.h>
#include <dbt.h>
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
static DWORD state(SC_HANDLE s, DWORD want)
{
    SERVICE_STATUS st = {0}; int i;
    for (i = 0; i < 60; i++) { if (!QueryServiceStatus(s, &st)) return 0; if (st.dwCurrentState == want) break; Sleep(500); }
    return st.dwCurrentState;
}
static void services(void)
{
    static const WCHAR *names[] = {L"Spooler", L"seclogon"}; int i; SERVICE_STATUS st; char what[60];
    SC_HANDLE m = OpenSCManager(NULL, NULL, SC_MANAGER_ALL_ACCESS);
    if (!say(m != NULL, "manager", "err=%lu", GetLastError())) return;
    for (i = 0; i < 2; i++) {
        SC_HANDLE s = OpenService(m, names[i], SERVICE_ALL_ACCESS); BOOL ok; DWORD x, e = GetLastError();
        sprintf(what, "%ls open", names[i]); if (!say(s != NULL, what, "err=%lu", e)) continue;
        if (state(s, SERVICE_RUNNING) != SERVICE_RUNNING) { StartService(s, 0, NULL); state(s, SERVICE_RUNNING); }
        ok = ControlService(s, SERVICE_CONTROL_STOP, &st); e = GetLastError(); x = state(s, SERVICE_STOPPED);
        sprintf(what, "%ls stop", names[i]); say(ok && x == SERVICE_STOPPED, what, "%d err=%lu state=%lu", ok, e, x);
        ok = StartService(s, 0, NULL); e = GetLastError(); x = state(s, SERVICE_RUNNING);
        sprintf(what, "%ls start", names[i]); say(ok && x == SERVICE_RUNNING, what, "%d err=%lu state=%lu", ok, e, x);
        CloseServiceHandle(s);
    }
}
static void jobs(void)
{
    AT_INFO in = {13 * 3600000 + 37 * 60000, 1 | 1 << 14, 1 << 2, 0, (WCHAR *)L"rpcifaces.exe /x"}, *one = NULL; AT_ENUM *l = NULL;
    DWORD id = 0, n = 0, t = 0, h = 0, r, i; BOOL hit = FALSE;
    r = NetScheduleJobAdd(NULL, (BYTE *)&in, &id); if (!say(r == 0, "add", "r=%lu", r)) return;
    r = NetScheduleJobEnum(NULL, (BYTE **)&l, MAX_PREFERRED_LENGTH, &n, &t, &h);
    for (i = 0; !r && i < n; i++) if (l[i].JobId == id) hit = l[i].JobTime == in.JobTime && l[i].DaysOfMonth == in.DaysOfMonth && l[i].DaysOfWeek == in.DaysOfWeek && !wcscmp(l[i].Command, in.Command);
    say(r == 0 && hit, "enum", "r=%lu n=%lu same=%d", r, n, hit);
    r = NetScheduleJobGetInfo(NULL, id, (BYTE **)&one);
    say(r == 0 && one->JobTime == in.JobTime && !wcscmp(one->Command, in.Command), "get", "r=%lu", r);
    r = NetScheduleJobDel(NULL, id, id); say(r == 0, "delete", "r=%lu", r);
}
static void devices(void)
{
    SP_DEVINFO_DATA d = {sizeof(d)}; WCHAR id[300]; DWORD n = 0, named = 0; HDEVNOTIFY h; BOOL ok;
    DEV_BROADCAST_DEVICEINTERFACE f = {sizeof(f), DBT_DEVTYP_DEVICEINTERFACE};
    HWND w = CreateWindow(L"STATIC", L"rpcifaces", 0, 0, 0, 9, 9, NULL, NULL, NULL, NULL);
    HDEVINFO s = SetupDiGetClassDevs(NULL, NULL, NULL, DIGCF_ALLCLASSES | DIGCF_PRESENT);
    while (SetupDiEnumDeviceInfo(s, n, &d)) { named += SetupDiGetDeviceInstanceId(s, &d, id, 300, NULL) && wcschr(id, '\\'); n++; }
    say(n > 3 && named == n, "list", "devices=%lu named=%lu", n, named);
    h = RegisterDeviceNotification(w, &f, DEVICE_NOTIFY_WINDOW_HANDLE | DEVICE_NOTIFY_ALL_INTERFACE_CLASSES);
    if (!say(h != NULL, "register", "err=%lu", GetLastError())) return;
    ok = UnregisterDeviceNotification(h); say(ok, "unregister", "err=%lu", GetLastError());
}
static void logon(void)
{
    USER_INFO_1 u = {0}; STARTUPINFO si = {sizeof(si)}; PROCESS_INFORMATION pi = {0}; DWORD r, c = 0xdead, w = 9; BOOL ok;
    WCHAR cmd[] = L"cmd.exe /c exit 7", root[4] = L"C:\\"; GetEnvironmentVariable(L"SystemDrive", root, 3); root[2] = '\\';
    u.usri1_name = (WCHAR *)L"rpcifaces"; u.usri1_password = (WCHAR *)L"Rpc5-pass.word"; u.usri1_priv = USER_PRIV_USER; u.usri1_flags = UF_SCRIPT | UF_NORMAL_ACCOUNT;
    r = NetUserAdd(NULL, 1, (BYTE *)&u, NULL); if (!say(r == 0, "user", "r=%lu", r)) return;
    ok = CreateProcessWithLogonW(u.usri1_name, L".", u.usri1_password, 0, NULL, cmd, CREATE_NO_WINDOW, NULL, root, &si, &pi); r = GetLastError();
    if (say(ok, "start", "err=%lu", r)) {
        w = WaitForSingleObject(pi.hProcess, 30000); GetExitCodeProcess(pi.hProcess, &c);
        say(w == 0 && c == 7, "process handle", "wait=%lu exit=%lu", w, c);
        say(GetThreadId(pi.hThread) == pi.dwThreadId, "thread handle", "id=%lu", GetThreadId(pi.hThread));
    }
    NetUserDel(NULL, u.usri1_name);
}
static void *info(BOOL (WINAPI *f)(HANDLE, DWORD, BYTE *, DWORD, DWORD *), HANDLE p, DWORD level)
{
    DWORD n = 0; BYTE *b; f(p, level, NULL, 0, &n); if (!n || !(b = calloc(1, n))) return NULL; return f(p, level, b, n, &n) ? b : NULL;
}
/* The first local printer. */
static HANDLE printer(PRINTER_INFO_2 **i)
{
    PRINTER_DEFAULTS pd = {NULL, NULL, PRINTER_ALL_ACCESS}; DWORD n = 0, c = 0; HANDLE p = NULL; BYTE *b; BOOL ok;
    EnumPrinters(PRINTER_ENUM_LOCAL, NULL, 2, NULL, 0, &n, &c); b = calloc(1, n + 1); ok = EnumPrinters(PRINTER_ENUM_LOCAL, NULL, 2, b, n, &n, &c);
    if (!say(ok && c, "printers", "%d n=%lu err=%lu", ok, c, GetLastError())) return NULL;
    ok = OpenPrinter(((PRINTER_INFO_2 *)b)->pPrinterName, &p, &pd); if (!say(ok, "open", "err=%lu", GetLastError())) return NULL;
    *i = info(GetPrinter, p, 2); say(*i && !wcscmp((*i)->pPrinterName, ((PRINTER_INFO_2 *)b)->pPrinterName) && (*i)->pDevMode, "get", "err=%lu", GetLastError());
    return *i ? p : NULL;
}
static void printers(void)
{
    BYTE *b; DWORD n = 0, c = 0, e; BOOL ok; PRINTER_INFO_2 *i;
    /* the port calls carry an HWND; the service has to answer, not the RPC layer (1700-1799) */
    ok = DeletePort(NULL, GetDesktopWindow(), (WCHAR *)L"rpcifaces:"); e = GetLastError(); say(!ok && e && (e < 1700 || e > 1799), "no such port", "%d err=%lu", ok, e);
    EnumPorts(NULL, 2, NULL, 0, &n, &c); b = calloc(1, n + 1); ok = EnumPorts(NULL, 2, b, n, &n, &c); say(ok && c, "ports", "%d n=%lu", ok, c);
    n = c = 0; EnumPrinterDrivers(NULL, NULL, 2, NULL, 0, &n, &c); b = calloc(1, n + 1); ok = EnumPrinterDrivers(NULL, NULL, 2, b, n, &n, &c); say(ok && c, "drivers", "%d n=%lu", ok, c);
    printer(&i);
}
static void settings(void)
{
    PRINTER_INFO_2 *i, *j; WCHAR *old; short copies; BOOL ok; DWORD e; HANDLE p = printer(&i);
    if (!p || !i->pDevMode) return;
    old = i->pComment; copies = i->pDevMode->dmCopies;
    i->pComment = (WCHAR *)L"rpcifaces comment"; i->pDevMode->dmCopies = 3; i->pDevMode->dmFields |= DM_COPIES;
    ok = SetPrinter(p, 2, (BYTE *)i, 0); e = GetLastError(); say(ok, "set", "err=%lu", e); j = info(GetPrinter, p, 2);
    say(j && j->pComment && !wcscmp(j->pComment, i->pComment), "comment", "not the one that was set");
    say(j && j->pDevMode && j->pDevMode->dmCopies == 3, "copies", "%d", j && j->pDevMode ? j->pDevMode->dmCopies : -1);
    i->pComment = old ? old : (WCHAR *)L""; i->pDevMode->dmCopies = copies; SetPrinter(p, 2, (BYTE *)i, 0);
}
static void printjob(void)
{
    DOC_INFO_1 doc = {(WCHAR *)L"rpcifaces page", NULL, (WCHAR *)L"RAW"}; PRINTER_INFO_2 *i; JOB_INFO_2 *q; DWORD id, e, n = 0, w = 0; BOOL ok; HANDLE p = printer(&i);
    if (!p) return;
    SetPrinter(p, 0, NULL, PRINTER_CONTROL_PAUSE);
    id = StartDocPrinter(p, 1, (BYTE *)&doc); e = GetLastError();
    if (say(id != 0, "start", "err=%lu", e)) {
        ok = StartPagePrinter(p) && WritePrinter(p, (void *)"hello", 5, &w) && EndPagePrinter(p) && EndDocPrinter(p); say(ok && w == 5, "page", "%d written=%lu err=%lu", ok, w, GetLastError());
        GetJob(p, id, 2, NULL, 0, &n); q = calloc(1, n + 1); ok = GetJob(p, id, 2, (BYTE *)q, n, &n); say(ok && q->pDocument && !wcscmp(q->pDocument, doc.pDocName), "job", "%d err=%lu", ok, GetLastError());
        ok = SetJob(p, id, 0, NULL, JOB_CONTROL_DELETE); say(ok, "delete", "err=%lu", GetLastError());
    }
    SetPrinter(p, 0, NULL, PRINTER_CONTROL_RESUME);
}
int main(int c, char **v)
{
    static const struct { const char *name; void (*run)(void); } parts[] = {{"services", services}, {"jobs", jobs}, {"devices", devices}, {"logon", logon}, {"printers", printers}, {"settings", settings}, {"printjob", printjob}};
    unsigned i;
    for (i = 0; i < ARRAYSIZE(parts); i++) if (c < 2 || !strcmp(v[1], parts[i].name)) { if (c < 2) printf("[%s]\n", parts[i].name); parts[i].run(); }
    printf("probe done\n"); return 0;
}
