/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     GPL-2.0-or-later
 * PURPOSE:     Job registration and non-FIFO teardown through native handles.
 */

#include <kmt_test.h>

START_TEST(PsJob)
{
    OBJECT_ATTRIBUTES Attributes;
    HANDLE Jobs[3] = { NULL, NULL, NULL };
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION Info;
    NTSTATUS Status;
    ULONG Index, Length = 0;

    InitializeObjectAttributes(&Attributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL);
    for (Index = 0; Index < RTL_NUMBER_OF(Jobs); ++Index)
    {
        Status = ZwCreateJobObject(&Jobs[Index], JOB_OBJECT_QUERY, &Attributes);
        ok_eq_hex(Status, STATUS_SUCCESS);
        if (!NT_SUCCESS(Status))
            goto Cleanup;
    }

    /* Retire the middle member, then its predecessor. */
    Status = ZwClose(Jobs[1]);
    ok_eq_hex(Status, STATUS_SUCCESS);
    Jobs[1] = NULL;
    Status = ZwClose(Jobs[0]);
    ok_eq_hex(Status, STATUS_SUCCESS);
    Jobs[0] = NULL;

    Status = ZwQueryInformationJobObject(Jobs[2], JobObjectBasicAccountingInformation,
                                         &Info, sizeof(Info), &Length);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (NT_SUCCESS(Status))
    {
        ok_eq_ulong(Length, sizeof(Info));
        ok_eq_ulong(Info.ActiveProcesses, 0);
    }

Cleanup:
    for (Index = 0; Index < RTL_NUMBER_OF(Jobs); ++Index)
    {
        if (Jobs[Index])
        {
            Status = ZwClose(Jobs[Index]);
            ok_eq_hex(Status, STATUS_SUCCESS);
        }
    }
    ok_eq_ulong(KeGetCurrentIrql(), PASSIVE_LEVEL);
}
