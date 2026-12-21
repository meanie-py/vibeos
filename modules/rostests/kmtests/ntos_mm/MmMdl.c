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
    volatile LONG Done;
} OOM_PROTO_FAULT_CONTEXT, *POOM_PROTO_FAULT_CONTEXT;

static KSTART_ROUTINE OomProtoFaultWorker;
static
VOID
NTAPI
OomProtoFaultWorker(
    _In_ PVOID Context)
{
    POOM_PROTO_FAULT_CONTEXT Ctx = Context;

    KeWaitForSingleObject(&Ctx->Go, Executive, KernelMode, FALSE, NULL);
    *(volatile ULONG *)Ctx->View = 0x4F4F4D21;
    InterlockedExchange(&Ctx->Done, 1);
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
    PKTHREAD Thread;
    NTSTATUS Status;
    ULONG Count = 0, i, c;
    LONG DoneWhileDrained;

    LowAddress.QuadPart = 0;
    HighAddress.QuadPart = -1;
    SkipBytes.QuadPart = 0;

    InitializeObjectAttributes(&ObjectAttributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL);
    MaximumSize.QuadPart = 4 * PAGE_SIZE;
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
    Ctx.Done = 0;
    Thread = KmtStartThread(OomProtoFaultWorker, &Ctx);
    if (skip(Thread != NULL, "No thread\n"))
    {
        MmUnmapViewInSystemSpace(Ctx.View);
        ObDereferenceObject(SectionObject);
        return;
    }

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
    KeWaitForSingleObject(Thread, Executive, KernelMode, FALSE, &Timeout);
    DoneWhileDrained = Ctx.Done;
    trace("Write %s while memory was drained\n", DoneWhileDrained ? "completed" : "was waiting");

    for (i = 0; i < Count; i++)
    {
        MmFreePagesFromMdl(OomMdls[i]);
        ExFreePoolWithTag(OomMdls[i], 0);
        OomMdls[i] = NULL;
    }

    /* The write must now complete (the fault retried) and stick */
    KmtFinishThread(Thread, NULL);
    ok_eq_long(Ctx.Done, 1L);
    ok_eq_hex(*(volatile ULONG *)Ctx.View, 0x4F4F4D21UL);

    Status = MmUnmapViewInSystemSpace(Ctx.View);
    ok_eq_hex(Status, STATUS_SUCCESS);
    ObDereferenceObject(SectionObject);
}

/*
 * vibeos: committing memory while physical memory is exhausted. The commit holds the
 * process's address space lock and needs page table pages. The balancer, looking for
 * pages, trims the same process's image pages and takes the same lock. A committer that
 * waits for the balancer there never wakes, and neither does the balancer, so every
 * later out-of-pages fault in the system hangs too (seen as services.exe stuck holding
 * the loader lock). The commit must finish once the pages are given back.
 */
#define OOM_COMMIT_STRIDE (4 * 1024 * 1024) /* a new page table on every arch */
#define OOM_COMMIT_COUNT 8

typedef struct _OOM_COMMIT_CONTEXT
{
    PEPROCESS Process;
    PVOID Base;
    KEVENT Go;
    NTSTATUS Status;
    volatile LONG Done;
} OOM_COMMIT_CONTEXT, *POOM_COMMIT_CONTEXT;

/* Not on the stack: a worker that never returns outlives the test.
 * [0] commits in the test process, [1] in the System process. */
static OOM_COMMIT_CONTEXT OomCommit[2];

static KSTART_ROUTINE OomCommitWorker;
static
VOID
NTAPI
OomCommitWorker(
    _In_ PVOID Context)
{
    POOM_COMMIT_CONTEXT Ctx = Context;
    KAPC_STATE ApcState;
    NTSTATUS Status = STATUS_SUCCESS;
    ULONG i;

    KeStackAttachProcess((PKPROCESS)Ctx->Process, &ApcState);
    KeWaitForSingleObject(&Ctx->Go, Executive, KernelMode, FALSE, NULL);
    for (i = 0; i < OOM_COMMIT_COUNT && NT_SUCCESS(Status); i++)
    {
        PVOID Address = (PUCHAR)Ctx->Base + i * OOM_COMMIT_STRIDE;
        SIZE_T Size = PAGE_SIZE;

        Status = ZwAllocateVirtualMemory(ZwCurrentProcess(), &Address, 0, &Size,
                                         MEM_COMMIT, PAGE_READWRITE);
    }
    Ctx->Status = Status;
    KeUnstackDetachProcess(&ApcState);
    InterlockedExchange(&Ctx->Done, 1);
}

static
VOID
TestCommitOutOfMemory(VOID)
{
    static const SIZE_T ChunkSizes[] = { 32 * 1024 * 1024, 64 * 1024, PAGE_SIZE };
    PHYSICAL_ADDRESS LowAddress, HighAddress, SkipBytes;
    LARGE_INTEGER Timeout;
    PKTHREAD Threads[2] = { NULL, NULL };
    KAPC_STATE ApcState;
    SIZE_T Size;
    NTSTATUS Status;
    ULONG Count = 0, i, c;
    BOOLEAN Stuck = FALSE;

    LowAddress.QuadPart = 0;
    HighAddress.QuadPart = -1;
    SkipBytes.QuadPart = 0;

    for (i = 0; i < 2; i++)
    {
        OomCommit[i].Process = i == 0 ? PsGetCurrentProcess() : PsInitialSystemProcess;
        OomCommit[i].Base = NULL;
        OomCommit[i].Status = STATUS_PENDING;
        OomCommit[i].Done = 0;
        KeInitializeEvent(&OomCommit[i].Go, NotificationEvent, FALSE);
        Size = OOM_COMMIT_COUNT * OOM_COMMIT_STRIDE;
        KeStackAttachProcess((PKPROCESS)OomCommit[i].Process, &ApcState);
        Status = ZwAllocateVirtualMemory(ZwCurrentProcess(), &OomCommit[i].Base, 0, &Size,
                                         MEM_RESERVE, PAGE_READWRITE);
        KeUnstackDetachProcess(&ApcState);
        ok_eq_hex(Status, STATUS_SUCCESS);
        if (NT_SUCCESS(Status))
            Threads[i] = KmtStartThread(OomCommitWorker, &OomCommit[i]);
    }

    if (!skip(Threads[0] != NULL && Threads[1] != NULL, "No threads\n"))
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

        /* The balancer still has other processes' image pages to give, so both commits
         * must finish while the drain is held: neither may stop it */
        for (i = 0; i < 2; i++)
            KeSetEvent(&OomCommit[i].Go, IO_NO_INCREMENT, FALSE);
        for (i = 0; i < 2; i++)
        {
            Timeout.QuadPart = -10LL * 1000 * 10 * 1000;
            KeWaitForSingleObject(Threads[i], Executive, KernelMode, FALSE, &Timeout);
        }
        c = OomCommit[0].Done | (OomCommit[1].Done << 1);

        for (i = 0; i < Count; i++)
        {
            MmFreePagesFromMdl(OomMdls[i]);
            ExFreePoolWithTag(OomMdls[i], 0);
            OomMdls[i] = NULL;
        }
        ok(c == 3, "Commits finished while drained: own process %lu, System %lu\n", c & 1, c >> 1);

        for (i = 0; i < 2; i++)
        {
            Timeout.QuadPart = -15LL * 1000 * 10 * 1000;
            Status = KeWaitForSingleObject(Threads[i], Executive, KernelMode, FALSE, &Timeout);
            ok_eq_hex(Status, STATUS_SUCCESS);
            if (Status != STATUS_SUCCESS)
            {
                trace("Commit %lu deadlocked against the balancer\n", i);
                Stuck = TRUE;
                continue;
            }
            KmtFinishThread(Threads[i], NULL);
            Threads[i] = NULL;
            ok_eq_hex(OomCommit[i].Status, STATUS_SUCCESS);
        }
    }

    /* A stuck worker still holds its address space lock: freeing there would hang too */
    if (Stuck)
        return;
    for (i = 0; i < 2; i++)
    {
        if (OomCommit[i].Base == NULL)
            continue;
        if (Threads[i] != NULL)
        {
            KeSetEvent(&OomCommit[i].Go, IO_NO_INCREMENT, FALSE);
            KmtFinishThread(Threads[i], NULL);
        }
        Size = 0;
        KeStackAttachProcess((PKPROCESS)OomCommit[i].Process, &ApcState);
        Status = ZwFreeVirtualMemory(ZwCurrentProcess(), &OomCommit[i].Base, &Size, MEM_RELEASE);
        KeUnstackDetachProcess(&ApcState);
        ok_eq_hex(Status, STATUS_SUCCESS);
    }
}

START_TEST(MmMdl)
{
    TestMmAllocatePagesForMdl();
    TestMmBuildMdlForNonPagedPool();
    TestProtoFaultOutOfMemory();
    TestCommitOutOfMemory();
}
