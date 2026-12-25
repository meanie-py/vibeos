/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     ntdll exports newer than Server 2003: Rtl, Ldr, Etw and WinSqm
 *
 * The expected values are what Windows 11 26300 returns, 64-bit and 32-bit.
 */

#include "precomp.h"
#include <winnls.h>
#include <winuser.h>

static HMODULE Ntdll;

#define LOAD(ret, conv, name, args) \
    ret (conv *p##name) args = (void *)GetProcAddress(Ntdll, #name); \
    ok(p##name != NULL, #name " is missing\n"); \
    if (p##name)

static void TestSmall(void)
{
    {
        LOAD(PCWSTR, NTAPI, RtlGetNtSystemRoot, (void))
        {
            WCHAR Windows[MAX_PATH];
            GetSystemWindowsDirectoryW(Windows, MAX_PATH);
            ok(!_wcsicmp(pRtlGetNtSystemRoot(), Windows), "got %ls, not %ls\n", pRtlGetNtSystemRoot(), Windows);
        }
    }
    {
        LOAD(BOOLEAN, NTAPI, RtlIsMultiSessionSku, (void))
        {
            BOOLEAN Multi = pRtlIsMultiSessionSku();
            ok(Multi == ((*(volatile ULONG *)0x7FFE02F0 >> 8) & 1), "got %d\n", Multi);
        }
    }
    {
        LOAD(void, NTAPI, RtlFlushHeaps, (void))
        {
            void *Block = HeapAlloc(GetProcessHeap(), 0, 100);
            pRtlFlushHeaps();
            ok(HeapValidate(GetProcessHeap(), 0, NULL), "heap is damaged\n");
            HeapFree(GetProcessHeap(), 0, Block);
        }
    }
    {
        LOAD(LONG, NTAPI, RtlReportException, (EXCEPTION_RECORD *, CONTEXT *, ULONG))
        {
            EXCEPTION_RECORD Record = { EXCEPTION_ACCESS_VIOLATION };
            CONTEXT Context;
            LONG Status;
            RtlCaptureContext(&Context);
            Status = pRtlReportException(&Record, &Context, 0x20);
            ok(Status == (LONG)0xC000000D, "unknown flag: %08lx\n", Status);
            /* With an error reporting service, 0 */
            Status = pRtlReportException(&Record, &Context, 0);
            ok(Status == (LONG)0xC0000080 || broken(Status == 0), "no service: %08lx\n", Status);
        }
    }
}

static void TestSid(void)
{
    LOAD(LONG, __cdecl, RtlInitializeSidEx, (PSID, SID_IDENTIFIER_AUTHORITY *, UCHAR, ...))
    {
        SID_IDENTIFIER_AUTHORITY Authority = { { 1, 2, 3, 4, 5, 6 } };
        static const UCHAR Counts[] = { 0, 1, 2, 5, 6, 15 };
        union { BYTE Bytes[80]; ULONG Words[20]; } Sid;
        int i, k;

        for (i = 0; i < _countof(Counts); i++)
        {
            LONG Status;
            memset(&Sid, 0xCC, sizeof(Sid));
            Status = pRtlInitializeSidEx(&Sid, &Authority, Counts[i], 101, 102, 103, 104, 105, 106, 107, 108,
                                         109, 110, 111, 112, 113, 114, 115);
            ok(Status == 0, "%d: %08lx\n", Counts[i], Status);
            ok(Sid.Bytes[0] == 1 && Sid.Bytes[1] == Counts[i], "%d: header %02x %02x\n", Counts[i], Sid.Bytes[0], Sid.Bytes[1]);
            ok(!memcmp(Sid.Bytes + 2, &Authority, 6), "%d: authority\n", Counts[i]);
            for (k = 0; k < 18; k++)
            {
                ULONG Expected = k < Counts[i] ? 101 + k : 0xCCCCCCCC;
                ok(Sid.Words[2 + k] == Expected, "%d: subauthority %d is %lx\n", Counts[i], k, Sid.Words[2 + k]);
            }
        }
        memset(&Sid, 0xCC, sizeof(Sid));
        ok(pRtlInitializeSidEx(&Sid, &Authority, 16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16) == (LONG)0xC000000D, "16 accepted\n");
        ok(Sid.Bytes[0] == 0xCC, "written\n");
    }
}

static void TestDeviceFamily(void)
{
    LOAD(LONG, NTAPI, RtlConvertDeviceFamilyInfoToString, (ULONG *, ULONG *, PWSTR, PWSTR))
    {
        static const struct { ULONG Family, Form; LONG Status; } Cases[] =
        {
            { 0, 0, 0xC0000023 }, { 31, 16, 0xC0000023 }, { 32, 15, 0xC0000023 }, { 32, 16, 0 }, { 200, 200, 0 },
        };
        int i;
        for (i = 0; i < _countof(Cases); i++)
        {
            WCHAR Family[100] = L"", Form[100] = L"";
            ULONG FamilySize = Cases[i].Family, FormSize = Cases[i].Form;
            LONG Status = pRtlConvertDeviceFamilyInfoToString(&FamilySize, &FormSize, Family, Form);
            ok(Status == Cases[i].Status, "%d: %08lx\n", i, Status);
            ok(FamilySize == 32 && FormSize == 16, "%d: sizes %lu %lu\n", i, FamilySize, FormSize);
            ok(!wcscmp(Family, Status ? L"" : L"Windows.Desktop"), "%d: %ls\n", i, Family);
            ok(!wcscmp(Form, Status ? L"" : L"Unknown"), "%d: %ls\n", i, Form);
        }
    }
}

static void TestPackage(void)
{
    LOAD(LONG, NTAPI, RtlQueryPackageIdentity, (HANDLE, PWSTR, SIZE_T *, PWSTR, SIZE_T *, BOOLEAN *))
    {
        static const struct { LONG_PTR Handle; LONG Status; } Cases[] =
        {
            { 0, 0xC0000008 }, { -1, 0xC0000024 }, { -4, 0xC0000225 }, { -5, 0xC0000225 }, { -6, 0xC0000225 },
        };
        WCHAR Name[300];
        SIZE_T Size = 600;
        HANDLE Token;
        LONG Status;
        int i;

        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &Token);
        Status = pRtlQueryPackageIdentity(Token, Name, &Size, NULL, NULL, NULL);
        ok(Status == (LONG)0xC0000225, "own token: %08lx\n", Status);
        ok(Size == 600, "size %lu\n", (ULONG)Size);
        CloseHandle(Token);
        for (i = 0; i < _countof(Cases); i++)
        {
            /* The thread has no token of its own (-5) */
            Status = pRtlQueryPackageIdentity((HANDLE)Cases[i].Handle, Name, &Size, NULL, NULL, NULL);
            ok(Status == Cases[i].Status || (Cases[i].Handle == -5 && Status == (LONG)0xC000007C),
               "%d: %08lx\n", (int)Cases[i].Handle, Status);
        }
    }
}

static void TestDecompress(void)
{
    LOAD(LONG, NTAPI, RtlDecompressBufferEx, (USHORT, void *, ULONG, void *, ULONG, ULONG *, void *))
    {
        LONG (NTAPI *pRtlCompressBuffer)(USHORT, void *, ULONG, void *, ULONG, ULONG, ULONG *, void *) =
            (void *)GetProcAddress(Ntdll, "RtlCompressBuffer");
        LONG (NTAPI *pRtlGetCompressionWorkSpaceSize)(USHORT, ULONG *, ULONG *) =
            (void *)GetProcAddress(Ntdll, "RtlGetCompressionWorkSpaceSize");
        static BYTE Plain[8192], Packed[16384], Out[8192];
        ULONG Buffer, Fragment, Length = 0, Final = 0, i;
        void *Work;
        LONG Status;

        for (i = 0; i < sizeof(Plain); i++) Plain[i] = (BYTE)(i / 7 % 13);
        Status = pRtlGetCompressionWorkSpaceSize(COMPRESSION_FORMAT_LZNT1, &Buffer, &Fragment);
        ok(Status == 0, "%08lx\n", Status);
        Work = HeapAlloc(GetProcessHeap(), 0, Buffer + Fragment);
        Status = pRtlCompressBuffer(COMPRESSION_FORMAT_LZNT1, Plain, sizeof(Plain), Packed, sizeof(Packed), 4096, &Length, Work);
        ok(Status == 0, "%08lx\n", Status);
        Status = pRtlDecompressBufferEx(COMPRESSION_FORMAT_LZNT1, Out, sizeof(Out), Packed, Length, &Final, Work);
        ok(Status == 0 && Final == sizeof(Out) && !memcmp(Plain, Out, sizeof(Out)), "%08lx, %lu bytes\n", Status, Final);
        memset(Out, 0, sizeof(Out));
        Status = pRtlDecompressBufferEx(COMPRESSION_FORMAT_LZNT1, Out, sizeof(Out), Packed, Length, &Final, NULL);
        ok(Status == 0 && !memcmp(Plain, Out, sizeof(Out)), "no workspace: %08lx\n", Status);
        for (i = 0; i < 2; i++)
        {
            Status = pRtlDecompressBufferEx((USHORT)i, Out, sizeof(Out), Packed, Length, &Final, Work);
            ok(Status == (LONG)0xC000000D, "format %lu: %08lx\n", i, Status);
        }
        HeapFree(GetProcessHeap(), 0, Work);
    }
}

static void TestEthernet(void)
{
    static const struct { const char *Text; int End; BOOL Good; } Cases[] =
    {
        { "01-23-45-67-89-ab", 17, TRUE }, { "01:23:45:67:89:AB", 17, TRUE }, { "01-23:45-67-89-ab", 17, TRUE },
        { "01-23-45-67-89-abx", 17, TRUE }, { "0123456789ab", 2 }, { "01-23-45-67-89", 14 }, { "1-2-3-4-5-6", 2 },
        { "01-23-45-67-89-ab-cd", 17 }, { "01-23-45-67-89-ab:", 17 }, { "01-23-45-67-89-1ab", 17 },
        { "0g-23-45-67-89-ab", 1 }, { "", 0 }, { " 01-23-45-67-89-ab", 0 }, { "01-23-45-67-89-", 15 },
        { "0123.4567.89ab", 2 }, { "01--23-45-67-89", 4 }, { "01-23-45-67-89-a", 16 }, { "-01-23-45-67-89", 1 },
    };
    static const BYTE Address[6] = { 0x01, 0x23, 0x45, 0x67, 0x89, 0xAB }, Unwritten[6] = { 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC };
    BYTE Out[6];
    int i;

    {
        LOAD(LONG, NTAPI, RtlEthernetStringToAddressA, (const char *, const char **, void *))
        for (i = 0; i < _countof(Cases); i++)
        {
            const char *End = NULL;
            LONG Status;
            memset(Out, 0xCC, 6);
            Status = pRtlEthernetStringToAddressA(Cases[i].Text, &End, Out);
            ok(Status == (Cases[i].Good ? 0 : (LONG)0xC000000D), "'%s': %08lx\n", Cases[i].Text, Status);
            ok(End == Cases[i].Text + Cases[i].End, "'%s': stopped at %d\n", Cases[i].Text, (int)(End - Cases[i].Text));
            ok(!memcmp(Out, Cases[i].Good ? Address : Unwritten, 6), "'%s': wrong address\n", Cases[i].Text);
        }
    }
    {
        LOAD(LONG, NTAPI, RtlEthernetStringToAddressW, (PCWSTR, PCWSTR *, void *))
        for (i = 0; i < _countof(Cases); i++)
        {
            WCHAR Text[40];
            PCWSTR End = NULL;
            LONG Status;
            MultiByteToWideChar(CP_ACP, 0, Cases[i].Text, -1, Text, 40);
            memset(Out, 0xCC, 6);
            Status = pRtlEthernetStringToAddressW(Text, &End, Out);
            ok(Status == (Cases[i].Good ? 0 : (LONG)0xC000000D), "'%s': %08lx\n", Cases[i].Text, Status);
            ok(End == Text + Cases[i].End, "'%s': stopped at %d\n", Cases[i].Text, (int)(End - Text));
            ok(!memcmp(Out, Cases[i].Good ? Address : Unwritten, 6), "'%s': wrong address\n", Cases[i].Text);
        }
    }
    {
        LOAD(char *, NTAPI, RtlEthernetAddressToStringA, (const void *, char *))
        {
            char Text[40] = "", *End = pRtlEthernetAddressToStringA(Address, Text);
            ok(!strcmp(Text, "01-23-45-67-89-AB"), "'%s'\n", Text);
            ok(End == Text + 17, "end %d\n", (int)(End - Text));
        }
    }
    {
        LOAD(PWSTR, NTAPI, RtlEthernetAddressToStringW, (const void *, PWSTR))
        {
            WCHAR Text[40] = L"", *End = pRtlEthernetAddressToStringW(Address, Text);
            ok(!wcscmp(Text, L"01-23-45-67-89-AB"), "'%ls'\n", Text);
            ok(End == Text + 17, "end %d\n", (int)(End - Text));
        }
    }
}

static ULONG (NTAPI *pActivity)(ULONG, GUID *);

static DWORD WINAPI OtherThread(void *Unused)
{
    static const GUID Zero;
    GUID Id;
    memset(&Id, 0xCC, sizeof(Id));
    ok(pActivity(1, &Id) == 0 && !memcmp(&Id, &Zero, sizeof(Id)), "another thread sees the id\n");
    return 0;
}

static void TestEtw(void)
{
    {
        LOAD(ULONG, NTAPI, EtwEventWriteNoRegistration, (const GUID *, const void *, ULONG, void *))
        {
            static const GUID Provider = { 0x12345678, 1, 2, { 3, 4, 5, 6, 7, 8, 9, 10 } };
            ULONG64 Descriptor[2] = { 0, 0 };
            ok(pEtwEventWriteNoRegistration(&Provider, Descriptor, 0, NULL) == 4212, "not ERROR_WMI_ALREADY_DISABLED\n");
            ok(pEtwEventWriteNoRegistration(NULL, Descriptor, 0, NULL) == ERROR_INVALID_PARAMETER, "null provider\n");
        }
    }
    {
        LOAD(ULONG, NTAPI, EtwEventActivityIdControl, (ULONG, GUID *))
        {
            static const GUID Zero, One = { 1 }, Two = { 2 };
            GUID Id, New;
            HANDLE Thread;

            pActivity = pEtwEventActivityIdControl;
            ok(pActivity(0, &Id) == ERROR_INVALID_PARAMETER, "code 0\n");
            ok(pActivity(6, &Id) == ERROR_INVALID_PARAMETER, "code 6\n");
            ok(pActivity(1, NULL) == ERROR_INVALID_PARAMETER, "null\n");
            Id = One;
            ok(pActivity(2, &Id) == 0 && !memcmp(&Id, &One, sizeof(Id)), "set\n");
            Id = Zero;
            ok(pActivity(1, &Id) == 0 && !memcmp(&Id, &One, sizeof(Id)), "get\n");
            Thread = CreateThread(NULL, 0, OtherThread, NULL, 0, NULL);
            WaitForSingleObject(Thread, INFINITE);
            CloseHandle(Thread);
            Id = Two;
            ok(pActivity(4, &Id) == 0 && !memcmp(&Id, &One, sizeof(Id)), "get and set: not the old id\n");
            ok(pActivity(3, &New) == 0 && memcmp(&New, &Zero, sizeof(Id)), "create\n");
            ok(pActivity(1, &Id) == 0 && !memcmp(&Id, &Two, sizeof(Id)), "create has set the id\n");
            ok(pActivity(3, &Id) == 0 && memcmp(&Id, &New, sizeof(Id)), "created the same id twice\n");
            ok(pActivity(5, &Id) == 0 && !memcmp(&Id, &Two, sizeof(Id)), "create and set: not the old id\n");
            ok(pActivity(1, &Id) == 0 && memcmp(&Id, &Two, sizeof(Id)) && memcmp(&Id, &Zero, sizeof(Id)), "create and set: not set\n");
            {
                HMODULE Advapi = LoadLibraryW(L"advapi32.dll");
                ULONG (NTAPI *pEvent)(ULONG, GUID *) = (void *)GetProcAddress(Advapi, "EventActivityIdControl");
                GUID Same;
                ok(pEvent && pEvent(1, &Same) == 0 && !memcmp(&Id, &Same, sizeof(Id)), "advapi32 has another id\n");
            }
        }
    }
}

static void TestSqm(void)
{
    {
        LOAD(BOOL, NTAPI, WinSqmIsOptedIn, (void)) ok(!pWinSqmIsOptedIn(), "opted in\n");
    }
    {
        LOAD(BOOL, NTAPI, WinSqmIsOptedInEx, (ULONG)) ok(!pWinSqmIsOptedInEx(1), "opted in\n");
    }
    {
        LOAD(HANDLE, NTAPI, WinSqmStartSession, (void *, ULONG, ULONG))
            ok(pWinSqmStartSession(NULL, 0, 0) == INVALID_HANDLE_VALUE, "a session\n");
    }
    {
        LOAD(void, NTAPI, WinSqmSetDWORD, (HANDLE, ULONG, ULONG)) pWinSqmSetDWORD(NULL, 1, 2);
    }
    {
        LOAD(void, NTAPI, WinSqmIncrementDWORD, (HANDLE, ULONG, ULONG)) pWinSqmIncrementDWORD(NULL, 1, 2);
    }
    {
        LOAD(void, NTAPI, WinSqmAddToStream, (HANDLE, ULONG, ULONG, void *)) pWinSqmAddToStream(NULL, 1, 0, NULL);
    }
    {
        LOAD(void, NTAPI, WinSqmAddToStreamEx, (HANDLE, ULONG, ULONG, void *, ULONG)) pWinSqmAddToStreamEx(NULL, 1, 0, NULL, 0);
    }
}

static void TestResource(void)
{
    LOAD(LONG, NTAPI, LdrResSearchResource, (HMODULE, ULONG_PTR *, ULONG, ULONG, void **, ULONG_PTR *, PWSTR, ULONG *))
    {
        /* A version resource in U.S. English */
        HMODULE Module = GetModuleHandleW(L"kernel32.dll");
        ULONG_PTR Ids[4] = { 16, 1, 0, 0 };
        HRSRC Found = FindResourceW(Module, MAKEINTRESOURCEW(1), RT_VERSION);
        void *Data = NULL;
        ULONG_PTR Size = 0;
        WCHAR Language[85];
        ULONG Length = 85;
        LONG Status;

        ok(Found != NULL, "no version resource\n");
        Status = pLdrResSearchResource(Module, Ids, 3, 0, &Data, &Size, Language, &Length);
        ok(Status == 0, "%08lx\n", Status);
        ok(Size == SizeofResource(Module, Found), "size %lu\n", (ULONG)Size);
        ok(Data == LockResource(LoadResource(Module, Found)), "data %p\n", Data);
        ok(!Status && !wcscmp(Language, L"en-US") && Length == 6, "language, %lu\n", Length);

        Length = 5;
        Data = NULL;
        Status = pLdrResSearchResource(Module, Ids, 3, 0, &Data, &Size, Language, &Length);
        ok(Status == (LONG)0xC0000023 && Length == 6 && Data != NULL, "short: %08lx, %lu\n", Status, Length);
        Status = pLdrResSearchResource(Module, Ids, 3, 0, NULL, NULL, NULL, NULL);
        ok(Status == 0, "no outputs: %08lx\n", Status);
        Ids[2] = 0x409;
        Status = pLdrResSearchResource(Module, Ids, 3, 0, &Data, &Size, NULL, NULL);
        ok(Status == 0, "en-US: %08lx\n", Status);
        Ids[2] = 0x407;
        Status = pLdrResSearchResource(Module, Ids, 3, 0, &Data, &Size, NULL, NULL);
        ok(Status == (LONG)0xC0000204, "German: %08lx\n", Status);
        Ids[2] = 0;
        Ids[1] = 77;
        Status = pLdrResSearchResource(Module, Ids, 3, 0, &Data, &Size, NULL, NULL);
        ok(Status == (LONG)0xC000008B, "no such name: %08lx\n", Status);
        Ids[0] = 999;
        Status = pLdrResSearchResource(Module, Ids, 3, 0, &Data, &Size, NULL, NULL);
        ok(Status == (LONG)0xC000008A, "no such type: %08lx\n", Status);
        Ids[0] = 16;
        Ids[1] = 1;
        Status = pLdrResSearchResource(Module, Ids, 2, 0, &Data, &Size, NULL, NULL);
        ok(Status == (LONG)0xC00000F1, "two ids: %08lx\n", Status);
        Status = pLdrResSearchResource(Module, Ids, 4, 0, &Data, &Size, NULL, NULL);
        ok(Status == (LONG)0xC00000F2, "four ids: %08lx\n", Status);
        Status = pLdrResSearchResource(NULL, Ids, 3, 0, &Data, &Size, NULL, NULL);
        ok(Status == (LONG)0xC000000D, "no module: %08lx\n", Status);
        Status = pLdrResSearchResource(Module, NULL, 3, 0, &Data, &Size, NULL, NULL);
        ok(Status == (LONG)0xC000000D, "no ids: %08lx\n", Status);
    }
}

/* RtlExitUserProcess ends the process, with its other threads, and sets the exit code */
static void TestExit(void)
{
    WCHAR Command[MAX_PATH + 40];
    STARTUPINFOW Startup = { sizeof(Startup) };
    PROCESS_INFORMATION Process;
    DWORD Code = 0;

    GetModuleFileNameW(NULL, Command + 1, MAX_PATH);
    Command[0] = L'"';
    wcscat(Command, L"\" Win10Exports exit");
    if (!CreateProcessW(NULL, Command, NULL, NULL, FALSE, 0, NULL, NULL, &Startup, &Process))
    {
        ok(0, "CreateProcess: %lu\n", GetLastError());
        return;
    }
    ok(WaitForSingleObject(Process.hProcess, 30000) == WAIT_OBJECT_0, "still running\n");
    GetExitCodeProcess(Process.hProcess, &Code);
    ok(Code == 0x1234567, "exit code %lx\n", Code);
    TerminateProcess(Process.hProcess, 0);
    CloseHandle(Process.hProcess);
    CloseHandle(Process.hThread);
}

static DWORD WINAPI SleepingThread(void *Unused)
{
    Sleep(INFINITE);
    return 0;
}

/* PROCESS_EXTENDED_BASIC_INFORMATION, as pointers: Size, the basic part, Flags. Its length asks
 * for it. Flags: 2 is WoW64, 4 is ended. */
static void CheckExtended(HANDLE Process, ULONG Pid, ULONG Flags, NTSTATUS ExitStatus)
{
    union { ULONG_PTR Field[9]; UCHAR Byte[9 * sizeof(ULONG_PTR)]; } Info;
    static const ULONG Good = 8 * sizeof(ULONG_PTR);
    static const LONG Off[] = { -1, 1, sizeof(ULONG_PTR) };
    BOOL Wow64 = 0xCC;
    ULONG Length = 0xCC, i;
    NTSTATUS Status;

    /* The Size passed in does not matter */
    memset(&Info, 0xCC, sizeof(Info));
    Info.Field[0] = 1;
    Status = NtQueryInformationProcess(Process, ProcessBasicInformation, &Info, Good, &Length);
    ok(Status == STATUS_SUCCESS && Length == Good, "0x%lx, length %lu\n", Status, Length);
    ok(Info.Field[0] == Good, "size %lu\n", (ULONG)Info.Field[0]);
    ok((NTSTATUS)Info.Field[1] == ExitStatus, "exit status 0x%lx\n", (ULONG)Info.Field[1]);
    ok(Info.Field[5] == Pid, "process id %lu, not %lu\n", (ULONG)Info.Field[5], Pid);
    ok((ULONG)Info.Field[7] == Flags, "flags 0x%lx, not 0x%lx\n", (ULONG)Info.Field[7], Flags);

    for (i = 0; i < RTL_NUMBER_OF(Off); i++)
    {
        memset(&Info, 0xCC, sizeof(Info));
        Length = 0xCC;
        Status = NtQueryInformationProcess(Process, ProcessBasicInformation, &Info, Good + Off[i], &Length);
        ok(Status == STATUS_INFO_LENGTH_MISMATCH && Length == 0xCC && Info.Byte[0] == 0xCC,
           "%ld: 0x%lx, length %lu, 0x%x\n", Off[i], Status, Length, Info.Byte[0]);
    }

    ok(IsWow64Process(Process, &Wow64) && Wow64 == !!(Flags & 2), "IsWow64Process: %d\n", Wow64);
}

/* A native process has no WoW64 machine, 0. A NULL handle counts as a native process. */
static void TestProcessMachines(void)
{
    NTSTATUS (NTAPI *pMachines)(HANDLE, PUSHORT, PUSHORT) = (void *)GetProcAddress(Ntdll, "RtlWow64GetProcessMachines");
    USHORT (NTAPI *pCurrent)(void) = (void *)GetProcAddress(Ntdll, "RtlWow64GetCurrentMachine");
    NTSTATUS (NTAPI *pSupported)(USHORT, PBOOLEAN) = (void *)GetProcAddress(Ntdll, "RtlWow64IsWowGuestMachineSupported");
    static const USHORT Guests[] = { 0, 0x14C, 0x1C4, 0x8664, 0xAA64, 0x1C0, 0x1234 };
    static const PCWSTR Children[] = { L"System32", L"Sysnative", L"SysWOW64" };
    SYSTEM_INFO Info;
    USHORT Native, Self, Process, Machine;
    BOOL Wow64 = FALSE;
    HANDLE Handle;
    NTSTATUS Status;
    ULONG i;

    ok(pMachines && pCurrent && pSupported, "%p %p %p\n", pMachines, pCurrent, pSupported);
    if (!pMachines || !pCurrent || !pSupported) return;

    GetNativeSystemInfo(&Info);
    Native = Info.wProcessorArchitecture == PROCESSOR_ARCHITECTURE_AMD64 ? 0x8664 :
             Info.wProcessorArchitecture == 12 ? 0xAA64 : 0x14C;
    IsWow64Process(GetCurrentProcess(), &Wow64);
    Self = Wow64 ? 0x14C : 0;
    ok(pCurrent() == (Wow64 ? 0x14C : Native), "got 0x%x\n", pCurrent());

#define CHECK(Handle, ExpStatus, ExpProcess, ExpNative) do { \
    Process = Machine = 0xCCCC; \
    Status = pMachines(Handle, &Process, &Machine); \
    ok(Status == (ExpStatus) && Process == (ExpProcess) && Machine == (ExpNative), \
       "line %d: status 0x%lx, process 0x%x, native 0x%x\n", __LINE__, Status, Process, Machine); } while (0)

    CHECK(GetCurrentProcess(), STATUS_SUCCESS, Self, Native);
    CHECK(NULL, STATUS_SUCCESS, 0, Native);
    CHECK((HANDLE)(ULONG_PTR)0x7FF4, STATUS_INVALID_HANDLE, 0xCCCC, 0xCCCC);
    CHECK(GetCurrentThread(), STATUS_OBJECT_TYPE_MISMATCH, 0xCCCC, 0xCCCC);
    Process = 0xCCCC;
    Status = pMachines(GetCurrentProcess(), &Process, NULL);
    ok(Status == STATUS_SUCCESS && Process == Self, "0x%lx 0x%x\n", Status, Process);
    Handle = OpenProcess(0x1000 /* PROCESS_QUERY_LIMITED_INFORMATION */, FALSE, GetCurrentProcessId());
    CHECK(Handle, STATUS_SUCCESS, Self, Native);
    CloseHandle(Handle);
    Handle = OpenProcess(SYNCHRONIZE, FALSE, GetCurrentProcessId());
    CHECK(Handle, STATUS_ACCESS_DENIED, 0xCCCC, 0xCCCC);
    CloseHandle(Handle);

    /* The 64-bit and the 32-bit cmd.exe, running and ended */
    for (i = 0; i < RTL_NUMBER_OF(Children); i++)
    {
        STARTUPINFOW Startup = { sizeof(Startup) };
        PROCESS_INFORMATION Child;
        WCHAR Path[MAX_PATH];
        USHORT Expected = (i == 2 || (i == 0 && Wow64)) ? 0x14C : 0;

        GetWindowsDirectoryW(Path, MAX_PATH - 20);
        wcscat(Path, L"\\");
        wcscat(Path, Children[i]);
        wcscat(Path, L"\\cmd.exe");
        if (!CreateProcessW(Path, NULL, NULL, NULL, FALSE, CREATE_SUSPENDED | CREATE_NO_WINDOW, NULL, NULL, &Startup, &Child))
        {
            trace("%ls does not start here: %lu\n", Path, GetLastError());
            continue;
        }
        trace("%ls\n", Path);
        CHECK(Child.hProcess, STATUS_SUCCESS, Expected, Native);
        CheckExtended(Child.hProcess, Child.dwProcessId, Expected ? 2 : 0, STATUS_PENDING);
        TerminateProcess(Child.hProcess, 7);
        WaitForSingleObject(Child.hProcess, 5000);
        CHECK(Child.hProcess, STATUS_SUCCESS, Expected, Native);
        CheckExtended(Child.hProcess, Child.dwProcessId, Expected ? 6 : 4, 7);
        CloseHandle(Child.hThread);
        CloseHandle(Child.hProcess);
    }

    for (i = 0; i < RTL_NUMBER_OF(Guests); i++)
    {
        BOOLEAN Supported = 0xCC;
        Status = pSupported(Guests[i], &Supported);
        ok(Status == STATUS_SUCCESS && Supported == (Guests[i] == 0x14C && Native != 0x14C),
           "0x%x: status 0x%lx, %u\n", Guests[i], Status, Supported);
    }
#undef CHECK
}

START_TEST(Win10Exports)
{
    char **Arguments;
    int Count = winetest_get_mainargs(&Arguments);

    Ntdll = GetModuleHandleW(L"ntdll.dll");
    if (Count > 2 && !strcmp(Arguments[2], "exit"))
    {
        void (NTAPI *pRtlExitUserProcess)(LONG) = (void *)GetProcAddress(Ntdll, "RtlExitUserProcess");
        CreateThread(NULL, 0, SleepingThread, NULL, 0, NULL);
        if (pRtlExitUserProcess) pRtlExitUserProcess(0x1234567);
        ExitProcess(1);
    }
    TestSmall();
    TestSid();
    TestDeviceFamily();
    TestPackage();
    TestProcessMachines();
    TestDecompress();
    TestEthernet();
    TestEtw();
    TestSqm();
    TestResource();
    TestExit();
}
