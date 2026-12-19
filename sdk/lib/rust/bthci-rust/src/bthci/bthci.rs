use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn BluetoothClassInstaller(InstallFunction: DI_FUNCTION, DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA) -> DWORD { match InstallFunction { _ => { DPRINT1!("Install function %u\n", InstallFunction); return ERROR_DI_DO_DEFAULT; } } }

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDll: HINSTANCE,
    dwReason: DWORD,
    reserved: LPVOID,
) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDll as HMODULE);
        }
        DLL_PROCESS_DETACH => {}
        _ => {}
    }

    return (TRUE) as BOOL;
}
