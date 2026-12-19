use crate::prelude::*;
use core::ffi::c_void;

// ros_dbg_log is the prelude's (port resolve), with the channel's real type.

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CVssWriter {
    pub vtable: *mut *mut core::ffi::c_void,
}

pub type PCVssWriter = *mut CVssWriter;

// WINE_DEFAULT_DEBUG_CHANNEL(vssapi): debug-channel declaration macro, no Rust equivalent emitted.
// DEFINE_THISCALL_WRAPPER(...) entries: asm thiscall trampolines, inlined by the functions instead.
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn VSSAPI_CVssWriter_default_ctor(
    mut writer: *mut CVssWriter,
) -> *mut CVssWriter {
    FIXME!("%p\n", writer);
    (*writer).vtable = core::ptr::null_mut::<*mut core::ffi::c_void>();
    return writer;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn VSSAPI_CVssWriter_default_ctor(
    mut writer: *mut CVssWriter,
) -> *mut CVssWriter {
    FIXME!("%p\n", writer);
    (*writer).vtable = core::ptr::null_mut::<*mut core::ffi::c_void>();
    return writer;
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn VSSAPI_CVssWriter_dtor(writer: *mut CVssWriter) {
    FIXME!("%p\n", writer);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn VSSAPI_CVssWriter_dtor(writer: *mut CVssWriter) {
    FIXME!("%p\n", writer);
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn VSSAPI_CVssWriter_Initialize(
    writer: *mut CVssWriter,
    id: VSS_ID,
    name: LPCWSTR,
    usage_type: VSS_USAGE_TYPE,
    source_type: VSS_SOURCE_TYPE,
    level: VSS_APPLICATION_LEVEL,
    timeout: DWORD,
    alt_writer_state: VSS_ALTERNATE_WRITER_STATE,
    throttle: BOOL,
    instance: LPCWSTR,
) -> HRESULT {
    FIXME!("%p, %s, %s, %u, %u, %u, %u, %u, %d, %s\n", writer, debugstr_guid(&id as *const _), debugstr_w(name), usage_type, source_type, level, timeout, alt_writer_state, throttle, debugstr_w(instance));
    S_OK
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn VSSAPI_CVssWriter_Initialize(
    writer: *mut CVssWriter,
    id: VSS_ID,
    name: LPCWSTR,
    usage_type: VSS_USAGE_TYPE,
    source_type: VSS_SOURCE_TYPE,
    level: VSS_APPLICATION_LEVEL,
    timeout: DWORD,
    alt_writer_state: VSS_ALTERNATE_WRITER_STATE,
    throttle: BOOL,
    instance: LPCWSTR,
) -> HRESULT {
    FIXME!("%p, %s, %s, %u, %u, %u, %u, %u, %d, %s\n", writer, debugstr_guid(&id as *const _), debugstr_w(name), usage_type, source_type, level, timeout, alt_writer_state, throttle, debugstr_w(instance));
    S_OK
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn VSSAPI_CVssWriter_Subscribe(
    writer: *mut CVssWriter,
    flags: DWORD,
) -> HRESULT {
    FIXME!("%p, %x\n", writer, flags);
    S_OK
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn VSSAPI_CVssWriter_Subscribe(
    writer: *mut CVssWriter,
    flags: DWORD,
) -> HRESULT {
    FIXME!("%p, %x\n", writer, flags);
    S_OK
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn VSSAPI_CVssWriter_Unsubscribe(
    writer: *mut CVssWriter,
) -> HRESULT {
    FIXME!("%p\n", writer);
    S_OK
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn VSSAPI_CVssWriter_Unsubscribe(
    writer: *mut CVssWriter,
) -> HRESULT {
    FIXME!("%p\n", writer);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CreateVssBackupComponentsInternal(
    backup: *mut *mut IVssBackupComponents,
) -> HRESULT {
    FIXME!("%p\n", backup);
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn VSSAPI_CreateVssBackupComponents(
    backup: *mut *mut IVssBackupComponents,
) -> HRESULT {
    FIXME!("%p\n", backup);
    CreateVssBackupComponentsInternal(backup)
}
