use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn phoneClose(hPhone: HPHONE) -> DWORD {
    FIXME!("(%p), stub.\n", hPhone);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneConfigDialogA(
    dwDeviceID: DWORD,
    hwndOwner: HWND,
    lpszDeviceClass: LPCSTR,
) -> DWORD {
    FIXME!("(%08lx, %p, %s): stub.\n", dwDeviceID, hwndOwner, lpszDeviceClass);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneDevSpecific(
    hPhone: HPHONE,
    lpParams: LPVOID,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %p, %ld): stub.\n", hPhone, lpParams, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetButtonInfoA(
    hPhone: HPHONE,
    dwButtonLampID: DWORD,
    lpButtonInfo: LPPHONEBUTTONINFO,
) -> DWORD {
    FIXME!("(%p, %08lx, %p): stub.\n", hPhone, dwButtonLampID, lpButtonInfo);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetData(
    hPhone: HPHONE,
    dwDataID: DWORD,
    lpData: LPVOID,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %ld): stub.\n", hPhone, dwDataID, lpData, dwSize);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetDevCapsA(
    hPhoneApp: HPHONEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    dwExtVersion: DWORD,
    lpPhoneCaps: LPPHONECAPS,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %08lx, %p): stub.\n", hPhoneApp, dwDeviceID, dwAPIVersion, dwExtVersion, lpPhoneCaps);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetDisplay(hPhone: HPHONE, lpDisplay: LPVARSTRING) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hPhone, lpDisplay);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetGain(
    hPhone: HPHONE,
    dwHookSwitchDev: DWORD,
    lpdwGain: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p): stub.\n", hPhone, dwHookSwitchDev, lpdwGain);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetHookSwitch(
    hPhone: HPHONE,
    lpdwHookSwitchDevs: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hPhone, lpdwHookSwitchDevs);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetIDA(
    hPhone: HPHONE,
    lpDeviceID: LPVARSTRING,
    lpszDeviceClass: LPCSTR,
) -> DWORD {
    FIXME!("(%p, %p, %s): stub.\n", hPhone, lpDeviceID, lpszDeviceClass);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetIconA(
    dwDeviceID: DWORD,
    lpszDeviceClass: LPCSTR,
    lphIcon: *mut HICON,
) -> DWORD {
    FIXME!("(%08lx, %s, %p): stub.\n", dwDeviceID, lpszDeviceClass, lphIcon);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetLamp(
    hPhone: HPHONE,
    dwButtonLampID: DWORD,
    lpdwLampMode: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p): stub.\n", hPhone, dwButtonLampID, lpdwLampMode);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetMessage(
    hPhoneApp: HPHONEAPP,
    lpMessage: LPPHONEMESSAGE,
    dwTimeout: DWORD,
) -> DWORD {
    FIXME!("(%p, %p, %08lx): stub.\n", hPhoneApp, lpMessage, dwTimeout);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetRing(
    hPhone: HPHONE,
    lpdwRingMode: LPDWORD,
    lpdwVolume: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %p, %p): stub.\n", hPhone, lpdwRingMode, lpdwVolume);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetStatusA(
    hPhone: HPHONE,
    lpPhoneStatus: LPPHONESTATUS,
) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hPhone, lpPhoneStatus);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetStatusMessages(
    hPhone: HPHONE,
    lpdwPhoneStates: LPDWORD,
    lpdwButtonModes: LPDWORD,
    lpdwButtonStates: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %p, %p, %p): stub.\n", hPhone, lpdwPhoneStates, lpdwButtonModes, lpdwButtonStates);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneGetVolume(
    hPhone: HPHONE,
    dwHookSwitchDevs: DWORD,
    lpdwVolume: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p): stub.\n", hPhone, dwHookSwitchDevs, lpdwVolume);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneInitialize(
    lphPhoneApp: LPHPHONEAPP,
    hInstance: HINSTANCE,
    lpfnCallback: PHONECALLBACK,
    lpszAppName: LPCSTR,
    lpdwNumDevs: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %p, %p, %s, %p): stub.\n", lphPhoneApp, hInstance, lpfnCallback, lpszAppName, lpdwNumDevs);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneInitializeExA(
    lphPhoneApp: LPHPHONEAPP,
    hInstance: HINSTANCE,
    lpfnCallback: PHONECALLBACK,
    lpszAppName: LPCSTR,
    lpdwNumDevs: LPDWORD,
    lpdwAPIVersion: LPDWORD,
    lpPhoneInitializeExParams: LPPHONEINITIALIZEEXPARAMS,
) -> DWORD {
    WINE_FIXME!("(%p, %p, %p, %s, %p, %p, %p): stub.\n", lphPhoneApp, hInstance, lpfnCallback, lpszAppName, lpdwNumDevs, lpdwAPIVersion, lpPhoneInitializeExParams);
    *lpdwNumDevs = 0;
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn phoneInitializeExW(
    lphPhoneApp: LPHPHONEAPP,
    hInstance: HINSTANCE,
    lpfnCallback: PHONECALLBACK,
    lpszAppName: LPCWSTR,
    lpdwNumDevs: LPDWORD,
    lpdwAPIVersion: LPDWORD,
    lpPhoneInitializeExParams: LPPHONEINITIALIZEEXPARAMS,
) -> DWORD {
    WINE_FIXME!("(%p, %p, %p, %s, %p, %p, %p): stub.\n", lphPhoneApp, hInstance, lpfnCallback, debugstr_w(lpszAppName as *const WCHAR), lpdwNumDevs, lpdwAPIVersion, lpPhoneInitializeExParams);
    *lpdwNumDevs = 0 as DWORD;
    return 0 as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn phoneNegotiateAPIVersion(
    hPhoneApp: HPHONEAPP,
    dwDeviceID: DWORD,
    dwAPILowVersion: DWORD,
    dwAPIHighVersion: DWORD,
    lpdwAPIVersion: LPDWORD,
    lpExtensionID: LPPHONEEXTENSIONID,
) -> DWORD {
    FIXME!("(): stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneNegotiateExtVersion(
    hPhoneApp: HPHONEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    dwExtLowVersion: DWORD,
    dwExtHighVersion: DWORD,
    lpdwExtVersion: LPDWORD,
) -> DWORD {
    FIXME!("(): stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneOpen(
    hPhoneApp: HPHONEAPP,
    dwDeviceID: DWORD,
    lphPhone: LPHPHONE,
    dwAPIVersion: DWORD,
    dwExtVersion: DWORD,
    dwCallbackInstance: DWORD,
    dwPrivileges: DWORD,
) -> DWORD {
    FIXME!("(): stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetButtonInfoA(
    hPhone: HPHONE,
    dwButtonLampID: DWORD,
    lpButtonInfo: LPPHONEBUTTONINFO,
) -> DWORD {
    FIXME!("(%p, %08lx, %p): stub.\n", hPhone, dwButtonLampID, lpButtonInfo);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetData(
    hPhone: HPHONE,
    dwDataID: DWORD,
    lpData: LPVOID,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %ld): stub.\n", hPhone, dwDataID, lpData, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetDisplay(
    hPhone: HPHONE,
    dwRow: DWORD,
    dwColumn: DWORD,
    lpszDisplay: LPCSTR,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, '%s' at %ld/%ld, len %ld): stub.\n", hPhone, lpszDisplay, dwRow, dwColumn, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetGain(
    hPhone: HPHONE,
    dwHookSwitchDev: DWORD,
    dwGain: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %ld): stub.\n", hPhone, dwHookSwitchDev, dwGain);
    1
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetHookSwitch(
    hPhone: HPHONE,
    dwHookSwitchDevs: DWORD,
    dwHookSwitchMode: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx): stub.\n", hPhone, dwHookSwitchDevs, dwHookSwitchMode);
    1
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetLamp(
    hPhone: HPHONE,
    dwButtonLampID: DWORD,
    lpdwLampMode: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx): stub.\n", hPhone, dwButtonLampID, lpdwLampMode);
    1
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetRing(
    hPhone: HPHONE,
    dwRingMode: DWORD,
    dwVolume: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx): stub.\n", hPhone, dwRingMode, dwVolume);
    1
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetStatusMessages(
    hPhone: HPHONE,
    dwPhoneStates: DWORD,
    dwButtonModes: DWORD,
    dwButtonStates: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %08lx): stub.\n", hPhone, dwPhoneStates, dwButtonModes, dwButtonStates);
    0
}

#[no_mangle]
pub unsafe extern "system" fn phoneSetVolume(
    hPhone: HPHONE,
    dwHookSwitchDev: DWORD,
    dwVolume: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx): stub.\n", hPhone, dwHookSwitchDev, dwVolume);
    1
}

#[no_mangle]
pub unsafe extern "system" fn phoneShutdown(hPhoneApp: HPHONEAPP) -> DWORD {
    FIXME!("(%p): stub.\n", hPhoneApp);
    0
}
