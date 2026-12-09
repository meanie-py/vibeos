use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut MAPI_ObjectCount: LONG = 0 as LONG;

#[no_mangle]
pub static mut hInstMAPI32: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, fImpLoad: LPVOID) -> BOOL {
    TRACE!("(%p,%ld,%p)\n", hinstDLL, fdwReason, fImpLoad);
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            hInstMAPI32 = hinstDLL;
            DisableThreadLibraryCalls(hinstDLL);
            load_mapi_providers();
        }
        DLL_PROCESS_DETACH => {
            if !fImpLoad.is_null() {
            } else {
                unload_mapi_providers();
            }
        }
        _ => {}
    }
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, iid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    if mapiFunctions.DllGetClassObject.is_some() {
        let mut ret: HRESULT = mapiFunctions.DllGetClassObject.unwrap_unchecked()(rclsid, iid, ppv);
        WINE_TRACE!("ret: %lx\n", ret);
        return ret;
    }
    WINE_FIXME!("\n\tCLSID:\t%s,\n\tIID:\t%s\n", debugstr_guid(rclsid as *const _GUID), debugstr_guid(iid as *const _GUID));
    *ppv = core::ptr::null_mut();
    return CLASS_E_CLASSNOTAVAILABLE;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    let mut ret: HRESULT = S_OK;

    if mapiFunctions.DllCanUnloadNow.is_some() {
        ret = mapiFunctions.DllCanUnloadNow.unwrap_unchecked()();
    }

    return if MAPI_ObjectCount == 0 { ret } else { S_FALSE };
}

#[no_mangle]
pub unsafe extern "system" fn MAPIInitialize(init: *mut ::core::ffi::c_void) -> HRESULT {
    WINE_TRACE!("(%p)\n", init);
    if mapiFunctions.MAPIInitialize.is_some() {
        return mapiFunctions.MAPIInitialize.unwrap_unchecked()(init);
    }
    MAPI_E_NOT_INITIALIZED
}

#[no_mangle]
pub unsafe extern "system" fn MAPILogon(
    uiparam: ULONG_PTR,
    profile: LPSTR,
    password: LPSTR,
    flags: FLAGS,
    reserved: ULONG,
    session: LPLHANDLE,
) -> ULONG {
    TRACE!("(0x%08Ix %s %p 0x%08lx 0x%08lx %p)\n", uiparam, debugstr_a(profile), password, flags, reserved, session);
    if let Some(f) = mapiFunctions.MAPILogon {
        return f(uiparam, profile, password, flags, reserved, session);
    }

    if !session.is_null() {
        *session = 1;
    }
    SUCCESS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn MAPILogoff(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    flags: FLAGS,
    reserved: ULONG,
) -> ULONG {
    TRACE!("(0x%08Ix 0x%08Ix 0x%08lx 0x%08lx)\n", session, uiparam, flags, reserved);
    if mapiFunctions.MAPILogoff.is_some() {
        return mapiFunctions.MAPILogoff.unwrap_unchecked()(
            session, uiparam, flags, reserved,
        );
    }

    return SUCCESS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn MAPILogonEx(uiparam: ULONG_PTR, profile: LPWSTR, password: LPWSTR, flags: ULONG, session: *mut LPMAPISESSION) -> HRESULT {
    TRACE!("(0x%08Ix %s %p 0x%08lx %p)\n", uiparam, debugstr_w(profile), password, flags, session);
    if !mapiFunctions.MAPILogonEx.is_none() {
        return (mapiFunctions.MAPILogonEx.unwrap_unchecked())(uiparam, profile, password, flags, session);
    }

    return E_FAIL;
}

#[no_mangle]
pub unsafe extern "system" fn MAPIOpenLocalFormContainer(ppfcnt: *mut LPVOID) -> HRESULT {
    if mapiFunctions.MAPIOpenLocalFormContainer.is_some() {
        return mapiFunctions
            .MAPIOpenLocalFormContainer
            .unwrap_unchecked()(ppfcnt);
    }

    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn MAPIUninitialize() {
    TRACE!("()\n");
    if let Some(f) = mapiFunctions.MAPIUninitialize {
        f();
    }
}

#[no_mangle]
pub unsafe extern "system" fn MAPIAdminProfiles(ulFlags: ULONG, lppProfAdmin: *mut LPPROFADMIN) -> HRESULT {
    if mapiFunctions.MAPIAdminProfiles.is_some() {
        return mapiFunctions.MAPIAdminProfiles.unwrap_unchecked()(ulFlags, lppProfAdmin);
    }
    *lppProfAdmin = core::ptr::null_mut();
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn MAPIAddress(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    caption: LPSTR,
    editfields: ULONG,
    labels: LPSTR,
    nRecips: ULONG,
    lpRecips: lpMapiRecipDesc,
    flags: FLAGS,
    reserved: ULONG,
    newRecips: LPULONG,
    lppNewRecips: *mut lpMapiRecipDesc,
) -> ULONG {
    if mapiFunctions.MAPIAddress.is_some() {
        return mapiFunctions
            .MAPIAddress
            .unwrap_unchecked()(
            session,
            uiparam,
            caption,
            editfields,
            labels,
            nRecips,
            lpRecips,
            flags,
            reserved,
            newRecips,
            lppNewRecips,
        );
    }

    return MAPI_E_NOT_SUPPORTED;
}

#[no_mangle]
pub unsafe extern "system" fn MAPIDeleteMail(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    msg_id: LPSTR,
    flags: FLAGS,
    reserved: ULONG,
) -> ULONG {
    if let Some(f) = mapiFunctions.MAPIDeleteMail {
        return f(session, uiparam, msg_id, flags, reserved);
    }

    MAPI_E_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn MAPIDetails(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    recip: lpMapiRecipDesc,
    flags: FLAGS,
    reserved: ULONG,
) -> ULONG {
    if mapiFunctions.MAPIDetails.is_some() {
        return mapiFunctions
            .MAPIDetails
            .unwrap_unchecked()(
            session, uiparam, recip, flags, reserved
        );
    }

    MAPI_E_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn MAPIFindNext(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    msg_type: LPSTR,
    seed_msg_id: LPSTR,
    flags: FLAGS,
    reserved: ULONG,
    msg_id: LPSTR,
) -> ULONG {
    if mapiFunctions.MAPIFindNext.is_some() {
        return mapiFunctions
            .MAPIFindNext
            .unwrap_unchecked()(
            session,
            uiparam,
            msg_type,
            seed_msg_id,
            flags,
            reserved,
            msg_id,
        );
    }

    return MAPI_E_NOT_SUPPORTED;
}

#[no_mangle]
pub unsafe extern "system" fn MAPIReadMail(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    msg_id: LPSTR,
    flags: FLAGS,
    reserved: ULONG,
    msg: lpMapiMessage,
) -> ULONG {
    if let Some(f) = mapiFunctions.MAPIReadMail {
        return f(session, uiparam, msg_id, flags, reserved, msg);
    }

    MAPI_E_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn MAPIResolveName(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    name: LPSTR,
    flags: FLAGS,
    reserved: ULONG,
    recip: *mut lpMapiRecipDesc,
) -> ULONG {
    if let Some(f) = mapiFunctions.MAPIResolveName {
        return f(session, uiparam, name, flags, reserved, recip);
    }

    MAPI_E_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn MAPISaveMail(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    msg: lpMapiMessage,
    flags: FLAGS,
    reserved: ULONG,
    msg_id: LPSTR,
) -> ULONG {
    if mapiFunctions.MAPISaveMail.is_some() {
        return mapiFunctions
            .MAPISaveMail
            .unwrap_unchecked()(
            session, uiparam, msg, flags, reserved, msg_id
        );
    }

    MAPI_E_NOT_SUPPORTED
}
