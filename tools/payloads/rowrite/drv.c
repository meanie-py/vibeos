/* A read-only page of system space: a section without a file, PAGE_READONLY, mapped there and read
 * once, so that the page is present. The write must stop the system with
 * ATTEMPTED_WRITE_TO_READONLY_MEMORY (0xBE). */
#include <windows.h>
#include <winternl.h>

/* The toolchain's DDK headers don't know arm64, so the calls are declared here. */
NTSYSAPI NTSTATUS NTAPI ZwCreateSection(PHANDLE, ACCESS_MASK, POBJECT_ATTRIBUTES, PLARGE_INTEGER, ULONG, ULONG, HANDLE);
NTSYSAPI NTSTATUS NTAPI ObReferenceObjectByHandle(HANDLE, ACCESS_MASK, PVOID type, CHAR mode, PVOID *, PVOID);
NTSYSAPI NTSTATUS NTAPI MmMapViewInSystemSpace(PVOID section, PVOID *base, PSIZE_T size);
NTSYSAPI ULONG __cdecl DbgPrint(const char *fmt, ...);

#define KERNEL_MODE 0

#define TAG "[ROWRITE] "

NTSTATUS NTAPI DriverEntry(PVOID driver, PUNICODE_STRING path)
{
    OBJECT_ATTRIBUTES attributes;
    LARGE_INTEGER size;
    SIZE_T view = 0;
    HANDLE handle;
    PVOID section, base = NULL;
    volatile ULONG *page;
    NTSTATUS status;
    ULONG was;

    size.QuadPart = 0x1000;
    InitializeObjectAttributes(&attributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL);
    status = ZwCreateSection(&handle, SECTION_ALL_ACCESS, &attributes, &size, PAGE_READONLY, SEC_COMMIT, NULL);
    if (!NT_SUCCESS(status)) { DbgPrint(TAG "done FAIL: section 0x%08lx\n", status); return status; }
    status = ObReferenceObjectByHandle(handle, SECTION_MAP_READ, NULL, KERNEL_MODE, &section, NULL);
    if (!NT_SUCCESS(status)) { DbgPrint(TAG "done FAIL: object 0x%08lx\n", status); return status; }
    status = MmMapViewInSystemSpace(section, &base, &view);
    if (!NT_SUCCESS(status)) { DbgPrint(TAG "done FAIL: view 0x%08lx\n", status); return status; }

    page = base;
    was = *page;
    DbgPrint(TAG "page %p reads 0x%lx, writing\n", base, was);
    *page = 0x524f5752;
    DbgPrint(TAG "done FAIL: the write went through, the page reads 0x%lx\n", *page);
    return (NTSTATUS)0xC0000001; /* STATUS_UNSUCCESSFUL */
}
