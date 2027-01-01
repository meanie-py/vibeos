/* ProcessPrng fills any size and always returns TRUE, for a program with few rights too. Each case is a
 * process of its own, so that its first call has to get its seed. Every line says ok on Windows 11. */
#include <windows.h>
#include <winternl.h>
#include <sddl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *, ...);

#define TAG "[PRNG] "

static BOOL (WINAPI *prng)(BYTE *, SIZE_T);
static BOOLEAN (WINAPI *generate)(void *, ULONG);
static const char *who = "main";
static int bad;

static void say(int ok, const char *format, ...)
{
    char text[300];
    va_list args;

    va_start(args, format);
    vsnprintf(text, sizeof text, format, args);
    va_end(args);
    bad += !ok;
    printf(TAG "%s: %s %s\n", who, text, ok ? "ok" : "WRONG");
    fflush(stdout);
    DbgPrint(TAG "%s: %s %s\n", who, text, ok ? "ok" : "WRONG");
}

/* Whether the bytes look filled: no 32 in a row are still 0xA5. */
static int filled(const BYTE *p, SIZE_T size)
{
    SIZE_T i, same = 0;

    for (i = 0; i < size; i++)
    {
        same = p[i] == 0xA5 ? same + 1 : 0;
        if (same == 32)
            return 0;
    }
    return 1;
}

static void sizes(void)
{
    static const SIZE_T list[] = { 1, 31, 64, 4096, 65537, 0x100000, 0x100001, 5000000 };
    SIZE_T room = 5000000 + 64;
    BYTE *p = VirtualAlloc(NULL, room, MEM_COMMIT, PAGE_READWRITE);
    int i;

    for (i = 0; i < (int)(sizeof list / sizeof *list); i++)
    {
        SIZE_T n = list[i], k, over = 0;
        BOOL r;

        memset(p, 0xA5, room);
        r = prng(p, n);
        for (k = n; k < n + 64; k++)
            over += p[k] != 0xA5;
        say(r == TRUE && filled(p, n) && !over, "%lu bytes: returns %d", (ULONG)n, r);
    }
    memset(p, 0xA5, 64);
    i = prng(p, 0);
    say(i == TRUE && p[0] == 0xA5, "no bytes: returns %d", i);
    VirtualFree(p, 0, MEM_RELEASE);
}

/* More than 4 GB in one call. The same 64 MB stand behind each piece but the last. */
static void large(void)
{
#ifdef _WIN64
    const SIZE_T piece = 64 << 20, tail = 1 << 20;
    HANDLE body = CreateFileMappingW(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, (DWORD)piece, NULL);
    HANDLE end = CreateFileMappingW(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, (DWORD)tail, NULL);
    BYTE *base = VirtualAlloc(NULL, 65 * piece, MEM_RESERVE, PAGE_NOACCESS);
    DWORD start;
    BOOL r;
    int i, mapped = 1;

    VirtualFree(base, 0, MEM_RELEASE);
    for (i = 0; i < 64; i++)
        mapped &= MapViewOfFileEx(body, FILE_MAP_WRITE, 0, 0, piece, base + i * piece) != NULL;
    mapped &= MapViewOfFileEx(end, FILE_MAP_WRITE, 0, 0, tail, base + 64 * piece) != NULL;
    if (!base || !mapped)
    {
        say(0, "cannot map more than 4 GB: %lu", GetLastError());
        return;
    }
    memset(base, 0xA5, piece);
    memset(base + 64 * piece, 0xA5, tail);
    start = GetTickCount();
    r = prng(base, 64 * piece + tail);
    start = GetTickCount() - start;
    say(r == TRUE && filled(base, piece) && filled(base + 64 * piece, tail), "4097 MB: returns %d", r);
    printf(TAG "4097 MB took %lu ms\n", start);
    DbgPrint(TAG "4097 MB took %lu ms\n", start);
#endif
}

/* The rights each case takes away, after the DLL is loaded and before the first call. */
static int set_level(const WCHAR *sid)
{
    TOKEN_MANDATORY_LABEL label = { { NULL, SE_GROUP_INTEGRITY } };
    HANDLE token;

    return OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_DEFAULT, &token) &&
           ConvertStringSidToSidW(sid, &label.Label.Sid) &&
           SetTokenInformation(token, TokenIntegrityLevel, &label, sizeof label + GetLengthSid(label.Label.Sid));
}

static int act_restricted(const WCHAR *sid)
{
    SID_AND_ATTRIBUTES only = { 0 };
    HANDLE token, less, copy;

    return OpenProcessToken(GetCurrentProcess(), TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY, &token) &&
           ConvertStringSidToSidW(sid, &only.Sid) &&
           CreateRestrictedToken(token, DISABLE_MAX_PRIVILEGE, 0, NULL, 0, NULL, 1, &only, &less) &&
           DuplicateTokenEx(less, TOKEN_IMPERSONATE | TOKEN_QUERY, NULL, SecurityImpersonation, TokenImpersonation, &copy) &&
           SetThreadToken(NULL, copy);
}

#define BIG ((1 << 20) + 1)

static const char *const cases[] = {
    "plain", "low level", "untrusted level", "acts restricted", "acts with a null restriction", "acts as anonymous",
    "RtlGenRandom, null restriction", "RtlGenRandom, anonymous",
};

static int child(int which)
{
    UNICODE_STRING name;
    OBJECT_ATTRIBUTES attributes;
    IO_STATUS_BLOCK io;
    HANDLE device = NULL;
    BYTE buffer[64], *big;
    LONG status;
    int set = 1, i, good;
    BOOL r;

    who = cases[which];
    switch (which)
    {
    case 1: set = set_level(L"S-1-16-4096"); break;
    case 2: set = set_level(L"S-1-16-0"); break;
    case 3: set = act_restricted(L"S-1-5-12"); break;
    case 4: case 6: set = act_restricted(L"S-1-0-0"); break;
    case 5: case 7: set = ImpersonateAnonymousToken(GetCurrentThread()); break;
    }
    if (!set)
        say(0, "cannot take the rights away: %lu", GetLastError());

    RtlInitUnicodeString(&name, L"\\Device\\KsecDD");
    InitializeObjectAttributes(&attributes, &name, OBJ_CASE_INSENSITIVE, NULL, NULL);
    status = NtOpenFile(&device, FILE_READ_DATA | SYNCHRONIZE, &attributes, &io,
                        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, FILE_SYNCHRONOUS_IO_NONALERT);
    printf(TAG "%s: opening the source gives %08lx\n", who, status);
    fflush(stdout);
    DbgPrint(TAG "%s: opening the source gives %08lx\n", who, status);

    memset(buffer, 0xA5, sizeof buffer);
    r = which < 6 ? prng(buffer, sizeof buffer) : generate(buffer, sizeof buffer);
    say(r == TRUE && filled(buffer, sizeof buffer), "the first call returns %d", r);

    /* A new seed is due after each megabyte. */
    big = VirtualAlloc(NULL, BIG, MEM_COMMIT, PAGE_READWRITE);
    for (i = good = 0; i < 4; i++)
    {
        memset(big, 0xA5, BIG);
        r = which < 6 ? prng(big, BIG) : generate(big, BIG);
        good += r == TRUE && filled(big, BIG);
    }
    say(good == 4, "%d of 4 calls for more than 1 MB", good);
    return bad;
}

static void note(const char *what, LARGE_INTEGER from, int times)
{
    LARGE_INTEGER to, second;
    ULONG each;

    QueryPerformanceCounter(&to);
    QueryPerformanceFrequency(&second);
    each = (ULONG)((to.QuadPart - from.QuadPart) * 1000000 / second.QuadPart / times);
    printf(TAG "%s: %lu microseconds each\n", what, each);
    DbgPrint(TAG "%s: %lu microseconds each\n", what, each);
}

/* What a new program's first random bytes cost beyond later ones: getting and setting up the seed.
 * Where advapi32 gets it while it loads, that time is part of the start, and this is close to 0. */
static int first_call(void)
{
    LARGE_INTEGER from, middle, to, second;
    BYTE buffer[64];

    QueryPerformanceFrequency(&second);
    QueryPerformanceCounter(&from);
    generate(buffer, sizeof buffer);
    QueryPerformanceCounter(&middle);
    generate(buffer, sizeof buffer);
    QueryPerformanceCounter(&to);
    return (int)(((middle.QuadPart - from.QuadPart) - (to.QuadPart - middle.QuadPart)) * 1000000 / second.QuadPart);
}

static int by_size(const void *a, const void *b)
{
    return *(const int *)a - *(const int *)b;
}

static void first_calls(const char *path)
{
    char command[MAX_PATH + 8];
    int took[101], i, n = 0;

    sprintf(command, "\"%s\" first", path);
    for (i = 0; i < 101; i++)
    {
        STARTUPINFOA start = { sizeof start };
        PROCESS_INFORMATION info;
        DWORD code;

        if (!CreateProcessA(NULL, command, NULL, NULL, FALSE, 0, NULL, NULL, &start, &info))
            continue;
        WaitForSingleObject(info.hProcess, 60000);
        if (GetExitCodeProcess(info.hProcess, &code))
            took[n++] = (int)code;
        CloseHandle(info.hThread);
        CloseHandle(info.hProcess);
    }
    qsort(took, n, sizeof *took, by_size);
    if (!n)
        return;
    printf(TAG "the seed in a new program: median %d, a tenth take over %d microseconds (%d programs)\n", took[n / 2], took[n * 9 / 10], n);
    DbgPrint(TAG "the seed in a new program: median %d, a tenth take over %d microseconds (%d programs)\n", took[n / 2], took[n * 9 / 10], n);
}

/* What a seed costs, and what starting a program that loads advapi32 costs. */
static void times(const char *path)
{
    BYTE seed[48];
    char command[MAX_PATH + 8];
    LARGE_INTEGER from;
    int i, round;

    for (round = 0; round < 3; round++)
    {
        QueryPerformanceCounter(&from);
        for (i = 0; i < 1000; i++)
        {
            UNICODE_STRING name;
            OBJECT_ATTRIBUTES attributes;
            IO_STATUS_BLOCK io;
            HANDLE device;

            RtlInitUnicodeString(&name, L"\\Device\\KsecDD");
            InitializeObjectAttributes(&attributes, &name, OBJ_CASE_INSENSITIVE, NULL, NULL);
            if (NtOpenFile(&device, FILE_READ_DATA | SYNCHRONIZE, &attributes, &io, 7, FILE_SYNCHRONOUS_IO_NONALERT) < 0)
                continue;
            NtDeviceIoControlFile(device, NULL, NULL, NULL, &io, 0x390008, NULL, 0, seed, sizeof seed);
            NtClose(device);
        }
        note("a seed from the source", from, 1000);

        sprintf(command, "\"%s\" start", path);
        QueryPerformanceCounter(&from);
        for (i = 0; i < 50; i++)
        {
            STARTUPINFOA start = { sizeof start };
            PROCESS_INFORMATION info;

            if (!CreateProcessA(NULL, command, NULL, NULL, FALSE, 0, NULL, NULL, &start, &info))
                continue;
            WaitForSingleObject(info.hProcess, 60000);
            CloseHandle(info.hThread);
            CloseHandle(info.hProcess);
        }
        note("a program from start to end", from, 50);
    }
}

int main(int argc, char **argv)
{
    char path[MAX_PATH], command[MAX_PATH + 8];
    int i;

    if (argc > 1 && !strcmp(argv[1], "start"))
        return 0;
    prng = (void *)GetProcAddress(LoadLibraryW(L"bcryptprimitives.dll"), "ProcessPrng");
    generate = (void *)GetProcAddress(LoadLibraryW(L"advapi32.dll"), "SystemFunction036");
    if (!prng || !generate)
        say(0, "no ProcessPrng or RtlGenRandom: %lu", GetLastError());
    else if (argc > 1 && !strcmp(argv[1], "first"))
        return first_call();
    else if (argc > 1)
        return child(atoi(argv[1]));
    else
    {
        GetModuleFileNameA(NULL, path, sizeof path);
        for (i = 0; i < (int)(sizeof cases / sizeof *cases); i++)
        {
            STARTUPINFOA start = { sizeof start };
            PROCESS_INFORMATION info;
            DWORD code = 99;

            sprintf(command, "\"%s\" %d", path, i);
            if (!CreateProcessA(NULL, command, NULL, NULL, FALSE, 0, NULL, NULL, &start, &info))
            {
                say(0, "cannot start the case: %lu", GetLastError());
                continue;
            }
            WaitForSingleObject(info.hProcess, 60000);
            GetExitCodeProcess(info.hProcess, &code);
            say(!code, "%s: exit code %lx", cases[i], code);
        }
        first_calls(path);
        times(path);
        sizes();
        large();
    }
    printf(TAG "done VERDICT=%s\n", bad ? "FAIL" : "PASS");
    DbgPrint(TAG "done VERDICT=%s\n", bad ? "FAIL" : "PASS");
    return bad != 0;
}
