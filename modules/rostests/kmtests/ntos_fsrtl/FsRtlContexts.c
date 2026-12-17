/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     GPL-2.0-or-later
 * PURPOSE:     Stream context membership and teardown callback ordering.
 */

#include <kmt_test.h>
#include <ntifs.h>

typedef struct _OBSERVATION
{
    FAST_MUTEX Mutex;
    ULONG Count;
    PVOID Order[2];
    BOOLEAN Available[2];
    KIRQL Level[2];
} OBSERVATION, *POBSERVATION;

static VOID NTAPI
ObserveRemoval(PVOID Context)
{
    PFSRTL_PER_STREAM_CONTEXT Record = Context;
    POBSERVATION Seen = Record->OwnerId;
    ULONG Index = Seen->Count++;

    if (Index >= RTL_NUMBER_OF(Seen->Order))
        return;

    Seen->Order[Index] = Record;
    Seen->Level[Index] = KeGetCurrentIrql();
    /* A callback must run after release. Never block on a failed test. */
    Seen->Available[Index] = ExTryToAcquireFastMutex(&Seen->Mutex);
    if (Seen->Available[Index])
        ExReleaseFastMutex(&Seen->Mutex);
}

START_TEST(FsRtlContexts)
{
    FSRTL_ADVANCED_FCB_HEADER Header = {0};
    FSRTL_PER_STREAM_CONTEXT Records[2] = {0};
    OBSERVATION Seen = {0};
    PFSRTL_PER_STREAM_CONTEXT Found;
    LIST_ENTRY Links;
    NTSTATUS Status;
    ULONG Index;

    ExInitializeFastMutex(&Seen.Mutex);
    FsRtlSetupAdvancedHeader(&Header, &Seen.Mutex);
    for (Index = 0; Index < RTL_NUMBER_OF(Records); ++Index)
    {
        Records[Index].OwnerId = &Seen;
        Records[Index].InstanceId = &Records[Index];
        Records[Index].FreeCallback = ObserveRemoval;
        Status = FsRtlInsertPerStreamContext(&Header, &Records[Index]);
        ok_eq_hex(Status, STATUS_SUCCESS);
        if (!NT_SUCCESS(Status))
            return;
    }

    /* Two records match the owner. Take only the most recent one. */
    Found = FsRtlLookupPerStreamContextInternal(&Header, &Seen, NULL);
    ok_eq_pointer(Found, &Records[1]);
    Links = Records[1].Links;
    Found = FsRtlRemovePerStreamContext(&Header, &Seen, NULL);
    ok_eq_pointer(Found, &Records[1]);
    if (Found != &Records[1])
        return;
    ok_eq_pointer(Found->Links.Flink, Links.Flink);
    ok_eq_pointer(Found->Links.Blink, Links.Blink);
    Found = FsRtlLookupPerStreamContextInternal(&Header, &Seen, NULL);
    ok_eq_pointer(Found, &Records[0]);
    if (Found != &Records[0])
        return;

    Status = FsRtlInsertPerStreamContext(&Header, &Records[1]);
    ok_eq_hex(Status, STATUS_SUCCESS);
    FsRtlTeardownPerStreamContexts(&Header);
    ok_irql(PASSIVE_LEVEL);
    ok_eq_ulong(Seen.Count, 2);
    ok_eq_pointer(Seen.Order[0], &Records[1]);
    ok_eq_pointer(Seen.Order[1], &Records[0]);
    for (Index = 0; Index < RTL_NUMBER_OF(Records); ++Index)
    {
        ok_eq_ulong(Seen.Available[Index], TRUE);
        ok_eq_ulong(Seen.Level[Index], PASSIVE_LEVEL);
    }
    ok(IsListEmpty(&Header.FilterContexts), "stream list still populated\n");
    FsRtlTeardownPerStreamContexts(&Header);
    ok_eq_ulong(Seen.Count, 2);
}
