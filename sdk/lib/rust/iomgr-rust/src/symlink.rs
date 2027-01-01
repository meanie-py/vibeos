use ntkrnl_sys::globals::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;

use ntkrnl_sys::ddk::{
    RtlCreateSecurityDescriptor, RtlSetDaclSecurityDescriptor, ZwCreateSymbolicLinkObject,
    ZwMakeTemporaryObject, ZwOpenSymbolicLinkObject, _OBJECT_ATTRIBUTES, _SECURITY_DESCRIPTOR,
    PACL, PSECURITY_DESCRIPTOR, PUNICODE_STRING,
};

use ntkrnl_sys::inline::common::InitializeObjectAttributes;
use ntkrnl_sys::token::{with_token, Passive};
use ntkrnl_sys::{opaque_ptr, opaque_ptr_const};

extern "system" {
    static mut SePublicDefaultSd: *mut core::ffi::c_void;
}

// Both create entries have already built OBJ_KERNEL_HANDLE attributes.
// Keep the exact create status, including informational success.
unsafe fn create_link(
    passive: &ntkrnl_sys::token::RunToken<'_, Passive>,
    attributes: &mut _OBJECT_ATTRIBUTES,
    device: PUNICODE_STRING,
) -> NTSTATUS {
    // SAFETY: a successful create returns one private kernel handle. Its
    // permanent link survives closing the handle at the end of this call.
    match crate::kernel_handles().open(passive, |out| {
        ZwCreateSymbolicLinkObject(out, SYMBOLIC_LINK_ALL_ACCESS, attributes, device)
    }) {
        Ok((status, _handle)) => status,
        Err(status) => status,
    }
}

#[no_mangle]
pub unsafe extern "system" fn IoCreateSymbolicLink(
    SymbolicLinkName: PUNICODE_STRING,
    DeviceName: PUNICODE_STRING,
) -> NTSTATUS {
    let SymbolicLinkName = opaque_ptr(SymbolicLinkName);
    let DeviceName = opaque_ptr(DeviceName);
    let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();

    InitializeObjectAttributes(
        &mut ObjectAttributes,
        SymbolicLinkName,
        OBJ_KERNEL_HANDLE | OBJ_PERMANENT | OBJ_CASE_INSENSITIVE,
        core::ptr::null_mut(),
        SePublicDefaultSd,
    );

    // SAFETY: the exported Io routine requires PASSIVE_LEVEL.
    with_token::<Passive, _>(|token| create_link(&token, &mut ObjectAttributes, DeviceName))
}

#[no_mangle]
pub unsafe extern "system" fn IoCreateUnprotectedSymbolicLink(
    SymbolicLinkName: PUNICODE_STRING,
    DeviceName: PUNICODE_STRING,
) -> NTSTATUS {
    let SymbolicLinkName = opaque_ptr(SymbolicLinkName);
    let DeviceName = opaque_ptr(DeviceName);
    let mut SecurityDescriptor: _SECURITY_DESCRIPTOR = core::mem::zeroed();
    let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();

    let mut Status = RtlCreateSecurityDescriptor(
        &mut SecurityDescriptor as *mut _SECURITY_DESCRIPTOR as PSECURITY_DESCRIPTOR,
        SECURITY_DESCRIPTOR_REVISION,
    );
    if Status < 0 {
        return Status;
    }

    Status = RtlSetDaclSecurityDescriptor(
        &mut SecurityDescriptor as *mut _SECURITY_DESCRIPTOR as PSECURITY_DESCRIPTOR,
        1u8,
        core::ptr::null_mut(),
        1u8,
    );
    if Status < 0 {
        return Status;
    }

    InitializeObjectAttributes(
        &mut ObjectAttributes,
        SymbolicLinkName,
        OBJ_KERNEL_HANDLE | OBJ_PERMANENT | OBJ_CASE_INSENSITIVE,
        core::ptr::null_mut(),
        &mut SecurityDescriptor as *mut _SECURITY_DESCRIPTOR as *mut core::ffi::c_void,
    );

    // SAFETY: the exported Io routine requires PASSIVE_LEVEL.
    with_token::<Passive, _>(|token| create_link(&token, &mut ObjectAttributes, DeviceName))
}

#[no_mangle]
pub unsafe extern "system" fn IoDeleteSymbolicLink(
    SymbolicLinkName: PUNICODE_STRING,
) -> NTSTATUS {
    let SymbolicLinkName = opaque_ptr(SymbolicLinkName);
    let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();

    InitializeObjectAttributes(
        &mut ObjectAttributes,
        SymbolicLinkName,
        OBJ_KERNEL_HANDLE | OBJ_CASE_INSENSITIVE,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    // SAFETY: passive entry, OBJ_KERNEL_HANDLE, no other owner. Making
    // the link temporary consumes no handle, even on failure.
    with_token::<Passive, _>(|token| {
        let handle = match crate::kernel_handles().open(&token, |out| {
            ZwOpenSymbolicLinkObject(out, DELETE, &mut ObjectAttributes)
        }) {
            Ok((_, handle)) => handle,
            Err(status) => return status,
        };
        ZwMakeTemporaryObject(handle.as_raw())
    })
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:         ReactOS Kernel
//  * LICENSE:         GPL - See COPYING in the top level directory
//  * FILE:            ntoskrnl/io/iomgr/symlink.c
//  * PURPOSE:         I/O Wrappers for Symbolic Links
//  * PROGRAMMERS:     Alex Ionescu (alex.ionescu@reactos.org)
//  *                  Eric Kohl
//  */
//
// /* INCLUDES *****************************************************************/
//
// #include <ntoskrnl.h>
// #define NDEBUG
// #include <debug.h>
//
// /* FUNCTIONS ****************************************************************/
//
// /*
//  * @implemented
//  */
// NTSTATUS
// NTAPI
// IoCreateSymbolicLink(IN PUNICODE_STRING SymbolicLinkName,
//                      IN PUNICODE_STRING DeviceName)
// {
//     OBJECT_ATTRIBUTES ObjectAttributes;
//     HANDLE Handle;
//     NTSTATUS Status;
//     PAGED_CODE();
//
//     /* Initialize the object attributes and create the link */
//     InitializeObjectAttributes(&ObjectAttributes,
//                                SymbolicLinkName,
//                                OBJ_KERNEL_HANDLE | OBJ_PERMANENT | OBJ_CASE_INSENSITIVE,
//                                NULL,
//                                SePublicDefaultSd);
//     Status = ZwCreateSymbolicLinkObject(&Handle,
//                                         SYMBOLIC_LINK_ALL_ACCESS,
//                                         &ObjectAttributes,
//                                         DeviceName);
//     if (NT_SUCCESS(Status)) ZwClose(Handle);
//
//     /* Return status */
//     return Status;
// }
//
// /*
//  * @implemented
//  */
// NTSTATUS
// NTAPI
// IoCreateUnprotectedSymbolicLink(IN PUNICODE_STRING SymbolicLinkName,
//                                 IN PUNICODE_STRING DeviceName)
// {
//     SECURITY_DESCRIPTOR SecurityDescriptor;
//     OBJECT_ATTRIBUTES ObjectAttributes;
//     HANDLE Handle;
//     NTSTATUS Status;
//     PAGED_CODE();
//
//     /* Create an SD */
//     Status = RtlCreateSecurityDescriptor(&SecurityDescriptor,
//                                          SECURITY_DESCRIPTOR_REVISION);
//     if (!NT_SUCCESS(Status)) return Status;
//
//     /* Set the DACL */
//     Status = RtlSetDaclSecurityDescriptor(&SecurityDescriptor,
//                                           TRUE,
//                                           NULL,
//                                           TRUE);
//     if (!NT_SUCCESS(Status)) return Status;
//
//     /* Initialize the object attributes and create the link */
//     InitializeObjectAttributes(&ObjectAttributes,
//                                SymbolicLinkName,
//                                OBJ_KERNEL_HANDLE | OBJ_PERMANENT | OBJ_CASE_INSENSITIVE,
//                                NULL,
//                                &SecurityDescriptor);
//     Status = ZwCreateSymbolicLinkObject(&Handle,
//                                         SYMBOLIC_LINK_ALL_ACCESS,
//                                         &ObjectAttributes,
//                                         DeviceName);
//     if (NT_SUCCESS(Status)) ZwClose(Handle);
//
//     /* Return status */
//     return Status;
// }
//
// /*
//  * @implemented
//  */
// NTSTATUS
// NTAPI
// IoDeleteSymbolicLink(IN PUNICODE_STRING SymbolicLinkName)
// {
//     OBJECT_ATTRIBUTES ObjectAttributes;
//     HANDLE Handle;
//     NTSTATUS Status;
//     PAGED_CODE();
//
//     /* Initialize the object attributes and open the link */
//     InitializeObjectAttributes(&ObjectAttributes,
//                                SymbolicLinkName,
//                                OBJ_KERNEL_HANDLE | OBJ_CASE_INSENSITIVE,
//                                NULL,
//                                NULL);
//     Status = ZwOpenSymbolicLinkObject(&Handle, DELETE, &ObjectAttributes);
//     if (!NT_SUCCESS(Status)) return Status;
//
//     /* Make the link temporary and close its handle */
//     Status = ZwMakeTemporaryObject(Handle);
//     if (NT_SUCCESS(Status)) ZwClose(Handle);
//
//     /* Return status */
//     return Status;
// }
//
// /* EOF */
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
