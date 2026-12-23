/*
 * PROJECT:     VibeOS kernel-mode tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     The HAL's DMA routines, called by their exported names
 *
 * Most drivers reach these through their adapter's DMA_OPERATIONS table. Older ones,
 * and our scsiport, import them by name, which can be different code.
 *
 * IoMapTransfer returns one physically contiguous run at a time, so how often it is called
 * depends on where the buffer's pages landed. Each property is therefore judged once over all
 * the runs, which keeps the number of checks the same on every boot, and a second buffer has
 * its pages in descending order, so that no two of them can share a run.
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

typedef struct _DMA_EXPORTS
{
    PFN_ALLOCATE_CHANNEL AllocateChannel;
    PFN_MAP_TRANSFER MapTransfer;
    PFN_FLUSH_BUFFERS FlushBuffers;
    PFN_FREE_CHANNEL FreeChannel;
    PFN_FREE_MAP_REGISTERS FreeMapRegisters;
} DMA_EXPORTS, *PDMA_EXPORTS;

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

/* Buffer is where the pages are mapped; CurrentVa is the same byte as the MDL counts it.
 * MinimumRuns is how many pieces the transfer has to take at least. */
static
VOID
TestTransfers(
    _In_ PDMA_EXPORTS Dma,
    _In_ PVOID Adapter,
    _In_ PMDL Mdl,
    _In_ PUCHAR CurrentVa,
    _In_ PUCHAR Buffer,
    _In_ ULONG MinimumRuns)
{
    WAIT_CONTEXT_BLOCK Wcb;
    CHANNEL_CONTEXT Channel;
    PHYSICAL_ADDRESS Address, First, Last;
    ULONG Length, Total, Round, Runs, BadLengths, NullAddresses, WrongAddresses, BrokenRuns;
    NTSTATUS Status;
    KIRQL OldIrql;

    /* Every round needs the channel that the round before gave back: a channel that is
     * still held would queue the request, and the routine would not have run yet. */
    for (Round = 0; Round < 4; Round++)
    {
        RtlZeroMemory(&Channel, sizeof(Channel));
        Channel.Action = (Round & 1) ? KeepObject : DeallocateObjectKeepRegisters;
        RtlZeroMemory(&Wcb, sizeof(Wcb));
        /* Only passed through to the routine */
        Wcb.DeviceObject = (PVOID)&Status;
        Wcb.CurrentIrp = (PVOID)&Address;
        Wcb.DeviceContext = &Channel;

        KeRaiseIrql(DISPATCH_LEVEL, &OldIrql);
        Status = Dma->AllocateChannel(Adapter, &Wcb, BUFFER_PAGES, ChannelRoutine);
        KeLowerIrql(OldIrql);
        ok_eq_hex(Status, STATUS_SUCCESS);
        ok_eq_ulong(Channel.Calls, 1UL);
        if (skip(Channel.Calls == 1, "The channel was not granted\n"))
            break;
        ok_eq_uint(Channel.Irql, DISPATCH_LEVEL);
        ok_eq_pointer(Channel.DeviceObject, (PVOID)&Status);
        ok_eq_pointer(Channel.Irp, (PVOID)&Address);

        Runs = BadLengths = NullAddresses = WrongAddresses = BrokenRuns = 0;
        for (Total = 0; Total < TRANSFER_LENGTH; Total += Length)
        {
            Length = TRANSFER_LENGTH - Total;
            Address = Dma->MapTransfer(Adapter, Mdl, Channel.MapRegisterBase, CurrentVa + Total, &Length, TRUE);
            Runs++;
            if (Address.QuadPart == 0)
                NullAddresses++;
            First = MmGetPhysicalAddress(Buffer + Total);
            if (Address.QuadPart != First.QuadPart)
            {
                WrongAddresses++;
                trace("Run %lu mapped at 0x%I64x, buffer is at 0x%I64x\n", Runs, Address.QuadPart, First.QuadPart);
            }
            if (Length == 0 || Length > TRANSFER_LENGTH - Total)
            {
                BadLengths++;
                trace("Run %lu has length %lu, %lu left\n", Runs, Length, TRANSFER_LENGTH - Total);
                break;
            }
            /* The run must be contiguous to its last byte */
            Last = MmGetPhysicalAddress(Buffer + Total + Length - 1);
            if (Address.QuadPart + Length - 1 != Last.QuadPart)
            {
                BrokenRuns++;
                trace("Run %lu of %lu ends at 0x%I64x, buffer at 0x%I64x\n", Runs, Length,
                      Address.QuadPart + Length - 1, Last.QuadPart);
            }
        }
        ok_eq_ulong(NullAddresses, 0UL);
        ok_eq_ulong(WrongAddresses, 0UL);
        ok_eq_ulong(BadLengths, 0UL);
        ok_eq_ulong(BrokenRuns, 0UL);
        ok_eq_ulong(Total, (ULONG)TRANSFER_LENGTH);
        ok(Runs >= MinimumRuns && Runs <= BUFFER_PAGES, "%lu runs, expected %lu to %u\n",
           Runs, MinimumRuns, BUFFER_PAGES);

        ok_bool_true(Dma->FlushBuffers(Adapter, Mdl, Channel.MapRegisterBase, CurrentVa,
                                       TRANSFER_LENGTH, TRUE), "IoFlushAdapterBuffers returned");
        KeRaiseIrql(DISPATCH_LEVEL, &OldIrql);
        Dma->FreeMapRegisters(Adapter, Channel.MapRegisterBase, BUFFER_PAGES);
        if (Channel.Action == KeepObject)
            Dma->FreeChannel(Adapter);
        KeLowerIrql(OldIrql);
    }
}

static
VOID
TestPoolBuffer(
    _In_ PDMA_EXPORTS Dma,
    _In_ PVOID Adapter)
{
    PUCHAR Buffer;
    PMDL Mdl;

    Buffer = ExAllocatePoolWithTag(NonPagedPool, BUFFER_PAGES * PAGE_SIZE, 'aDmK');
    Mdl = Buffer ? IoAllocateMdl(Buffer + BUFFER_OFFSET, TRANSFER_LENGTH, FALSE, FALSE, NULL) : NULL;
    ok(Mdl != NULL, "No buffer or MDL\n");
    if (!skip(Mdl != NULL, "No buffer or MDL\n"))
    {
        MmBuildMdlForNonPagedPool(Mdl);
        TestTransfers(Dma, Adapter, Mdl, Buffer + BUFFER_OFFSET, Buffer + BUFFER_OFFSET, 1);
        IoFreeMdl(Mdl);
    }
    if (Buffer)
        ExFreePoolWithTag(Buffer, 'aDmK');
}

static
VOID
TestFragmentedBuffer(
    _In_ PDMA_EXPORTS Dma,
    _In_ PVOID Adapter)
{
    PHYSICAL_ADDRESS Low, High, Skip;
    PPFN_NUMBER Pages;
    PFN_NUMBER Page;
    PUCHAR Buffer;
    PMDL Mdl;
    ULONG i, j;

    Low.QuadPart = 0;
    High.QuadPart = -1;
    Skip.QuadPart = 0;
    Mdl = MmAllocatePagesForMdl(Low, High, Skip, BUFFER_PAGES * PAGE_SIZE);
    ok(Mdl != NULL && MmGetMdlByteCount(Mdl) == BUFFER_PAGES * PAGE_SIZE, "No pages\n");
    if (skip(Mdl != NULL, "No pages\n"))
        return;

    if (!skip(MmGetMdlByteCount(Mdl) == BUFFER_PAGES * PAGE_SIZE, "Too few pages\n"))
    {
        /* Descending, so no page is followed by its physical neighbour */
        Pages = MmGetMdlPfnArray(Mdl);
        for (i = 1; i < BUFFER_PAGES; i++)
        {
            Page = Pages[i];
            for (j = i; j > 0 && Pages[j - 1] < Page; j--)
                Pages[j] = Pages[j - 1];
            Pages[j] = Page;
        }

        Buffer = MmMapLockedPagesSpecifyCache(Mdl, KernelMode, MmCached, NULL, FALSE, NormalPagePriority);
        ok(Buffer != NULL, "The pages were not mapped\n");
        if (!skip(Buffer != NULL, "No mapping\n"))
        {
            TestTransfers(Dma, Adapter, Mdl, (PUCHAR)MmGetMdlVirtualAddress(Mdl) + BUFFER_OFFSET,
                          Buffer + BUFFER_OFFSET, BUFFER_PAGES);
            MmUnmapLockedPages(Buffer, Mdl);
        }
    }
    MmFreePagesFromMdl(Mdl);
    ExFreePool(Mdl);
}

START_TEST(HalDmaExports)
{
    PFN_GET_ADAPTER GetAdapter = GetExport(L"HalGetAdapter");
    DMA_EXPORTS Dma;
    DEVICE_DESCRIPTION Description;
    ULONG MapRegisters = 0;
    PVOID Adapter;
    PDMA_ADAPTER DmaAdapter;

    Dma.AllocateChannel = GetExport(L"HalAllocateAdapterChannel");
    Dma.MapTransfer = GetExport(L"IoMapTransfer");
    Dma.FlushBuffers = GetExport(L"IoFlushAdapterBuffers");
    Dma.FreeChannel = GetExport(L"IoFreeAdapterChannel");
    Dma.FreeMapRegisters = GetExport(L"IoFreeMapRegisters");
    if (skip(GetAdapter && Dma.AllocateChannel && Dma.MapTransfer && Dma.FlushBuffers && Dma.FreeChannel &&
             Dma.FreeMapRegisters, "A DMA export is missing\n"))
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

    TestPoolBuffer(&Dma, Adapter);
    TestFragmentedBuffer(&Dma, Adapter);

    DmaAdapter = Adapter;
    DmaAdapter->DmaOperations->PutDmaAdapter(DmaAdapter);
}
