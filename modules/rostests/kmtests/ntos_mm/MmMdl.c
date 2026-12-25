/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Kernel-Mode Test Suite MDL test
 * COPYRIGHT:   Copyright 2015,2023 Thomas Faber (thomas.faber@reactos.org)
 * COPYRIGHT:   Copyright 2017 Pierre Schweitzer (pierre@reactos.org)
 */

#include <kmt_test.h>

static
VOID
TestMmAllocatePagesForMdl(VOID)
{
    PMDL Mdl;
    PHYSICAL_ADDRESS LowAddress;
    PHYSICAL_ADDRESS HighAddress;
    PHYSICAL_ADDRESS SkipBytes;
    PVOID SystemVa;
    PMDL Mdls[32];
    PVOID SystemVas[32];
    ULONG i;
    PPFN_NUMBER MdlPages;
    ULONG MdlPageCount;

    LowAddress.QuadPart = 0;
    HighAddress.QuadPart = -1;
    SkipBytes.QuadPart = 0;
    /* simple allocate/free */
    Mdl = MmAllocatePagesForMdl(LowAddress,
                                HighAddress,
                                SkipBytes,
                                2 * 1024 * 1024);
    ok(Mdl != NULL, "MmAllocatePagesForMdl failed\n");
    if (skip(Mdl != NULL, "No Mdl\n"))
        return;
    ok(MmGetMdlByteCount(Mdl) == 2 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdl));
    ok(MmGetMdlVirtualAddress(Mdl) == NULL, "Virtual address: %p\n", MmGetMdlVirtualAddress(Mdl));
    ok(!(Mdl->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdl->MdlFlags);
    MdlPages = MmGetMdlPfnArray(Mdl);
    MdlPageCount = ADDRESS_AND_SIZE_TO_SPAN_PAGES(MmGetMdlVirtualAddress(Mdl), MmGetMdlByteCount(Mdl));
    ok(MdlPageCount == 2 * 1024 * 1024 / PAGE_SIZE, "MdlPageCount = %lu\n", MdlPageCount);
    for (i = 0; i < MdlPageCount; i++)
    {
        ok(MdlPages[i] != 0 && MdlPages[i] != (PFN_NUMBER)-1,
           "MdlPages[%lu] = 0x%I64x\n", i, (ULONGLONG)MdlPages[i]);
    }
    MmFreePagesFromMdl(Mdl);
    ExFreePoolWithTag(Mdl, 0);

    /* Now map/unmap it */
    Mdl = MmAllocatePagesForMdl(LowAddress,
                                HighAddress,
                                SkipBytes,
                                2 * 1024 * 1024);
    ok(Mdl != NULL, "MmAllocatePagesForMdl failed\n");
    if (skip(Mdl != NULL, "No Mdl\n"))
        return;
    ok(MmGetMdlByteCount(Mdl) == 2 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdl));
    ok(MmGetMdlVirtualAddress(Mdl) == NULL, "Virtual address: %p\n", MmGetMdlVirtualAddress(Mdl));
    ok(!(Mdl->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdl->MdlFlags);
    SystemVa = MmMapLockedPagesSpecifyCache(Mdl,
                                            KernelMode,
                                            MmCached,
                                            NULL,
                                            FALSE,
                                            NormalPagePriority);
    ok(SystemVa != NULL, "MmMapLockedPagesSpecifyCache failed\n");
    if (!skip(SystemVa != NULL, "No system VA\n"))
    {
        ok(MmGetMdlByteCount(Mdl) == 2 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdl));
        ok(MmGetMdlVirtualAddress(Mdl) == NULL, "Virtual address: %p, System VA: %p\n", MmGetMdlVirtualAddress(Mdl), SystemVa);
        ok(Mdl->MappedSystemVa == SystemVa, "MappedSystemVa: %p, System VA: %p\n", Mdl->MappedSystemVa, SystemVa);
        ok((Mdl->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdl->MdlFlags);
        MmUnmapLockedPages(SystemVa, Mdl);
    }
    ok(MmGetMdlByteCount(Mdl) == 2 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdl));
    ok(MmGetMdlVirtualAddress(Mdl) == NULL, "Virtual address: %p\n", MmGetMdlVirtualAddress(Mdl));
    ok(!(Mdl->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdl->MdlFlags);
    MmFreePagesFromMdl(Mdl);
    ExFreePoolWithTag(Mdl, 0);

    /* Now map it, and free without unmapping */
    Mdl = MmAllocatePagesForMdl(LowAddress,
                                HighAddress,
                                SkipBytes,
                                2 * 1024 * 1024);
    ok(Mdl != NULL, "MmAllocatePagesForMdl failed\n");
    if (skip(Mdl != NULL, "No Mdl\n"))
        return;
    ok(MmGetMdlByteCount(Mdl) == 2 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdl));
    ok(MmGetMdlVirtualAddress(Mdl) == NULL, "Virtual address: %p\n", MmGetMdlVirtualAddress(Mdl));
    ok(!(Mdl->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdl->MdlFlags);
    SystemVa = MmMapLockedPagesSpecifyCache(Mdl,
                                            KernelMode,
                                            MmCached,
                                            NULL,
                                            FALSE,
                                            NormalPagePriority);
    ok(SystemVa != NULL, "MmMapLockedPagesSpecifyCache failed\n");
    ok(MmGetMdlByteCount(Mdl) == 2 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdl));
    ok(MmGetMdlVirtualAddress(Mdl) == NULL, "Virtual address: %p, System VA: %p\n", MmGetMdlVirtualAddress(Mdl), SystemVa);
    ok(Mdl->MappedSystemVa == SystemVa, "MappedSystemVa: %p, System VA: %p\n", Mdl->MappedSystemVa, SystemVa);
    ok((Mdl->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdl->MdlFlags);
    MmFreePagesFromMdl(Mdl);
    ExFreePoolWithTag(Mdl, 0);

    /* try to allocate 2 GB -- should succeed (possibly with fewer pages) but not map */
    Mdl = MmAllocatePagesForMdl(LowAddress,
                                HighAddress,
                                SkipBytes,
                                2UL * 1024 * 1024 * 1024);
    ok(Mdl != NULL, "MmAllocatePagesForMdl failed for 2 GB\n");
    if (Mdl != NULL)
    {
        ok(MmGetMdlByteCount(Mdl) <= 2UL * 1024 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdl));
        ok(MmGetMdlVirtualAddress(Mdl) == NULL, "Virtual address: %p\n", MmGetMdlVirtualAddress(Mdl));
        ok(!(Mdl->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdl->MdlFlags);
        MdlPages = MmGetMdlPfnArray(Mdl);
        MdlPageCount = ADDRESS_AND_SIZE_TO_SPAN_PAGES(MmGetMdlVirtualAddress(Mdl), MmGetMdlByteCount(Mdl));
        ok(MdlPageCount <= 2UL * 1024 * 1024 * 1024 / PAGE_SIZE, "MdlPageCount = %lu\n", MdlPageCount);
        for (i = 0; i < MdlPageCount; i++)
        {
            if (MdlPages[i] == 0 ||
                MdlPages[i] == (PFN_NUMBER)-1)
            {
                ok(0, "MdlPages[%lu] = 0x%I64x\n", i, (ULONGLONG)MdlPages[i]);
            }
        }
        SystemVa = MmMapLockedPagesSpecifyCache(Mdl,
                                                KernelMode,
                                                MmCached,
                                                NULL,
                                                FALSE,
                                                NormalPagePriority);
#ifdef _M_IX86
        /*
         * MmAllocatePagesForMdl is allowed to return fewer pages than requested.
         * Only enforce the x86 mapping expectation if we actually got ~2GB.
         */
        if (MmGetMdlByteCount(Mdl) >= (1UL << 31))
            ok(SystemVa == NULL, "MmMapLockedPagesSpecifyCache succeeded for 2 GB\n");
        else
            trace("Skipping 2GB mapping expectation (allocated %lu bytes)\n",
                  MmGetMdlByteCount(Mdl));
#endif
        if (SystemVa != NULL)
            MmUnmapLockedPages(SystemVa, Mdl);
        ok(MmGetMdlByteCount(Mdl) <= 2UL * 1024 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdl));
        ok(MmGetMdlVirtualAddress(Mdl) == NULL, "Virtual address: %p\n", MmGetMdlVirtualAddress(Mdl));
        ok(!(Mdl->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdl->MdlFlags);
        MmFreePagesFromMdl(Mdl);
        ExFreePoolWithTag(Mdl, 0);
    }

    /* now allocate and map 32 MB Mdls until we fail */
    for (i = 0; i < sizeof(Mdls) / sizeof(Mdls[0]); i++)
    {
        Mdls[i] = MmAllocatePagesForMdl(LowAddress,
                                        HighAddress,
                                        SkipBytes,
                                        32 * 1024 * 1024);
        if (Mdls[i] == NULL)
        {
            trace("MmAllocatePagesForMdl failed with i = %lu\n", i);
            break;
        }
        ok(MmGetMdlVirtualAddress(Mdls[i]) == NULL, "Virtual address: %p\n", MmGetMdlVirtualAddress(Mdls[i]));
        ok(!(Mdls[i]->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdls[i]->MdlFlags);
        SystemVas[i] = MmMapLockedPagesSpecifyCache(Mdls[i],
                                                    KernelMode,
                                                    MmCached,
                                                    NULL,
                                                    FALSE,
                                                    NormalPagePriority);
        if (SystemVas[i] == NULL)
        {
            ok(MmGetMdlByteCount(Mdls[i]) <= 32 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdls[i]));
            ok(MmGetMdlVirtualAddress(Mdls[i]) == NULL, "Virtual address: %p\n", MmGetMdlVirtualAddress(Mdls[i]));
            ok(!(Mdls[i]->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdls[i]->MdlFlags);
            trace("MmMapLockedPagesSpecifyCache failed with i = %lu\n", i);
            break;
        }
        ok(MmGetMdlByteCount(Mdls[i]) <= 32 * 1024 * 1024, "Byte count: %lu\n", MmGetMdlByteCount(Mdls[i]));
        ok(MmGetMdlVirtualAddress(Mdls[i]) == NULL, "Virtual address: %p, System VA: %p\n", MmGetMdlVirtualAddress(Mdls[i]), SystemVas[i]);
        ok(Mdls[i]->MappedSystemVa == SystemVas[i], "MappedSystemVa: %p\n", Mdls[i]->MappedSystemVa, SystemVas[i]);
        ok((Mdls[i]->MdlFlags & MDL_MAPPED_TO_SYSTEM_VA), "MdlFlags: %lx\n", Mdls[i]->MdlFlags);
    }
    for (i = 0; i < sizeof(Mdls) / sizeof(Mdls[0]); i++)
    {
        if (Mdls[i] == NULL)
            break;
        if (SystemVas[i] != NULL)
            MmUnmapLockedPages(SystemVas[i], Mdls[i]);
        MmFreePagesFromMdl(Mdls[i]);
        ExFreePoolWithTag(Mdls[i], 0);
        if (SystemVas[i] == NULL)
            break;
    }
}

static
VOID
TestMmBuildMdlForNonPagedPool(VOID)
{
    PVOID Page;
    PMDL Mdl;

    Page = ExAllocatePoolWithTag(PagedPool, PAGE_SIZE, 'Test');
    ok(Page != NULL, "ExAllocatePoolWithTag failed\n");
    if (skip(Page != NULL, "No buffer\n"))
        return;

    Mdl = IoAllocateMdl(Page, PAGE_SIZE, FALSE, FALSE, NULL);
    ok(Mdl != NULL, "IoAllocateMdl failed\n");
    if (skip(Mdl != NULL, "No MDL\n"))
        return;

    ok((Mdl->MdlFlags & MDL_PAGES_LOCKED) == 0, "MDL locked\n");
    ok((Mdl->MdlFlags & MDL_SOURCE_IS_NONPAGED_POOL) == 0, "MDL from non paged\n");

    // This fails an assertion on Windows 8+ checked and can bugcheck Windows 10+ free.
    if (GetNTVersion() < _WIN32_WINNT_WIN8)
    {
        MmBuildMdlForNonPagedPool(Mdl);
        ok((Mdl->MdlFlags & MDL_PAGES_LOCKED) == 0, "MDL locked\n");
        ok((Mdl->MdlFlags & MDL_SOURCE_IS_NONPAGED_POOL) != 0, "MDL from paged\n");
    }

    IoFreeMdl(Mdl);
    ExFreePoolWithTag(Page, 'Test');

    Page = ExAllocatePoolWithTag(NonPagedPool, PAGE_SIZE, 'Test');
    ok(Page != NULL, "ExAllocatePoolWithTag failed\n");
    if (skip(Page != NULL, "No buffer\n"))
        return;

    Mdl = IoAllocateMdl(Page, PAGE_SIZE, FALSE, FALSE, NULL);
    ok(Mdl != NULL, "IoAllocateMdl failed\n");
    if (skip(Mdl != NULL, "No MDL\n"))
        return;

    ok((Mdl->MdlFlags & MDL_PAGES_LOCKED) == 0, "MDL locked\n");
    ok((Mdl->MdlFlags & MDL_SOURCE_IS_NONPAGED_POOL) == 0, "MDL from non paged\n");

    MmBuildMdlForNonPagedPool(Mdl);
    ok((Mdl->MdlFlags & MDL_PAGES_LOCKED) == 0, "MDL locked\n");
    ok((Mdl->MdlFlags & MDL_SOURCE_IS_NONPAGED_POOL) != 0, "MDL from paged\n");

    IoFreeMdl(Mdl);
    ExFreePoolWithTag(Page, 'Test');
}

/*
 * vibeos: a kernel-mode write to a fresh page of a pagefile-backed section view,
 * taken while physical memory is exhausted. That fault goes through the
 * prototype-PTE demand-zero path, whose page allocation fails with
 * STATUS_NO_MEMORY; MmAccessFault must wait for pages and retry instead of
 * completing the fault on a never-validated prototype PTE (which double-released
 * the PFN lock and ended in BUGCHECK 0xBE on arm64). The writer is started before
 * the drain (a thread needs a stack), released once memory is gone, and must
 * finish with its value in place after the pages are given back.
 */
typedef struct _OOM_PROTO_FAULT_CONTEXT
{
    PVOID View;
    KEVENT Go;
    volatile LONG Next;
    volatile LONG Done;
} OOM_PROTO_FAULT_CONTEXT, *POOM_PROTO_FAULT_CONTEXT;

/* Several writers at once: they all wait for the same balancer pass, and it must wake every
 * one of them, not just the first */
#define OOM_PROTO_WRITERS 4

static KSTART_ROUTINE OomProtoFaultWorker;
static
VOID
NTAPI
OomProtoFaultWorker(
    _In_ PVOID Context)
{
    POOM_PROTO_FAULT_CONTEXT Ctx = Context;

    ULONG Page = InterlockedIncrement(&Ctx->Next) - 1;

    KeWaitForSingleObject(&Ctx->Go, Executive, KernelMode, FALSE, NULL);
    *(volatile ULONG *)((PUCHAR)Ctx->View + Page * PAGE_SIZE) = 0x4F4F4D21;
    InterlockedIncrement(&Ctx->Done);
}

#define OOM_MAX_MDLS 8192
static PMDL OomMdls[OOM_MAX_MDLS];

static
VOID
TestProtoFaultOutOfMemory(VOID)
{
    static const SIZE_T ChunkSizes[] = { 32 * 1024 * 1024, 64 * 1024, PAGE_SIZE };
    PHYSICAL_ADDRESS LowAddress, HighAddress, SkipBytes;
    OBJECT_ATTRIBUTES ObjectAttributes;
    LARGE_INTEGER MaximumSize, Timeout;
    OOM_PROTO_FAULT_CONTEXT Ctx;
    PVOID SectionObject = NULL;
    HANDLE SectionHandle;
    SIZE_T ViewSize = 0;
    PKTHREAD Threads[OOM_PROTO_WRITERS];
    NTSTATUS Status;
    ULONG Count = 0, i, c;
    LONG DoneWhileDrained;

    LowAddress.QuadPart = 0;
    HighAddress.QuadPart = -1;
    SkipBytes.QuadPart = 0;

    InitializeObjectAttributes(&ObjectAttributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL);
    MaximumSize.QuadPart = OOM_PROTO_WRITERS * PAGE_SIZE;
    /* Zw*, not MmCreateSection: the test runs with PreviousMode == UserMode, and
     * MmCreateSection would probe our kernel-stack MaximumSize as a user pointer */
    Status = ZwCreateSection(&SectionHandle,
                             SECTION_ALL_ACCESS,
                             &ObjectAttributes,
                             &MaximumSize,
                             PAGE_READWRITE,
                             SEC_COMMIT,
                             NULL);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No section\n"))
        return;
    Status = ObReferenceObjectByHandle(SectionHandle,
                                       SECTION_ALL_ACCESS,
                                       NULL,
                                       KernelMode,
                                       &SectionObject,
                                       NULL);
    ZwClose(SectionHandle);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No section object\n"))
        return;

    Ctx.View = NULL;
    Status = MmMapViewInSystemSpace(SectionObject, &Ctx.View, &ViewSize);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No view\n"))
    {
        ObDereferenceObject(SectionObject);
        return;
    }

    KeInitializeEvent(&Ctx.Go, NotificationEvent, FALSE);
    Ctx.Next = 0;
    Ctx.Done = 0;
    for (i = 0; i < OOM_PROTO_WRITERS; i++)
        Threads[i] = KmtStartThread(OomProtoFaultWorker, &Ctx);

    /* Take every page the allocator will give, big chunks first */
    for (c = 0; c < sizeof(ChunkSizes) / sizeof(ChunkSizes[0]); c++)
    {
        while (Count < OOM_MAX_MDLS)
        {
            OomMdls[Count] = MmAllocatePagesForMdl(LowAddress, HighAddress, SkipBytes, ChunkSizes[c]);
            if (OomMdls[Count] == NULL)
                break;
            Count++;
        }
    }
    {
        ULONG Pages = 0;
        for (i = 0; i < Count; i++)
            Pages += MmGetMdlByteCount(OomMdls[i]) >> PAGE_SHIFT;
        trace("Drained %lu pages into %lu MDLs\n", Pages, Count);
    }

    /* Fault the fresh section page with no page to give it */
    KeSetEvent(&Ctx.Go, IO_NO_INCREMENT, FALSE);
    Timeout.QuadPart = -250 * 10 * 1000; /* 250 ms: keep the drained window short */
    KeDelayExecutionThread(KernelMode, FALSE, &Timeout);
    DoneWhileDrained = Ctx.Done;
    trace("%ld of %d writes completed while memory was drained\n", DoneWhileDrained, OOM_PROTO_WRITERS);

    for (i = 0; i < Count; i++)
    {
        MmFreePagesFromMdl(OomMdls[i]);
        ExFreePoolWithTag(OomMdls[i], 0);
        OomMdls[i] = NULL;
    }

    /* Every write must now complete (the fault retried) and stick. Report a stuck one before
     * KmtFinishThread waits for it without a limit. */
    Timeout.QuadPart = -10LL * 1000 * 10 * 1000;
    for (i = 0; i < OOM_PROTO_WRITERS; i++)
    {
        Status = KeWaitForSingleObject(Threads[i], Executive, KernelMode, FALSE, &Timeout);
        ok(Status == STATUS_SUCCESS, "Writer %lu still waiting for pages, %ld of %d done\n",
           i, Ctx.Done, OOM_PROTO_WRITERS);
    }
    for (i = 0; i < OOM_PROTO_WRITERS; i++)
    {
        KmtFinishThread(Threads[i], NULL);
        ok_eq_hex(*(volatile ULONG *)((PUCHAR)Ctx.View + i * PAGE_SIZE), 0x4F4F4D21UL);
    }
    ok_eq_long(Ctx.Done, (LONG)OOM_PROTO_WRITERS);

    Status = MmUnmapViewInSystemSpace(Ctx.View);
    ok_eq_hex(Status, STATUS_SUCCESS);
    ObDereferenceObject(SectionObject);
}

/*
 * vibeos: the balancer must never block on a process's address space lock. A thread that
 * commits memory holds that lock and waits for the balancer when it needs a page table
 * page; if the balancer then blocks on the lock to trim the same process, neither wakes,
 * and every later out-of-pages fault in the system waits behind them.
 *
 * Racing for that is unreliable, so test the rule: hold this process's lock, drain memory,
 * let another process ask for pages, then give some back with the lock still held. The
 * balancer has to get past the pages this process maps before it can wake the other
 * process; a blocked one leaves it waiting with memory free. The pages come from here
 * because the balancer may have none to give: without a pagefile, private pages stay. The
 * lock is released afterwards either way, so a balancer that blocks fails the test without
 * hanging the guest.
 */
#define OOM_COMMIT_STRIDE (4 * 1024 * 1024) /* a new page table on every arch */
#define OOM_COMMIT_COUNT 64
#define OOM_DRAIN_ROUNDS 8

typedef struct _OOM_COMMIT_CONTEXT
{
    PVOID Base;
    KEVENT Go;
    NTSTATUS Status;
    volatile LONG Committed;
} OOM_COMMIT_CONTEXT, *POOM_COMMIT_CONTEXT;

static OOM_COMMIT_CONTEXT OomCommit;

/* Runs in the System process, where KmtStartThread creates its threads */
static KSTART_ROUTINE OomCommitWorker;
static
VOID
NTAPI
OomCommitWorker(
    _In_ PVOID Context)
{
    POOM_COMMIT_CONTEXT Ctx = Context;
    SIZE_T Size = OOM_COMMIT_COUNT * OOM_COMMIT_STRIDE;
    NTSTATUS Status;
    ULONG i;

    Status = ZwAllocateVirtualMemory(ZwCurrentProcess(), &Ctx->Base, 0, &Size,
                                     MEM_RESERVE, PAGE_READWRITE);
    KeWaitForSingleObject(&Ctx->Go, Executive, KernelMode, FALSE, NULL);
    for (i = 0; i < OOM_COMMIT_COUNT && NT_SUCCESS(Status); i++)
    {
        PVOID Address = (PUCHAR)Ctx->Base + i * OOM_COMMIT_STRIDE;

        Size = PAGE_SIZE;
        Status = ZwAllocateVirtualMemory(ZwCurrentProcess(), &Address, 0, &Size,
                                         MEM_COMMIT, PAGE_READWRITE);
        if (NT_SUCCESS(Status))
            InterlockedIncrement(&Ctx->Committed);
    }
    if (Ctx->Base != NULL)
    {
        Size = 0;
        ZwFreeVirtualMemory(ZwCurrentProcess(), &Ctx->Base, &Size, MEM_RELEASE);
    }
    Ctx->Status = Status;
}

static
VOID
TestTrimWithLockedProcess(VOID)
{
    static const SIZE_T ChunkSizes[] = { 32 * 1024 * 1024, 64 * 1024, PAGE_SIZE };
    PKGUARDED_MUTEX Lock = &PsGetCurrentProcess()->AddressCreationLock;
    PHYSICAL_ADDRESS LowAddress, HighAddress, SkipBytes;
    LARGE_INTEGER Timeout;
    PKTHREAD Thread;
    NTSTATUS Status;
    ULONG Count = 0, First = 0, i, c, Round;
    LONG CommittedWhileDrained, CommittedWhileLocked;

    LowAddress.QuadPart = 0;
    HighAddress.QuadPart = -1;
    SkipBytes.QuadPart = 0;

    RtlZeroMemory(&OomCommit, sizeof(OomCommit));
    OomCommit.Status = STATUS_PENDING;
    KeInitializeEvent(&OomCommit.Go, NotificationEvent, FALSE);
    Thread = KmtStartThread(OomCommitWorker, &OomCommit);
    if (skip(Thread != NULL, "No thread\n"))
        return;

    KeAcquireGuardedMutex(Lock);

    /* Several rounds: each takes back what the balancer freed, so it keeps walking the
     * page list until it has met pages this process maps */
    for (Round = 0; Round < OOM_DRAIN_ROUNDS; Round++)
    {
        for (c = 0; c < sizeof(ChunkSizes) / sizeof(ChunkSizes[0]); c++)
        {
            while (Count < OOM_MAX_MDLS)
            {
                OomMdls[Count] = MmAllocatePagesForMdl(LowAddress, HighAddress, SkipBytes, ChunkSizes[c]);
                if (OomMdls[Count] == NULL)
                    break;
                Count++;
            }
        }
        if (Round == 0)
            First = Count;
        Timeout.QuadPart = -50 * 10 * 1000; /* 50 ms */
        KeDelayExecutionThread(KernelMode, FALSE, &Timeout);
    }

    KeSetEvent(&OomCommit.Go, IO_NO_INCREMENT, FALSE);
    Timeout.QuadPart = -500 * 10 * 1000; /* 500 ms: the commits are now waiting for pages */
    KeDelayExecutionThread(KernelMode, FALSE, &Timeout);
    CommittedWhileDrained = OomCommit.Committed;
    if (Count != 0)
    {
        MmFreePagesFromMdl(OomMdls[0]); /* a 32 MB one */
        ExFreePoolWithTag(OomMdls[0], 0);
        OomMdls[0] = NULL;
    }
    Timeout.QuadPart = -10LL * 1000 * 10 * 1000;
    Status = KeWaitForSingleObject(Thread, Executive, KernelMode, FALSE, &Timeout);
    CommittedWhileLocked = OomCommit.Committed;

    KeReleaseGuardedMutex(Lock);

    for (i = 1; i < Count; i++)
    {
        MmFreePagesFromMdl(OomMdls[i]);
        ExFreePoolWithTag(OomMdls[i], 0);
        OomMdls[i] = NULL;
    }

    trace("Drained into %lu MDLs, %lu of them refills; %ld commits while drained, %ld while locked\n",
          Count, Count - First, CommittedWhileDrained, CommittedWhileLocked);
    ok_eq_hex(Status, STATUS_SUCCESS);
    ok(CommittedWhileLocked == OOM_COMMIT_COUNT,
       "Balancer blocked on a held address space lock: %ld of %d commits\n",
       CommittedWhileLocked, OOM_COMMIT_COUNT);

    /* The commits must finish now that the lock and the pages are back */
    KmtFinishThread(Thread, NULL);
    ok_eq_hex(OomCommit.Status, STATUS_SUCCESS);
}

START_TEST(MmMdl)
{
    TestMmAllocatePagesForMdl();
    TestMmBuildMdlForNonPagedPool();
    TestProtoFaultOutOfMemory();
    TestTrimWithLockedProcess();
}
