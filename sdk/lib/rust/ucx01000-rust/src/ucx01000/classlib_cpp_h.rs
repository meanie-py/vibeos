use crate::ucx01000::exports_cpp_h::UcxBuildExportTable;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

#[no_mangle]
pub static mut UcxClassLibraryInfo: WDF_CLASS_LIBRARY_INFO = WDF_CLASS_LIBRARY_INFO {
    // classlib.cpp: { sizeof(..), { MAJOR, MINOR, 0 }, Load, Unload, Bind, Unbind } --
    // positional, so the fields are wdfldr.h's (the model invented a type and four names).
    Size: core::mem::size_of::<WDF_CLASS_LIBRARY_INFO>() as ULONG,
    Version: WDF_CLASS_VERSION {
        Major: UCX_CLASS_MAJOR_VERSION as ULONG,
        Minor: UCX_CLASS_MINOR_VERSION as ULONG,
        Build: 0,
    },
    ClassLibraryInitialize: Some(UcxOnClassLoad),
    ClassLibraryDeinitialize: Some(UcxOnClassUnload),
    ClassLibraryBindClient: Some(UcxOnClientBind),
    ClassLibraryUnbindClient: Some(UcxOnClientUnbind),
};
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxTableEntriesForMinor(Minor: ULONG) -> ULONG {
    if Minor >= 4 {
        return UcxFunctionTableNumEntries;
    }

    /* SetIdStrings arrived in 1.3 */
    if Minor == 3 {
        return UcxControllerSetIdStringsTableIndex + 1;
    }

    return UcxInitializeDeviceInitTableIndex + 1;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxTableEntriesForMinor(Minor: ULONG) -> ULONG {
    if Minor >= 4 {
        return UcxFunctionTableNumEntries;
    }

    /* SetIdStrings arrived in 1.3 */
    if Minor == 3 {
        return UcxControllerSetIdStringsTableIndex + 1;
    }

    return UcxInitializeDeviceInitTableIndex + 1;
}
#[no_mangle]
pub unsafe extern "system" fn UcxOnClassLoad() -> NTSTATUS {
    PAGED_CODE!();

    DPRINT!("Class library initialize\n");
    UcxBuildExportTable();
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn UcxOnClassUnload() {
    // DPRINT("Class library deinitialize\n");
    PAGED_CODE!();
}
#[no_mangle]
pub unsafe extern "system" fn UcxOnClientBind(
    ClassBindInfo: PWDF_CLASS_BIND_INFO,
    ComponentGlobals: *mut PWDF_COMPONENT_GLOBALS,
) -> NTSTATUS {
    let mut ClientGlobals: *mut PUCX_DRIVER_GLOBALS;
    let mut Globals: PUCX_DRIVER_GLOBALS;
    let mut Minor: ULONG;

    PAGED_CODE!();

    ClientGlobals = (*ClassBindInfo).ClassBindInfo as *mut PUCX_DRIVER_GLOBALS;
    if ClientGlobals.is_null() {
        DPRINT1!("Client bind info %p has no globals slot\n", ClassBindInfo);
        return STATUS_INVALID_PARAMETER;
    }

    /* KMDF unbinds even after a failed bind, so clear the slot up front */
    *ClientGlobals = core::ptr::null_mut();

    Minor = (*ClassBindInfo).Version.Minor;
    if (*ClassBindInfo).Version.Major != UCX_CLASS_MAJOR_VERSION || Minor > UCX_CLASS_MINOR_VERSION {
        DPRINT1!(
            "Client wants UCX %lu.%lu, have %u.%u\n",
            (*ClassBindInfo).Version.Major,
            Minor,
            UCX_CLASS_MAJOR_VERSION,
            UCX_CLASS_MINOR_VERSION
        );
        return STATUS_INVALID_PARAMETER;
    }

    if (*ClassBindInfo).FunctionTableCount != UcxTableEntriesForMinor(Minor) {
        DPRINT1!(
            "UCX 1.%lu client has %lu table slots\n",
            Minor,
            (*ClassBindInfo).FunctionTableCount
        );
        return STATUS_INVALID_PARAMETER;
    }

    /* Filled even if the allocation below fails */
    RtlCopyMemory!(
        (*ClassBindInfo).FunctionTable as *mut core::ffi::c_void,
        core::ptr::addr_of!(UcxExportTable) as *const core::ffi::c_void,
        ((*ClassBindInfo).FunctionTableCount as usize)
            * core::mem::size_of_val(&(*core::ptr::addr_of!(UcxExportTable))[0]),
    );

    Globals = ExAllocatePoolZero(
        NonPagedPool,
        (core::mem::size_of::<UCX_DRIVER_GLOBALS>()) as _,
        UCX_POOL_TAG,
    ) as PUCX_DRIVER_GLOBALS;
    if Globals.is_null() {
        DPRINT1!("Client globals allocation failed\n");
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*Globals).Size = core::mem::size_of::<UCX_DRIVER_GLOBALS>() as ULONG;
    (*Globals).WdfDriverGlobals = ComponentGlobals as PWDF_DRIVER_GLOBALS;

    DPRINT!("Bound UCX 1.%lu client, globals %p\n", Minor, Globals);
    *ClientGlobals = Globals;
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn UcxOnClientUnbind(ClassBindInfo: PWDF_CLASS_BIND_INFO, ComponentGlobals: *mut PWDF_COMPONENT_GLOBALS) {
    let ClientGlobals: *mut PUCX_DRIVER_GLOBALS;

    PAGED_CODE!();
    UNREFERENCED_PARAMETER!(ComponentGlobals);

    ClientGlobals = (*ClassBindInfo).ClassBindInfo as *mut PUCX_DRIVER_GLOBALS;
    if ClientGlobals.is_null() || (*ClientGlobals).is_null() {
        return;
    }

    DPRINT!("Unbinding client globals %p\n", *ClientGlobals);
    ExFreePoolWithTag((*ClientGlobals).cast(), UCX_POOL_TAG);
    *ClientGlobals = core::ptr::null_mut();
}
