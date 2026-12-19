use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Clone, Copy)]
pub struct _BTH_LE_UUID {
    pub IsShortUuid: BOOLEAN,
    pub Value: _BTH_LE_UUID_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union _BTH_LE_UUID_Value {
    pub ShortUuid: USHORT,
    pub LongUuid: GUID,
}

pub type BTH_LE_UUID = _BTH_LE_UUID;
pub type PBTH_LE_UUID = *mut _BTH_LE_UUID;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _BTH_LE_GATT_SERVICE {
    pub ServiceUuid: BTH_LE_UUID,
    pub AttributeHandle: USHORT,
}

pub type BTH_LE_GATT_SERVICE = _BTH_LE_GATT_SERVICE;
pub type PBTH_LE_GATT_SERVICE = *mut _BTH_LE_GATT_SERVICE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _BTH_LE_GATT_CHARACTERISTIC {
    pub ServiceHandle: USHORT,
    pub CharacteristicUuid: BTH_LE_UUID,
    pub AttributeHandle: USHORT,
    pub CharacteristicValueHandle: USHORT,
    pub IsBroadcastable: BOOLEAN,
    pub IsReadable: BOOLEAN,
    pub IsWritable: BOOLEAN,
    pub IsWritableWithoutResponse: BOOLEAN,
    pub IsSignedWritable: BOOLEAN,
    pub IsNotifiable: BOOLEAN,
    pub IsIndicatable: BOOLEAN,
    pub HasExtendedProperties: BOOLEAN,
}

pub type BTH_LE_GATT_CHARACTERISTIC = _BTH_LE_GATT_CHARACTERISTIC;
pub type PBTH_LE_GATT_CHARACTERISTIC = *mut _BTH_LE_GATT_CHARACTERISTIC;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _BTH_LE_GATT_CHARACTERISTIC_VALUE {
    pub DataSize: ULONG,
    pub Data: [UCHAR; 1],
}

pub type BTH_LE_GATT_CHARACTERISTIC_VALUE = _BTH_LE_GATT_CHARACTERISTIC_VALUE;
pub type PBTH_LE_GATT_CHARACTERISTIC_VALUE = *mut _BTH_LE_GATT_CHARACTERISTIC_VALUE;

pub type BTH_LE_GATT_DESCRIPTOR_TYPE = i32;
pub const CharacteristicExtendedProperties: BTH_LE_GATT_DESCRIPTOR_TYPE = 0;
pub const CharacteristicUserDescription: BTH_LE_GATT_DESCRIPTOR_TYPE = 1;
pub const ClientCharacteristicConfiguration: BTH_LE_GATT_DESCRIPTOR_TYPE = 2;
pub const ServerCharacteristicConfiguration: BTH_LE_GATT_DESCRIPTOR_TYPE = 3;
pub const CharacteristicFormat: BTH_LE_GATT_DESCRIPTOR_TYPE = 4;
pub const CharacteristicAggregateFormat: BTH_LE_GATT_DESCRIPTOR_TYPE = 5;
pub const CustomDescriptor: BTH_LE_GATT_DESCRIPTOR_TYPE = 6;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _BTH_LE_GATT_DESCRIPTOR {
    pub ServiceHandle: USHORT,
    pub CharacteristicHandle: USHORT,
    pub DescriptorType: BTH_LE_GATT_DESCRIPTOR_TYPE,
    pub DescriptorUuid: BTH_LE_UUID,
    pub AttributeHandle: USHORT,
}

pub type BTH_LE_GATT_DESCRIPTOR = _BTH_LE_GATT_DESCRIPTOR;
pub type PBTH_LE_GATT_DESCRIPTOR = *mut _BTH_LE_GATT_DESCRIPTOR;

/// Real definition is a large union-bearing struct; only the pointer is used here.
#[repr(C)]
pub struct _BTH_LE_GATT_DESCRIPTOR_VALUE {
    _opaque: [u8; 0],
}

pub type BTH_LE_GATT_DESCRIPTOR_VALUE = _BTH_LE_GATT_DESCRIPTOR_VALUE;
pub type PBTH_LE_GATT_DESCRIPTOR_VALUE = *mut _BTH_LE_GATT_DESCRIPTOR_VALUE;

pub type BTH_LE_GATT_EVENT_TYPE = i32;
pub const CharacteristicValueChangedEvent: BTH_LE_GATT_EVENT_TYPE = 0;

pub type BLUETOOTH_GATT_EVENT_HANDLE = PVOID;
pub type BTH_LE_GATT_RELIABLE_WRITE_CONTEXT = UINT64;
pub type PFNBLUETOOTH_GATT_EVENT_CALLBACK =
    Option<unsafe extern "system" fn(BTH_LE_GATT_EVENT_TYPE, PVOID, PVOID)>;

unsafe extern "C" fn gatt_no_such_device(device: HANDLE) -> HRESULT {
    let mut flags: DWORD = 0;
    if device == INVALID_HANDLE_VALUE || GetHandleInformation(device, core::ptr::addr_of_mut!(flags)) == 0 {
        return HRESULT_FROM_WIN32!(ERROR_INVALID_HANDLE);
    }
    return HRESULT_FROM_WIN32!(ERROR_INVALID_FUNCTION);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGATTGetServices(
    le_device: HANDLE,
    count: USHORT,
    buf: *mut BTH_LE_GATT_SERVICE,
    actual: *mut USHORT,
    flags: ULONG,
) -> HRESULT {
    let _ = flags;

    TRACE!("(%p, %u, %p, %p, %#lx)\n", le_device, count, buf, actual, flags);
if actual.is_null() {
        return E_POINTER;
    }
    if (!buf.is_null()) as i32 != (count != 0) as i32 {
        return E_INVALIDARG;
    }
    return gatt_no_such_device(le_device);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGATTGetCharacteristics(
    device: HANDLE,
    service: *mut BTH_LE_GATT_SERVICE,
    count: USHORT,
    buf: *mut BTH_LE_GATT_CHARACTERISTIC,
    actual: *mut USHORT,
    flags: ULONG,
) -> HRESULT {

    TRACE!("(%p, %p, %u, %p, %p, %#lx)\n", device, service, count, buf, actual, flags);
if actual.is_null() {
        return E_POINTER;
    }
    if !buf.is_null() && count == 0 {
        return E_INVALIDARG;
    }
    return gatt_no_such_device(device);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGATTGetDescriptors(
    device: HANDLE,
    characteristic: *mut BTH_LE_GATT_CHARACTERISTIC,
    count: USHORT,
    buf: *mut BTH_LE_GATT_DESCRIPTOR,
    actual: *mut USHORT,
    flags: ULONG,
) -> HRESULT {

    TRACE!("(%p, %p, %u, %p, %p, %#lx)\n", device, characteristic, count, buf, actual, flags);
if actual.is_null() {
        return E_POINTER;
    }
    if characteristic.is_null() || (!buf.is_null() && count == 0) {
        return E_INVALIDARG;
    }
    return gatt_no_such_device(device);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGATTGetCharacteristicValue(
    device: HANDLE,
    chrc: *mut BTH_LE_GATT_CHARACTERISTIC,
    size: ULONG,
    val: *mut BTH_LE_GATT_CHARACTERISTIC_VALUE,
    actual: *mut USHORT,
    flags: ULONG,
) -> HRESULT {

    TRACE!("(%p, %p, %lu, %p, %p, %#lx)\n", device, chrc, size, val, actual, flags);
if device.is_null() {
        return E_HANDLE;
    }
    if chrc.is_null()
        || !(size != 0 || !val.is_null() || !actual.is_null())
        || size != 0
            && (size as usize) < ::core::mem::size_of::<BTH_LE_GATT_CHARACTERISTIC_VALUE>() as usize
    {
        return E_INVALIDARG;
    }
    if size != 0 && val.is_null() {
        return E_POINTER;
    }
    return gatt_no_such_device(device);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGATTSetCharacteristicValue(
    device: HANDLE,
    chrc: *mut BTH_LE_GATT_CHARACTERISTIC,
    val: *mut BTH_LE_GATT_CHARACTERISTIC_VALUE,
    reliable_write_ctx: BTH_LE_GATT_RELIABLE_WRITE_CONTEXT,
    flags: ULONG,
) -> HRESULT {

    TRACE!("(%p, %p, %p, %s, %#lx)\n", device, chrc, val, wine_dbgstr_longlong(reliable_write_ctx), flags);
if device.is_null() {
        return E_HANDLE;
    }
    if chrc.is_null() || val.is_null() {
        return E_INVALIDARG;
    }
    return gatt_no_such_device(device);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGATTSetDescriptorValue(
    mut device: HANDLE,
    mut descriptor: *mut BTH_LE_GATT_DESCRIPTOR,
    mut val: *mut BTH_LE_GATT_DESCRIPTOR_VALUE,
    mut flags: ULONG,
) -> HRESULT {

    TRACE!("(%p, %p, %p, %#lx)\n", device, descriptor, val, flags);
if device.is_null() {
        return E_HANDLE;
    }
    if descriptor.is_null() || val.is_null() {
        return E_INVALIDARG;
    }
    return gatt_no_such_device(device);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGATTRegisterEvent(
    service: HANDLE,
    type_0: BTH_LE_GATT_EVENT_TYPE,
    event_param: PVOID,
    callback: PFNBLUETOOTH_GATT_EVENT_CALLBACK,
    context: PVOID,
    event_handle: *mut BLUETOOTH_GATT_EVENT_HANDLE,
    flags: ULONG,
) -> HRESULT {
    WINE_TRACE!("(%p, %d, %p, %p, %p, %p, %#lx)\n", service, type_0 as ::core::ffi::c_uint, event_param, callback, context, event_handle, flags);
    if event_handle.is_null() {
        return E_POINTER;
    }
    *event_handle = core::ptr::null_mut();
    if service.is_null() {
        return E_HANDLE;
    }
    if type_0 as ::core::ffi::c_uint
        != CharacteristicValueChangedEvent as ::core::ffi::c_int as ::core::ffi::c_uint
        || event_param.is_null()
        || callback.is_none()
    {
        return E_INVALIDARG;
    }
    return gatt_no_such_device(service);
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothGATTUnregisterEvent(
    event_handle: BLUETOOTH_GATT_EVENT_HANDLE,
    flags: ULONG,
) -> HRESULT {
    TRACE!("(%p, %#lx)\n", event_handle, flags);
    E_INVALIDARG
}
