use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut GUID_BTHPORT_DEVICE_INTERFACE: GUID = _GUID {
    Data1: 0x850302a as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb344 as ::core::ffi::c_ushort,
    Data3: 0x4fda as ::core::ffi::c_ushort,
    Data4: [
        0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

// WINE_DEFAULT_DEBUG_CHANNEL(bluetoothapis): Wine debug-channel registration macro; no Rust declaration emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct bluetooth_find_radio_handle {
    pub devinfo: HDEVINFO,
    pub idx: DWORD,
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothFindFirstDevice(params: *mut BLUETOOTH_DEVICE_SEARCH_PARAMS, info: *mut BLUETOOTH_DEVICE_INFO) -> HBLUETOOTH_DEVICE_FIND {

    FIXME!("(%p %p): stub!\n", params, info);
SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothFindFirstRadio(
    params: *mut BLUETOOTH_FIND_RADIO_PARAMS,
    radio: *mut HANDLE,
) -> HBLUETOOTH_RADIO_FIND {
    let mut find: *mut bluetooth_find_radio_handle = core::ptr::null_mut();
    let mut device_ret: HANDLE = core::ptr::null_mut();
    let mut err: DWORD;


    TRACE!("(%p, %p)\n", params, radio);
if params.is_null() {
        SetLastError( ERROR_INVALID_PARAMETER );
        return core::ptr::null_mut();
    }
    if (*params).dwSize as usize != core::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() {
        SetLastError( ERROR_REVISION_MISMATCH );
        return core::ptr::null_mut();
    }
    find = calloc( 1, (core::mem::size_of::<bluetooth_find_radio_handle>()) as _ ) as *mut bluetooth_find_radio_handle;
    if find.is_null() {
        SetLastError( ERROR_OUTOFMEMORY );
        return core::ptr::null_mut();
    }

    (*find).devinfo = SetupDiGetClassDevsW( &raw const GUID_BTHPORT_DEVICE_INTERFACE, core::ptr::null::<WCHAR>(), core::ptr::null_mut::<HWND__>(),
                                          DIGCF_PRESENT | DIGCF_DEVICEINTERFACE );
    if (*find).devinfo == INVALID_HANDLE_VALUE {
        free( (find).cast() );
        return core::ptr::null_mut();
    }

    if BluetoothFindNextRadio( find as HBLUETOOTH_RADIO_FIND, &raw mut device_ret ) != 0 {
        *radio = device_ret;
        return find as HBLUETOOTH_RADIO_FIND;
    }

    err = GetLastError();
    BluetoothFindRadioClose( find as HBLUETOOTH_RADIO_FIND );
    SetLastError( err );
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothFindRadioClose(find_handle: HBLUETOOTH_RADIO_FIND) -> BOOL {
    let find: *mut bluetooth_find_radio_handle = find_handle as *mut bluetooth_find_radio_handle;


    TRACE!("(%p)\n", find_handle);
if find_handle.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }

    SetupDiDestroyDeviceInfoList((*find).devinfo);
    free(find as *mut core::ffi::c_void);
    SetLastError(ERROR_SUCCESS as DWORD);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothFindDeviceClose(find: HBLUETOOTH_DEVICE_FIND) -> BOOL {

    FIXME!("(%p): stub!\n", find);
SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothFindNextRadio(
    mut find_handle: HBLUETOOTH_RADIO_FIND,
    mut radio: *mut HANDLE,
) -> BOOL {
    const BUFFER_SIZE: usize = core::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>()
        + MAX_PATH as usize * core::mem::size_of::<WCHAR>();
    // The C's `char buffer[]` is cast to SP_DEVICE_INTERFACE_DETAIL_DATA_W (a DWORD first): the
    // wrapper gives it that alignment, which the C array only has by stack-slot luck.
    #[repr(C, align(4))]
    struct Buffer([::core::ffi::c_char; BUFFER_SIZE]);
    let mut buffer = Buffer([0 as ::core::ffi::c_char; BUFFER_SIZE]);
    let mut find: *mut bluetooth_find_radio_handle = find_handle as *mut bluetooth_find_radio_handle;
    TRACE!("(%p, %p)\n", find_handle, radio);
    let mut iface_detail: *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W =
        buffer.0.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
    let mut iface_data: SP_DEVICE_INTERFACE_DATA = core::mem::zeroed();
    let mut device_ret: HANDLE = core::ptr::null_mut();
    let mut found: BOOL;

    if find_handle.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }

    (*iface_detail).cbSize = core::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as DWORD;
    iface_data.cbSize = core::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as DWORD;
    found = (FALSE) as BOOL;
    loop {
        let fresh15 = (*find).idx;
        (*find).idx = (*find).idx.wrapping_add(1);
        if !(SetupDiEnumDeviceInterfaces(
            (*find).devinfo,
            core::ptr::null_mut(),
            &raw const GUID_BTHPORT_DEVICE_INTERFACE,
            fresh15,
            &raw mut iface_data,
        ) != 0)
        {
            break;
        }
        if SetupDiGetDeviceInterfaceDetailW(
            (*find).devinfo,
            &raw mut iface_data,
            iface_detail,
            BUFFER_SIZE as DWORD,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        ) == 0
        {
            continue;
        }
        device_ret = CreateFileW(
            &raw mut (*iface_detail).DevicePath as *mut WCHAR as LPCWSTR,
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            core::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            core::ptr::null_mut(),
        );
        if device_ret != INVALID_HANDLE_VALUE {
            found = (TRUE) as BOOL;
            break;
        }
    }

    if found != 0 {
        *radio = device_ret;
    }

    return found;
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGetRadioInfo(
    radio: HANDLE,
    info: PBLUETOOTH_RADIO_INFO,
) -> DWORD {
    FIXME!("(%p, %p): stub!\n", radio, info);
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothFindNextDevice(find: HBLUETOOTH_DEVICE_FIND, info: *mut BLUETOOTH_DEVICE_INFO) -> BOOL {

    FIXME!("(%p, %p): stub!\n", find, info);
SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothRegisterForAuthenticationEx(
    info: *const BLUETOOTH_DEVICE_INFO,
    out: *mut HBLUETOOTH_AUTHENTICATION_REGISTRATION,
    callback: PFN_AUTHENTICATION_CALLBACK_EX,
    param: *mut core::ffi::c_void,
) -> DWORD {
    FIXME!("(%p, %p, %p, %p): stub!\n", info, out, callback, param);
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothUnregisterAuthentication(
    handle: HBLUETOOTH_AUTHENTICATION_REGISTRATION,
) -> BOOL {

    FIXME!("(%p): stub!\n", handle);
if handle.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
    }
    return (FALSE) as BOOL;
}
