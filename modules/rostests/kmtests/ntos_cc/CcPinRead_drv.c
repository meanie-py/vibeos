/*
 * PROJECT:         ReactOS kernel-mode tests
 * LICENSE:         LGPLv2.1+ - See COPYING.LIB in the top level directory
 * PURPOSE:         Test driver for CcPinRead function
 * PROGRAMMER:      Pierre Schweitzer <pierre@reactos.org>
 */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

#define IOCTL_START_TEST  1
#define IOCTL_FINISH_TEST 2

typedef struct _TEST_FCB
{
    FSRTL_ADVANCED_FCB_HEADER Header;
    SECTION_OBJECT_POINTERS SectionObjectPointers;
    FAST_MUTEX HeaderMutex;
} TEST_FCB, *PTEST_FCB;

typedef struct _TEST_CONTEXT
{
    PVOID Bcb;
    PVOID Buffer;
    ULONG Length;
} TEST_CONTEXT, *PTEST_CONTEXT;

static ULONG TestTestId = -1;
static PFILE_OBJECT TestFileObject;
static PDEVICE_OBJECT TestDeviceObject;
static KMT_IRP_HANDLER TestIrpHandler;
static KMT_MESSAGE_HANDLER TestMessageHandler;
static BOOLEAN TestWriteCalled = FALSE;
static ULONGLONG Memory = 0;
static BOOLEAN TS = FALSE;

LARGE_INTEGER WriteOffset;
ULONG WriteLength;

/* Test 7: the first value of the page in the last write, and the number of writes */
static ULONG LastWritten;
static LONG PageWrites;
/* Test 8: writes of the page under way, and the most there were at one time */
static LONG WritesNow;
static LONG WritesMost;
/* ...and a write that waits after it has taken the data */
static BOOLEAN HoldWrite;
static KEVENT WriteStarted;
static KEVENT WriteMayEnd;

NTSTATUS
TestEntry(
    _In_ PDRIVER_OBJECT DriverObject,
    _In_ PCUNICODE_STRING RegistryPath,
    _Out_ PCWSTR *DeviceName,
    _Inout_ INT *Flags)
{
    ULONG Length;
    SYSTEM_BASIC_INFORMATION SBI;
    NTSTATUS Status = STATUS_SUCCESS;
    RTL_OSVERSIONINFOEXW VersionInfo;

    PAGED_CODE();

    UNREFERENCED_PARAMETER(RegistryPath);

    *DeviceName = L"CcPinRead";
    *Flags = TESTENTRY_NO_EXCLUSIVE_DEVICE |
             TESTENTRY_BUFFERED_IO_DEVICE |
             TESTENTRY_NO_READONLY_DEVICE;

    KmtRegisterIrpHandler(IRP_MJ_READ, NULL, TestIrpHandler);
    KmtRegisterIrpHandler(IRP_MJ_WRITE, NULL, TestIrpHandler);
    KmtRegisterMessageHandler(0, NULL, TestMessageHandler);

    Status = ZwQuerySystemInformation(SystemBasicInformation,
                                      &SBI,
                                      sizeof(SBI),
                                      &Length);
    if (NT_SUCCESS(Status))
    {
        Memory = (SBI.NumberOfPhysicalPages * SBI.PageSize) / 1024 / 1024;
    }
    else
    {
        Status = STATUS_SUCCESS;
    }

    VersionInfo.dwOSVersionInfoSize = sizeof(VersionInfo);
    Status = RtlGetVersion((PRTL_OSVERSIONINFOW)&VersionInfo);
    if (NT_SUCCESS(Status))
    {
        TS = BooleanFlagOn(VersionInfo.wSuiteMask, VER_SUITE_TERMINAL) &&
             !BooleanFlagOn(VersionInfo.wSuiteMask, VER_SUITE_SINGLEUSERTS);
    }
    else
    {
        Status = STATUS_SUCCESS;
    }

    trace("System with %I64dMb RAM and terminal services %S\n",  Memory, (TS ? L"enabled" : L"disabled"));

    return Status;
}

VOID
TestUnload(
    _In_ PDRIVER_OBJECT DriverObject)
{
    PAGED_CODE();
}

BOOLEAN
NTAPI
AcquireForLazyWrite(
    _In_ PVOID Context,
    _In_ BOOLEAN Wait)
{
    return TRUE;
}

VOID
NTAPI
ReleaseFromLazyWrite(
    _In_ PVOID Context)
{
    return;
}

BOOLEAN
NTAPI
AcquireForReadAhead(
    _In_ PVOID Context,
    _In_ BOOLEAN Wait)
{
    return TRUE;
}

VOID
NTAPI
ReleaseFromReadAhead(
    _In_ PVOID Context)
{
    return;
}

static CACHE_MANAGER_CALLBACKS Callbacks = {
    AcquireForLazyWrite,
    ReleaseFromLazyWrite,
    AcquireForReadAhead,
    ReleaseFromReadAhead,
};

static CC_FILE_SIZES FileSizes = {
    RTL_CONSTANT_LARGE_INTEGER((LONGLONG)0x4000), // .AllocationSize
    RTL_CONSTANT_LARGE_INTEGER((LONGLONG)0x4000), // .FileSize
    RTL_CONSTANT_LARGE_INTEGER((LONGLONG)0x4000)  // .ValidDataLength
};

static CC_FILE_SIZES SmallFileSizes = {
    RTL_CONSTANT_LARGE_INTEGER((LONGLONG)512), // .AllocationSize
    RTL_CONSTANT_LARGE_INTEGER((LONGLONG)496), // .FileSize
    RTL_CONSTANT_LARGE_INTEGER((LONGLONG)496)  // .ValidDataLength
};

static
PVOID
MapAndLockUserBuffer(
    _In_ _Out_ PIRP Irp,
    _In_ ULONG BufferLength)
{
    PMDL Mdl;

    if (Irp->MdlAddress == NULL)
    {
        Mdl = IoAllocateMdl(Irp->UserBuffer, BufferLength, FALSE, FALSE, Irp);
        if (Mdl == NULL)
        {
            return NULL;
        }

        _SEH2_TRY
        {
            MmProbeAndLockPages(Mdl, Irp->RequestorMode, IoWriteAccess);
        }
        _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
        {
            IoFreeMdl(Mdl);
            Irp->MdlAddress = NULL;
            _SEH2_YIELD(return NULL);
        }
        _SEH2_END;
    }

    return MmGetSystemAddressForMdlSafe(Irp->MdlAddress, NormalPagePriority);
}

#define ok_bcb(B, L, O)                                                                   \
{                                                                                         \
    PPUBLIC_BCB public_bcb = (B);                                                         \
    ok(public_bcb->NodeTypeCode == 0x2FD, "Not a BCB: %04x\n", public_bcb->NodeTypeCode); \
    ok(public_bcb->NodeByteSize == 0, "Invalid size: %d\n", public_bcb->NodeByteSize);    \
    ok_eq_ulong(public_bcb->MappedLength, (L));                                           \
    ok_eq_longlong(public_bcb->MappedFileOffset.QuadPart, (O));                           \
}

static
VOID
NTAPI
PinInAnotherThread(IN PVOID Context)
{
    BOOLEAN Ret;
    PULONG Buffer;
    PVOID Bcb;
    LARGE_INTEGER Offset;
    PTEST_CONTEXT TestContext;

    ok(TestFileObject != NULL, "Called in invalid context!\n");
    ok_eq_ulong(TestTestId, 3);

    TestContext = Context;
    ok(TestContext != NULL, "Called in invalid context!\n");
    ok(TestContext->Bcb != NULL, "Called in invalid context!\n");
    ok(TestContext->Buffer != NULL, "Called in invalid context!\n");
    ok(TestContext->Length != 0, "Called in invalid context!\n");

    Ret = FALSE;
    Offset.QuadPart = 0x1000;
    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
    {
        ok_bcb(Bcb, 12288, Offset.QuadPart);
        ok_eq_pointer(Bcb, TestContext->Bcb);
        ok_eq_pointer(Buffer, TestContext->Buffer);

        CcUnpinData(Bcb);
    }

    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, PIN_WAIT | PIN_IF_BCB, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
    {
        ok_bcb(Bcb, 12288, Offset.QuadPart);
        ok_eq_pointer(Bcb, TestContext->Bcb);
        ok_eq_pointer(Buffer, TestContext->Buffer);

        CcUnpinData(Bcb);
    }

    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, PIN_EXCLUSIVE, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
    {
        ok_bcb(Bcb, 12288, Offset.QuadPart);
        ok_eq_pointer(Bcb, TestContext->Bcb);
        ok_eq_pointer(Buffer, TestContext->Buffer);

        CcUnpinData(Bcb);
    }

    KmtStartSeh();
    Ret = CcMapData(TestFileObject, &Offset, TestContext->Length, MAP_WAIT, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcMapData failed\n"))
    {
        ok(Bcb != TestContext->Bcb, "Returned same BCB!\n");
        ok_eq_pointer(Buffer, TestContext->Buffer);

        CcUnpinData(Bcb);
    }

    Offset.QuadPart = 0x1500;
    TestContext->Length -= 0x500;

    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, PIN_WAIT | PIN_IF_BCB, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
    {
        ok_bcb(Bcb, 12288, 4096);
        ok_eq_pointer(Bcb, TestContext->Bcb);
        ok_eq_pointer(Buffer, (PVOID)((ULONG_PTR)TestContext->Buffer + 0x500));

        CcUnpinData(Bcb);
    }

    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
    {
        ok_bcb(Bcb, 12288, 4096);
        ok_eq_pointer(Bcb, TestContext->Bcb);
        ok_eq_pointer(Buffer, (PVOID)((ULONG_PTR)TestContext->Buffer + 0x500));

        CcUnpinData(Bcb);
    }

    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, PIN_EXCLUSIVE, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
    {
        ok_bcb(Bcb, 12288, 4096);
        ok_eq_pointer(Bcb, TestContext->Bcb);
        ok_eq_pointer(Buffer, (PVOID)((ULONG_PTR)TestContext->Buffer + 0x500));

        CcUnpinData(Bcb);
    }

    return;
}

static
VOID
NTAPI
PinInAnotherThreadExclusive(IN PVOID Context)
{
    BOOLEAN Ret;
    PULONG Buffer;
    PVOID Bcb;
    LARGE_INTEGER Offset;
    PTEST_CONTEXT TestContext;

    ok(TestFileObject != NULL, "Called in invalid context!\n");
    ok_eq_ulong(TestTestId, 3);

    TestContext = Context;
    ok(TestContext != NULL, "Called in invalid context!\n");
    ok(TestContext->Bcb != NULL, "Called in invalid context!\n");
    ok(TestContext->Buffer != NULL, "Called in invalid context!\n");
    ok(TestContext->Length != 0, "Called in invalid context!\n");

    Ret = FALSE;
    Offset.QuadPart = 0x1000;
    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, PIN_EXCLUSIVE, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);
    ok(Ret == FALSE, "CcPinRead succeed\n");

    if (Ret)
    {
        CcUnpinData(Bcb);
    }

    KmtStartSeh();
    Ret = CcMapData(TestFileObject, &Offset, TestContext->Length, 0, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcMapData failed\n"))
    {
        ok(Bcb != TestContext->Bcb, "Returned same BCB!\n");
        ok_eq_pointer(Buffer, TestContext->Buffer);

        CcUnpinData(Bcb);
    }

    Offset.QuadPart = 0x1500;
    TestContext->Length -= 0x500;

    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, PIN_IF_BCB, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);
    ok(Ret == FALSE, "CcPinRead succeed\n");

    if (Ret)
    {
        CcUnpinData(Bcb);
    }

    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, TestContext->Length, 0, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);
    ok(Ret == FALSE, "CcPinRead succeed\n");

    if (Ret)
    {
        CcUnpinData(Bcb);
    }

    KmtStartSeh();
    Ret = CcMapData(TestFileObject, &Offset, TestContext->Length, 0, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);

    if (!skip(Ret == TRUE, "CcMapData failed\n"))
    {
        ok(Bcb != TestContext->Bcb, "Returned same BCB!\n");
        ok_eq_pointer(Buffer, (PVOID)((ULONG_PTR)TestContext->Buffer + 0x500));

        CcUnpinData(Bcb);
    }

    return;
}

typedef struct _FLUSH_CONTEXT
{
    KEVENT Done;
    LARGE_INTEGER Offset;
} FLUSH_CONTEXT, *PFLUSH_CONTEXT;

static
VOID
NTAPI
FlushInAnotherThread(IN PVOID Context)
{
    PFLUSH_CONTEXT Flush = Context;

    FsRtlEnterFileSystem();
    CcFlushCache(TestFileObject->SectionObjectPointer, &Flush->Offset, PAGE_SIZE, NULL);
    FsRtlExitFileSystem();
    KeSetEvent(&Flush->Done, IO_NO_INCREMENT, FALSE);
}

typedef enum _CHANGE_CASE
{
    ChangeThenUnpin,
    ChangeThenUnpinRepinned,
    /* Another owner of the same BCB unpins it before the flush */
    ChangeByLastOwner,
    /* The change comes while the page is being written */
    ChangeDuringWrite,
    ChangeCases
} CHANGE_CASE;

/* A page may be marked dirty first and changed afterwards, as long as it stays pinned.
 * A flush in between runs in a thread of its own: it may write the page at once, or wait
 * until the page is unpinned. Whichever it does, the change has to reach the file. */
static
VOID
ChangeAfterSetDirty(CHANGE_CASE Case)
{
    PVOID OtherBcb;
    BOOLEAN Repin = (Case == ChangeThenUnpinRepinned);
    BOOLEAN Ret;
    PULONG Buffer;
    PVOID Bcb;
    PKTHREAD Thread;
    NTSTATUS Status;
    FLUSH_CONTEXT Flush;
    IO_STATUS_BLOCK Iosb;
    LARGE_INTEGER Timeout;
    LONG WritesBefore;
    ULONG First = 0x11111111 * (2 * Case + 1);
    ULONG Second = 0x11111111 * (2 * Case + 2);
    ULONG PinFlags = PIN_WAIT | (Case == ChangeByLastOwner ? 0 : PIN_EXCLUSIVE);

    KeInitializeEvent(&Flush.Done, NotificationEvent, FALSE);
    Flush.Offset.QuadPart = 0;

    Ret = FALSE;
    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Flush.Offset, PAGE_SIZE, PinFlags, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);
    if (skip(Ret == TRUE, "CcPinRead failed\n"))
        return;

    *Buffer = First;
    CcSetDirtyPinnedData(Bcb, NULL);
    if (Repin)
        CcRepinBcb(Bcb);
    if (Case == ChangeByLastOwner)
    {
        Ret = FALSE;
        KmtStartSeh();
        Ret = CcPinRead(TestFileObject, &Flush.Offset, PAGE_SIZE, PIN_WAIT, &OtherBcb, (PVOID *)&Buffer);
        KmtEndSeh(STATUS_SUCCESS);
        if (!skip(Ret == TRUE, "CcPinRead failed\n"))
        {
            ok_eq_pointer(OtherBcb, Bcb);
            CcUnpinData(OtherBcb);
        }
    }

    KeInitializeEvent(&WriteStarted, NotificationEvent, FALSE);
    KeInitializeEvent(&WriteMayEnd, NotificationEvent, FALSE);
    HoldWrite = (Case == ChangeDuringWrite);

    Thread = KmtStartThread(FlushInAnotherThread, &Flush);
    Timeout.QuadPart = -2 * 1000 * 1000 * 10LL;
    Status = KeWaitForSingleObject(HoldWrite ? &WriteStarted : &Flush.Done,
                                   Executive, KernelMode, FALSE, &Timeout);
    trace("Flush of a pinned page: %s, last written %08lx\n",
          Status != STATUS_SUCCESS ? "waits for the pin" : HoldWrite ? "is writing" : "done",
          LastWritten);

    *Buffer = Second;
    CcUnpinData(Bcb);
    HoldWrite = FALSE;
    KeSetEvent(&WriteMayEnd, IO_NO_INCREMENT, FALSE);
    KmtFinishThread(Thread, NULL);

    if (Repin)
    {
        CcUnpinRepinnedBcb(Bcb, TRUE, &Iosb);
        ok_eq_hex(Iosb.Status, STATUS_SUCCESS);
    }
    else
    {
        CcFlushCache(TestFileObject->SectionObjectPointer, &Flush.Offset, PAGE_SIZE, NULL);
    }
    ok_eq_hex(LastWritten, Second);

    /* Nothing changed since: another pin and flush write nothing */
    WritesBefore = PageWrites;
    Ret = FALSE;
    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Flush.Offset, PAGE_SIZE, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);
    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
        CcUnpinData(Bcb);
    CcFlushCache(TestFileObject->SectionObjectPointer, &Flush.Offset, PAGE_SIZE, NULL);
    ok_eq_long(PageWrites, WritesBefore);
}

static
BOOLEAN
SetFirstValue(ULONG Value)
{
    LARGE_INTEGER Offset = RTL_CONSTANT_LARGE_INTEGER(0LL);
    BOOLEAN Ret = FALSE;
    PULONG Buffer;
    PVOID Bcb;

    KmtStartSeh();
    Ret = CcPinRead(TestFileObject, &Offset, PAGE_SIZE, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
    KmtEndSeh(STATUS_SUCCESS);
    if (skip(Ret == TRUE, "CcPinRead failed\n"))
        return FALSE;

    *Buffer = Value;
    CcSetDirtyPinnedData(Bcb, NULL);
    CcUnpinData(Bcb);
    return TRUE;
}

/* The lazy writer writes the page, and the write is held. A flush meanwhile must not return
 * before that write has ended. If the page has changed since, the new contents are written
 * after the first write, not beside it. */
static
VOID
OneWriteAtATime(VOID)
{
    PKTHREAD Thread;
    NTSTATUS Status;
    FLUSH_CONTEXT Flush;
    LARGE_INTEGER Timeout;
    ULONG Change;

    for (Change = 0; Change < 2; Change++)
    {
        ULONG First = 0xA0000001 + 0x10 * Change;
        ULONG Last = First + Change;
        LONG WritesBefore = PageWrites;

        KeInitializeEvent(&WriteStarted, NotificationEvent, FALSE);
        KeInitializeEvent(&WriteMayEnd, NotificationEvent, FALSE);
        KeInitializeEvent(&Flush.Done, NotificationEvent, FALSE);
        Flush.Offset.QuadPart = 0;
        WritesMost = 0;
        HoldWrite = TRUE;

        if (!SetFirstValue(First))
        {
            HoldWrite = FALSE;
            return;
        }

        Timeout.QuadPart = -30 * 1000 * 1000 * 10LL;
        Status = KeWaitForSingleObject(&WriteStarted, Executive, KernelMode, FALSE, &Timeout);
        if (!skip(Status == STATUS_SUCCESS, "The lazy writer did not write the page\n"))
        {
            if (Change)
                SetFirstValue(Last);

            Thread = KmtStartThread(FlushInAnotherThread, &Flush);
            Timeout.QuadPart = -2 * 1000 * 1000 * 10LL;
            Status = KeWaitForSingleObject(&Flush.Done, Executive, KernelMode, FALSE, &Timeout);
            ok_eq_hex(Status, STATUS_TIMEOUT);
            ok_eq_long(PageWrites, WritesBefore + 1);

            HoldWrite = FALSE;
            KeSetEvent(&WriteMayEnd, IO_NO_INCREMENT, FALSE);
            KmtFinishThread(Thread, NULL);
            ok_eq_hex(LastWritten, Last);
            ok_eq_long(PageWrites, WritesBefore + 1 + (LONG)Change);
            ok_eq_long(WritesMost, 1L);
        }

        HoldWrite = FALSE;
        KeSetEvent(&WriteMayEnd, IO_NO_INCREMENT, FALSE);
    }
}

static
VOID
PerformTest(
    ULONG TestId,
    PDEVICE_OBJECT DeviceObject)
{
    PVOID Bcb;
    BOOLEAN Ret;
    PULONG Buffer;
    PTEST_FCB Fcb;
    LARGE_INTEGER Offset;

    ok_eq_pointer(TestFileObject, NULL);
    ok_eq_pointer(TestDeviceObject, NULL);
    ok_eq_ulong(TestTestId, -1);

    TestDeviceObject = DeviceObject;
    TestTestId = TestId;
    TestFileObject = IoCreateStreamFileObject(NULL, DeviceObject);
    if (!skip(TestFileObject != NULL, "Failed to allocate FO\n"))
    {
        Fcb = ExAllocatePool(NonPagedPool, sizeof(TEST_FCB));
        if (!skip(Fcb != NULL, "ExAllocatePool failed\n"))
        {
            BOOLEAN PinAccess = (TestId != 4);

            RtlZeroMemory(Fcb, sizeof(TEST_FCB));
            ExInitializeFastMutex(&Fcb->HeaderMutex);
            FsRtlSetupAdvancedHeader(&Fcb->Header, &Fcb->HeaderMutex);

            TestFileObject->FsContext = Fcb;
            TestFileObject->SectionObjectPointer = &Fcb->SectionObjectPointers;

            KmtStartSeh();
            if (TestId != 6)
            {
                CcInitializeCacheMap(TestFileObject, &FileSizes, PinAccess, &Callbacks, NULL);
            }
            else
            {
                CcInitializeCacheMap(TestFileObject, &SmallFileSizes, PinAccess, &Callbacks, NULL);
            }
            KmtEndSeh(STATUS_SUCCESS);

            if (!skip(CcIsFileCached(TestFileObject) == TRUE, "CcInitializeCacheMap failed\n"))
            {
                if (TestId < 3)
                {
                    Ret = FALSE;
                    Offset.QuadPart = TestId * 0x1000;
                    KmtStartSeh();
                    Ret = CcPinRead(TestFileObject, &Offset, FileSizes.FileSize.QuadPart - Offset.QuadPart, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
                    KmtEndSeh(STATUS_SUCCESS);

                    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
                    {
                        ok_bcb(Bcb, ((4 - TestId) * 4096), Offset.QuadPart);
                        ok_eq_ulong(Buffer[(0x3000 - TestId * 0x1000) / sizeof(ULONG)], 0xDEADBABE);

                        CcUnpinData(Bcb);
                    }
                }
                else if (TestId == 3)
                {
                    PTEST_CONTEXT TestContext;

                    TestContext = ExAllocatePool(NonPagedPool, sizeof(TEST_CONTEXT));
                    if (!skip(TestContext != NULL, "ExAllocatePool failed\n"))
                    {
                        Ret = FALSE;
                        Offset.QuadPart = 0x1000;

                        /* Try enforce BCB first */
                        KmtStartSeh();
                        Ret = CcPinRead(TestFileObject, &Offset, FileSizes.FileSize.QuadPart - Offset.QuadPart, PIN_WAIT | PIN_IF_BCB, &Bcb, (PVOID *)&Buffer);
                        KmtEndSeh(STATUS_SUCCESS);
                        ok(Ret == FALSE, "CcPinRead succeed\n");
                        if (Ret)
                        {
                            CcUnpinData(Bcb);
                        }

                        KmtStartSeh();
                        Ret = CcPinRead(TestFileObject, &Offset, FileSizes.FileSize.QuadPart - Offset.QuadPart, PIN_WAIT, &TestContext->Bcb, &TestContext->Buffer);
                        KmtEndSeh(STATUS_SUCCESS);

                        if (!skip(Ret == TRUE, "CcPinRead failed\n"))
                        {
                            PKTHREAD ThreadHandle;

                            ok_bcb(TestContext->Bcb, 12288, Offset.QuadPart);

                            /* That's a bit rough but should do the job */
#ifdef _X86_
                            if (Memory >= 2 * 1024)
                            {
                                ok((TestContext->Buffer >= (PVOID)0xC1000000 && TestContext->Buffer < (PVOID)0xE0FFFFFF) ||
                                   (TestContext->Buffer >= (PVOID)0xA4000000 && TestContext->Buffer < (PVOID)0xBFFFFFFF),
                                   "Buffer %p not mapped in system space\n", TestContext->Buffer);
                            }
                            else if (TS)
                            {
                                ok(TestContext->Buffer >= (PVOID)0xC1000000 && TestContext->Buffer < (PVOID)0xDCFFFFFF,
                                   "Buffer %p not mapped in system space\n", TestContext->Buffer);
                            }
                            else
                            {
                                ok(TestContext->Buffer >= (PVOID)0xC1000000 && TestContext->Buffer < (PVOID)0xDBFFFFFF,
                                   "Buffer %p not mapped in system space\n", TestContext->Buffer);
                            }
#elif defined(_M_AMD64)
                            ok(TestContext->Buffer >= (PVOID)0xFFFFF98000000000 && TestContext->Buffer < (PVOID)0xFFFFFA8000000000,
                               "Buffer %p not mapped in system space\n", TestContext->Buffer);
#else
                            skip(FALSE, "System space mapping not defined\n");
#endif

                            TestContext->Length = FileSizes.FileSize.QuadPart - Offset.QuadPart;
                            ThreadHandle = KmtStartThread(PinInAnotherThread, TestContext);
                            KmtFinishThread(ThreadHandle, NULL);

                            TestContext->Length = FileSizes.FileSize.QuadPart - 2 * Offset.QuadPart;
                            ThreadHandle = KmtStartThread(PinInAnotherThread, TestContext);
                            KmtFinishThread(ThreadHandle, NULL);

                            CcUnpinData(TestContext->Bcb);
                        }

                        KmtStartSeh();
                        Ret = CcPinRead(TestFileObject, &Offset, FileSizes.FileSize.QuadPart - Offset.QuadPart, PIN_WAIT | PIN_EXCLUSIVE, &TestContext->Bcb, &TestContext->Buffer);
                        KmtEndSeh(STATUS_SUCCESS);

                        if (!skip(Ret == TRUE, "CcPinRead failed\n"))
                        {
                            PKTHREAD ThreadHandle;

                            ok_bcb(TestContext->Bcb, 12288, Offset.QuadPart);

                            TestContext->Length = FileSizes.FileSize.QuadPart - Offset.QuadPart;
                            ThreadHandle = KmtStartThread(PinInAnotherThreadExclusive, TestContext);
                            KmtFinishThread(ThreadHandle, NULL);

                            CcUnpinData(TestContext->Bcb);
                        }

                        ExFreePool(TestContext);
                    }
                }
                else if (TestId == 4)
                {
                    Ret = FALSE;
                    Offset.QuadPart = 0x1000;
                    KmtStartSeh();
                    Ret = CcPinRead(TestFileObject, &Offset, FileSizes.FileSize.QuadPart - Offset.QuadPart, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
                    KmtEndSeh(STATUS_SUCCESS);

                    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
                    {
                        ok_bcb(Bcb, 12288, Offset.QuadPart);
                        ok_eq_ulong(Buffer[0x2000 / sizeof(ULONG)], 0);

                        CcUnpinData(Bcb);
                    }
                }
                else if (TestId == 5)
                {
                    FileSizes.AllocationSize.QuadPart += VACB_MAPPING_GRANULARITY;
                    CcSetFileSizes(TestFileObject, &FileSizes);

                    /* Pin after EOF */
                    Ret = FALSE;
                    Offset.QuadPart = FileSizes.FileSize.QuadPart + 0x1000;

                    KmtStartSeh();
                    Ret = CcPinRead(TestFileObject, &Offset, 0x1000, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
                    KmtEndSeh(STATUS_SUCCESS);
                    ok(Ret == TRUE, "CcPinRead failed\n");
                    if (Ret)
                    {
                        CcUnpinData(Bcb);
                    }

                    /* Pin a VACB after EOF */
                    Ret = FALSE;
                    Offset.QuadPart = FileSizes.FileSize.QuadPart + 0x1000 + VACB_MAPPING_GRANULARITY;

                    KmtStartSeh();
                    Ret = CcPinRead(TestFileObject, &Offset, 0x1000, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
                    KmtEndSeh(STATUS_SUCCESS);
                    ok(Ret == TRUE, "CcPinRead failed\n");
                    if (Ret)
                    {
                        CcUnpinData(Bcb);
                    }

                    /* Pin after Allocation */
                    Ret = FALSE;
                    Offset.QuadPart = FileSizes.AllocationSize.QuadPart + 0x1000;

                    KmtStartSeh();
                    Ret = CcPinRead(TestFileObject, &Offset, 0x1000, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
                    KmtEndSeh(STATUS_SUCCESS);
                    ok(Ret == TRUE, "CcPinRead failed\n");
                    if (Ret)
                    {
                        /* Set this one dirty */
                        CcSetDirtyPinnedData(Bcb, NULL);

                        CcUnpinData(Bcb);

                        WriteOffset.QuadPart = -1LL;
                        WriteLength = MAXULONG;
                        /* Flush to trigger the write */
                        CcFlushCache(TestFileObject->SectionObjectPointer, &Offset, 0x1000, NULL);

                        ok_eq_longlong(WriteOffset.QuadPart, Offset.QuadPart);
                        ok_eq_ulong(WriteLength, 0x1000);
                    }

                    /* Pin a VACB after Allocation */
                    Ret = FALSE;
                    Offset.QuadPart = FileSizes.AllocationSize.QuadPart + 0x1000 + VACB_MAPPING_GRANULARITY;

                    KmtStartSeh();
                    Ret = CcPinRead(TestFileObject, &Offset, 0x1000, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
                    KmtEndSeh(STATUS_SUCCESS);
                    ok(Ret == TRUE, "CcPinRead failed\n");
                    if (Ret)
                    {
                        /* Set this one dirty */
                        CcSetDirtyPinnedData(Bcb, NULL);

                        CcUnpinData(Bcb);

                        WriteOffset.QuadPart = -1LL;
                        WriteLength = MAXULONG;
                        /* Flush to trigger the write */
                        CcFlushCache(TestFileObject->SectionObjectPointer, &Offset, 0x1000, NULL);

                        ok_eq_longlong(WriteOffset.QuadPart, Offset.QuadPart);
                        ok_eq_ulong(WriteLength, 0x1000);
                    }

                    /* Pin more than a VACB */
                    Ret = FALSE;
                    Offset.QuadPart = 0x0;

                    KmtStartSeh();
                    Ret = CcPinRead(TestFileObject, &Offset, 0x1000 + VACB_MAPPING_GRANULARITY, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
                    KmtEndSeh(STATUS_SUCCESS);
                    ok(Ret == TRUE, "CcPinRead failed\n");
                    if (Ret)
                    {
                        /* Set this one dirty */
                        CcSetDirtyPinnedData(Bcb, NULL);

                        CcUnpinData(Bcb);

                        /* The data is dirtified through the VACB */
                        WriteOffset.QuadPart = -1LL;
                        WriteLength = MAXULONG;
                        CcFlushCache(TestFileObject->SectionObjectPointer, &Offset, VACB_MAPPING_GRANULARITY + 0x1000, NULL);

                        ok_eq_longlong(WriteOffset.QuadPart, Offset.QuadPart);
                        ok_eq_ulong(WriteLength, VACB_MAPPING_GRANULARITY + 0x1000);
                    }
                }
                else if (TestId == 6)
                {
                    Ret = FALSE;
                    Offset.QuadPart = 0;

                    KmtStartSeh();
                    Ret = CcPinRead(TestFileObject, &Offset, FileSizes.FileSize.QuadPart, PIN_WAIT, &Bcb, (PVOID *)&Buffer);
                    KmtEndSeh(STATUS_SUCCESS);

                    if (!skip(Ret == TRUE, "CcPinRead failed\n"))
                    {
                        ok_bcb(Bcb, PAGE_SIZE * 4, Offset.QuadPart);
                        RtlFillMemory(Buffer, 0xbd, FileSizes.FileSize.LowPart);
                        CcSetDirtyPinnedData(Bcb, NULL);

                        CcUnpinData(Bcb);
                    }
                }
                else if (TestId == 7)
                {
                    CHANGE_CASE Case;

                    LastWritten = 0;
                    PageWrites = 0;
                    for (Case = ChangeThenUnpin; Case < ChangeCases; Case++)
                        ChangeAfterSetDirty(Case);
                }
                else if (TestId == 8)
                {
                    LastWritten = 0;
                    PageWrites = 0;
                    OneWriteAtATime();
                }
            }
        }
    }
}


static
VOID
CleanupTest(
    ULONG TestId,
    PDEVICE_OBJECT DeviceObject)
{
    LARGE_INTEGER Zero = RTL_CONSTANT_LARGE_INTEGER(0LL);
    CACHE_UNINITIALIZE_EVENT CacheUninitEvent;

    ok_eq_pointer(TestDeviceObject, DeviceObject);
    ok_eq_ulong(TestTestId, TestId);

    if (!skip(TestFileObject != NULL, "No test FO\n"))
    {
        if (CcIsFileCached(TestFileObject))
        {
            KeInitializeEvent(&CacheUninitEvent.Event, NotificationEvent, FALSE);
            CcUninitializeCacheMap(TestFileObject, &Zero, &CacheUninitEvent);
            KeWaitForSingleObject(&CacheUninitEvent.Event, Executive, KernelMode, FALSE, NULL);
        }

        if (TestFileObject->FsContext != NULL)
        {
            ExFreePool(TestFileObject->FsContext);
            TestFileObject->FsContext = NULL;
            TestFileObject->SectionObjectPointer = NULL;
        }

        if (TestTestId == 6)
        {
            ok_bool_true(TestWriteCalled, "Write was not called!\n");
        }
        else
        {
            ok_bool_false(TestWriteCalled, "Write was unexpectedly called\n");
        }

        ObDereferenceObject(TestFileObject);
    }

    TestFileObject = NULL;
    TestDeviceObject = NULL;
    TestTestId = -1;
    TestWriteCalled = FALSE;
}


static
NTSTATUS
TestMessageHandler(
    _In_ PDEVICE_OBJECT DeviceObject,
    _In_ ULONG ControlCode,
    _In_opt_ PVOID Buffer,
    _In_ SIZE_T InLength,
    _Inout_ PSIZE_T OutLength)
{
    NTSTATUS Status = STATUS_SUCCESS;

    FsRtlEnterFileSystem();

    switch (ControlCode)
    {
        case IOCTL_START_TEST:
            ok_eq_ulong((ULONG)InLength, sizeof(ULONG));
            PerformTest(*(PULONG)Buffer, DeviceObject);
            break;

        case IOCTL_FINISH_TEST:
            ok_eq_ulong((ULONG)InLength, sizeof(ULONG));
            CleanupTest(*(PULONG)Buffer, DeviceObject);
            break;

        default:
            Status = STATUS_NOT_IMPLEMENTED;
            break;
    }

    FsRtlExitFileSystem();

    return Status;
}

static
NTSTATUS
TestIrpHandler(
    _In_ PDEVICE_OBJECT DeviceObject,
    _In_ PIRP Irp,
    _In_ PIO_STACK_LOCATION IoStack)
{
    NTSTATUS Status;

    PAGED_CODE();

    DPRINT("IRP %x/%x\n", IoStack->MajorFunction, IoStack->MinorFunction);
    ASSERT(IoStack->MajorFunction == IRP_MJ_READ ||
           IoStack->MajorFunction == IRP_MJ_WRITE);

    FsRtlEnterFileSystem();

    Status = STATUS_NOT_SUPPORTED;
    Irp->IoStatus.Information = 0;

    if (IoStack->MajorFunction == IRP_MJ_READ)
    {
        PMDL Mdl;
        ULONG Length;
        PVOID Buffer;
        LARGE_INTEGER Offset;

        Offset = IoStack->Parameters.Read.ByteOffset;
        Length = IoStack->Parameters.Read.Length;

        ok_eq_pointer(DeviceObject, TestDeviceObject);
        ok_eq_pointer(IoStack->FileObject, TestFileObject);

        ok(FlagOn(Irp->Flags, IRP_NOCACHE), "Not coming from Cc\n");

        ok_irql(APC_LEVEL);
        ok((Offset.QuadPart % PAGE_SIZE == 0 || Offset.QuadPart == 0), "Offset is not aligned: %I64i\n", Offset.QuadPart);
        ok(Length % PAGE_SIZE == 0, "Length is not aligned: %I64i\n", Length);

        ok(Irp->AssociatedIrp.SystemBuffer == NULL, "A SystemBuffer was allocated!\n");
        Buffer = MapAndLockUserBuffer(Irp, Length);
        ok(Buffer != NULL, "Null pointer!\n");
        RtlFillMemory(Buffer, Length, 0xBA);

        Status = STATUS_SUCCESS;
        if (Offset.QuadPart <= 0x3000 && Offset.QuadPart + Length > 0x3000)
        {
            *(PULONG)((ULONG_PTR)Buffer + (ULONG_PTR)(0x3000 - Offset.QuadPart)) = 0xDEADBABE;
        }

        Mdl = Irp->MdlAddress;
        ok(Mdl != NULL, "Null pointer for MDL!\n");
        ok((Mdl->MdlFlags & MDL_PAGES_LOCKED) != 0, "MDL not locked\n");
        ok((Mdl->MdlFlags & MDL_SOURCE_IS_NONPAGED_POOL) == 0, "MDL from non paged\n");
        ok((Mdl->MdlFlags & MDL_IO_PAGE_READ) != 0, "Non paging IO\n");
        ok((Irp->Flags & IRP_PAGING_IO) != 0, "Non paging IO\n");

        Irp->IoStatus.Information = Length;
    }
    else if (IoStack->MajorFunction == IRP_MJ_WRITE)
    {
        PMDL Mdl;
        ULONG Length;
        PVOID Buffer;
        LARGE_INTEGER Offset;

        Offset = IoStack->Parameters.Write.ByteOffset;
        Length = IoStack->Parameters.Write.Length;

        ok((TestTestId >= 5) && (TestTestId <= 8), "Unexpected test id: %d\n", TestTestId);
        ok_eq_pointer(DeviceObject, TestDeviceObject);
        ok_eq_pointer(IoStack->FileObject, TestFileObject);

        ok(FlagOn(Irp->Flags, IRP_NOCACHE), "Not coming from Cc\n");

        /* The page-out may get to a dirty page before the lazy writer does; it writes at APC_LEVEL. */
        if (IoGetTopLevelIrp() == (PIRP)FSRTL_MOD_WRITE_TOP_LEVEL_IRP)
            ok(KeGetCurrentIrql() <= APC_LEVEL, "IRQL is %d\n", KeGetCurrentIrql());
        else
            ok_irql(PASSIVE_LEVEL);

        if (TestTestId == 5)
        {
            /* This assumes continuous writes. */
            if (WriteOffset.QuadPart != -1)
            {
                LONGLONG WriteEnd = WriteOffset.QuadPart + WriteLength;

                if (WriteOffset.QuadPart > Offset.QuadPart)
                    WriteOffset = Offset;
                if (WriteEnd < (Offset.QuadPart + Length))
                    WriteLength = (Offset.QuadPart + Length) - WriteOffset.QuadPart;
            }
            else
            {
                WriteOffset = Offset;
                WriteLength = Length;
            }
        }
        else if (TestTestId >= 7)
        {
            LONG Now;

            Buffer = MapAndLockUserBuffer(Irp, Length);
            ok(Buffer != NULL, "Null pointer!\n");
            if (Buffer != NULL && Offset.QuadPart == 0)
            {
                LastWritten = *(PULONG)Buffer;
                InterlockedIncrement(&PageWrites);
                Now = InterlockedIncrement(&WritesNow);
                if (Now > WritesMost)
                    WritesMost = Now;
                if (HoldWrite)
                {
                    KeSetEvent(&WriteStarted, IO_NO_INCREMENT, FALSE);
                    KeWaitForSingleObject(&WriteMayEnd, Executive, KernelMode, FALSE, NULL);
                }
                InterlockedDecrement(&WritesNow);
            }
        }
        else
        {
            ok(Offset.QuadPart == 0, "Offset is not null: %I64i\n", Offset.QuadPart);
            ok(Length % PAGE_SIZE == 0, "Length is not aligned: %I64i\n", Length);
            ok(Length == PAGE_SIZE * 4, "Length is not MappedLength-sized: %I64i\n", Length);

            Buffer = MapAndLockUserBuffer(Irp, Length);
            ok(Buffer != NULL, "Null pointer!\n");

            Mdl = Irp->MdlAddress;
            ok(Mdl != NULL, "Null pointer for MDL!\n");
            ok((Mdl->MdlFlags & MDL_PAGES_LOCKED) != 0, "MDL not locked\n");
            ok((Mdl->MdlFlags & MDL_SOURCE_IS_NONPAGED_POOL) == 0, "MDL from non paged\n");
            ok((Irp->Flags & IRP_PAGING_IO) != 0, "Non paging IO\n");

            ok_bool_false(TestWriteCalled, "Write has been unexpectedly called twice!\n");
            TestWriteCalled = TRUE;
        }

        Status = STATUS_SUCCESS;
        Irp->IoStatus.Information = Length;
    }

    if (Status == STATUS_PENDING)
    {
        IoMarkIrpPending(Irp);
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
        Status = STATUS_PENDING;
    }
    else
    {
        Irp->IoStatus.Status = Status;
        IoCompleteRequest(Irp, IO_NO_INCREMENT);
    }

    FsRtlExitFileSystem();

    return Status;
}
