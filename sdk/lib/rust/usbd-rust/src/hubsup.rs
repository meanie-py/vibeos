//! drivers/usb/usbd/hubsup.c (upstream 065abb35f5e, 2026-11-05): the hub-number allocator
//! and the serial-number device list that usbhub3 keeps in usbd.sys, plus usbd's
//! DllInitialize/DllUnload. Hand-ported; the C stays on disk as the reference.
//!
//! The list is a plain doubly linked LIST_ENTRY ring of pool records under a spin lock,
//! exactly as the C keeps it, so a debugger walking UsbdSerialList sees the same shape.

use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};

use ntkrnl_sys::ddk::{
    ExAllocatePoolWithTag, ExFreePoolWithTag, KeInitializeEvent, KeSetEvent, KeWaitForSingleObject,
    RtlClearBits, RtlFindClearBitsAndSet, RtlGetVersion, RtlInitializeBitMap, RtlSetBits, KEVENT,
    LIST_ENTRY, PUNICODE_STRING, RTL_BITMAP, RTL_OSVERSIONINFOW, _EVENT_TYPE_SynchronizationEvent,
    _KWAIT_REASON_Executive, _MODE_KernelMode, _POOL_TYPE_NonPagedPool, _POOL_TYPE_PagedPool,
    POOL_TYPE,
};

type NTSTATUS = i32;
const STATUS_SUCCESS: NTSTATUS = 0;

/// 'DBSU' as the C's multi-character literal: pool dumps show "USBD".
const USBD_POOL_TAG: u32 = u32::from_be_bytes(*b"DBSU");
/// POOL_TYPE for no-execute nonpaged pool on NT 6.2 and later.
const USBD_NONPAGED_POOL_NX: POOL_TYPE = 0x200;

// drivers/usb3/usbdhub.h
const USBD_HUB_NUMBER_NONE: u32 = 0;
const USBD_HUB_NUMBER_COUNT: u32 = 256;
const USBD_GLOBAL_LIST_ADDED: u32 = 1;
const USBD_GLOBAL_LIST_DUPLICATE_PENDING: u32 = 2;
const USBD_GLOBAL_LIST_DUPLICATE: u32 = 3;
const USBD_GLOBAL_LIST_NO_MEMORY: u32 = 4;

/// usbioctl.h USB_ID_STRING.
#[repr(C)]
pub struct USB_ID_STRING {
    pub LanguageId: u16,
    pub Pad: u16,
    pub LengthInBytes: u32,
    pub Buffer: *mut u16,
}

/// One record per attached device that reported a serial number; the serial follows it.
#[repr(C)]
struct USBD_SERIAL_RECORD {
    Link: LIST_ENTRY,
    DeviceContext: *mut c_void,
    HubContext: *mut c_void,
    PortNumber: u32,
    ConnectorNode: *mut c_void,
    IdVendor: u16,
    IdProduct: u16,
    Disconnected: u8,
    SerialLength: u32,
    Serial: *mut u16,
}

static mut UsbdNonPagedPoolType: POOL_TYPE = _POOL_TYPE_NonPagedPool;
static mut UsbdHubNumbers: *mut RTL_BITMAP = null_mut();
static mut UsbdHubNumberLock: KEVENT = unsafe { core::mem::zeroed() };
static mut UsbdSerialList: LIST_ENTRY = LIST_ENTRY { Flink: null_mut(), Blink: null_mut() };
static mut UsbdSerialListLock: usize = 0;

unsafe fn list_head() -> *mut LIST_ENTRY {
    addr_of_mut!(UsbdSerialList)
}

unsafe fn lock_list() -> u8 {
    let mut old = 0u8;
    ntkrnl_sys::ke::KeAcquireSpinLock(addr_of_mut!(UsbdSerialListLock), &mut old);
    old
}

unsafe fn unlock_list(old: u8) {
    ntkrnl_sys::ke::KeReleaseSpinLock(addr_of_mut!(UsbdSerialListLock), old);
}

unsafe fn lock_hub_numbers() {
    KeWaitForSingleObject(
        addr_of_mut!(UsbdHubNumberLock).cast(),
        _KWAIT_REASON_Executive,
        _MODE_KernelMode as _,
        0,
        null_mut(),
    );
}

unsafe fn unlock_hub_numbers() {
    KeSetEvent(addr_of_mut!(UsbdHubNumberLock), 0, 0);
}

#[no_mangle]
pub unsafe extern "system" fn DllInitialize(_RegistryPath: PUNICODE_STRING) -> NTSTATUS {
    let mut ver: RTL_OSVERSIONINFOW = core::mem::zeroed();
    ver.dwOSVersionInfoSize = core::mem::size_of::<RTL_OSVERSIONINFOW>() as _;
    if RtlGetVersion(&mut ver) >= 0
        && (ver.dwMajorVersion > 6 || (ver.dwMajorVersion == 6 && ver.dwMinorVersion >= 2))
    {
        UsbdNonPagedPoolType = USBD_NONPAGED_POOL_NX;
    }

    ntkrnl_sys::inline::ke::KeInitializeSpinLock(addr_of_mut!(UsbdSerialListLock) as _);
    let head = list_head();
    (*head).Flink = head;
    (*head).Blink = head;
    KeInitializeEvent(addr_of_mut!(UsbdHubNumberLock), _EVENT_TYPE_SynchronizationEvent, 1);

    // Without the bitmap every hub simply gets number 0.
    let size = core::mem::size_of::<RTL_BITMAP>() + (USBD_HUB_NUMBER_COUNT / 8) as usize;
    let bitmap = ExAllocatePoolWithTag(_POOL_TYPE_PagedPool, size as _, USBD_POOL_TAG) as *mut RTL_BITMAP;
    if !bitmap.is_null() {
        core::ptr::write_bytes(bitmap.cast::<u8>(), 0, size);
        RtlInitializeBitMap(bitmap, bitmap.add(1).cast(), USBD_HUB_NUMBER_COUNT);
        RtlSetBits(bitmap, USBD_HUB_NUMBER_NONE, 1);
        UsbdHubNumbers = bitmap;
    }
    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn DllUnload() -> NTSTATUS {
    if !UsbdHubNumbers.is_null() {
        ExFreePoolWithTag(UsbdHubNumbers.cast(), USBD_POOL_TAG);
        UsbdHubNumbers = null_mut();
    }
    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn USBD_AllocateHubNumber() -> u32 {
    if UsbdHubNumbers.is_null() {
        return USBD_HUB_NUMBER_NONE;
    }
    lock_hub_numbers();
    let n = RtlFindClearBitsAndSet(UsbdHubNumbers, 1, 0);
    unlock_hub_numbers();
    if n == u32::MAX {
        USBD_HUB_NUMBER_NONE
    } else {
        n
    }
}

#[no_mangle]
pub unsafe extern "system" fn USBD_ReleaseHubNumber(HubNumber: u32) {
    // 0 is reserved and anything past the map would land outside the buffer.
    if UsbdHubNumbers.is_null() || HubNumber == USBD_HUB_NUMBER_NONE || HubNumber >= USBD_HUB_NUMBER_COUNT {
        return;
    }
    lock_hub_numbers();
    RtlClearBits(UsbdHubNumbers, HubNumber, 1);
    unlock_hub_numbers();
}

unsafe fn record_matches(r: *const USBD_SERIAL_RECORD, vid: u16, pid: u16, serial: *const USB_ID_STRING) -> bool {
    if (*r).IdVendor != vid || (*r).IdProduct != pid || (*r).SerialLength != (*serial).LengthInBytes {
        return false;
    }
    let n = (*r).SerialLength as usize;
    n == 0
        || core::slice::from_raw_parts((*r).Serial.cast::<u8>(), n)
            == core::slice::from_raw_parts((*serial).Buffer.cast::<u8>(), n)
}

/// Decides whether a device colliding with an existing record may still be added.
unsafe fn classify_collision(
    existing: *const USBD_SERIAL_RECORD,
    hub: *mut c_void,
    port: u32,
    connector: *mut c_void,
) -> u32 {
    let same_connector = !connector.is_null() && (*existing).ConnectorNode == connector;
    let same_port = !hub.is_null() && (*existing).HubContext == hub && (*existing).PortNumber == port;
    // A connected record on the same connector is the other speed's copy that has not left yet.
    if (*existing).Disconnected == 0 {
        return if same_connector { USBD_GLOBAL_LIST_DUPLICATE_PENDING } else { USBD_GLOBAL_LIST_DUPLICATE };
    }
    if same_connector || same_port {
        USBD_GLOBAL_LIST_ADDED
    } else {
        USBD_GLOBAL_LIST_DUPLICATE_PENDING
    }
}

unsafe fn find_by_device(device: *mut c_void) -> *mut USBD_SERIAL_RECORD {
    let head = list_head();
    let mut e = (*head).Flink;
    while e != head {
        // Link is the first field: CONTAINING_RECORD is the identity.
        let r = e.cast::<USBD_SERIAL_RECORD>();
        if (*r).DeviceContext == device {
            return r;
        }
        e = (*e).Flink;
    }
    null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn USBD_AddDeviceToGlobalList(
    DeviceContext: *mut c_void,
    HubContext: *mut c_void,
    PortNumber: u32,
    ConnectorNode: *mut c_void,
    IdVendor: u16,
    IdProduct: u16,
    SerialNumber: *mut USB_ID_STRING,
) -> u32 {
    let mut result = USBD_GLOBAL_LIST_ADDED;
    let old = lock_list();
    let head = list_head();

    // Only the first record with the same identity decides.
    let mut e = (*head).Flink;
    while e != head {
        let r = e.cast::<USBD_SERIAL_RECORD>();
        if record_matches(r, IdVendor, IdProduct, SerialNumber) {
            result = classify_collision(r, HubContext, PortNumber, ConnectorNode);
            break;
        }
        e = (*e).Flink;
    }

    if result == USBD_GLOBAL_LIST_ADDED {
        let len = (*SerialNumber).LengthInBytes as usize;
        // The serial is stored right after the record.
        let rec = ExAllocatePoolWithTag(
            UsbdNonPagedPoolType,
            (core::mem::size_of::<USBD_SERIAL_RECORD>() + len) as _,
            USBD_POOL_TAG,
        ) as *mut USBD_SERIAL_RECORD;
        if rec.is_null() {
            result = USBD_GLOBAL_LIST_NO_MEMORY;
        } else {
            core::ptr::write_bytes(rec, 0, 1);
            if len != 0 {
                (*rec).Serial = rec.add(1).cast();
                core::ptr::copy_nonoverlapping((*SerialNumber).Buffer.cast::<u8>(), (*rec).Serial.cast::<u8>(), len);
            }
            (*rec).SerialLength = len as u32;
            (*rec).DeviceContext = DeviceContext;
            (*rec).HubContext = HubContext;
            (*rec).PortNumber = PortNumber;
            (*rec).ConnectorNode = ConnectorNode;
            (*rec).IdVendor = IdVendor;
            (*rec).IdProduct = IdProduct;
            // InsertTailList
            let link = addr_of_mut!((*rec).Link);
            let tail = (*head).Blink;
            (*link).Flink = head;
            (*link).Blink = tail;
            (*tail).Flink = link;
            (*head).Blink = link;
        }
    }

    unlock_list(old);
    result
}

#[no_mangle]
pub unsafe extern "system" fn USBD_MarkDeviceAsDisconnected(DeviceContext: *mut c_void) {
    let old = lock_list();
    let r = find_by_device(DeviceContext);
    if !r.is_null() {
        (*r).Disconnected = 1;
    }
    unlock_list(old);
}

#[no_mangle]
pub unsafe extern "system" fn USBD_RemoveDeviceFromGlobalList(DeviceContext: *mut c_void) {
    let old = lock_list();
    let r = find_by_device(DeviceContext);
    if !r.is_null() {
        // RemoveEntryList
        let link = addr_of_mut!((*r).Link);
        let (f, b) = ((*link).Flink, (*link).Blink);
        (*b).Flink = f;
        (*f).Blink = b;
    }
    unlock_list(old);
    if !r.is_null() {
        ExFreePoolWithTag(r.cast(), USBD_POOL_TAG);
    }
}
