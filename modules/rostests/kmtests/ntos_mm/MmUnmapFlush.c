/*
 * PROJECT:     ReactOS Kernel-Mode Tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Dirty pages of a file mapping are written when its last view is unmapped
 */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

#define VIEW_PAGES 4

START_TEST(MmUnmapFlush)
{
    UNICODE_STRING FileName = RTL_CONSTANT_STRING(L"\\SystemRoot\\kmtest-MmUnmapFlush.bin");
    OBJECT_ATTRIBUTES ObjectAttributes;
    IO_STATUS_BLOCK Iosb;
    HANDLE FileHandle = NULL, SectionHandle = NULL;
    PFILE_OBJECT FileObject = NULL;
    LARGE_INTEGER Size, Offset;
    PVOID View = NULL;
    SIZE_T ViewSize = 0;
    NTSTATUS Status;
    ULONG i;

    InitializeObjectAttributes(&ObjectAttributes, &FileName, OBJ_CASE_INSENSITIVE | OBJ_KERNEL_HANDLE, NULL, NULL);
    Status = ZwCreateFile(&FileHandle, GENERIC_READ | GENERIC_WRITE | DELETE | SYNCHRONIZE, &ObjectAttributes, &Iosb,
                          NULL, FILE_ATTRIBUTE_NORMAL, 0, FILE_SUPERSEDE,
                          FILE_NON_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT | FILE_DELETE_ON_CLOSE, NULL, 0);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No file\n"))
        return;

    Size.QuadPart = VIEW_PAGES * PAGE_SIZE;
    InitializeObjectAttributes(&ObjectAttributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL);
    Status = ZwCreateSection(&SectionHandle, SECTION_ALL_ACCESS, &ObjectAttributes, &Size, PAGE_READWRITE, SEC_COMMIT, FileHandle);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (!skip(NT_SUCCESS(Status), "No section\n"))
    {
        Status = ObReferenceObjectByHandle(FileHandle, FILE_READ_DATA, *IoFileObjectType, KernelMode, (PVOID *)&FileObject, NULL);
        ok_eq_hex(Status, STATUS_SUCCESS);
        Status = ZwMapViewOfSection(SectionHandle, ZwCurrentProcess(), &View, 0, 0, NULL, &ViewSize, ViewUnmap, 0, PAGE_READWRITE);
        ok_eq_hex(Status, STATUS_SUCCESS);
        if (!skip(NT_SUCCESS(Status) && FileObject, "No view\n"))
        {
            for (i = 0; i < VIEW_PAGES; i++)
                *((volatile ULONG *)((PUCHAR)View + i * PAGE_SIZE)) = 0xD1570000 + i;
            Status = ZwUnmapViewOfSection(ZwCurrentProcess(), View);
            ok_eq_hex(Status, STATUS_SUCCESS);

            /* The section handle still holds the segment, so only the unmap can have written the pages.
             * CcFlushCache reports how many bytes were left for it. Windows writes mapped pages lazily,
             * so the zero is a promise of ours alone. */
            Offset.QuadPart = 0;
            RtlFillMemory(&Iosb, sizeof(Iosb), 0x55);
            CcFlushCache(FileObject->SectionObjectPointer, &Offset, VIEW_PAGES * PAGE_SIZE, &Iosb);
            ok_eq_hex(Iosb.Status, STATUS_SUCCESS);
            if (is_reactos())
                ok_eq_ulongptr(Iosb.Information, 0);

            View = NULL;
            ViewSize = 0;
            Status = ZwMapViewOfSection(SectionHandle, ZwCurrentProcess(), &View, 0, 0, NULL, &ViewSize, ViewUnmap, 0, PAGE_READONLY);
            ok_eq_hex(Status, STATUS_SUCCESS);
            if (NT_SUCCESS(Status))
            {
                for (i = 0; i < VIEW_PAGES; i++)
                    ok_eq_hex(*((volatile ULONG *)((PUCHAR)View + i * PAGE_SIZE)), 0xD1570000 + i);
                ZwUnmapViewOfSection(ZwCurrentProcess(), View);
            }
        }
        if (FileObject)
            ObDereferenceObject(FileObject);
        ZwClose(SectionHandle);
    }
    ZwClose(FileHandle);
}
