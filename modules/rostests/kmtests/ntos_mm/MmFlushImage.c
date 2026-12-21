/*
 * PROJECT:     ReactOS Kernel-Mode Tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     MmFlushImageSection discards an image's cached pages, so a rewritten file maps as new
 */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

/* Inside the DOS stub's text: never relocated, never checked */
#define PATCH_OFFSET 0x50

static
NTSTATUS
MapImage(HANDLE FileHandle, PHANDLE SectionHandle, PVOID *View)
{
    OBJECT_ATTRIBUTES ObjectAttributes;
    SIZE_T ViewSize = 0;
    NTSTATUS Status;

    *View = NULL;
    InitializeObjectAttributes(&ObjectAttributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL);
    Status = ZwCreateSection(SectionHandle, SECTION_ALL_ACCESS, &ObjectAttributes, NULL, PAGE_EXECUTE, SEC_IMAGE, FileHandle);
    if (!NT_SUCCESS(Status))
        return Status;
    Status = ZwMapViewOfSection(*SectionHandle, ZwCurrentProcess(), View, 0, 0, NULL, &ViewSize, ViewUnmap, 0, PAGE_EXECUTE_READ);
    if (!NT_SUCCESS(Status))
        ZwClose(*SectionHandle);
    return Status;
}

START_TEST(MmFlushImage)
{
    UNICODE_STRING SourceName = RTL_CONSTANT_STRING(L"\\SystemRoot\\system32\\version.dll");
    UNICODE_STRING CopyName = RTL_CONSTANT_STRING(L"\\SystemRoot\\kmtest-MmFlushImage.dll");
    OBJECT_ATTRIBUTES ObjectAttributes;
    FILE_STANDARD_INFORMATION Info;
    IO_STATUS_BLOCK Iosb;
    HANDLE Source, Copy = NULL, Section;
    PFILE_OBJECT FileObject = NULL;
    LARGE_INTEGER Offset;
    PVOID View;
    PUCHAR Data = NULL;
    UCHAR Old, New;
    NTSTATUS Status;

    InitializeObjectAttributes(&ObjectAttributes, &SourceName, OBJ_CASE_INSENSITIVE | OBJ_KERNEL_HANDLE, NULL, NULL);
    Status = ZwCreateFile(&Source, GENERIC_READ | SYNCHRONIZE, &ObjectAttributes, &Iosb, NULL, FILE_ATTRIBUTE_NORMAL,
                          FILE_SHARE_READ, FILE_OPEN, FILE_NON_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT, NULL, 0);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No source image\n"))
        return;
    Status = ZwQueryInformationFile(Source, &Iosb, &Info, sizeof(Info), FileStandardInformation);
    ok_eq_hex(Status, STATUS_SUCCESS);
    /* Failures, not just a skip: skipping the rest here would pass without testing the flush */
    if (NT_SUCCESS(Status))
    {
        Data = ExAllocatePoolWithTag(PagedPool, Info.EndOfFile.LowPart, 'IFmK');
        ok(Data != NULL, "No pool for %lu bytes\n", Info.EndOfFile.LowPart);
    }
    Offset.QuadPart = 0;
    if (Data)
    {
        Status = ZwReadFile(Source, NULL, NULL, NULL, &Iosb, Data, Info.EndOfFile.LowPart, &Offset, NULL);
        ok_eq_hex(Status, STATUS_SUCCESS);
    }
    ZwClose(Source);
    if (skip(Data && NT_SUCCESS(Status), "Source image not read\n"))
        goto Cleanup;

    InitializeObjectAttributes(&ObjectAttributes, &CopyName, OBJ_CASE_INSENSITIVE | OBJ_KERNEL_HANDLE, NULL, NULL);
    Status = ZwCreateFile(&Copy, GENERIC_READ | GENERIC_WRITE | GENERIC_EXECUTE | DELETE | SYNCHRONIZE, &ObjectAttributes,
                          &Iosb, NULL, FILE_ATTRIBUTE_NORMAL, 0, FILE_SUPERSEDE,
                          FILE_NON_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT, NULL, 0);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No copy\n"))
        goto Cleanup;
    Status = ZwWriteFile(Copy, NULL, NULL, NULL, &Iosb, Data, Info.EndOfFile.LowPart, &Offset, NULL);
    ok_eq_hex(Status, STATUS_SUCCESS);
    Status = ObReferenceObjectByHandle(Copy, FILE_READ_DATA, *IoFileObjectType, KernelMode, (PVOID *)&FileObject, NULL);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No file object\n"))
        goto Cleanup;

    Old = Data[PATCH_OFFSET];
    New = (UCHAR)~Old;

    Status = MapImage(Copy, &Section, &View);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No image view\n"))
        goto Cleanup;
    ok_eq_hex(((volatile UCHAR *)View)[PATCH_OFFSET], Old);
    ok_bool_false(MmFlushImageSection(FileObject->SectionObjectPointer, MmFlushForWrite), "Flush while mapped");
    ZwUnmapViewOfSection(ZwCurrentProcess(), View);
    ZwClose(Section);

    /* Nothing maps it now, but its pages are still cached */
    ok_bool_true(MmFlushImageSection(FileObject->SectionObjectPointer, MmFlushForWrite), "Flush after unmap");
    ok_eq_pointer(FileObject->SectionObjectPointer->ImageSectionObject, NULL);

    Offset.QuadPart = PATCH_OFFSET;
    Status = ZwWriteFile(Copy, NULL, NULL, NULL, &Iosb, &New, sizeof(New), &Offset, NULL);
    ok_eq_hex(Status, STATUS_SUCCESS);
    Status = MapImage(Copy, &Section, &View);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (NT_SUCCESS(Status))
    {
        ok_eq_hex(((volatile UCHAR *)View)[PATCH_OFFSET], New);
        ZwUnmapViewOfSection(ZwCurrentProcess(), View);
        ZwClose(Section);
    }

Cleanup:
    if (FileObject)
        ObDereferenceObject(FileObject);
    if (Copy)
    {
        ZwClose(Copy);
        ZwDeleteFile(&ObjectAttributes);
    }
    if (Data)
        ExFreePoolWithTag(Data, 'IFmK');
}
