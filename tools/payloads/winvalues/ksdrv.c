/* A device whose writes take 300 ms, written to through ks.sys. For a file opened for synchronous
 * I/O KsWriteFile returns when the write is done; for any other it returns STATUS_PENDING at once
 * and sets the caller's event later. */
#include <ntddk.h>

NTSTATUS NTAPI KsWriteFile(PFILE_OBJECT, PKEVENT, PVOID, PIO_STATUS_BLOCK, PVOID, ULONG, ULONG, KPROCESSOR_MODE);

#define TAG "[WINVALUES] KsWriteFile "
#define WRITE_MS 300

static KTIMER timer;
static KDPC dpc;
static PDEVICE_OBJECT device;
static UNICODE_STRING name = RTL_CONSTANT_STRING(L"\\Device\\WinvaluesSlow");

static VOID NTAPI write_done(PKDPC d, PVOID irp, PVOID a, PVOID b)
{
    ((PIRP)irp)->IoStatus.Status = STATUS_SUCCESS;
    ((PIRP)irp)->IoStatus.Information = 4;
    IoCompleteRequest((PIRP)irp, IO_NO_INCREMENT);
}

static NTSTATUS NTAPI write(PDEVICE_OBJECT d, PIRP irp)
{
    LARGE_INTEGER due;

    due.QuadPart = -10000LL * WRITE_MS;
    IoMarkIrpPending(irp);
    KeInitializeDpc(&dpc, write_done, irp);
    KeSetTimer(&timer, due, &dpc);
    return STATUS_PENDING;
}

static NTSTATUS NTAPI succeed(PDEVICE_OBJECT d, PIRP irp)
{
    irp->IoStatus.Status = STATUS_SUCCESS;
    irp->IoStatus.Information = 0;
    IoCompleteRequest(irp, IO_NO_INCREMENT);
    return STATUS_SUCCESS;
}

static VOID NTAPI unload(PDRIVER_OBJECT driver)
{
    IoDeleteDevice(device);
}

static ULONG one(ULONG options, const char *kind, NTSTATUS want, int want_wait)
{
    OBJECT_ATTRIBUTES attributes;
    IO_STATUS_BLOCK io;
    HANDLE handle;
    PFILE_OBJECT file;
    KEVENT event;
    LARGE_INTEGER start, end, limit;
    static ULONG data;
    NTSTATUS status, waited;
    ULONG ms;

    InitializeObjectAttributes(&attributes, &name, OBJ_KERNEL_HANDLE, NULL, NULL);
    status = ZwCreateFile(&handle, GENERIC_WRITE | SYNCHRONIZE, &attributes, &io, NULL, 0, 0, FILE_OPEN, options, NULL, 0);
    if (!NT_SUCCESS(status)) { DbgPrint(TAG "%s: open 0x%08lx FAIL\n", kind, status); return 1; }
    /* No type: this driver is linked without the start-up code that would import IoFileObjectType. */
    status = ObReferenceObjectByHandle(handle, FILE_WRITE_DATA, NULL, KernelMode, (PVOID *)&file, NULL);
    if (!NT_SUCCESS(status)) { DbgPrint(TAG "%s: file object 0x%08lx FAIL\n", kind, status); ZwClose(handle); return 1; }

    KeInitializeEvent(&event, NotificationEvent, FALSE);
    KeQuerySystemTime(&start);
    status = KsWriteFile(file, &event, NULL, &io, &data, sizeof(data), 0, KernelMode);
    KeQuerySystemTime(&end);
    ms = (ULONG)((end.QuadPart - start.QuadPart) / 10000);
    /* Whatever it returned, the write must be over before this stack frame is. */
    limit.QuadPart = -10000LL * 5000;
    waited = KeWaitForSingleObject(&event, Executive, KernelMode, FALSE, &limit);
    ObDereferenceObject(file);
    ZwClose(handle);

    status = status == want && (ms >= WRITE_MS / 2) == want_wait && waited == STATUS_SUCCESS && io.Information == 4 ? 0 : status | 1;
    DbgPrint(TAG "%s: returned after %lu ms, event 0x%08lx: %s\n", kind, ms, waited, status ? "FAIL" : "ok");
    return status != 0;
}

NTSTATUS NTAPI DriverEntry(PDRIVER_OBJECT driver, PUNICODE_STRING path)
{
    NTSTATUS status;
    ULONG failed;

    driver->MajorFunction[IRP_MJ_CREATE] = driver->MajorFunction[IRP_MJ_CLOSE] = driver->MajorFunction[IRP_MJ_CLEANUP] = succeed;
    driver->MajorFunction[IRP_MJ_WRITE] = write;
    driver->DriverUnload = unload;
    KeInitializeTimer(&timer);
    status = IoCreateDevice(driver, 0, &name, FILE_DEVICE_UNKNOWN, 0, FALSE, &device);
    if (!NT_SUCCESS(status)) return status;
    device->Flags &= ~DO_DEVICE_INITIALIZING;
    failed = one(FILE_SYNCHRONOUS_IO_NONALERT, "synchronous", STATUS_SUCCESS, 1);
    failed += one(0, "asynchronous", STATUS_PENDING, 0);
    if (!failed) return STATUS_SUCCESS;
    IoDeleteDevice(device);
    return STATUS_UNSUCCESSFUL;
}
