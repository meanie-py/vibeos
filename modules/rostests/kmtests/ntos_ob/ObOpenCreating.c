/*
 * PROJECT:         vibeos kernel-mode tests
 * LICENSE:         GPLv2+ - See COPYING in the top level directory
 * PURPOSE:         A thread or process cannot be opened before its creator inserts it
 */

#include <kmt_test.h>
#define NDEBUG
#include <debug.h>

/*
 * A thread or process is on its lists, where a walk finds it, before its creator inserts it. Opening
 * it then must fail and leave it alone: the first handle takes the create information that
 * ObInsertObject needs, so the open would succeed and the creation fail.
 */
static
VOID
TestOpenBeforeInsert(
    IN POBJECT_TYPE Type,
    IN BOOLEAN Insert)
{
    /* Larger than any ETHREAD or EPROCESS. All zero is safe to delete for a thread, not a process. */
    const ULONG Size = PAGE_SIZE;
    NTSTATUS Status;
    HANDLE Handle = NULL;
    PVOID Object = NULL;
    BOOLEAN Untouched;

    Status = ObCreateObject(KernelMode, Type, NULL, KernelMode, NULL, Size, 0, 0, &Object);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (skip(NT_SUCCESS(Status), "No object\n"))
        return;
    RtlZeroMemory(Object, Size);

    Status = ObOpenObjectByPointer(Object, OBJ_KERNEL_HANDLE, NULL, READ_CONTROL, Type, KernelMode, &Handle);
    ok_eq_hex(Status, STATUS_INVALID_PARAMETER);
    ok(Handle == NULL, "Handle = %p\n", Handle);
    Untouched = (OBJECT_TO_OBJECT_HEADER(Object)->Flags & OB_FLAG_CREATE_INFO) != 0;
    ok(Untouched, "The open took the create information\n");
    if (NT_SUCCESS(Status))
        ZwClose(Handle);

    /* Without the create information ObInsertObject would stop at a breakpoint. */
    if (!Insert || !Untouched)
    {
        /* A process object is left behind: deleting one needs a quota block. */
        if (Insert)
            ObDereferenceObject(Object);
        return;
    }

    Handle = NULL;
    Status = ObInsertObject(Object, NULL, READ_CONTROL, 0, NULL, &Handle);
    ok_eq_hex(Status, STATUS_SUCCESS);
    ok(Handle != NULL, "No handle\n");
    if (NT_SUCCESS(Status))
    {
        Status = ZwClose(Handle);
        ok_eq_hex(Status, STATUS_SUCCESS);
    }
}

START_TEST(ObOpenCreating)
{
    /* What Windows does here has not been measured. */
    if (skip(is_reactos(), "Not measured on Windows\n"))
        return;

    TestOpenBeforeInsert(*PsThreadType, TRUE);
    TestOpenBeforeInsert(*PsProcessType, FALSE);
}
