use crate::prelude::*;
use crate::usbhub3::desccheck_cpp_h::HubDescCheck20Hub;
use crate::usbhub3::desccheck_cpp_h::HubDescCheck30Hub;
use crate::usbhub3::desccheck_cpp_h::HubDescCheckConfiguration;
use crate::usbhub3::desccheck_cpp_h::HubDescCodeName;
use crate::usbhub3::desccheck_cpp_h::HubDescInitHubContext;
use crate::usbhub3::desccheck_cpp_h::HubDescLog;
use core::ffi::c_void;

unsafe extern "system" fn HubLogHubFinding(Context: PVOID, Code: HubDescCode, Warning: BOOLEAN) {
    if Context.is_null() {
        return;
    }

    if Warning != 0 {
        DPRINT!("Hub %p descriptor check %s (%lu) ignored\n", Context, HubDescCodeName(Code), Code as ULONG);
    } else {
        DPRINT1!("Hub %p descriptor check %s (%lu) failed\n", Context, HubDescCodeName(Code), Code as ULONG);
    }
}

unsafe extern "system" fn HubBuildDescContext(Hub: *mut HubFdo, Context: *mut HubDescContext) {
    HubDescInitHubContext(Context, (*Hub).m_ParentInfo.DeviceDescriptor.bcdUSB, (*Hub).m_Parent.HubSpeed);
    (*Context).Log = Some(HubLogHubFinding);
    (*Context).LogContext = Hub as PVOID;
}

#[no_mangle]
pub unsafe extern "system" fn HubValidateHubConfiguration(Hub: *mut HubFdo, Descriptor: PUSB_CONFIGURATION_DESCRIPTOR, Length: ULONG) -> BOOLEAN {
    let mut Context: HubDescContext = HubDescContext__make_0();

    HubBuildDescContext(Hub, core::ptr::addr_of_mut!(Context));
    return HubDescCheckConfiguration(core::ptr::addr_of_mut!(Context), Descriptor, Length, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "system" fn HubCheckUsb2HubDescriptor(
    Hub: *mut HubFdo,
    Descriptor: PUSB_HUB_DESCRIPTOR,
    Length: ULONG,
) -> BOOLEAN {
    let mut Context: HubDescContext = HubDescContext__make_0();

    HubBuildDescContext(Hub, core::ptr::addr_of_mut!(Context));
    return HubDescCheck20Hub(core::ptr::addr_of_mut!(Context), Descriptor, Length);
}
#[no_mangle]
pub unsafe extern "system" fn HubCheckUsb3HubDescriptor(Hub: *mut HubFdo, Descriptor: PUSB_30_HUB_DESCRIPTOR, Length: ULONG) -> BOOLEAN {
    let mut Context: HubDescContext = HubDescContext__make_0();

    HubBuildDescContext(Hub, core::ptr::addr_of_mut!(Context));
    return HubDescCheck30Hub(core::ptr::addr_of_mut!(Context), Descriptor, Length);
}
#[no_mangle]
pub unsafe extern "system" fn HubLogConfigTotalLengthMismatch(Hub: *mut HubFdo) {
    let mut Context: HubDescContext = HubDescContext__make_0();

    HubBuildDescContext(Hub, &mut Context);
    HubDescLog(&mut Context, HubDescCode_ConfigTotalLengthTooLarge, FALSE);
}
