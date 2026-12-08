use crate::prelude::*;
use ntkrnl_sys::ddk::{_KWAIT_REASON_Executive, KeWaitForSingleObject, LARGE_INTEGER, PCSTR, PKEVENT};
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn HubWaitForPnpEvent(Event: PKEVENT, What: PCSTR, Object: WDFOBJECT) {
    let mut Timeout: LARGE_INTEGER = RTL_CONSTANT_LARGE_INTEGER!(-60 * 1000 * 1000 * 10);
    let mut Minutes: ULONG = 0;

    PAGED_CODE!();

    while KeWaitForSingleObject((Event).cast(), _KWAIT_REASON_Executive, (0i32) as KPROCESSOR_MODE, FALSE, core::ptr::addr_of_mut!(Timeout)) == STATUS_TIMEOUT {
        Minutes += 1;
        DbgPrint(b"USBHUB3 Watchdog: Thread 0x%p has waited %lu minutes for %s to complete for WDF object 0x%p\n\0".as_ptr() as PCSTR,
                 KeGetCurrentThread(), Minutes, What, Object);
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubAllocateHubNumber(HubNumber: PULONG) -> NTSTATUS {
    *HubNumber = USBD_AllocateHubNumber();
    if *HubNumber == 0 {
        DPRINT1!("No free hub number\n");
    }

    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn HubReleaseHubNumber(HubNumber: ULONG) {
    USBD_ReleaseHubNumber(HubNumber);
}
