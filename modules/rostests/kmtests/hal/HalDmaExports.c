/*
 * PROJECT:     VibeOS kernel-mode tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     The HAL's DMA routines, called by their exported names
 *
 * Most drivers reach these through their adapter's DMA_OPERATIONS table. Older ones,
 * and our scsiport, import them by name, which can be different code.
 */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

#define BUFFER_PAGES    4
#define BUFFER_OFFSET   0x123
#define TRANSFER_LENGTH (3 * PAGE_SIZE - 0x40)

typedef PVOID (NTAPI *PFN_GET_ADAPTER)(PDEVICE_DESCRIPTION, PULONG);
typedef NTSTATUS (NTAPI *PFN_ALLOCATE_CHANNEL)(PVOID, PWAIT_CONTEXT_BLOCK, ULONG, PDRIVER_CONTROL);
typedef PHYSICAL_ADDRESS (NTAPI *PFN_MAP_TRANSFER)(PVOID, PMDL, PVOID, PVOID, PULONG, BOOLEAN);
typedef BOOLEAN (NTAPI *PFN_FLUSH_BUFFERS)(PVOID, PMDL, PVOID, PVOID, ULONG, BOOLEAN);
typedef VOID (NTAPI *PFN_FREE_CHANNEL)(PVOID);
typedef VOID (NTAPI *PFN_FREE_MAP_REGISTERS)(PVOID, PVOID, ULONG);

typedef struct _CHANNEL_CONTEXT
{
    IO_ALLOCATION_ACTION Action;
    ULONG Calls;
    KIRQL Irql;
    PDEVICE_OBJECT DeviceObject;
    PIRP Irp;
    PVOID MapRegisterBase;
} CHANNEL_CONTEXT, *PCHANNEL_CONTEXT;

static
PVOID
GetExport(
    _In_ PCWSTR Name)
{
    UNICODE_STRING String;
    PVOID Routine;

    RtlInitUnicodeString(&String, Name);
    Routine = MmGetSystemRoutineAddress(&String);
    ok(Routine != NULL, "%ls is not exported\n", Name);
    return Routine;
}

static DRIVER_CONTROL ChannelRoutine;
static
IO_ALLOCATION_ACTION
NTAPI
ChannelRoutine(
    _In_ PDEVICE_OBJECT DeviceObject,
    _Inout_ PIRP Irp,
    _In_ PVOID MapRegisterBase,
    _In_ PVOID Context)
{
    PCHANNEL_CONTEXT Channel = Context;

    Channel->Calls++;
    Channel->Irql = KeGetCurrentIrql();
    Channel->DeviceObject = DeviceObject;
    Channel->Irp = Irp;
    Channel->MapRegisterBase = MapRegisterBase;
    return Channel->Action;
}

START_TEST(HalDmaExports)
{
    PFN_GET_ADAPTER GetAdapter = GetExport(L"HalGetAdapter");
    PFN_ALLOCATE_CHANNEL AllocateChannel = GetExport(L"HalAllocateAdapterChannel");
    PFN_MAP_TRANSFER MapTransfer = GetExport(L"IoMapTransfer");
    PFN_FLUSH_BUFFERS FlushBuffers = GetExport(L"IoFlushAdapterBuffers");
    PFN_FREE_CHANNEL FreeChannel = GetExport(L"IoFreeAdapterChannel");
    PFN_FREE_MAP_REGISTERS FreeMapRegisters = GetExport(L"IoFreeMapRegisters");
    DEVICE_DESCRIPTION Description;
    WAIT_CONTEXT_BLOCK Wcb;
    CHANNEL_CONTEXT Channel;
    PHYSICAL_ADDRESS Address, Expected;
    ULONG MapRegisters = 0, Length, Total, Round;
    PVOID Adapter;
    PDMA_ADAPTER DmaAdapter;
    PUCHAR Buffer, Va;
    PMDL Mdl;
    NTSTATUS Status;
    KIRQL OldIrql;

    if (skip(GetAdapter && AllocateChannel && MapTransfer && FlushBuffers && FreeChannel && FreeMapRegisters,
             "A DMA export is missing\n"))
        return;

    RtlZeroMemory(&Description, sizeof(Description));
    Description.Version = DEVICE_DESCRIPTION_VERSION;
    Description.Master = TRUE;
    Description.ScatterGather = TRUE;
    Description.Dma32BitAddresses = TRUE;
    Description.Dma64BitAddresses = TRUE;
    Description.InterfaceType = PCIBus;
    Description.MaximumLength = BUFFER_PAGES * PAGE_SIZE;
    Adapter = GetAdapter(&Description, &MapRegisters);
    ok(Adapter != NULL, "HalGetAdapter failed\n");
    if (skip(Adapter != NULL, "No adapter\n"))
        return;
    ok(MapRegisters >= BUFFER_PAGES, "MapRegisters = %lu\n", MapRegisters);

    Buffer = ExAllocatePoolWithTag(NonPagedPool, BUFFER_PAGES * PAGE_SIZE, 'aDmK');
    Mdl = Buffer ? IoAllocateMdl(Buffer + BUFFER_OFFSET, TRANSFER_LENGTH, FALSE, FALSE, NULL) : NULL;
    ok(Mdl != NULL, "No buffer or MDL\n");
    if (!skip(Mdl != NULL, "No buffer or MDL\n"))
    {
        MmBuildMdlForNonPagedPool(Mdl);

        /* Every round needs the channel that the round before gave back: a channel that is
         * still held would queue the request, and the routine would not have run yet. */
        for (Round = 0; Round < 4; Round++)
        {
            RtlZeroMemory(&Channel, sizeof(Channel));
            Channel.Action = (Round & 1) ? KeepObject : DeallocateObjectKeepRegisters;
            RtlZeroMemory(&Wcb, sizeof(Wcb));
            /* Only passed through to the routine */
            Wcb.DeviceObject = (PVOID)&Description;
            Wcb.CurrentIrp = (PVOID)&Address;
            Wcb.DeviceContext = &Channel;

            KeRaiseIrql(DISPATCH_LEVEL, &OldIrql);
            Status = AllocateChannel(Adapter, &Wcb, BUFFER_PAGES, ChannelRoutine);
            KeLowerIrql(OldIrql);
            ok_eq_hex(Status, STATUS_SUCCESS);
            ok_eq_ulong(Channel.Calls, 1UL);
            if (skip(Channel.Calls == 1, "The channel was not granted\n"))
                break;
            ok_eq_uint(Channel.Irql, DISPATCH_LEVEL);
            ok_eq_pointer(Channel.DeviceObject, (PVOID)&Description);
            ok_eq_pointer(Channel.Irp, (PVOID)&Address);

            for (Total = 0; Total < TRANSFER_LENGTH; Total += Length)
            {
                Va = Buffer + BUFFER_OFFSET + Total;
                Length = TRANSFER_LENGTH - Total;
                Address = MapTransfer(Adapter, Mdl, Channel.MapRegisterBase, Va, &Length, TRUE);
                Expected = MmGetPhysicalAddress(Va);
                ok(Address.QuadPart != 0, "Mapped at address 0\n");
                ok(Address.QuadPart == Expected.QuadPart, "Mapped at 0x%I64x, buffer is at 0x%I64x\n",
                   Address.QuadPart, Expected.QuadPart);
                ok(Length != 0 && Length <= TRANSFER_LENGTH - Total, "Length = %lu\n", Length);
                if (Length == 0 || Length > TRANSFER_LENGTH - Total)
                    break;
                /* The run must be contiguous to its last byte */
                Expected = MmGetPhysicalAddress(Va + Length - 1);
                ok(Address.QuadPart + Length - 1 == Expected.QuadPart, "Run of %lu ends at 0x%I64x, buffer at 0x%I64x\n",
                   Length, Address.QuadPart + Length - 1, Expected.QuadPart);
            }
            ok_eq_ulong(Total, (ULONG)TRANSFER_LENGTH);

            ok_bool_true(FlushBuffers(Adapter, Mdl, Channel.MapRegisterBase, Buffer + BUFFER_OFFSET,
                                      TRANSFER_LENGTH, TRUE), "IoFlushAdapterBuffers returned");
            KeRaiseIrql(DISPATCH_LEVEL, &OldIrql);
            FreeMapRegisters(Adapter, Channel.MapRegisterBase, BUFFER_PAGES);
            if (Channel.Action == KeepObject)
                FreeChannel(Adapter);
            KeLowerIrql(OldIrql);
        }
        IoFreeMdl(Mdl);
    }
    if (Buffer)
        ExFreePoolWithTag(Buffer, 'aDmK');

    DmaAdapter = Adapter;
    DmaAdapter->DmaOperations->PutDmaAdapter(DmaAdapter);
}
