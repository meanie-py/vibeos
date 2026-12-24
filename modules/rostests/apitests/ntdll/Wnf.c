/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Windows Notification Facility: names, data and subscriptions
 *
 * The expected values are what Windows 11 26300 returns, 64-bit and 32-bit.
 */

#include "precomp.h"
#include <sddl.h>

typedef ULONG64 WNF;
typedef NTSTATUS (NTAPI *CALLBACK_T)(WNF, ULONG, const GUID *, void *, const void *, ULONG);

#define NTFUNCS(X) \
    X(NtCreateWnfStateName, (WNF *, ULONG, ULONG, BOOLEAN, const GUID *, ULONG, PSECURITY_DESCRIPTOR)) \
    X(NtDeleteWnfStateName, (const WNF *)) \
    X(NtDeleteWnfStateData, (const WNF *, const void *)) \
    X(NtUpdateWnfStateData, (const WNF *, const void *, ULONG, const GUID *, const void *, ULONG, ULONG)) \
    X(NtQueryWnfStateData, (const WNF *, const GUID *, const void *, ULONG *, void *, ULONG *)) \
    X(NtQueryWnfStateNameInformation, (const WNF *, ULONG, const void *, void *, ULONG)) \
    X(RtlPublishWnfStateData, (WNF, const GUID *, const void *, ULONG, const void *)) \
    X(RtlTestAndPublishWnfStateData, (WNF, const GUID *, const void *, ULONG, const void *, ULONG)) \
    X(RtlQueryWnfStateData, (ULONG *, WNF, CALLBACK_T, void *, const GUID *)) \
    X(RtlSubscribeWnfStateChangeNotification, (void **, WNF, ULONG, CALLBACK_T, void *, const GUID *, ULONG, ULONG)) \
    X(RtlUnsubscribeWnfStateChangeNotification, (void *)) \
    X(RtlUnsubscribeWnfNotificationWaitForCompletion, (void *))
#define DECLARE(name, args) static NTSTATUS (NTAPI *p##name) args;
NTFUNCS(DECLARE)

enum { SCOPE_SYSTEM, SCOPE_SESSION, SCOPE_USER, SCOPE_PROCESS, SCOPE_MACHINE };
#define TEMPORARY 3
#define WNF_KEY 0x41C64E6DA3BC0074ull

static NTSTATUS Create(WNF *Name, ULONG Life, ULONG Scope, ULONG Max, const GUID *Type, const char *Sddl)
{
    PSECURITY_DESCRIPTOR Sd = NULL;
    NTSTATUS Status;
    BOOL Ret = ConvertStringSecurityDescriptorToSecurityDescriptorA(Sddl, SDDL_REVISION_1, &Sd, NULL);
    ok(Ret, "%s: error %lu\n", Sddl, GetLastError());
    *Name = 0;
    Status = pNtCreateWnfStateName(Name, Life, Scope, FALSE, Type, Max, Sd);
    LocalFree(Sd);
    return Status;
}

/* SYSTEM has these two; an administrator does not */
static BOOL HasPrivilege(PCWSTR Privilege)
{
    PRIVILEGE_SET Set = { 1, PRIVILEGE_SET_ALL_NECESSARY };
    HANDLE Token;
    BOOL Held = FALSE;

    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE, &Token);
    if (LookupPrivilegeValueW(NULL, Privilege, &Set.Privilege[0].Luid))
    {
        HANDLE Client;
        DuplicateToken(Token, SecurityIdentification, &Client);
        PrivilegeCheck(Client, &Set, &Held);
        CloseHandle(Client);
    }
    CloseHandle(Token);
    return Held;
}

#define EVERYONE "D:(A;;GA;;;WD)"

static WNF New(ULONG Max)
{
    WNF Name;
    ok_hex(Create(&Name, TEMPORARY, SCOPE_MACHINE, Max, NULL, EVERYONE), STATUS_SUCCESS);
    return Name;
}

static NTSTATUS Publish(WNF Name, const char *Text)
{
    return pNtUpdateWnfStateData(&Name, Text, (ULONG)strlen(Text), NULL, NULL, 0, 0);
}

static void CheckData_(int Line, WNF Name, NTSTATUS Expect, ULONG Stamp, const char *Text)
{
    char Buffer[64] = "";
    ULONG GotStamp = 99, Size = sizeof(Buffer) - 1;
    NTSTATUS Status = pNtQueryWnfStateData(&Name, NULL, NULL, &GotStamp, Buffer, &Size);
    ok_(__FILE__, Line)(Status == Expect, "status %lx\n", Status);
    if (!NT_SUCCESS(Expect))
        return;
    ok_(__FILE__, Line)(GotStamp == Stamp, "stamp %lu, not %lu\n", GotStamp, Stamp);
    ok_(__FILE__, Line)(Size == strlen(Text) && !memcmp(Buffer, Text, Size), "%lu bytes, not '%s'\n", Size, Text);
}
#define CheckData(...) CheckData_(__LINE__, __VA_ARGS__)

static void TestCreate(void)
{
    static const ULONG Bad[] = { 0, 4 };
    PSECURITY_DESCRIPTOR Sd;
    WNF Name;
    ULONG i;

    for (i = 0; i < 2; i++)
        ok_hex(Create(&Name, Bad[i], SCOPE_MACHINE, 16, NULL, EVERYONE), STATUS_INVALID_PARAMETER);
    /* Names that outlive their process take a privilege */
    for (i = 1; i < 3; i++)
    {
        NTSTATUS Status = Create(&Name, i, SCOPE_MACHINE, 16, NULL, EVERYONE);
        if (!HasPrivilege(L"SeCreatePermanentPrivilege"))
        {
            ok_hex(Status, STATUS_PRIVILEGE_NOT_HELD);
            continue;
        }
        if (i == 1 && Status == STATUS_NOT_SUPPORTED)
        {
            skip("no names that survive a restart\n");
            continue;
        }
        ok_hex(Status, STATUS_SUCCESS);
        if (NT_SUCCESS(Status))
        {
            ok(((Name ^ WNF_KEY) & 0x7FF) == (1 | i << 4 | SCOPE_MACHINE << 6), "name %I64x\n", Name);
            ok_hex(Publish(Name, "x"), STATUS_SUCCESS);
            CheckData(Name, STATUS_SUCCESS, 1, "x");
            ok_hex(pNtDeleteWnfStateName(&Name), STATUS_SUCCESS);
        }
    }
    for (i = 0; i < 7; i++)
    {
        BOOL Valid = i <= SCOPE_MACHINE && i != SCOPE_PROCESS;
        ok_hex(Create(&Name, TEMPORARY, i, 16, NULL, EVERYONE), Valid ? STATUS_SUCCESS : STATUS_INVALID_PARAMETER);
        if (Valid)
        {
            ok(((Name ^ WNF_KEY) & 0x7FF) == (1 | TEMPORARY << 4 | i << 6), "name %I64x\n", Name);
            ok_hex(pNtDeleteWnfStateName(&Name), STATUS_SUCCESS);
        }
    }
    ok_hex(Create(&Name, TEMPORARY, SCOPE_MACHINE, 4096, NULL, EVERYONE), STATUS_SUCCESS);
    ok_hex(pNtDeleteWnfStateName(&Name), STATUS_SUCCESS);
    ok_hex(Create(&Name, TEMPORARY, SCOPE_MACHINE, 4097, NULL, EVERYONE), STATUS_INVALID_PARAMETER);
    ok_hex(pNtCreateWnfStateName(&Name, TEMPORARY, SCOPE_MACHINE, FALSE, NULL, 16, NULL), STATUS_ACCESS_VIOLATION);
    ConvertStringSecurityDescriptorToSecurityDescriptorA(EVERYONE, SDDL_REVISION_1, &Sd, NULL);
    ok_hex(pNtCreateWnfStateName(&Name, TEMPORARY, SCOPE_MACHINE, TRUE, NULL, 16, Sd), STATUS_INVALID_PARAMETER);
    LocalFree(Sd);
}

static SIZE_T PoolCharged(HANDLE Process)
{
    VM_COUNTERS Counters = { 0 };
    NTSTATUS Status = NtQueryInformationProcess(Process, ProcessVmCounters, &Counters, sizeof(Counters), NULL);
    ok_hex(Status, STATUS_SUCCESS);
    return Counters.QuotaPagedPoolUsage;
}

/* The process pays for its names with its paged pool quota, and gets it back. Windows 11 took
   20000 names with 4096 bytes each; we refuse a process more than 4 MB. */
static void TestQuota(void)
{
    static WNF Names[2000];
    static const char Data[4096];
    SIZE_T Before = PoolCharged(NtCurrentProcess()), Used;
    NTSTATUS Status = STATUS_SUCCESS;
    int Round, i, Count = 0;

    for (Round = 0; Round < 2; Round++)
    {
        int Made = 0, Published = 0;
        for (i = 0; i < _countof(Names); i++)
        {
            Status = Create(&Names[i], TEMPORARY, SCOPE_MACHINE, sizeof(Data), NULL, EVERYONE);
            if (Status != STATUS_SUCCESS) break;
            Made++;
            Status = pNtUpdateWnfStateData(&Names[i], Data, sizeof(Data), NULL, NULL, 0, 0);
            if (Status != STATUS_SUCCESS) break;
            Published++;
        }
        ok(Status == STATUS_SUCCESS || Status == STATUS_QUOTA_EXCEEDED, "status 0x%lx\n", Status);
        ok(Published >= 900, "only %d names\n", Published);
        ok(Round == 0 || Published == Count, "%d names, then %d\n", Count, Published);
        Count = Published;
        Used = PoolCharged(NtCurrentProcess()) - Before;
        ok(Used >= Published * sizeof(Data), "%d names cost %lu bytes\n", Published, (ULONG)Used);
        trace("%d names of 4096 bytes: status 0x%lx, %lu bytes charged\n", Published, Status, (ULONG)Used);
        for (i = 0; i < Made; i++) pNtDeleteWnfStateName(&Names[i]);
        Used = PoolCharged(NtCurrentProcess());
        ok(Used < Before + 0x10000, "%lu bytes charged before, %lu after\n", (ULONG)Before, (ULONG)Used);
    }
}

static void TestData(void)
{
    WNF Name = New(16), Zero = 0, Unknown = WNF_KEY ^ 0xFFFFFFFF00000101ull;
    ULONG Stamp, Size, Value;
    char Buffer[16];

    CheckData(Name, STATUS_SUCCESS, 0, "");
    ok_hex(Publish(Name, "hello"), STATUS_SUCCESS);
    CheckData(Name, STATUS_SUCCESS, 1, "hello");
    ok_hex(Publish(Name, "0123456789abcdef"), STATUS_SUCCESS);
    CheckData(Name, STATUS_SUCCESS, 2, "0123456789abcdef");
    ok_hex(Publish(Name, "0123456789abcdefg"), STATUS_INVALID_PARAMETER);

    Stamp = 99;
    Size = 5;
    ok_hex(pNtQueryWnfStateData(&Name, NULL, NULL, &Stamp, Buffer, &Size), STATUS_BUFFER_TOO_SMALL);
    ok_long(Stamp, 2);
    ok_long(Size, 16);
    Size = 0;
    ok_hex(pNtQueryWnfStateData(&Name, NULL, NULL, &Stamp, NULL, &Size), STATUS_BUFFER_TOO_SMALL);
    ok_long(Size, 16);

    ok_hex(pNtUpdateWnfStateData(&Name, "x", 1, NULL, NULL, 1, TRUE), STATUS_UNSUCCESSFUL);
    ok_hex(pNtUpdateWnfStateData(&Name, "x", 1, NULL, NULL, 2, TRUE), STATUS_SUCCESS);
    ok_hex(pRtlTestAndPublishWnfStateData(Name, NULL, "y", 1, NULL, 2), STATUS_UNSUCCESSFUL);
    ok_hex(pRtlTestAndPublishWnfStateData(Name, NULL, "y", 1, NULL, 3), STATUS_SUCCESS);
    CheckData(Name, STATUS_SUCCESS, 4, "y");
    ok_hex(pRtlPublishWnfStateData(Name, NULL, "z", 1, NULL), STATUS_SUCCESS);

    /* Deleting the data does not start the stamps over */
    ok_hex(pNtDeleteWnfStateData(&Name, NULL), STATUS_SUCCESS);
    CheckData(Name, STATUS_SUCCESS, 0, "");
    ok_hex(Publish(Name, "n"), STATUS_SUCCESS);
    CheckData(Name, STATUS_SUCCESS, 6, "n");

    Value = 99;
    ok_hex(pNtQueryWnfStateNameInformation(&Name, 0, NULL, &Value, sizeof(Value)), STATUS_SUCCESS);
    ok_long(Value, 1);
    ok_hex(pNtQueryWnfStateNameInformation(&Name, 1, NULL, &Value, sizeof(Value)), STATUS_SUCCESS);
    ok_long(Value, 0);
    ok_hex(pNtQueryWnfStateNameInformation(&Name, 3, NULL, &Value, sizeof(Value)), STATUS_INVALID_INFO_CLASS);
    ok_hex(pNtQueryWnfStateNameInformation(&Name, 0, NULL, &Value, 3), STATUS_INVALID_PARAMETER);

    Size = sizeof(Buffer);
    ok_hex(pNtUpdateWnfStateData(&Name, (void *)8, 4, NULL, NULL, 0, 0), STATUS_ACCESS_VIOLATION);
    ok_hex(pNtUpdateWnfStateData((void *)8, "x", 1, NULL, NULL, 0, 0), STATUS_ACCESS_VIOLATION);
    ok_hex(pNtQueryWnfStateData(&Name, NULL, NULL, NULL, Buffer, &Size), STATUS_ACCESS_VIOLATION);
    ok_hex(pNtQueryWnfStateData(&Name, NULL, NULL, &Stamp, Buffer, NULL), STATUS_ACCESS_VIOLATION);
    ok_hex(pNtQueryWnfStateData(&Name, NULL, NULL, &Stamp, NULL, &Size), STATUS_ACCESS_VIOLATION);

    ok_hex(pNtDeleteWnfStateName(&Name), STATUS_SUCCESS);
    ok_hex(pNtDeleteWnfStateName(&Name), STATUS_OBJECT_NAME_NOT_FOUND);
    ok_hex(Publish(Name, "x"), STATUS_OBJECT_NAME_NOT_FOUND);
    CheckData(Name, STATUS_OBJECT_NAME_NOT_FOUND, 0, "");
    ok_hex(pNtQueryWnfStateNameInformation(&Name, 0, NULL, &Value, sizeof(Value)), STATUS_SUCCESS);
    ok_long(Value, 0);
    ok_hex(pNtQueryWnfStateNameInformation(&Name, 1, NULL, &Value, sizeof(Value)), STATUS_OBJECT_NAME_NOT_FOUND);
    CheckData(Zero, STATUS_INVALID_PARAMETER, 0, "");
    /* A well-known name nobody defined */
    CheckData(Unknown, STATUS_OBJECT_NAME_NOT_FOUND, 0, "");
    ok_hex(pNtDeleteWnfStateName(&Unknown), STATUS_INVALID_PARAMETER);
}

static void TestType(void)
{
    static const GUID Right = { 1, 2, 3, { 4 } }, Wrong = { 9 };
    ULONG Stamp, Size = 0;
    WNF Name;

    ok_hex(Create(&Name, TEMPORARY, SCOPE_MACHINE, 16, &Right, EVERYONE), STATUS_SUCCESS);
    ok_hex(pNtUpdateWnfStateData(&Name, NULL, 0, NULL, NULL, 0, 0), STATUS_INVALID_PARAMETER);
    ok_hex(pNtUpdateWnfStateData(&Name, NULL, 0, &Wrong, NULL, 0, 0), STATUS_INVALID_PARAMETER);
    ok_hex(pNtUpdateWnfStateData(&Name, NULL, 0, &Right, NULL, 0, 0), STATUS_SUCCESS);
    ok_hex(pNtQueryWnfStateData(&Name, NULL, NULL, &Stamp, NULL, &Size), STATUS_INVALID_PARAMETER);
    ok_hex(pNtQueryWnfStateData(&Name, &Wrong, NULL, &Stamp, NULL, &Size), STATUS_INVALID_PARAMETER);
    ok_hex(pNtQueryWnfStateData(&Name, &Right, NULL, &Stamp, NULL, &Size), STATUS_SUCCESS);
    ok_hex(pNtDeleteWnfStateName(&Name), STATUS_SUCCESS);
}

static NTSTATUS QueryScope(WNF Name, const void *Scope)
{
    ULONG Stamp, Size = 0;
    return pNtQueryWnfStateData(&Name, NULL, Scope, &Stamp, NULL, &Size);
}

static void TestAccess(void)
{
    static const struct { const char *Sddl; NTSTATUS Update, Query, Delete; } Cases[] =
    {
        { "D:(A;;0x1;;;WD)", STATUS_ACCESS_DENIED, STATUS_SUCCESS, STATUS_ACCESS_DENIED },
        { "D:(A;;0x2;;;WD)", STATUS_SUCCESS, STATUS_ACCESS_DENIED, STATUS_ACCESS_DENIED },
        { "D:(A;;SD;;;WD)", STATUS_ACCESS_DENIED, STATUS_ACCESS_DENIED, STATUS_SUCCESS },
        { "D:(A;;GR;;;WD)", STATUS_ACCESS_DENIED, STATUS_SUCCESS, STATUS_ACCESS_DENIED },
        { "D:(A;;GW;;;WD)", STATUS_SUCCESS, STATUS_ACCESS_DENIED, STATUS_ACCESS_DENIED },
        { "D:(A;;GX;;;WD)", STATUS_ACCESS_DENIED, STATUS_ACCESS_DENIED, STATUS_SUCCESS },
    };
    DWORD Session = 0, NoSession = 7777, Zero = 0;
    BOOL Privileged = HasPrivilege(L"SeTcbPrivilege");
    BYTE Sid[SECURITY_MAX_SID_SIZE];
    ULONG i, Value;
    DWORD Size;
    WNF Name;

    for (i = 0; i < _countof(Cases); i++)
    {
        winetest_push_context("%s", Cases[i].Sddl);
        ok_hex(Create(&Name, TEMPORARY, SCOPE_MACHINE, 16, NULL, Cases[i].Sddl), STATUS_SUCCESS);
        ok_hex(Publish(Name, ""), Cases[i].Update);
        CheckData(Name, Cases[i].Query, Cases[i].Update ? 0 : 1, "");
        ok_hex(pNtDeleteWnfStateData(&Name, NULL), Cases[i].Update);
        ok_hex(pNtQueryWnfStateNameInformation(&Name, 0, NULL, &Value, 4), STATUS_SUCCESS);
        ok_hex(pNtQueryWnfStateNameInformation(&Name, 1, NULL, &Value, 4), Cases[i].Update);
        ok_hex(pNtDeleteWnfStateName(&Name), Cases[i].Delete);
        winetest_pop_context();
    }

    /* Naming the session or user takes a privilege, even for one's own. This one is of the token,
     * so SYSTEM gets further than an administrator. */
    ProcessIdToSessionId(GetCurrentProcessId(), &Session);
    ok_hex(Create(&Name, TEMPORARY, SCOPE_SESSION, 16, NULL, EVERYONE), STATUS_SUCCESS);
    ok_hex(Publish(Name, "s"), STATUS_SUCCESS);
    CheckData(Name, STATUS_SUCCESS, 1, "s");
    ok_hex(QueryScope(Name, &Session), Privileged ? STATUS_BUFFER_TOO_SMALL : STATUS_PRIVILEGE_NOT_HELD);
    ok_hex(QueryScope(Name, &NoSession), STATUS_INVALID_PARAMETER);
    ok_hex(QueryScope(Name, (void *)8), STATUS_ACCESS_VIOLATION);
    pNtDeleteWnfStateName(&Name);
    ok_hex(Create(&Name, TEMPORARY, SCOPE_USER, 16, NULL, EVERYONE), STATUS_SUCCESS);
    ok_hex(Publish(Name, "u"), STATUS_SUCCESS);
    CheckData(Name, STATUS_SUCCESS, 1, "u");
    ok_hex(QueryScope(Name, &Zero), STATUS_INVALID_SID);
    /* Nobody's data: there is a user LocalService, but they published nothing */
    Size = sizeof(Sid);
    CreateWellKnownSid(WinLocalServiceSid, NULL, Sid, &Size);
    ok_hex(QueryScope(Name, Sid), Privileged ? STATUS_OBJECT_NAME_NOT_FOUND : STATUS_PRIVILEGE_NOT_HELD);
    pNtDeleteWnfStateName(&Name);
    Name = New(16);
    ok_hex(QueryScope(Name, &Zero), STATUS_INVALID_PARAMETER);
    pNtDeleteWnfStateName(&Name);
}

typedef struct
{
    LONG Calls;
    ULONG Stamp, Length, Delay, Thread;
    char First;
    NTSTATUS Return;
    HANDLE Called;
    LONG Order;
} SEEN;
static LONG Order;

static NTSTATUS NTAPI Callback(WNF Name, ULONG Stamp, const GUID *Type, void *Context, const void *Data, ULONG Length)
{
    SEEN *Seen = Context;
    ok(Type == NULL, "type %p\n", Type);
    Seen->Stamp = Stamp;
    Seen->Length = Length;
    Seen->First = Length ? *(const char *)Data : 0;
    Seen->Thread = GetCurrentThreadId();
    Seen->Order = InterlockedIncrement(&Order);
    if (Seen->Called)
        SetEvent(Seen->Called);
    if (Seen->Delay)
        Sleep(Seen->Delay);
    InterlockedIncrement(&Seen->Calls);
    return Seen->Return;
}

static void Expect_(int Line, SEEN *Seen, LONG Calls, ULONG Stamp, char First)
{
    ULONG i;
    for (i = 0; i < 300 && Seen->Calls < Calls; i++)
        Sleep(10);
    Sleep(50); /* and none too many */
    ok_(__FILE__, Line)(Seen->Calls == Calls, "%ld calls, not %ld\n", Seen->Calls, Calls);
    if (Calls)
        ok_(__FILE__, Line)(Seen->Stamp == Stamp && Seen->First == First, "stamp %lu data %d, not %lu, %d\n",
                            Seen->Stamp, Seen->First, Stamp, First);
}
#define Expect(...) Expect_(__LINE__, __VA_ARGS__)

static void TestSubscribe(void)
{
    static const GUID Type = { 5 };
    SEEN A = { 0 }, B = { 0 }, Ahead = { 0 }, Q = { 0 };
    WNF Name = New(16), Typed;
    void *SubA = NULL, *SubB = NULL, *SubAhead = NULL, *Sub;
    ULONG i, Value = 99, Stamp = 99, Start;

    ok_hex(pRtlSubscribeWnfStateChangeNotification(&SubA, Name, 0, Callback, &A, NULL, 0, 0), STATUS_SUCCESS);
    ok(SubA != NULL, "no subscription\n");
    Expect(&A, 0, 0, 0);
    ok_hex(pNtQueryWnfStateNameInformation(&Name, 1, NULL, &Value, 4), STATUS_SUCCESS);
    ok_long(Value, 1);
    ok_hex(Publish(Name, "a"), STATUS_SUCCESS);
    Expect(&A, 1, 1, 'a');
    ok(A.Thread != GetCurrentThreadId(), "called on the publisher's thread\n");

    /* A later subscriber gets the data there is; one that says it has seen more does not */
    ok_hex(pRtlSubscribeWnfStateChangeNotification(&SubB, Name, 0, Callback, &B, NULL, 0, 0), STATUS_SUCCESS);
    Expect(&B, 1, 1, 'a');
    ok_hex(pRtlSubscribeWnfStateChangeNotification(&SubAhead, Name, 99, Callback, &Ahead, NULL, 0, 0), STATUS_SUCCESS);
    ok_hex(Publish(Name, "b"), STATUS_SUCCESS);
    Expect(&A, 2, 2, 'b');
    Expect(&B, 2, 2, 'b');
    Expect(&Ahead, 0, 0, 0);
    ok(A.Order < B.Order, "called in order %ld, %ld\n", A.Order, B.Order);

    /* Changes during a callback come as one, and a callback's failure changes nothing */
    A.Called = CreateEventW(NULL, FALSE, FALSE, NULL);
    A.Delay = 400;
    A.Return = STATUS_UNSUCCESSFUL;
    ok_hex(Publish(Name, "c"), STATUS_SUCCESS);
    ok_long(WaitForSingleObject(A.Called, 5000), WAIT_OBJECT_0);
    for (i = 0; i < 4; i++)
        ok_hex(Publish(Name, i == 3 ? "z" : "-"), STATUS_SUCCESS);
    Expect(&A, 4, 7, 'z');
    Expect(&B, 4, 7, 'z');

    /* The synchronous query */
    Q.Return = STATUS_ACCESS_DENIED;
    ok_hex(pRtlQueryWnfStateData(&Stamp, Name, Callback, &Q, NULL), STATUS_ACCESS_DENIED);
    ok_long(Stamp, 7);
    ok_long(Q.Calls, 1);
    ok_long(Q.Thread, GetCurrentThreadId());
    ok(Q.Stamp == 7 && Q.First == 'z', "stamp %lu data %d\n", Q.Stamp, Q.First);

    /* Waiting for a callback that is running */
    ResetEvent(A.Called);
    ok_hex(Publish(Name, "w"), STATUS_SUCCESS);
    ok_long(WaitForSingleObject(A.Called, 5000), WAIT_OBJECT_0);
    Start = GetTickCount();
    ok_hex(pRtlUnsubscribeWnfNotificationWaitForCompletion(SubA), STATUS_SUCCESS);
    ok(A.Calls == 5, "returned after %lu ms with the callback still running\n", GetTickCount() - Start);
    Expect(&B, 5, 8, 'w');
    ok_hex(Publish(Name, "x"), STATUS_SUCCESS);
    Expect(&B, 6, 9, 'x');
    ok_long(A.Calls, 5);

    /* The end of the name is a call with no data, for every subscriber */
    ok_hex(pNtDeleteWnfStateName(&Name), STATUS_SUCCESS);
    Expect(&B, 7, 0, 0);
    Expect(&Ahead, 1, 0, 0);
    ok_hex(pRtlUnsubscribeWnfStateChangeNotification(SubB), STATUS_SUCCESS);
    ok_hex(pRtlUnsubscribeWnfStateChangeNotification(SubAhead), STATUS_SUCCESS);
    CloseHandle(A.Called);

    Sub = NULL;
    ok_hex(pRtlSubscribeWnfStateChangeNotification(&Sub, Name, 0, Callback, &A, NULL, 0, 0), STATUS_OBJECT_NAME_NOT_FOUND);
    ok_hex(Create(&Typed, TEMPORARY, SCOPE_MACHINE, 16, &Type, EVERYONE), STATUS_SUCCESS);
    {
        static const GUID Wrong = { 6 };
        ok_hex(pRtlSubscribeWnfStateChangeNotification(&Sub, Typed, 0, Callback, &A, &Wrong, 0, 0), STATUS_INVALID_PARAMETER);
    }
    pNtDeleteWnfStateName(&Typed);
    ok_hex(Create(&Name, TEMPORARY, SCOPE_MACHINE, 16, NULL, "D:(A;;0x2;;;WD)"), STATUS_SUCCESS);
    ok_hex(pRtlSubscribeWnfStateChangeNotification(&Sub, Name, 0, Callback, &A, NULL, 0, 0), STATUS_ACCESS_DENIED);
}

/* A name belongs to the process that made it, and ends with it */
#define LEFT_BEHIND 100

static void TestProcesses(void)
{
    static const char MapName[] = "Local\\WnfApitest";
    char **argv, Path[MAX_PATH], Command[MAX_PATH + 32];
    STARTUPINFOA Info = { sizeof(Info) };
    PROCESS_INFORMATION Process;
    WNF Name = New(16), *Shared;
    SEEN Seen = { 0 };
    void *Sub;
    HANDLE Map = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, 2 * sizeof(WNF), MapName);
    BOOL Ret;

    Shared = MapViewOfFile(Map, FILE_MAP_WRITE, 0, 0, 0);
    ok(Shared != NULL, "error %lu\n", GetLastError());
    if (!Shared)
        return;
    Shared[0] = Name;
    ok_hex(pRtlSubscribeWnfStateChangeNotification(&Sub, Name, 0, Callback, &Seen, NULL, 0, 0), STATUS_SUCCESS);
    winetest_get_mainargs(&argv);
    GetModuleFileNameA(NULL, Path, sizeof(Path));
    sprintf(Command, "\"%s\" Wnf child", Path);
    Ret = CreateProcessA(Path, Command, NULL, NULL, FALSE, 0, NULL, NULL, &Info, &Process);
    ok(Ret, "error %lu\n", GetLastError());
    if (Ret)
    {
        SIZE_T Left;
        winetest_wait_child_process(Process.hProcess);
        Left = PoolCharged(Process.hProcess);
        ok(Left < LEFT_BEHIND * 4096, "%lu bytes still charged to the ended child\n", (ULONG)Left);
        CloseHandle(Process.hThread);
        CloseHandle(Process.hProcess);
        Expect(&Seen, 1, 1, 'k');
        ok(Shared[1] != 0, "the child made no name\n");
        Sleep(200);
        CheckData(Shared[1], STATUS_OBJECT_NAME_NOT_FOUND, 0, "");
    }
    ok_hex(pRtlUnsubscribeWnfStateChangeNotification(Sub), STATUS_SUCCESS);
    ok_hex(pNtDeleteWnfStateName(&Name), STATUS_SUCCESS);
    UnmapViewOfFile(Shared);
    CloseHandle(Map);
}

static void Child(void)
{
    HANDLE Map = OpenFileMappingA(FILE_MAP_WRITE, FALSE, "Local\\WnfApitest");
    WNF *Shared = MapViewOfFile(Map, FILE_MAP_WRITE, 0, 0, 0);
    SEEN Seen = { 0 };
    static const char Data[4096];
    SIZE_T Before = PoolCharged(NtCurrentProcess()), Used;
    void *Sub;
    int i;

    ok(Shared != NULL, "error %lu\n", GetLastError());
    if (!Shared)
        return;
    for (i = 0; i < LEFT_BEHIND; i++)
    {
        WNF Name = New(sizeof(Data));
        ok_hex(pNtUpdateWnfStateData(&Name, Data, sizeof(Data), NULL, NULL, 0, 0), STATUS_SUCCESS);
    }
    Used = PoolCharged(NtCurrentProcess()) - Before;
    ok(Used >= LEFT_BEHIND * sizeof(Data), "%d names cost %lu bytes\n", LEFT_BEHIND, (ULONG)Used);
    CheckData(Shared[0], STATUS_SUCCESS, 0, "");
    ok_hex(Publish(Shared[0], "k"), STATUS_SUCCESS);
    ok_hex(pNtDeleteWnfStateName(&Shared[0]), STATUS_ACCESS_DENIED);
    Shared[1] = New(16);
    /* Left behind on purpose: the process's exit has to clean up both, and the names above */
    ok_hex(pRtlSubscribeWnfStateChangeNotification(&Sub, Shared[1], 0, Callback, &Seen, NULL, 0, 0), STATUS_SUCCESS);
    ok_hex(Publish(Shared[1], "c"), STATUS_SUCCESS);
    Expect(&Seen, 1, 1, 'c');
}

START_TEST(Wnf)
{
    HMODULE Ntdll = GetModuleHandleW(L"ntdll.dll");
    char **argv;
    int argc = winetest_get_mainargs(&argv);
    BOOL Missing = FALSE;

#define RESOLVE(name, args) \
    p##name = (void *)GetProcAddress(Ntdll, #name); \
    ok(p##name != NULL, #name " is missing\n"); \
    Missing |= p##name == NULL;
    NTFUNCS(RESOLVE)
    if (Missing)
        return;
    if (argc > 2 && !strcmp(argv[2], "child"))
    {
        Child();
        return;
    }
    TestCreate();
    TestQuota();
    TestData();
    TestType();
    TestAccess();
    TestSubscribe();
    TestProcesses();
}
