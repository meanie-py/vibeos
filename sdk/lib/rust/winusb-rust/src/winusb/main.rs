use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(winusb): debug-channel macro, handled by the crate's ERR!/WARN!/DPRINT1! macros.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _WINUSB_SETUP_PACKET {
    pub RequestType: UCHAR,
    pub Request: UCHAR,
    pub Value: USHORT,
    pub Index: USHORT,
    pub Length: USHORT,
}
pub type WINUSB_SETUP_PACKET = _WINUSB_SETUP_PACKET;
pub type PWINUSB_SETUP_PACKET = *mut _WINUSB_SETUP_PACKET;

#[repr(C)]
pub struct _WINUSB_PIPE_INFORMATION {
    pub PipeType: USBD_PIPE_TYPE,
    pub PipeId: UCHAR,
    pub MaximumPacketSize: USHORT,
    pub Interval: UCHAR,
}
pub type WINUSB_PIPE_INFORMATION = _WINUSB_PIPE_INFORMATION;
pub type PWINUSB_PIPE_INFORMATION = *mut _WINUSB_PIPE_INFORMATION;

unsafe extern "C" fn winusb_no_interface() -> BOOL {
    SetLastError(ERROR_INVALID_HANDLE as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_AbortPipe(handle: WINUSB_INTERFACE_HANDLE, pipe_id: UCHAR) -> BOOL {
    WINE_TRACE!("(%p, %#x)\n", handle, pipe_id as i32);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_ControlTransfer(
    handle: WINUSB_INTERFACE_HANDLE,
    mut setup: WINUSB_SETUP_PACKET,
    buffer: PUCHAR,
    length: ULONG,
    transferred: PULONG,
    overlapped: LPOVERLAPPED,
) -> BOOL {
    WINE_TRACE!("(%p, %p, %p, %lu, %p, %p)\n", handle, core::ptr::addr_of_mut!(setup), buffer, length, transferred, overlapped);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_FlushPipe(handle: WINUSB_INTERFACE_HANDLE, pipe_id: UCHAR) -> BOOL {
    TRACE!("(%p, %#x)\n", handle, pipe_id as u32);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_Free(handle: WINUSB_INTERFACE_HANDLE) -> BOOL {
    WINE_TRACE!("(%p)\n", handle);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_GetAssociatedInterface(
    handle: WINUSB_INTERFACE_HANDLE,
    index: UCHAR,
    associated: PWINUSB_INTERFACE_HANDLE,
) -> BOOL {
    if !associated.is_null() {
        *associated = core::ptr::null_mut();
    }
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_GetCurrentAlternateSetting(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut setting: PUCHAR,
) -> BOOL {
    WINE_TRACE!("(%p, %p)\n", handle, setting);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_GetDescriptor(
    handle: WINUSB_INTERFACE_HANDLE,
    type_0: UCHAR,
    index: UCHAR,
    language_id: USHORT,
    buffer: PUCHAR,
    length: ULONG,
    transferred: PULONG,
) -> BOOL {
    WINE_TRACE!("(%p, %#x, %#x, %#x, %p, %lu, %p)\n", handle, type_0 as i32, index as i32, language_id as i32, buffer, length, transferred);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_GetOverlappedResult(
    handle: WINUSB_INTERFACE_HANDLE,
    overlapped: LPOVERLAPPED,
    transferred: LPDWORD,
    wait: BOOL,
) -> BOOL {
    let _ = (handle, overlapped, transferred, wait);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_GetPipePolicy(
    handle: WINUSB_INTERFACE_HANDLE,
    pipe_id: UCHAR,
    type_0: ULONG,
    length: PULONG,
    value: PVOID,
) -> BOOL {
    WINE_TRACE!("(%p, %#x, %lu, %p, %p)\n", handle, pipe_id as i32, type_0, length, value);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_GetPowerPolicy(
    handle: WINUSB_INTERFACE_HANDLE,
    type_: ULONG,
    length: PULONG,
    value: PVOID,
) -> BOOL {
    TRACE!("(%p, %lu, %p, %p)\n", handle, type_, length, value);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_Initialize(device: HANDLE, interface_handle: PWINUSB_INTERFACE_HANDLE) -> BOOL {
    /* No winusb.sys function driver exists, so there is no interface to hand back. */
    if !interface_handle.is_null() {
        *interface_handle = core::ptr::null_mut();
    }
    SetLastError(ERROR_NOT_SUPPORTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_QueryDeviceInformation(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut type_0: ULONG,
    mut length: PULONG,
    mut buffer: PVOID,
) -> BOOL {
    WINE_TRACE!("(%p, %lu, %p, %p)\n", handle, type_0, length, buffer);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_QueryInterfaceSettings(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut alt_setting: UCHAR,
    mut descriptor: PUSB_INTERFACE_DESCRIPTOR,
) -> BOOL {
    WINE_TRACE!("(%p, %#x, %p)\n", handle, alt_setting as ::core::ffi::c_int, descriptor);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_QueryPipe(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut alt_setting: UCHAR,
    mut index: UCHAR,
    mut info: PWINUSB_PIPE_INFORMATION,
) -> BOOL {
    WINE_TRACE!("(%p, %#x, %#x, %p)\n", handle, alt_setting as ::core::ffi::c_int, index as ::core::ffi::c_int, info);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_ReadPipe(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut pipe_id: UCHAR,
    mut buffer: PUCHAR,
    mut length: ULONG,
    mut transferred: PULONG,
    mut overlapped: LPOVERLAPPED,
) -> BOOL {
    WINE_TRACE!("(%p, %#x, %p, %lu, %p, %p)\n", handle, pipe_id as ::core::ffi::c_int, buffer, length, transferred, overlapped);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_ResetPipe(handle: WINUSB_INTERFACE_HANDLE, pipe_id: UCHAR) -> BOOL {
    WINE_TRACE!("(%p, %#x)\n", handle, pipe_id as i32);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_SetCurrentAlternateSetting(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut setting: UCHAR,
) -> BOOL {
    WINE_TRACE!("(%p, %#x)\n", handle, setting as ::core::ffi::c_int);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_SetPipePolicy(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut pipe_id: UCHAR,
    mut type_0: ULONG,
    mut length: ULONG,
    mut value: PVOID,
) -> BOOL {
    WINE_TRACE!("(%p, %#x, %lu, %lu, %p)\n", handle, pipe_id as ::core::ffi::c_int, type_0, length, value);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_SetPowerPolicy(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut type_0: ULONG,
    mut length: ULONG,
    mut value: PVOID,
) -> BOOL {
    WINE_TRACE!("(%p, %lu, %lu, %p)\n", handle, type_0, length, value);
    return winusb_no_interface();
}

#[no_mangle]
pub unsafe extern "system" fn WinUsb_WritePipe(
    mut handle: WINUSB_INTERFACE_HANDLE,
    mut pipe_id: UCHAR,
    mut buffer: PUCHAR,
    mut length: ULONG,
    mut transferred: PULONG,
    mut overlapped: LPOVERLAPPED,
) -> BOOL {
    WINE_TRACE!("(%p, %#x, %p, %lu, %p, %p)\n", handle, pipe_id as core::ffi::c_int, buffer, length, transferred, overlapped);
    return winusb_no_interface();
}
