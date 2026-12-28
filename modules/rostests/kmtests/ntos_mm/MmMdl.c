/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Kernel-Mode Test Suite MDL test
 * COPYRIGHT:   Copyright 2015,2023 Thomas Faber (thomas.faber@reactos.org)
 * COPYRIGHT:   Copyright 2017 Pierre Schweitzer (pierre@reactos.org)
 */

#include <kmt_test.h>

#include "DrainPages.h"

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

static
VOID
TestProtoFaultOutOfMemory(VOID)
{
    OBJECT_ATTRIBUTES ObjectAttributes;
    LARGE_INTEGER MaximumSize, Timeout;
    OOM_PROTO_FAULT_CONTEXT Ctx;
    PVOID SectionObject = NULL;
    HANDLE SectionHandle;
    SIZE_T ViewSize = 0;
    PKTHREAD Threads[OOM_PROTO_WRITERS];
    NTSTATUS Status;
    ULONG Count, i;
    LONG DoneWhileDrained;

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

    Count = DrainPages(0);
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

    GiveBackPages(0, Count);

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
    PKGUARDED_MUTEX Lock = &PsGetCurrentProcess()->AddressCreationLock;
    LARGE_INTEGER Timeout;
    PKTHREAD Thread;
    NTSTATUS Status;
    ULONG Count = 0, First = 0, Round;
    LONG CommittedWhileDrained, CommittedWhileLocked;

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
        Count = DrainPages(Count);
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
        GiveBackPages(0, 1); /* a 32 MB one */
    Timeout.QuadPart = -10LL * 1000 * 10 * 1000;
    Status = KeWaitForSingleObject(Thread, Executive, KernelMode, FALSE, &Timeout);
    CommittedWhileLocked = OomCommit.Committed;

    KeReleaseGuardedMutex(Lock);

    GiveBackPages(1, Count);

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

/*
 * vibeos: creating a thread or a process returns an error when no page is free, every thread
 * that was created has a stack of its own, and the pages come back afterwards.
 *
 * The creating happens in its own thread, because it may touch paged memory and then waits
 * until pages come back. Each new thread keeps a mark on its stack while the others run.
 *
 * Processes with a program are created from user mode while the pages come back one by one.
 * With none free the address space is refused already; so some get further, up to the PEB.
 */
#define NO_PAGE_PROGRAMS 48
/* Exported by our kernel only: an import would keep the whole test driver from loading on Windows */
typedef NTSTATUS (NTAPI *PCREATE_SYSTEM_PROCESS)(
    _Out_ PHANDLE ProcessHandle,
    _In_ ACCESS_MASK DesiredAccess,
    _In_opt_ POBJECT_ATTRIBUTES ObjectAttributes);
static PCREATE_SYSTEM_PROCESS CreateSystemProcess;

#define NO_PAGE_THREADS 64
#define NO_PAGE_PROCESSES 16

typedef struct _NO_PAGE_CONTEXT
{
    KEVENT Go;
    KEVENT SystemDone;
    KEVENT Release;
    PKTHREAD Threads[NO_PAGE_THREADS];
    HANDLE Processes[NO_PAGE_PROCESSES];
    ULONG ThreadCount;
    ULONG ProcessCount;
    NTSTATUS ThreadStatus;
    NTSTATUS ProcessStatus;
    BOOLEAN ProgramsAnswered;
    ULONG ProgramsCreated;
    ULONG ProgramsRefused;
    NTSTATUS ProgramStatus;
    ULONG PagesTaken;
    volatile LONG OnPageZero;
    volatile LONG Damaged;
} NO_PAGE_CONTEXT, *PNO_PAGE_CONTEXT;

static NO_PAGE_CONTEXT NoPage;

static KSTART_ROUTINE NoPageThread;
static
VOID
NTAPI
NoPageThread(
    _In_ PVOID Context)
{
    PNO_PAGE_CONTEXT Ctx = Context;
    volatile ULONG_PTR Mark[8];
    ULONG i;

    for (i = 0; i < RTL_NUMBER_OF(Mark); i++)
        Mark[i] = (ULONG_PTR)&Mark[i];
    if ((MmGetPhysicalAddress((PVOID)Mark).QuadPart >> PAGE_SHIFT) == 0)
        InterlockedIncrement(&Ctx->OnPageZero);

    KeWaitForSingleObject(&Ctx->Release, Executive, KernelMode, FALSE, NULL);

    for (i = 0; i < RTL_NUMBER_OF(Mark); i++)
    {
        if (Mark[i] != (ULONG_PTR)&Mark[i])
        {
            InterlockedIncrement(&Ctx->Damaged);
            break;
        }
    }
}

static KSTART_ROUTINE NoPageCreator;
static
VOID
NTAPI
NoPageCreator(
    _In_ PVOID Context)
{
    PNO_PAGE_CONTEXT Ctx = Context;
    PKMT_RESPONSE Response;
    OBJECT_ATTRIBUTES ObjectAttributes;
    HANDLE Handle;
    NTSTATUS Status = STATUS_SUCCESS;

    InitializeObjectAttributes(&ObjectAttributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL);
    KeWaitForSingleObject(&Ctx->Go, Executive, KernelMode, FALSE, NULL);

    while (Ctx->ThreadCount < NO_PAGE_THREADS)
    {
        Status = PsCreateSystemThread(&Handle, SYNCHRONIZE, &ObjectAttributes, NULL, NULL,
                                      NoPageThread, Ctx);
        if (!NT_SUCCESS(Status))
            break;
        Status = ObReferenceObjectByHandle(Handle, SYNCHRONIZE, NULL, KernelMode,
                                           (PVOID *)&Ctx->Threads[Ctx->ThreadCount], NULL);
        ZwClose(Handle);
        if (!NT_SUCCESS(Status))
            break;
        Ctx->ThreadCount++;
    }
    Ctx->ThreadStatus = Status;

    while (Ctx->ProcessCount < NO_PAGE_PROCESSES)
    {
        Status = CreateSystemProcess(&Handle, PROCESS_ALL_ACCESS, &ObjectAttributes);
        if (!NT_SUCCESS(Status))
            break;
        Ctx->Processes[Ctx->ProcessCount++] = Handle;
    }
    Ctx->ProcessStatus = Status;
    KeSetEvent(&Ctx->SystemDone, IO_NO_INCREMENT, FALSE);

    Response = KmtUserModeCallback(CreatePrograms, (PVOID)(ULONG_PTR)NO_PAGE_PROGRAMS);
    if (Response != NULL)
    {
        Ctx->ProgramsAnswered = TRUE;
        Ctx->ProgramsCreated = Response->Programs.Created;
        Ctx->ProgramsRefused = Response->Programs.Refused;
        Ctx->ProgramStatus = Response->Programs.LastError;
        KmtFreeCallbackResponse(Response);
    }
}

/* Free pages, or 0 if the query fails */
static
ULONG
AvailablePages(VOID)
{
    static SYSTEM_PERFORMANCE_INFORMATION Info;

    if (!NT_SUCCESS(ZwQuerySystemInformation(SystemPerformanceInformation, &Info, sizeof(Info), NULL)))
        return 0;
    return Info.AvailablePages;
}

/* The number of free pages once it holds still: a worker cleans up exited threads and processes */
static
ULONG
SettledPages(VOID)
{
    LARGE_INTEGER Timeout;
    ULONG Last = AvailablePages(), Now, Still = 0, i;

    for (i = 0; i < 40 && Still < 5; i++)
    {
        Timeout.QuadPart = -100 * 10 * 1000; /* 100 ms */
        KeDelayExecutionThread(KernelMode, FALSE, &Timeout);
        Now = AvailablePages();
        Still = (Now >= Last ? Now - Last : Last - Now) <= 8 ? Still + 1 : 0;
        Last = Now;
    }
    return Last;
}

/* Creates threads and processes, with no page free or with all of them, and ends them again.
 * Returns the number of processes created. */
static
ULONG
CreateRound(
    _In_ BOOLEAN Drained)
{
    LARGE_INTEGER Timeout;
    PKTHREAD Creator;
    NTSTATUS Status;
    ULONG Count = 0, Round, i;

    RtlZeroMemory(&NoPage, sizeof(NoPage));
    KeInitializeEvent(&NoPage.Go, NotificationEvent, FALSE);
    KeInitializeEvent(&NoPage.SystemDone, NotificationEvent, FALSE);
    KeInitializeEvent(&NoPage.Release, NotificationEvent, FALSE);
    Creator = KmtStartThread(NoPageCreator, &NoPage);
    if (skip(Creator != NULL, "No thread\n"))
        return 0;

    if (Drained)
    {
        /* Until the balancer has nothing left to give */
        for (Round = 0; Round < OOM_DRAIN_ROUNDS; Round++)
        {
            Count = DrainPages(Count);
            Timeout.QuadPart = -50 * 10 * 1000; /* 50 ms */
            KeDelayExecutionThread(KernelMode, FALSE, &Timeout);
        }
        Count = DrainPages(Count);
        for (i = 0; i < Count; i++)
            NoPage.PagesTaken += MmGetMdlByteCount(OomMdls[i]) >> PAGE_SHIFT;
    }

    KeSetEvent(&NoPage.Go, IO_NO_INCREMENT, FALSE);
    Timeout.QuadPart = -2LL * 1000 * 10 * 1000;
    Status = KeWaitForSingleObject(&NoPage.SystemDone, Executive, KernelMode, FALSE, &Timeout);
    trace("%s free pages: %lu threads, then 0x%08lx; %lu processes, then 0x%08lx; creator %s\n",
          Drained ? "Without" : "With",
          NoPage.ThreadCount, NoPage.ThreadStatus, NoPage.ProcessCount, NoPage.ProcessStatus,
          Status == STATUS_SUCCESS ? "done" : "waiting");

    /* The last ones taken are single pages */
    for (Round = 0; Round < NO_PAGE_PROGRAMS && Count != 0; Round++)
    {
        Count--;
        GiveBackPages(Count, Count + 1);
        Timeout.QuadPart = -25 * 10 * 1000; /* 25 ms */
        KeDelayExecutionThread(KernelMode, FALSE, &Timeout);
    }
    GiveBackPages(0, Count);
    KmtFinishThread(Creator, NULL);
    trace("%s free pages: %lu programs, %lu refused, last 0x%08lx\n",
          Drained ? "Without" : "With",
          NoPage.ProgramsCreated, NoPage.ProgramsRefused, NoPage.ProgramStatus);
    KeSetEvent(&NoPage.Release, IO_NO_INCREMENT, FALSE);
    for (i = 0; i < NoPage.ThreadCount; i++)
        KmtFinishThread(NoPage.Threads[i], NULL);
    for (i = 0; i < NoPage.ProcessCount; i++)
        ZwClose(NoPage.Processes[i]);

    ok(NoPage.ProgramsAnswered, "No answer from user mode\n");
    if (Drained)
    {
        ok_eq_hex(NoPage.ThreadStatus, STATUS_INSUFFICIENT_RESOURCES);
        ok_eq_hex(NoPage.ProcessStatus, STATUS_INSUFFICIENT_RESOURCES);
    }
    else
    {
        ok_eq_ulong(NoPage.ThreadCount, NO_PAGE_THREADS);
        ok_eq_ulong(NoPage.ProcessCount, NO_PAGE_PROCESSES);
        ok_eq_ulong(NoPage.ProgramsCreated, NO_PAGE_PROGRAMS);
    }
    ok_eq_long(NoPage.OnPageZero, 0L);
    ok_eq_long(NoPage.Damaged, 0L);
    return NoPage.ProcessCount + NoPage.ProgramsCreated;
}

/* A process that ends keeps this many pages (roadmap, "Every process that ends keeps a few
 * pages"). Whoever fixes that makes this 0. */
#define KNOWN_LEAK 2

/* A round is measured by the pages that could be taken in all, at its start and at the start of
 * the next. Free pages say little: the file cache fills and empties by hundreds, but it is
 * empty once everything is taken. The first round does not count, since it fills other caches
 * (stacks kept for reuse, pool that grew). Other programs still move the number a little, so
 * rounds go on until the loss per round, over all of them, is below NO_PAGE_NOISE. One page lost
 * for each process or thread is more than 60 a round. */
#define NO_PAGE_MIN_ROUNDS 5
#define NO_PAGE_MAX_ROUNDS 20
#define NO_PAGE_NOISE 16

/* The kmtest sweep ends a test after 180 s; no round starts after this many */
#define NO_PAGE_SECONDS 110

/* Says at once who holds memory: what is committed in all, both pools, and the private and
 * resident pages of all living processes, with the three largest */
static
VOID
PrintHolders(
    _In_ ULONG Round)
{
    static SYSTEM_PERFORMANCE_INFORMATION Info;
    const ULONG Size = 512 * 1024;
    PSYSTEM_PROCESS_INFORMATION Process, Top[3] = { NULL };
    SIZE_T Private = 0, Resident = 0;
    ULONG Count = 0, i, j;
    PVOID Buffer;

    if (!NT_SUCCESS(ZwQuerySystemInformation(SystemPerformanceInformation, &Info, sizeof(Info), NULL)))
        return;
    Buffer = ExAllocatePoolWithTag(PagedPool, Size, 'dMmK');
    if (Buffer == NULL)
        return;
    if (NT_SUCCESS(ZwQuerySystemInformation(SystemProcessInformation, Buffer, Size, NULL)))
    {
        for (Process = Buffer; ; Process = (PVOID)((PUCHAR)Process + Process->NextEntryOffset))
        {
            Count++;
            Private += Process->PrivatePageCount >> PAGE_SHIFT;
            Resident += Process->WorkingSetSize >> PAGE_SHIFT;
            for (i = 0; i < RTL_NUMBER_OF(Top); i++)
            {
                if (Top[i] == NULL || Process->PrivatePageCount > Top[i]->PrivatePageCount)
                {
                    for (j = RTL_NUMBER_OF(Top) - 1; j > i; j--)
                        Top[j] = Top[j - 1];
                    Top[i] = Process;
                    break;
                }
            }
            if (Process->NextEntryOffset == 0)
                break;
        }
        DbgPrint("[MmMdl] round %lu: %lu free, %lu committed, pools %lu + %lu, %lu processes with %Iu private and %Iu resident\n",
                 Round, Info.AvailablePages, Info.CommittedPages, Info.PagedPoolPages,
                 Info.NonPagedPoolPages, Count, Private, Resident);
        for (i = 0; i < RTL_NUMBER_OF(Top) && Top[i] != NULL; i++)
            DbgPrint("[MmMdl]   %wZ: %Iu private\n", &Top[i]->ImageName, Top[i]->PrivatePageCount >> PAGE_SHIFT);
    }
    ExFreePoolWithTag(Buffer, 'dMmK');
}

static
VOID
TestCreateWithoutPages(VOID)
{
    ULONG First = 0, Processes = 0, Round;
    LONG Lost = 0, PerRound = MAXLONG;
    ULONGLONG Start = KeQueryInterruptTime();
    UNICODE_STRING Name = RTL_CONSTANT_STRING(L"PsCreateSystemProcess");
    PKMT_RESPONSE Response;

    CreateSystemProcess = (PCREATE_SYSTEM_PROCESS)MmGetSystemRoutineAddress(&Name);
    if (skip(CreateSystemProcess != NULL, "No PsCreateSystemProcess\n"))
        return;

    /* The user part opens what it needs while there is memory for it */
    Response = KmtUserModeCallback(CreatePrograms, (PVOID)0);
    if (skip(Response != NULL, "No answer from user mode\n"))
        return;
    ok_eq_hex(Response->Programs.LastError, STATUS_SUCCESS);
    KmtFreeCallbackResponse(Response);

    for (Round = 1; Round <= NO_PAGE_MAX_ROUNDS; Round++)
    {
        ULONG Created;

        PrintHolders(Round);
        Created = CreateRound(TRUE);
        DbgPrint("[MmMdl] round %lu: %lu taken\n", Round, NoPage.PagesTaken);
        ok(NoPage.PagesTaken != 0, "No page taken\n");
        /* Without its user part the rest only waits for time limits */
        if (!NoPage.ProgramsAnswered)
            return;
        if (Round == 2)
            First = NoPage.PagesTaken;
        if (Round > 2)
        {
            Lost = (LONG)(First - NoPage.PagesTaken - KNOWN_LEAK * Processes);
            PerRound = Lost / (LONG)(Round - 2);
        }
        trace("Round %lu: %lu pages taken; since round 2 %lu processes, %ld pages lost besides the known leak\n",
              Round, NoPage.PagesTaken, Processes, Lost);
        if (Round >= NO_PAGE_MIN_ROUNDS && PerRound < NO_PAGE_NOISE)
            break;
        if (Round >= NO_PAGE_MIN_ROUNDS &&
            KeQueryInterruptTime() - Start > NO_PAGE_SECONDS * 10000000ULL)
        {
            break;
        }

        Created += CreateRound(FALSE);
        /* A worker still cleans up the last ones */
        SettledPages();
        if (Round >= 2)
            Processes += Created;
    }

    ok(PerRound < NO_PAGE_NOISE, "%ld pages lost in each round\n", PerRound);
    if (PerRound < -NO_PAGE_NOISE)
        trace("More pages than expected: if the known leak is fixed, set KNOWN_LEAK to 0\n");
}

START_TEST(MmMdl)
{
    TestMmAllocatePagesForMdl();
    TestMmBuildMdlForNonPagedPool();
    TestProtoFaultOutOfMemory();
    TestTrimWithLockedProcess();
    TestCreateWithoutPages();
}
