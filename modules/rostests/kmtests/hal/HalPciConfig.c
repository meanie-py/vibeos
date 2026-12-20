/*
 * PROJECT:     ReactOS Kernel-Mode Tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     PCI configuration reads from several CPUs at once
 *
 * A type 1 access is two port steps: the address to CF8, then the data through CFC. Without the HAL's
 * lock, two CPUs interleave them and one reads the other's device. Each CPU reads its own device's ID
 * here, so that shows up as a wrong ID. With one CPU or one device there is nothing to race.
 */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

#define MAX_READERS 8
#define READS_PER_CPU 10000

typedef struct _READER
{
    KAFFINITY Affinity;
    PKEVENT Go;
    ULONG Slot;
    ULONG Expected;
    ULONG Short;
    ULONG Wrong;
    ULONG FirstWrong;
} READER, *PREADER;

static
ULONG
ReadId(ULONG Slot, PULONG Id)
{
    *Id = 0x55555555;
    return HalGetBusDataByOffset(PCIConfiguration, 0, Slot, Id,
                                 FIELD_OFFSET(PCI_COMMON_HEADER, VendorID), sizeof(*Id));
}

static
VOID
NTAPI
ReaderThread(PVOID Context)
{
    PREADER Reader = Context;
    ULONG i, Id;

    KeSetSystemAffinityThread(Reader->Affinity);
    KeWaitForSingleObject(Reader->Go, Executive, KernelMode, FALSE, NULL);
    for (i = 0; i < READS_PER_CPU; i++)
    {
        if (ReadId(Reader->Slot, &Id) != sizeof(Id))
            Reader->Short++;
        else if (Id != Reader->Expected && Reader->Wrong++ == 0)
            Reader->FirstWrong = Id;
    }
    KeRevertToUserAffinityThread();
}

START_TEST(HalPciConfig)
{
    static READER Readers[MAX_READERS];
    PKTHREAD Threads[MAX_READERS];
    ULONG Slots[MAX_READERS], Ids[MAX_READERS];
    ULONG Devices = 0, Count = 0, i, j, Id;
    KAFFINITY Active = KeQueryActiveProcessors();
    PCI_SLOT_NUMBER Slot;
    KEVENT Go;

    /* Devices on bus 0 whose IDs all differ, so that reading the wrong one is visible */
    for (i = 0; i < PCI_MAX_DEVICES && Devices < MAX_READERS; i++)
    {
        Slot.u.AsULONG = 0;
        Slot.u.bits.DeviceNumber = i;
        if (ReadId(Slot.u.AsULONG, &Id) != sizeof(Id) || (Id & 0xFFFF) == PCI_INVALID_VENDORID)
            continue;
        for (j = 0; j < Devices && Ids[j] != Id; j++)
            ;
        if (j < Devices)
            continue;
        Slots[Devices] = Slot.u.AsULONG;
        Ids[Devices++] = Id;
    }
    trace("%lu distinct devices on bus 0, active CPUs 0x%Ix\n", Devices, (ULONG_PTR)Active);
    if (skip(Devices >= 2, "Fewer than two distinct PCI devices\n"))
        return;

    KeInitializeEvent(&Go, NotificationEvent, FALSE);
    RtlZeroMemory(Readers, sizeof(Readers));
    for (i = 0; i < sizeof(KAFFINITY) * 8 && Count < MAX_READERS; i++)
    {
        if (!(Active & ((KAFFINITY)1 << i)))
            continue;
        Readers[Count].Affinity = (KAFFINITY)1 << i;
        Readers[Count].Go = &Go;
        Readers[Count].Slot = Slots[Count % Devices];
        Readers[Count].Expected = Ids[Count % Devices];
        Threads[Count] = KmtStartThread(ReaderThread, &Readers[Count]);
        Count++;
    }
    KeSetEvent(&Go, IO_NO_INCREMENT, FALSE);

    for (i = 0; i < Count; i++)
    {
        KmtFinishThread(Threads[i], NULL);
        ok(Readers[i].Short == 0, "CPU reader %lu: %lu short reads\n", i, Readers[i].Short);
        ok(Readers[i].Wrong == 0, "CPU reader %lu: %lu of %u reads returned another device (0x%08lx, expected 0x%08lx)\n",
           i, Readers[i].Wrong, READS_PER_CPU, Readers[i].FirstWrong, Readers[i].Expected);
    }
}
