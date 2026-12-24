/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Test for KeRegisterNmiCallback and the return from a claimed NMI
 */

#include <kmt_test.h>

#ifdef _M_AMD64

/* The HAL maps the local APIC here. HalSendNMI does nothing in the uniprocessor HAL. */
#define LOCAL_APIC              0xFFFFFFFFFFFE0000ULL
#define APIC_REGISTER(Offset)   (*(volatile ULONG *)(LOCAL_APIC + (Offset)))
#define APIC_ID                 0x020
#define APIC_ICR_LOW            0x300
#define APIC_ICR_HIGH           0x310
#define ICR_NMI_ASSERT          0x4400
#define ICR_PENDING             0x1000

typedef struct _NMI_RECORD
{
    volatile LONG Calls;
    volatile KIRQL Irql;
    BOOLEAN Claim;
} NMI_RECORD, *PNMI_RECORD;

static
BOOLEAN
NTAPI
NmiCallback(
    IN PVOID Context,
    IN BOOLEAN Handled)
{
    PNMI_RECORD Record = Context;

    /* No ok() here: it takes locks, and an NMI may have interrupted their owner */
    Record->Irql = KeGetCurrentIrql();
    Record->Calls++;
    return Record->Claim;
}

/* Sends this processor an NMI and waits for it to have been delivered */
static
VOID
SendNmiToSelf(
    IN PNMI_RECORD Record,
    IN KIRQL Irql)
{
    KIRQL OldIrql;
    LONG Before = Record->Calls;
    ULONG i;

    KeRaiseIrql(Irql, &OldIrql);
    APIC_REGISTER(APIC_ICR_HIGH) = APIC_REGISTER(APIC_ID);
    APIC_REGISTER(APIC_ICR_LOW) = ICR_NMI_ASSERT;
    for (i = 0; i < 1000 && (Record->Calls == Before || (APIC_REGISTER(APIC_ICR_LOW) & ICR_PENDING)); i++)
        KeStallExecutionProcessor(10);
    ok_irql(Irql);
    KeLowerIrql(OldIrql);
}

START_TEST(KeNmi)
{
    /* Whichever is called first, one callback claims the NMI and one does not */
    NMI_RECORD Claims = { 0, 0, TRUE };
    NMI_RECORD Declines = { 0, 0, FALSE };
    PVOID ClaimsHandle, DeclinesHandle;
    NTSTATUS Status;
    LONG i;

    ClaimsHandle = KeRegisterNmiCallback(NmiCallback, &Claims);
    DeclinesHandle = KeRegisterNmiCallback(NmiCallback, &Declines);
    ok(ClaimsHandle != NULL, "ClaimsHandle is NULL\n");
    ok(DeclinesHandle != NULL, "DeclinesHandle is NULL\n");

    /* Without the callback that claims it, the NMI would be a bugcheck */
    if (!skip(ClaimsHandle != NULL && DeclinesHandle != NULL, "No callback\n"))
    {
        for (i = 1; i <= 3; i++)
        {
            SendNmiToSelf(&Claims, i == 3 ? DISPATCH_LEVEL : APC_LEVEL);
            ok_eq_long(Claims.Calls, i);
            ok_eq_long(Declines.Calls, i);
            ok_eq_uint(Claims.Irql, HIGH_LEVEL);
            ok_eq_uint(Declines.Irql, HIGH_LEVEL);
            ok_irql(PASSIVE_LEVEL);
            ok_bool_true(KmtAreInterruptsEnabled(), "Interrupts enabled:");
        }
    }

    /* ok_eq_hex evaluates its argument twice */
    if (DeclinesHandle)
    {
        Status = KeDeregisterNmiCallback(DeclinesHandle);
        ok_eq_hex(Status, STATUS_SUCCESS);
    }

    /* A callback that was removed is not called again */
    if (ClaimsHandle)
    {
        SendNmiToSelf(&Claims, APC_LEVEL);
        ok_eq_long(Claims.Calls, 4L);
        ok_eq_long(Declines.Calls, 3L);
        Status = KeDeregisterNmiCallback(ClaimsHandle);
        ok_eq_hex(Status, STATUS_SUCCESS);
    }
}

#else

START_TEST(KeNmi)
{
    skip(FALSE, "Only amd64 sends itself an NMI\n");
}

#endif
