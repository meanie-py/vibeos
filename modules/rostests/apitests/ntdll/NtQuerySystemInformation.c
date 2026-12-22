/*
 * PROJECT:     ReactOS Kernel
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Test for NtQuerySystemInformation
 * COPYRIGHT:   Copyright 2019 Thomas Faber (thomas.faber@reactos.org)
 */

#include "precomp.h"

/* RTL_DYNAMIC_TIME_ZONE_INFORMATION, which the NDK does not declare */
typedef struct _TEST_DYNAMIC_TIME_ZONE
{
    RTL_TIME_ZONE_INFORMATION Zone;
    WCHAR TimeZoneKeyName[128];
    BOOLEAN DynamicDaylightTimeDisabled;
} TEST_DYNAMIC_TIME_ZONE;

static void Test_DynamicTimeZone(void)
{
    TEST_DYNAMIC_TIME_ZONE Dynamic;
    RTL_TIME_ZONE_INFORMATION Zone;
    NTSTATUS Status;
    ULONG Length, i;

    Length = 0;
    Status = NtQuerySystemInformation(SystemDynamicTimeZoneInformation, &Dynamic, sizeof(Dynamic) - 4, &Length);
    ok_hex(Status, STATUS_INFO_LENGTH_MISMATCH);
    ok_int(Length, sizeof(Dynamic));

    RtlZeroMemory(&Zone, sizeof(Zone));
    Status = NtQuerySystemInformation(SystemCurrentTimeZoneInformation, &Zone, sizeof(Zone), NULL);
    ok_hex(Status, STATUS_SUCCESS);

    /* Every field is written, not only the zone */
    RtlFillMemory(&Dynamic, sizeof(Dynamic), 0xCC);
    Length = 0;
    Status = NtQuerySystemInformation(SystemDynamicTimeZoneInformation, &Dynamic, sizeof(Dynamic), &Length);
    ok_hex(Status, STATUS_SUCCESS);
    ok_int(Length, sizeof(Dynamic));
    ok(RtlEqualMemory(&Dynamic.Zone, &Zone, sizeof(Zone)), "Classes 44 and 102 report different zones\n");
    for (i = 0; i < RTL_NUMBER_OF(Dynamic.TimeZoneKeyName) && Dynamic.TimeZoneKeyName[i]; i++)
        ;
    ok(i < RTL_NUMBER_OF(Dynamic.TimeZoneKeyName), "The key name is not terminated\n");
    ok(Dynamic.DynamicDaylightTimeDisabled == FALSE || Dynamic.DynamicDaylightTimeDisabled == TRUE,
       "DynamicDaylightTimeDisabled is 0x%x\n", Dynamic.DynamicDaylightTimeDisabled);

    Status = NtSetSystemInformation(SystemDynamicTimeZoneInformation, &Dynamic, sizeof(Dynamic) - 4);
    ok_hex(Status, STATUS_INFO_LENGTH_MISMATCH);
}

/* Class 57 is class 5 with a longer thread record: find this thread in both. */
static PVOID QueryProcessList(SYSTEM_INFORMATION_CLASS Class)
{
    ULONG Size = 0x10000, Needed;
    PVOID Buffer;
    NTSTATUS Status;

    for (;;)
    {
        Buffer = RtlAllocateHeap(RtlGetProcessHeap(), 0, Size);
        if (!Buffer) return NULL;
        Needed = 0;
        Status = NtQuerySystemInformation(Class, Buffer, Size, &Needed);
        if (NT_SUCCESS(Status)) return Buffer;
        RtlFreeHeap(RtlGetProcessHeap(), 0, Buffer);
        if (Status != STATUS_INFO_LENGTH_MISMATCH || Size > 0x4000000)
        {
            ok(FALSE, "Class %u failed: 0x%lx\n", Class, Status);
            return NULL;
        }
        Size = max(Size, Needed) * 2;
    }
}

static PSYSTEM_THREAD_INFORMATION FindThisThread(PVOID List, ULONG ThreadSize, PSYSTEM_PROCESS_INFORMATION *Found)
{
    PSYSTEM_PROCESS_INFORMATION Process = List;
    ULONG i;

    for (;;)
    {
        if (Process->UniqueProcessId == NtCurrentTeb()->ClientId.UniqueProcess)
        {
            *Found = Process;
            for (i = 0; i < Process->NumberOfThreads; i++)
            {
                PSYSTEM_THREAD_INFORMATION Thread = (PVOID)((PUCHAR)(Process + 1) + i * ThreadSize);
                if (Thread->ClientId.UniqueThread == NtCurrentTeb()->ClientId.UniqueThread) return Thread;
            }
        }
        if (!Process->NextEntryOffset) return NULL;
        Process = (PVOID)((PUCHAR)Process + Process->NextEntryOffset);
    }
}

static void Test_ExtendedProcessInformation(void)
{
    PVOID Plain = QueryProcessList(SystemProcessInformation);
    PVOID Extended = QueryProcessList(SystemExtendedProcessInformation);
    PSYSTEM_PROCESS_INFORMATION P5 = NULL, P57 = NULL;
    PSYSTEM_THREAD_INFORMATION T5;
    PSYSTEM_EXTENDED_THREAD_INFORMATION T57;

    if (Plain && Extended)
    {
        T5 = FindThisThread(Plain, sizeof(SYSTEM_THREAD_INFORMATION), &P5);
        T57 = (PVOID)FindThisThread(Extended, sizeof(SYSTEM_EXTENDED_THREAD_INFORMATION), &P57);
        ok(T5 != NULL, "This thread is not in class 5\n");
        ok(T57 != NULL, "This thread is not in class 57\n");
        if (T5 && T57)
        {
            ok(T57->ThreadInfo.StartAddress == T5->StartAddress, "Start addresses differ: %p %p\n",
               T57->ThreadInfo.StartAddress, T5->StartAddress);
            ok(T57->ThreadInfo.CreateTime.QuadPart == T5->CreateTime.QuadPart, "Create times differ\n");
            ok(RtlEqualUnicodeString(&P57->ImageName, &P5->ImageName, FALSE), "Names differ: %wZ %wZ\n",
               &P57->ImageName, &P5->ImageName);
            ok(T57->Win32StartAddress != NULL, "No Win32 start address\n");
#ifdef _WIN64
            ok(T57->TebBase == NtCurrentTeb(), "TebBase is %p, not %p\n", T57->TebBase, NtCurrentTeb());
            ok(T57->StackBase > T57->StackLimit, "Stack %p..%p\n", T57->StackLimit, T57->StackBase);
#endif
        }
    }
    if (Plain) RtlFreeHeap(RtlGetProcessHeap(), 0, Plain);
    if (Extended) RtlFreeHeap(RtlGetProcessHeap(), 0, Extended);
}

static void Test_RecommendedSharedDataAlignment(void)
{
    ULONG Alignment = 0, Needed = 0;
    NTSTATUS Status;

    Status = NtQuerySystemInformation(SystemRecommendedSharedDataAlignment, &Alignment, sizeof(Alignment) - 1, &Needed);
    ok(Status == STATUS_INFO_LENGTH_MISMATCH, "Short buffer: 0x%lx\n", Status);
    Status = NtQuerySystemInformation(SystemRecommendedSharedDataAlignment, &Alignment, sizeof(Alignment), &Needed);
    ok(Status == STATUS_SUCCESS, "Status 0x%lx\n", Status);
    ok(Needed == sizeof(Alignment), "Needed %lu\n", Needed);
    ok(Alignment != 0 && (Alignment & (Alignment - 1)) == 0, "Alignment %lu\n", Alignment);
}

START_TEST(NtQuerySystemInformation)
{
    NTSTATUS Status;

    Status = NtQuerySystemInformation(0, NULL, 0, NULL);
    ok_hex(Status, STATUS_INFO_LENGTH_MISMATCH);

    Status = NtQuerySystemInformation(0x80000000, NULL, 0, NULL);
    ok_hex(Status, STATUS_INVALID_INFO_CLASS);

    Test_DynamicTimeZone();
    Test_ExtendedProcessInformation();
    Test_RecommendedSharedDataAlignment();
}
