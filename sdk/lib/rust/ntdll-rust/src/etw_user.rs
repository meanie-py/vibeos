//! ntdll.dll user-mode ETW provider surface (the `EtwEvent*` family that
//! advapi32's `Event*` forwarders resolve to).
//!
//! No trace session exists in this OS, so every provider registers
//! successfully and every event is dropped, which is exactly what Windows
//! does when nothing is listening: `EtwEventRegister` hands back a handle,
//! `EtwEventEnabled` reports FALSE, and the write calls succeed without
//! delivering anything. The provider callback is never invoked, since no
//! session can enable it.

use core::ffi::c_void;
use core::sync::atomic::{AtomicU64, Ordering};

type ULONG = u32;
type BOOLEAN = u8;
type PVOID = *mut c_void;
type PCWSTR = *const u16;
type GUID = c_void; // only ever passed by pointer

const ERROR_SUCCESS: ULONG = 0;
const ERROR_INVALID_PARAMETER: ULONG = 87;

/// Source of unique, nonzero REGHANDLE values. Starts at 1 so 0 stays free
/// as the "no registration" value.
static NEXT_REG_HANDLE: AtomicU64 = AtomicU64::new(1);

/// C: `ULONG EtwEventRegister(LPCGUID ProviderId, PENABLECALLBACK EnableCallback,
/// PVOID CallbackContext, PREGHANDLE RegHandle)`.
#[no_mangle]
pub unsafe extern "system" fn EtwEventRegister(
    ProviderId: *const GUID,
    EnableCallback: PVOID,
    CallbackContext: PVOID,
    RegHandle: *mut u64,
) -> ULONG {
    let _ = (EnableCallback, CallbackContext);
    if ProviderId.is_null() || RegHandle.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    let handle = NEXT_REG_HANDLE.fetch_add(1, Ordering::Relaxed);
    core::ptr::write_volatile(RegHandle, handle);
    ERROR_SUCCESS
}

/// C: `ULONG EtwEventUnregister(REGHANDLE RegHandle)`. Unknown handles are
/// not an error on Windows, so this always succeeds.
#[no_mangle]
pub unsafe extern "system" fn EtwEventUnregister(RegHandle: u64) -> ULONG {
    let _ = RegHandle;
    ERROR_SUCCESS
}

/// C: `BOOLEAN EtwEventEnabled(REGHANDLE RegHandle, PCEVENT_DESCRIPTOR EventDescriptor)`.
/// No session ever enables a provider, so this is always FALSE.
#[no_mangle]
pub unsafe extern "system" fn EtwEventEnabled(RegHandle: u64, EventDescriptor: PVOID) -> BOOLEAN {
    let _ = (RegHandle, EventDescriptor);
    0
}

/// C: `ULONG EtwEventWrite(REGHANDLE RegHandle, PCEVENT_DESCRIPTOR EventDescriptor,
/// ULONG UserDataCount, PEVENT_DATA_DESCRIPTOR UserData)`. Event is dropped.
#[no_mangle]
pub unsafe extern "system" fn EtwEventWrite(
    RegHandle: u64,
    EventDescriptor: PVOID,
    UserDataCount: ULONG,
    UserData: PVOID,
) -> ULONG {
    let _ = (RegHandle, EventDescriptor, UserDataCount, UserData);
    ERROR_SUCCESS
}

/// C: `ULONG EtwEventWriteTransfer(REGHANDLE RegHandle, PCEVENT_DESCRIPTOR Descriptor,
/// LPCGUID ActivityId, LPCGUID RelatedActivityId, ULONG UserDataCount,
/// PEVENT_DATA_DESCRIPTOR UserData)`. Event is dropped.
#[no_mangle]
pub unsafe extern "system" fn EtwEventWriteTransfer(
    RegHandle: u64,
    Descriptor: PVOID,
    ActivityId: *const GUID,
    RelatedActivityId: *const GUID,
    UserDataCount: ULONG,
    UserData: PVOID,
) -> ULONG {
    let _ = (
        RegHandle,
        Descriptor,
        ActivityId,
        RelatedActivityId,
        UserDataCount,
        UserData,
    );
    ERROR_SUCCESS
}

/// C: `ULONG EtwEventWriteString(REGHANDLE RegHandle, UCHAR Level, ULONGLONG Keyword,
/// PCWSTR String)`. Event is dropped.
#[no_mangle]
pub unsafe extern "system" fn EtwEventWriteString(
    RegHandle: u64,
    Level: u8,
    Keyword: u64,
    String: PCWSTR,
) -> ULONG {
    let _ = (RegHandle, Level, Keyword, String);
    ERROR_SUCCESS
}

/// C: `ULONG EtwEventWriteEx(REGHANDLE RegHandle, PCEVENT_DESCRIPTOR Descriptor,
/// ULONG64 Filter, ULONG Flags, LPCGUID ActivityId, LPCGUID RelatedActivityId,
/// ULONG UserDataCount, PEVENT_DATA_DESCRIPTOR UserData)`. Event is dropped.
#[no_mangle]
pub unsafe extern "system" fn EtwEventWriteEx(
    RegHandle: u64,
    Descriptor: PVOID,
    Filter: u64,
    Flags: ULONG,
    ActivityId: *const GUID,
    RelatedActivityId: *const GUID,
    UserDataCount: ULONG,
    UserData: PVOID,
) -> ULONG {
    let _ = (
        RegHandle,
        Descriptor,
        Filter,
        Flags,
        ActivityId,
        RelatedActivityId,
        UserDataCount,
        UserData,
    );
    ERROR_SUCCESS
}

/// C: `ULONG EtwEventSetInformation(REGHANDLE RegHandle, EVENT_INFO_CLASS InformationClass,
/// PVOID EventInformation, ULONG InformationLength)`. Accepted and ignored.
#[no_mangle]
pub unsafe extern "system" fn EtwEventSetInformation(
    RegHandle: u64,
    InformationClass: u32,
    Information: PVOID,
    Length: ULONG,
) -> ULONG {
    let _ = (RegHandle, InformationClass, Information, Length);
    ERROR_SUCCESS
}

/// C: `ULONG EtwEventWriteNoRegistration(LPCGUID ProviderId, PCEVENT_DESCRIPTOR EventDescriptor,
/// ULONG UserDataCount, PEVENT_DATA_DESCRIPTOR UserData)`. Unlike EtwEventWrite, this one says
/// that no session has the provider enabled.
#[no_mangle]
pub extern "system" fn EtwEventWriteNoRegistration(
    ProviderId: *const GUID,
    _EventDescriptor: PVOID,
    _UserDataCount: ULONG,
    _UserData: PVOID,
) -> ULONG {
    const ERROR_WMI_ALREADY_DISABLED: ULONG = 4212;
    if ProviderId.is_null() {
        ERROR_INVALID_PARAMETER
    } else {
        ERROR_WMI_ALREADY_DISABLED
    }
}

/// The current thread's activity id, where TEB.ActivityId is since Windows 7. Our TEB
/// declaration still has the place as part of Instrumentation, which nothing uses.
fn thread_activity_id() -> *mut [u8; 16] {
    use ntdll_sys::nt::_TEB;
    const OFFSET: usize = if cfg!(target_pointer_width = "64") {
        0x1710
    } else {
        0xF50
    };
    const _: () = assert!(
        OFFSET >= core::mem::offset_of!(_TEB, Instrumentation)
            && OFFSET + 16 <= core::mem::offset_of!(_TEB, SubProcessTag)
    );
    // SAFETY: only reads the thread register.
    (unsafe { ntdll_sys::nt::NtCurrentTeb() } as usize + OFFSET) as *mut [u8; 16]
}

/// An id no other call returns: a number unique since startup, and the time.
fn new_activity_id() -> [u8; 16] {
    let mut parts = [0u64; 2];
    let [unique, time] = &mut parts;
    // SAFETY: both write 8 bytes, to a u64 of ours.
    unsafe {
        ntdll_sys::nt::NtAllocateLocallyUniqueId(unique as *mut u64 as _);
        ntdll_sys::nt::NtQuerySystemTime(time as *mut u64 as _);
    }
    let mut id = [0; 16];
    id[..8].copy_from_slice(&parts[0].to_le_bytes());
    id[8..].copy_from_slice(&parts[1].to_le_bytes());
    id
}

/// C: `ULONG EtwEventActivityIdControl(ULONG ControlCode, LPGUID ActivityId)`.
#[no_mangle]
pub unsafe extern "system" fn EtwEventActivityIdControl(
    ControlCode: ULONG,
    ActivityId: *mut GUID,
) -> ULONG {
    let id = ActivityId as *mut [u8; 16];
    if id.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    let current = thread_activity_id();
    match ControlCode {
        // EVENT_ACTIVITY_CTRL_GET_ID, _SET_ID, _CREATE_ID, _GET_SET_ID, _CREATE_SET_ID
        1 => id.write_unaligned(current.read_unaligned()),
        2 => current.write_unaligned(id.read_unaligned()),
        3 => id.write_unaligned(new_activity_id()),
        4 => {
            let new = id.read_unaligned();
            id.write_unaligned(current.read_unaligned());
            current.write_unaligned(new);
        }
        5 => {
            id.write_unaligned(current.read_unaligned());
            current.write_unaligned(new_activity_id());
        }
        _ => return ERROR_INVALID_PARAMETER,
    }
    ERROR_SUCCESS
}
