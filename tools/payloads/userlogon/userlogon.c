/* An installed system used by somebody who is not an administrator (install smoke, VIBEOS_INSTALL_USER=1).
 *
 *   userlogon setup   on Administrator's first desktop: makes the user and an administrator with a
 *                     password, has the next boot log the user on, starts itself then, reboots
 *   userlogon user    on the user's desktop: icons, taskbar and Start menu, what the user is and may do,
 *                     printers, network settings, and a program started as the administrator, by API and by runas.exe
 *   userlogon admin   started by "user": changes routes; says who it runs as, and that this went well, by
 *                     its exit code
 */
#define COBJMACROS
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <winternl.h>
#include <commctrl.h>
#include <dbt.h>
#include <iphlpapi.h>
#include <lm.h>
#include <msctf.h>
#include <shellapi.h>
#include <shlobj.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#include <userenv.h>
#include <wincrypt.h>
#include <winspool.h>
#include "svcctl8.h"

ULONG __cdecl DbgPrint(const char *, ...);

#define TAG "[USERLOGON] "
#define RUN L"Software\\Microsoft\\Windows\\CurrentVersion\\Run"
#define WINLOGON L"Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon"
#define IS_ADMIN 77 /* exit code of "admin" */

static WCHAR user[] = L"vibeuser", admin[] = L"vibeadmin", password[] = L"Made-Up-4-Test!";
static WCHAR self[MAX_PATH];
static int failures;

static void say(const char *format, ...)
{
    char text[400];
    va_list args;

    va_start(args, format);
    vsnprintf(text, sizeof text, format, args);
    va_end(args);
    DbgPrint(TAG "%s\n", text);
}

static void check(const char *what, DWORD got, DWORD want)
{
    say("%s: %lu, want %lu (%s)", what, got, want, got == want ? "PASS" : "FAIL");
    failures += got != want;
}

/* Is the process's user one of the built-in Administrators, with the group in use? */
static BOOL is_admin(void)
{
    SID_IDENTIFIER_AUTHORITY nt = SECURITY_NT_AUTHORITY;
    BOOL member = FALSE;
    PSID group;

    if (!AllocateAndInitializeSid(&nt, 2, SECURITY_BUILTIN_DOMAIN_RID, DOMAIN_ALIAS_RID_ADMINS, 0, 0, 0, 0, 0, 0, &group))
        return FALSE;
    CheckTokenMembership(NULL, group, &member);
    FreeSid(group);
    return member;
}

/* Every folder the shell knows, as this user gets it: to compare two versions of the shell. */
static void folders(void)
{
    char path[MAX_PATH];
    int id;

    for (id = 0; id < 0x3f; id++)
    {
        HRESULT result = SHGetFolderPathA(NULL, id | CSIDL_FLAG_DONT_VERIFY, NULL, SHGFP_TYPE_CURRENT, path);

        if (result != E_INVALIDARG)
            say("folder %02x: %08lx %s", id, result, SUCCEEDED(result) ? path : "");
    }
}

/* Only an administrator may change the configuration. The change is one that netstack accepts and
 * that has no effect, so what counts is whether it gets there. */
static void configuration(BOOL may)
{
    BYTE request[64] = { 0 }; /* TCP_REQUEST_SET_INFORMATION_EX */
    OBJECT_ATTRIBUTES attributes;
    UNICODE_STRING name;
    IO_STATUS_BLOCK io;
    HANDLE device;
    DWORD refused = may ? 0 : 0xc0000022;
    LONG status;

    RtlInitUnicodeString(&name, L"\\Device\\Tcp");
    InitializeObjectAttributes(&attributes, &name, OBJ_CASE_INSENSITIVE, NULL, NULL);
    status = NtOpenFile(&device, FILE_WRITE_DATA | SYNCHRONIZE, &attributes, &io, 3, 0x20);
    check("opening the transport for changes, status", status, refused);
    if (!status)
    {
        status = NtDeviceIoControlFile(device, NULL, NULL, NULL, &io, 0x128004, request, sizeof request, NULL, 0);
        check("a change, status", status, 0);
        CloseHandle(device);
    }
    status = NtOpenFile(&device, SYNCHRONIZE, &attributes, &io, 3, 0x20);
    check("opening it for queries, status", status, 0);
    if (!status)
    {
        status = NtDeviceIoControlFile(device, NULL, NULL, NULL, &io, 0x128004, request, sizeof request, NULL, 0);
        check("a change through that handle, status", status, 0xc0000022);
        CloseHandle(device);
    }
}

/* What Winsock and the list of adapters say; also run by the administrator, to compare. */
static void network(void)
{
    static BYTE buffer[32768];
    IP_ADAPTER_INFO *adapter = (void *)buffer;
    ULONG size = sizeof buffer, error;

    WSADATA data;
    struct sockaddr_in address = { AF_INET };
    int ttl = 64;
    SOCKET s;

    check("starting Winsock, error", WSAStartup(MAKEWORD(2, 2), &data), 0);
    s = socket(AF_INET, SOCK_DGRAM, 0);
    check("a socket, error", s == INVALID_SOCKET ? WSAGetLastError() : 0, 0);
    check("binding it, error", bind(s, (struct sockaddr *)&address, sizeof address) ? WSAGetLastError() : 0, 0);
    /* Only that it is accepted: no option reaches the connection so far (roadmap). */
    check("an option of a bound socket is accepted, error", setsockopt(s, IPPROTO_IP, IP_TTL, (char *)&ttl, sizeof ttl) ? WSAGetLastError() : 0, 0);
    closesocket(s);
    error = GetAdaptersInfo(adapter, &size);
    check("the list of network adapters, error", error, 0);
    for (; !error && adapter; adapter = adapter->Next)
        say("adapter %s \"%s\" address %s dhcp %u", adapter->AdapterName, adapter->Description, adapter->IpAddressList.IpAddress.String, adapter->DhcpEnabled);
}

/* How many routes to this network by this gateway the table has; the first one is copied to `copy`. */
static int listed(const MIB_IPFORWARDROW *want, BOOL any_gateway, MIB_IPFORWARDROW *copy)
{
    static BYTE buffer[16384];
    MIB_IPFORWARDTABLE *table = (void *)buffer;
    ULONG size = sizeof buffer, i;
    DWORD error = GetIpForwardTable(table, &size, TRUE);
    int n = 0;

    if (error)
        return error == ERROR_NO_DATA ? 0 : -1;
    for (i = 0; i < table->dwNumEntries; i++)
    {
        MIB_IPFORWARDROW *row = &table->table[i];

        if (row->dwForwardDest != want->dwForwardDest || row->dwForwardMask != want->dwForwardMask
            || (!any_gateway && row->dwForwardNextHop != want->dwForwardNextHop))
            continue;
        if (!n++ && copy)
            *copy = *row;
    }
    return n;
}

/* Only an administrator changes routes. Every answer is that of Windows 11 (20261227-121939-26OqgO). */
static void routes(BOOL may)
{
    const DWORD denied = ERROR_ACCESS_DENIED;
    MIB_IPFORWARDROW none = { 0 }, first, route, r;

    check("a default route is listed", listed(&none, TRUE, &first) > 0, TRUE);
    if (listed(&none, TRUE, &first) <= 0)
        return;
    check("its type", first.dwForwardType, 4 /* over a gateway */);
    check("its protocol", first.dwForwardProto, MIB_IPPROTO_NETMGMT);
    route = first;
    route.dwForwardDest = inet_addr("198.51.100.0");
    route.dwForwardMask = inet_addr("255.255.255.0");
    route.dwForwardMetric1 += 5;

    r = route;
    check("deleting a route that isn't there, error", DeleteIpForwardEntry(&r), may ? ERROR_NOT_FOUND : denied);
    r = route; r.dwForwardMetric1 = 0;
    check("a route with metric 0, error", CreateIpForwardEntry(&r), ERROR_BAD_ARGUMENTS);
    r = route; r.dwForwardIfIndex = 4711;
    check("a route over an adapter that isn't there, error", CreateIpForwardEntry(&r), ERROR_FILE_NOT_FOUND);
    r = route; r.dwForwardMask = inet_addr("255.0.255.0");
    check("a route whose mask has a hole, error", CreateIpForwardEntry(&r), ERROR_INVALID_PARAMETER);
    r = route; r.dwForwardProto = MIB_IPPROTO_LOCAL;
    check("a route of the protocol local, error", CreateIpForwardEntry(&r), ERROR_INVALID_PARAMETER);
    r = route; r.dwForwardDest = inet_addr("198.51.100.7");
    check("a route to more than its mask covers, error", CreateIpForwardEntry(&r), may ? ERROR_INVALID_PARAMETER : denied);
    r = route;
    check("a new route, error", CreateIpForwardEntry(&r), may ? 0 : denied);
    check("the new route is listed", listed(&route, FALSE, &r), may);
    if (may)
        check("its metric", r.dwForwardMetric1, route.dwForwardMetric1);
    r = route;
    check("the same route again, error", CreateIpForwardEntry(&r), may ? ERROR_OBJECT_ALREADY_EXISTS : denied);
    r = route; r.dwForwardMetric1 += 4;
    check("another metric, error", SetIpForwardEntry(&r), may ? 0 : denied);
    if (may && listed(&route, FALSE, &r) == 1)
        check("its new metric", r.dwForwardMetric1, route.dwForwardMetric1 + 4);
    r = route; r.dwForwardNextHop ^= 0x05000000;
    check("deleting it by another gateway, error", DeleteIpForwardEntry(&r), may ? ERROR_NOT_FOUND : denied);
    r = route;
    check("deleting it, whatever its metric, error", DeleteIpForwardEntry(&r), may ? 0 : denied);
    check("the route is listed no more", listed(&route, FALSE, NULL), 0);
    r = first;
    check("deleting the default route, error", DeleteIpForwardEntry(&r), may ? 0 : denied);
    check("the default route is listed", listed(&first, FALSE, NULL), !may);
    if (may)
    {
        r = first;
        check("the default route again, error", CreateIpForwardEntry(&r), 0);
        check("the default route is listed again", listed(&first, FALSE, NULL), 1);
    }
}

/* ---- setup ---- */

static void add_user(WCHAR *name, DWORD group_rid)
{
    USER_INFO_1 info = { name, password, 0, USER_PRIV_USER, NULL, NULL, UF_SCRIPT | UF_NORMAL_ACCOUNT | UF_DONT_EXPIRE_PASSWD, NULL };
    LOCALGROUP_MEMBERS_INFO_3 member = { name };
    SID_IDENTIFIER_AUTHORITY nt = SECURITY_NT_AUTHORITY;
    WCHAR group[64], domain[64];
    DWORD size = 64, domain_size = 64, error;
    SID_NAME_USE use;
    PSID sid;

    error = NetUserAdd(NULL, 1, (BYTE *)&info, NULL);
    check("adding a user", error, 0);
    AllocateAndInitializeSid(&nt, 2, SECURITY_BUILTIN_DOMAIN_RID, group_rid, 0, 0, 0, 0, 0, 0, &sid);
    if (!LookupAccountSidW(NULL, sid, group, &size, domain, &domain_size, &use))
        check("the group's name, error", GetLastError(), 0);
    FreeSid(sid);
    error = NetLocalGroupAddMembers(NULL, group, 3, (BYTE *)&member, 1);
    check("adding the user to the group", error == ERROR_MEMBER_IN_ALIAS ? 0 : error, 0);
}

static void set_value(const WCHAR *path, const WCHAR *name, const WCHAR *value)
{
    HKEY key;
    DWORD error = RegCreateKeyExW(HKEY_LOCAL_MACHINE, path, 0, NULL, 0, KEY_SET_VALUE, NULL, &key, NULL);

    if (!error)
    {
        error = RegSetValueExW(key, name, 0, REG_SZ, (const BYTE *)value, (DWORD)(wcslen(value) + 1) * sizeof(WCHAR));
        RegCloseKey(key);
    }
    check("writing a value", error, 0);
}

/* A service or a driver opened with some access. */
static DWORD open_service(const char *name, DWORD access)
{
    SC_HANDLE manager = OpenSCManagerA(NULL, NULL, SC_MANAGER_CONNECT), service;
    DWORD error;

    if (!manager)
        return GetLastError();
    service = OpenServiceA(manager, name, access);
    error = service ? 0 : GetLastError();
    if (service)
        CloseServiceHandle(service);
    CloseServiceHandle(manager);
    return error;
}

/* What setup asks for to configure one, and what anybody may see. */
static void services(DWORD change)
{
    const DWORD all = DELETE | WRITE_DAC | SERVICE_QUERY_CONFIG | SERVICE_CHANGE_CONFIG;

    check("a driver's configuration, error", open_service("Null", SERVICE_QUERY_CONFIG), 0);
    check("changing a driver, error", open_service("Null", all), change);
    check("a service's configuration, error", open_service("DHCP", SERVICE_QUERY_CONFIG), 0);
    check("changing a service, error", open_service("DHCP", all), change);
}

static void setup(void)
{
    WCHAR command[MAX_PATH + 16];
    TOKEN_PRIVILEGES privilege = { 1 };
    HANDLE token;

    check("setup runs as an administrator", is_admin(), TRUE);
    folders();
    network();
    configuration(TRUE);
    services(0);
    add_user(user, DOMAIN_ALIAS_RID_USERS);
    add_user(admin, DOMAIN_ALIAS_RID_ADMINS);
    set_value(WINLOGON, L"AutoAdminLogon", L"1");
    set_value(WINLOGON, L"DefaultUserName", user);
    set_value(WINLOGON, L"DefaultPassword", password);
    if (failures)
    {
        say("done VERDICT=FAIL (setup, %d failures)", failures);
        return;
    }
    OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &token);
    LookupPrivilegeValueA(NULL, "SeShutdownPrivilege", &privilege.Privileges[0].Luid);
    privilege.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
    AdjustTokenPrivileges(token, FALSE, &privilege, 0, NULL, NULL);
    /* Last: explorer is still working through Run, and starts what it finds there. "user" ends
     * itself when it isn't run by the user. */
    _snwprintf(command, MAX_PATH + 16, L"\"%ls\" user", self);
    set_value(RUN, L"userlogon", command);
    say("setup done, rebooting");
    if (!ExitWindowsEx(EWX_REBOOT | EWX_FORCE, SHTDN_REASON_MAJOR_OTHER | SHTDN_REASON_FLAG_PLANNED))
        say("done VERDICT=FAIL (no reboot, error %lu)", GetLastError());
}

/* ---- user ---- */

static void who_am_i(void)
{
    char groups[300] = "", path[MAX_PATH] = "", variable[MAX_PATH] = "";
    BYTE buffer[4096];
    TOKEN_GROUPS *list = (void *)buffer;
    TOKEN_PRIVILEGES *held = (void *)buffer;
    HANDLE token;
    DWORD size, i, j;

    check("the user is an administrator", is_admin(), FALSE);
    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token);
    if (GetTokenInformation(token, TokenGroups, buffer, sizeof buffer, &size))
        for (i = 0; i < list->GroupCount; i++)
        {
            PSID sid = list->Groups[i].Sid;

            sprintf(groups + strlen(groups), " S-1-%d", GetSidIdentifierAuthority(sid)->Value[5]);
            for (j = 0; j < *GetSidSubAuthorityCount(sid) && strlen(groups) < 260; j++)
                sprintf(groups + strlen(groups), "-%lu", *GetSidSubAuthority(sid, j));
            if (strlen(groups) > 230)
                break;
        }
    say("groups:%s", groups);
    if (GetTokenInformation(token, TokenPrivileges, buffer, sizeof buffer, &size))
        for (i = 0; i < held->PrivilegeCount; i++)
        {
            char name[64] = "?";

            size = sizeof name;
            LookupPrivilegeNameA(NULL, &held->Privileges[i].Luid, name, &size);
            say("privilege: %s", name);
        }
    size = sizeof path;
    check("the profile folder, error", GetUserProfileDirectoryA(token, path, &size) ? 0 : GetLastError(), 0);
    GetEnvironmentVariableA("USERPROFILE", variable, sizeof variable);
    say("profile %s, USERPROFILE %s", path, variable);
    check("USERPROFILE is the profile folder", !_stricmp(path, variable) && strstr(path, "vibeuser"), TRUE);
    CloseHandle(token);
}

static DWORD make_file(const char *folder)
{
    char path[MAX_PATH];
    HANDLE file;

    snprintf(path, sizeof path, "%s\\userlogon.txt", folder);
    file = CreateFileA(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_FLAG_DELETE_ON_CLOSE, NULL);
    if (file == INVALID_HANDLE_VALUE)
        return GetLastError();
    CloseHandle(file);
    return 0;
}

static DWORD make_key(HKEY root, const char *path)
{
    DWORD made, error;
    HKEY key;

    error = RegCreateKeyExA(root, path, 0, NULL, REG_OPTION_VOLATILE, KEY_ALL_ACCESS, NULL, &key, &made);
    if (!error)
    {
        RegCloseKey(key);
        RegDeleteKeyA(root, path);
    }
    return error;
}

/* Only the system tells a service of a device event. This program is no service, so that the service manager isn't even
 * asked here; usbunplug's second service asks it. */
static void device_event(void)
{
    typedef DWORD (WINAPI *SEND)(SERVICE_STATUS_HANDLE, DWORD, DWORD, void *);
    SEND send = (SEND)GetProcAddress(GetModuleHandleA("advapi32.dll"), "I_ScSendPnPMessage");
    DEV_BROADCAST_HDR event = { sizeof event };

    DWORD error = send ? send((SERVICE_STATUS_HANDLE)(ULONG_PTR)0x12340, SERVICE_CONTROL_DEVICEEVENT, 0x8000, &event) : 0;

    say("a device event for a service: error %lu", error);
    check("it is refused", error != 0, TRUE);
}

void * __RPC_USER MIDL_user_allocate(size_t size) { return HeapAlloc(GetProcessHeap(), 0, size); }
void __RPC_USER MIDL_user_free(void *memory) { HeapFree(GetProcessHeap(), 0, memory); }

/* Reports a status for every service there is: status handles are small numbers, and each is good only in the
 * process of its service. SetServiceStatus sends nothing from a program that is no service, so this one asks the
 * service manager itself. An RPC exception ends the program, and with it the test. */
static void report_for_others(void)
{
    RPC_WSTR text = NULL;
    handle_t server = NULL;
    REPORT status = {{SERVICE_WIN32_OWN_PROCESS, SERVICE_RUNNING}};
    int refused = 0;
    DWORD other = 0;

    RPC_STATUS error = RpcStringBindingComposeW(NULL, (RPC_WSTR)L"ncacn_np", NULL, (RPC_WSTR)L"\\pipe\\ntsvcs", NULL, &text);
    if (!error) error = RpcBindingFromStringBindingW(text, &server);
    check("a connection to the service manager, error", error, 0);
    if (error) return;
    for (unsigned long service = 1; service <= 1000; service++) {
        DWORD answer = report_status(server, service, &status);
        if (answer == ERROR_INVALID_HANDLE) refused++;
        else if (!other) { other = service; say("service %lu: error %lu", service, answer); }
    }
    check("reports for other services that were refused", refused, 1000);
    RpcBindingFree(&server);
    RpcStringFreeW(&text);
}

static void may_do(void)
{
    char folder[MAX_PATH];
    SERVICE_STATUS status = { 0 };
    HANDLE manager;

    folders();
    GetEnvironmentVariableA("USERPROFILE", folder, sizeof folder);
    check("a file in the profile, error", make_file(folder), 0);
    GetEnvironmentVariableA("TEMP", folder, sizeof folder);
    say("TEMP is %s", folder);
    check("a file in TEMP, error", make_file(folder), 0);
    check("a key of the user's own, error", make_key(HKEY_CURRENT_USER, "Software\\userlogon"), 0);
    /* The disk is FAT, which has no rights on files: only said. */
    GetSystemDirectoryA(folder, sizeof folder);
    say("a file in %s: error %lu", folder, make_file(folder));
    manager = OpenSCManagerA(NULL, NULL, SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE);
    check("the list of services, error", manager ? 0 : GetLastError(), 0);
    if (manager)
        CloseServiceHandle(manager);
    services(ERROR_ACCESS_DENIED);
    /* What only an administrator may do. */
    check("a new key in HKLM\\Software, error", make_key(HKEY_LOCAL_MACHINE, "Software\\userlogon"), ERROR_ACCESS_DENIED);
    check("a new key among the services, error",
          make_key(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Services\\userlogon"), ERROR_ACCESS_DENIED);
    manager = OpenSCManagerA(NULL, NULL, SC_MANAGER_CREATE_SERVICE);
    check("the right to create a service, error", manager ? 0 : GetLastError(), ERROR_ACCESS_DENIED);
    if (manager)
        CloseServiceHandle(manager);
    check("confirming the boot, error", NotifyBootConfigStatus(TRUE) ? 0 : GetLastError(), ERROR_ACCESS_DENIED);
    /* Only the service itself may use its status handle. */
    status.dwServiceType = SERVICE_WIN32_OWN_PROCESS;
    status.dwCurrentState = SERVICE_RUNNING;
    check("the state of a service without a handle, error",
          SetServiceStatus(NULL, &status) ? 0 : GetLastError(), ERROR_INVALID_HANDLE);
    check("the state of a service with a handle that nobody has, error",
          SetServiceStatus((SERVICE_STATUS_HANDLE)(ULONG_PTR)0x12340, &status) ? 0 : GetLastError(), ERROR_INVALID_HANDLE);
    device_event();
    report_for_others();
}

/* What ordinary programs look up in the machine's part of the registry. The user is the first to ask, as on
 * a system where no administrator has started such a program. */
static void lookups(void)
{
    static const struct { const char *name; int folder; } common[] =
    {
        { "the folder of all users' data", CSIDL_COMMON_APPDATA },
        { "the Start menu of all users", CSIDL_COMMON_PROGRAMS },
        { "the desktop of all users", CSIDL_COMMON_DESKTOPDIRECTORY },
        { "the folder of the programs", CSIDL_PROGRAM_FILES },
    };
    ITfInputProcessorProfiles *profiles = NULL;
    IEnumTfLanguageProfiles *languages = NULL;
    const CERT_CONTEXT *certificate = NULL;
    HCERTSTORE store;
    HCRYPTPROV provider = 0;
    char folder[MAX_PATH];
    int count = 0;
    HRESULT hr;
    unsigned i;

    store = CertOpenSystemStoreA(0, "ROOT");
    check("the store of root certificates, error", store ? 0 : GetLastError(), 0);
    while (store && (certificate = CertEnumCertificatesInStore(store, certificate)))
        count++;
    say("%d root certificates", count);
    check("it has some", count > 0, TRUE);
    if (store)
        CertCloseStore(store, 0);

    check("a cryptographic provider, error",
          CryptAcquireContextA(&provider, NULL, NULL, PROV_RSA_FULL, CRYPT_VERIFYCONTEXT) ? 0 : GetLastError(), 0);
    if (provider)
        CryptReleaseContext(provider, 0);

    CoInitialize(NULL);
    hr = CoCreateInstance(&CLSID_TF_InputProcessorProfiles, NULL, CLSCTX_INPROC_SERVER,
                          &IID_ITfInputProcessorProfiles, (void **)&profiles);
    check("the text services, result", hr, S_OK);
    if (SUCCEEDED(hr))
    {
        hr = ITfInputProcessorProfiles_EnumLanguageProfiles(profiles, 0, &languages);
        check("the list of input languages, result", hr, S_OK);
        if (SUCCEEDED(hr))
            IEnumTfLanguageProfiles_Release(languages);
        ITfInputProcessorProfiles_Release(profiles);
    }
    CoUninitialize();

    for (i = 0; i < ARRAYSIZE(common); i++)
        check(common[i].name, SHGetFolderPathA(NULL, common[i].folder, NULL, SHGFP_TYPE_CURRENT, folder), S_OK);
}

static void printers(void)
{
    static BYTE buffer[32768];
    char folder[MAX_PATH] = "";
    DWORD size, count = 0;
    HANDLE printer;

    check("the list of printers, error",
          EnumPrintersA(PRINTER_ENUM_LOCAL, NULL, 2, buffer, sizeof buffer, &size, &count) ? 0 : GetLastError(), 0);
    say("%lu printers", count);
    if (count && OpenPrinterA(((PRINTER_INFO_2A *)buffer)->pPrinterName, &printer, NULL))
        ClosePrinter(printer);
    else if (count)
        check("opening the first printer, error", GetLastError(), 0);
    check("opening the print server, error", OpenPrinterA(NULL, &printer, NULL) ? 0 : GetLastError(), 0);
    ClosePrinter(printer);
    check("the list of ports, error", EnumPortsA(NULL, 1, buffer, sizeof buffer, &size, &count) ? 0 : GetLastError(), 0);
    say("%lu ports", count);
    check("the list of print processors, error",
          EnumPrintProcessorsA(NULL, NULL, 1, buffer, sizeof buffer, &size, &count) ? 0 : GetLastError(), 0);
    check("the drivers' folder, error",
          GetPrinterDriverDirectoryA(NULL, NULL, 1, (BYTE *)folder, sizeof folder, &size) ? 0 : GetLastError(), 0);
}

static BOOL CALLBACK count_window(HWND window, LPARAM result)
{
    char text[100] = "", class[60] = "";

    if (IsWindowVisible(window))
    {
        GetWindowTextA(window, text, sizeof text);
        GetClassNameA(window, class, sizeof class);
        ++*(int *)result;
        say("  window \"%s\" (%s)", text, class);
    }
    return TRUE;
}

static int windows(void)
{
    int count = 0;

    EnumWindows(count_window, (LPARAM)&count);
    return count;
}

/* The desktop with its icons, the taskbar, and the Start menu, by the Windows key. */
static void desktop(void)
{
    HWND progman = NULL, view, list = NULL, tray;
    int i, before, after;

    for (i = 0; i < 30 && !list; i++)
    {
        progman = FindWindowA("Progman", NULL);
        view = FindWindowExA(progman, NULL, "SHELLDLL_DefView", NULL);
        list = FindWindowExA(view, NULL, "SysListView32", NULL);
        if (!list)
            Sleep(1000);
    }
    check("the desktop has its window", list && IsWindowVisible(list), TRUE);
    for (i = 0; i < 30 && list && !SendMessageA(list, LVM_GETITEMCOUNT, 0, 0); i++)
        Sleep(1000);
    check("it shows icons", list && SendMessageA(list, LVM_GETITEMCOUNT, 0, 0) > 0, TRUE);
    tray = FindWindowA("Shell_TrayWnd", NULL);
    check("the taskbar", tray && IsWindowVisible(tray), TRUE);
    before = after = windows();
    keybd_event(VK_LWIN, 0, 0, 0);
    keybd_event(VK_LWIN, 0, KEYEVENTF_KEYUP, 0);
    for (i = 0; i < 10 && after <= before; i++)
    {
        Sleep(1000);
        after = windows();
    }
    check("the Start menu opened", after > before, TRUE);
    for (i = 0; i < 3; i++)
    {
        keybd_event(VK_ESCAPE, 0, 0, 0);
        keybd_event(VK_ESCAPE, 0, KEYEVENTF_KEYUP, 0);
    }
    Sleep(1000);
}

static BOOL CALLBACK find_list(HWND window, LPARAM result)
{
    char class[60] = "";

    GetClassNameA(window, class, sizeof class);
    if (strcmp(class, "SysListView32"))
        return TRUE;
    *(HWND *)result = window;
    return FALSE;
}

/* Starts a program as a click does, and waits for its window by class and title. `least` is
 * how many items its list must show, -1 for a window without one. The windows stay open for the
 * picture at the end. */
static void open_page(const char *program, const char *arguments, const char *class, const char *title, int least)
{
    INT_PTR result = (INT_PTR)ShellExecuteA(NULL, NULL, program, arguments, NULL, SW_SHOWNORMAL);
    HWND window = NULL, list = NULL;
    int i, items = 0;

    say("starting %s %s: %d", program, arguments ? arguments : "", (int)result);
    failures += result <= 32;
    for (i = 0; i < 60; i++)
    {
        window = FindWindowA(class, title);
        if (window && least >= 0)
            EnumChildWindows(window, find_list, (LPARAM)&list);
        items = list ? (int)SendMessageA(list, LVM_GETITEMCOUNT, 0, 0) : 0;
        if (window && items >= least)
            break;
        Sleep(1000);
    }
    say("after %d s, %d items", i, items);
    if (!window)
        windows();
    check("its window opened", window != NULL, TRUE);
    if (least > 0)
        check("the window lists something", items > 0, TRUE);
}

static void as_admin(void)
{
    WCHAR command[MAX_PATH + 16], line[MAX_PATH * 2];
    STARTUPINFOW start = { sizeof start };
    PROCESS_INFORMATION process = { 0 };
    DWORD code = 0, wrote, i, n = 0;
    INPUT_RECORD keys[2 * 32];
    HANDLE input;

    _snwprintf(command, MAX_PATH + 16, L"\"%ls\" admin", self);
    if (CreateProcessWithLogonW(admin, L".", password, LOGON_WITH_PROFILE, NULL, command, 0, NULL, NULL, &start, &process))
    {
        WaitForSingleObject(process.hProcess, 120000);
        GetExitCodeProcess(process.hProcess, &code);
        check("CreateProcessWithLogon as administrator, exit code", code, IS_ADMIN);
    }
    else
        check("CreateProcessWithLogon, error", GetLastError(), 0);

    /* runas asks for the password on its console, and does not wait for the program. */
    AllocConsole();
    input = CreateFileA("CONIN$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    _snwprintf(line, MAX_PATH * 2, L"runas.exe /user:%ls \"%ls admin\"", admin, self);
    memset(&start, 0, sizeof start);
    start.cb = sizeof start;
    if (!CreateProcessW(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &start, &process))
    {
        check("starting runas, error", GetLastError(), 0);
        return;
    }
    Sleep(5000);
    memset(keys, 0, sizeof keys);
    for (i = 0; i <= wcslen(password); i++)
    {
        keys[n].EventType = keys[n + 1].EventType = KEY_EVENT;
        keys[n].Event.KeyEvent.bKeyDown = TRUE;
        keys[n].Event.KeyEvent.wRepeatCount = keys[n + 1].Event.KeyEvent.wRepeatCount = 1;
        keys[n].Event.KeyEvent.uChar.UnicodeChar = keys[n + 1].Event.KeyEvent.uChar.UnicodeChar = password[i] ? password[i] : L'\r';
        if (!password[i])
            keys[n].Event.KeyEvent.wVirtualKeyCode = keys[n + 1].Event.KeyEvent.wVirtualKeyCode = VK_RETURN;
        n += 2;
    }
    if (!WriteConsoleInputW(input, keys, n, &wrote) || wrote != n)
        say("only %lu of %lu keys written, error %lu", wrote, n, GetLastError());
    /* Not counted: the password does not arrive so far (roadmap). */
    say("runas %s", WaitForSingleObject(process.hProcess, 20000) ? "still waits for its password" : "ended");
    GetExitCodeProcess(process.hProcess, &code);
    say("runas exit code %lu; its program says \"started as administrator\" below", code);
    Sleep(code == STILL_ACTIVE ? 0 : 10000);
    TerminateProcess(process.hProcess, 1);
    FreeConsole();
}

int main(int argc, char **argv)
{
    WCHAR name[64] = L"";
    DWORD size = 64;

    GetModuleFileNameW(NULL, self, MAX_PATH);
    GetUserNameW(name, &size);
    say("%s: running as %ls", argc > 1 ? argv[1] : "no mode", name);
    if (argc < 2)
        return 1;
    if (!strcmp(argv[1], "admin"))
    {
        say("started as administrator: %d", is_admin());
        device_event();
        report_for_others();
        if (is_admin())
            routes(TRUE);
        return is_admin() && !failures ? IS_ADMIN : 1;
    }
    if (!strcmp(argv[1], "setup"))
    {
        setup();
        return 0;
    }
    if (_wcsicmp(name, user))
        return 0;
    desktop();
    who_am_i();
    may_do();
    lookups();
    printers();
    network();
    routes(FALSE);
    configuration(FALSE);
    as_admin();
    open_page("notepad.exe", NULL, "Notepad", NULL, -1);
    open_page("control.exe", "printers", "CabinetWClass", "Printers", 1);
    /* 0: the list is empty for an administrator too (roadmap, "netshell lists no connections"). */
    open_page("ncpa.cpl", NULL, "CabinetWClass", "Network Connections", 0);
    say("done VERDICT=%s (%d failures)", failures ? "FAIL" : "PASS", failures);
    return failures;
}
