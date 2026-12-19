/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     GPL-2.0-or-later
 * PURPOSE:     Check the critical region on duplicate filesystem registration.
 */

#include <kmt_test.h>

static VOID NTAPI
ObserveFileSystem(PDEVICE_OBJECT Device, BOOLEAN Active)
{
    UNREFERENCED_PARAMETER(Device);
    UNREFERENCED_PARAMETER(Active);
}

START_TEST(IoFsRegistration)
{
    PKTHREAD Thread = KeGetCurrentThread();
    SHORT Depth = Thread->KernelApcDisable;
    NTSTATUS Status;

    Status = IoRegisterFsRegistrationChange(KmtDriverObject, ObserveFileSystem);
    ok_eq_hex(Status, STATUS_SUCCESS);
    ok_eq_int(Thread->KernelApcDisable, Depth);
    if (!NT_SUCCESS(Status))
        return;

    /* The second, successive registration returns from inside the resource. */
    Status = IoRegisterFsRegistrationChange(KmtDriverObject, ObserveFileSystem);
    ok_eq_hex(Status, STATUS_DEVICE_ALREADY_ATTACHED);
    ok_eq_int(Thread->KernelApcDisable, Depth);
    if (NT_SUCCESS(Status))
        IoUnregisterFsRegistrationChange(KmtDriverObject, ObserveFileSystem);
    IoUnregisterFsRegistrationChange(KmtDriverObject, ObserveFileSystem);
    ok_eq_int(Thread->KernelApcDisable, Depth);
}
