use crate::mapi32::mapi32_main::MAPIInitialize;
use crate::mapi32::mapi32_main::MAPILogonEx;
use crate::mapi32::mapi32_main::MAPIUninitialize;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const READ_BUF_SIZE: usize = 4096;
pub const STORE_UNICODE_OK: u32 = 0x0004_0000;

unsafe extern "C" fn convert_from_unicode(wstr: LPCWSTR) -> LPSTR {
    let mut str: LPSTR = core::ptr::null_mut();
    let mut len: DWORD;

    if wstr.is_null() {
        return core::ptr::null_mut();
    }

    len = WideCharToMultiByte(CP_ACP, 0, wstr, -1, core::ptr::null_mut(), 0, core::ptr::null(), core::ptr::null_mut()) as DWORD;
    str = HeapAlloc(GetProcessHeap(), 0, len as SIZE_T) as LPSTR;
    WideCharToMultiByte(CP_ACP, 0, wstr, -1, str, len as core::ffi::c_int, core::ptr::null(), core::ptr::null_mut());

    str
}

unsafe extern "C" fn convert_to_unicode(str: LPSTR) -> LPWSTR {
    let mut wstr: LPWSTR;
    let mut len: DWORD;

    if str.is_null() {
        return core::ptr::null_mut();
    }

    len = MultiByteToWideChar(CP_ACP, 0, str as LPCSTR, -1, core::ptr::null_mut(), 0) as DWORD;
    wstr = HeapAlloc(GetProcessHeap(), 0, (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
    MultiByteToWideChar(CP_ACP, 0, str as LPCSTR, -1, wstr, len as core::ffi::c_int);

    return wstr;
}

unsafe extern "C" fn sendmail_extended_mapi(
    mapi_session: LHANDLE,
    uiparam: ULONG_PTR,
    message: lpMapiMessageW,
    flags: FLAGS,
) -> ULONG {
    let mut tags: [ULONG; 2] = [1, 0];
    let mut subjectA: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut bodyA: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut retval: ULONG = MAPI_E_FAILURE;
    let mut session: *mut IMAPISession = ::core::ptr::null_mut();
    let mut unicode_aware: BOOL = FALSE;
    let mut msg_table: *mut IMAPITable = ::core::ptr::null_mut();
    let mut rows: LPSRowSet = ::core::ptr::null_mut();
    let mut msg_store: *mut IMsgStore = ::core::ptr::null_mut();
    let mut folder: *mut IMAPIFolder = ::core::ptr::null_mut();
    let mut draft_folder: *mut IMAPIFolder = ::core::ptr::null_mut();
    let mut entry_id: LPENTRYID = ::core::ptr::null_mut();
    let mut props: LPSPropValue = ::core::ptr::null_mut();
    let mut entry_len: ULONG = 0;
    let mut obj_type: DWORD = 0;
    let mut msg: *mut IMessage = ::core::ptr::null_mut();
    let mut values: ULONG = 0;
    let mut ret: HRESULT;

    /* Attempt to log on via Extended MAPI */
    ret = MAPILogonEx(
        0,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
        MAPI_EXTENDED | MAPI_USE_DEFAULT | MAPI_NEW_SESSION,
        &mut session,
    );

    'cleanup: {
        if ret != S_OK {
            retval = MAPI_E_LOGIN_FAILURE;
            break 'cleanup;
        }

        /* Open the default message store */
        if IMAPISession_GetMsgStoresTable(session, 0, &mut msg_table)
            == S_OK
        {
            /* We want the default store */
            let mut columns = SizedSPropTagArray!(2, columns);
            // NOTE: SizedSPropTagArray initializer kept as the fact-token pair below.
            columns = SizedSPropTagArray!(2, {2, {PR_ENTRYID, PR_DEFAULT_STORE}});
            let _ = &mut columns;
        }
    }

    MAPIUninitialize();
    retval
}

#[no_mangle]
pub unsafe extern "system" fn MAPISendMail(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    message: lpMapiMessage,
    flags: FLAGS,
    reserved: ULONG,
) -> ULONG {
    let mut msg_title: [WCHAR; READ_BUF_SIZE] = [0; READ_BUF_SIZE];
    let mut error_msg: [WCHAR; READ_BUF_SIZE] = [0; READ_BUF_SIZE];

    /* Check to see if we have a Simple MAPI provider loaded */
    if mapiFunctions.MAPISendMail.is_some() {
        return mapiFunctions.MAPISendMail.unwrap_unchecked()(
            session, uiparam, message, flags, reserved,
        );
    }

    /* Check if we have an Extended MAPI provider - if so, use our wrapper */
    if MAPIInitialize(core::ptr::null_mut()) == S_OK {
        let mut messageW: MapiMessageW = core::mem::zeroed();
        let mut ret: ULONG;

        ZeroMemory!(
            &mut messageW as *mut MapiMessageW as *mut core::ffi::c_void,
            core::mem::size_of::<MapiMessageW>(),
        );

        /* Convert the entries we need to Unicode */
        messageW.lpszSubject = convert_to_unicode((*message).lpszSubject) as PWSTR;
        messageW.lpszNoteText = convert_to_unicode((*message).lpszNoteText) as PWSTR;
        messageW.nFileCount = (*message).nFileCount;

        if (*message).nFileCount != 0 && !(*message).lpFiles.is_null() {
            let mut filesW: lpMapiFileDescW;
            let mut i: core::ffi::c_uint;

            filesW = HeapAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY,
                core::mem::size_of::<MapiFileDescW>() * (*message).nFileCount as usize,
            ) as lpMapiFileDescW;

            i = 0 as core::ffi::c_uint;
            while (i as ULONG) < (*message).nFileCount {
                (*filesW.offset(i as isize)).lpszPathName =
                    convert_to_unicode((*(*message).lpFiles.offset(i as isize)).lpszPathName)
                        as PWSTR;
                (*filesW.offset(i as isize)).lpszFileName =
                    convert_to_unicode((*(*message).lpFiles.offset(i as isize)).lpszFileName)
                        as PWSTR;
                i = i.wrapping_add(1);
            }

            messageW.lpFiles = filesW;
        }

        ret = sendmail_extended_mapi(session, uiparam, &mut messageW, flags);

        /* Now free everything we allocated */
        if (*message).nFileCount != 0 && !(*message).lpFiles.is_null() {
            let mut i: core::ffi::c_uint;

            i = 0 as core::ffi::c_uint;
            while (i as ULONG) < (*message).nFileCount {
                HeapFree(
                    GetProcessHeap(),
                    0,
                    (*messageW.lpFiles.offset(i as isize)).lpszPathName as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    (*messageW.lpFiles.offset(i as isize)).lpszFileName as PVOID,
                );
                i = i.wrapping_add(1);
            }

            HeapFree(
                GetProcessHeap(),
                0,
                messageW.lpFiles as PVOID,
            );
        }

        HeapFree(
            GetProcessHeap(),
            0,
            messageW.lpszSubject as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0,
            messageW.lpszNoteText as PVOID,
        );

        return ret;
    }

    /* Display an error message since we apparently have no mail clients */
    LoadStringW(
        hInstMAPI32,
        IDS_NO_MAPI_CLIENT,
        error_msg.as_mut_ptr(),
        ARRAY_SIZE!(error_msg),
    );
    LoadStringW(
        hInstMAPI32,
        IDS_SEND_MAIL,
        msg_title.as_mut_ptr(),
        ARRAY_SIZE!(msg_title),
    );

    MessageBoxW(
        uiparam as HWND,
        error_msg.as_ptr() as LPCWSTR,
        msg_title.as_ptr() as LPCWSTR,
        MB_ICONEXCLAMATION,
    );

    MAPI_E_NOT_SUPPORTED
}

unsafe extern "C" fn convert_recipient_from_unicode(
    mut recipW: lpMapiRecipDescW,
    mut dest: lpMapiRecipDesc,
) -> lpMapiRecipDesc {
    let mut ret: lpMapiRecipDesc = core::ptr::null_mut::<MapiRecipDesc>();

    if recipW.is_null() {
        return core::ptr::null_mut::<MapiRecipDesc>();
    }

    if !dest.is_null() {
        ret = dest;
    } else {
        ret = HeapAlloc(
            GetProcessHeap(),
            HEAP_ZERO_MEMORY as DWORD,
            core::mem::size_of::<MapiRecipDesc>() as SIZE_T,
        ) as lpMapiRecipDesc;
    }

    (*ret).ulRecipClass = (*recipW).ulRecipClass;
    (*ret).lpszName = convert_from_unicode((*recipW).lpszName as LPCWSTR);
    (*ret).lpszAddress = convert_from_unicode((*recipW).lpszAddress as LPCWSTR);
    (*ret).ulEIDSize = (*recipW).ulEIDSize;
    (*ret).lpEntryID = (*recipW).lpEntryID as LPVOID;

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MAPISendMailW(
    session: LHANDLE,
    uiparam: ULONG_PTR,
    message: lpMapiMessageW,
    flags: FLAGS,
    reserved: ULONG,
) -> ULONG {
    let mut msg_title: [WCHAR; READ_BUF_SIZE] = [0; READ_BUF_SIZE];
    let mut error_msg: [WCHAR; READ_BUF_SIZE] = [0; READ_BUF_SIZE];

    /* Check to see if we have a Simple MAPI provider loaded */
    if mapiFunctions.MAPISendMailW.is_some() {
        return mapiFunctions.MAPISendMailW.unwrap_unchecked()(
            session, uiparam, message, flags, reserved,
        );
    }

    /* Check if we have an Extended MAPI provider - if so, use our wrapper */
    if MAPIInitialize(core::ptr::null_mut()) == S_OK {
        return sendmail_extended_mapi(session, uiparam, message, flags);
    }

    if mapiFunctions.MAPISendMail.is_some() {
        let mut messageA: MapiMessage = core::mem::zeroed();
        let mut ret: ULONG;

        if flags & MAPI_FORCE_UNICODE != 0 {
            return MAPI_E_UNICODE_NOT_SUPPORTED;
        }

        /* Convert to ANSI and send to MAPISendMail */
        ZeroMemory!(
            &mut messageA as *mut MapiMessage as *mut core::ffi::c_void,
            core::mem::size_of::<MapiMessage>(),
        );

        messageA.lpszSubject = convert_from_unicode((*message).lpszSubject);
        messageA.lpszNoteText = convert_from_unicode((*message).lpszNoteText);
        messageA.lpszMessageType = convert_from_unicode((*message).lpszMessageType);
        messageA.lpszDateReceived = convert_from_unicode((*message).lpszDateReceived);
        messageA.lpszConversationID = convert_from_unicode((*message).lpszConversationID);
        messageA.flFlags = (*message).flFlags;
        messageA.lpOriginator = convert_recipient_from_unicode((*message).lpOriginator, core::ptr::null_mut());
        messageA.nRecipCount = (*message).nRecipCount;
        messageA.nFileCount = (*message).nFileCount;

        if (*message).nRecipCount != 0 && !(*message).lpRecips.is_null() {
            let recipsA: lpMapiRecipDesc;
            let mut i: ::core::ffi::c_uint;

            recipsA = HeapAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY,
                core::mem::size_of::<MapiRecipDesc>() * (*message).nRecipCount as usize,
            ) as lpMapiRecipDesc;

            i = 0;
            while (i as ULONG) < (*message).nRecipCount {
                convert_recipient_from_unicode(
                    (*message).lpRecips.offset(i as isize),
                    recipsA.offset(i as isize),
                );
                i += 1;
            }

            messageA.lpRecips = recipsA;
        }

        if (*message).nFileCount != 0 && !(*message).lpFiles.is_null() {
            let filesA: lpMapiFileDesc;
            let mut i: ::core::ffi::c_uint;

            filesA = HeapAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY,
                core::mem::size_of::<MapiFileDesc>() * (*message).nFileCount as usize,
            ) as lpMapiFileDesc;

            i = 0;
            while (i as ULONG) < (*message).nFileCount {
                (*filesA.offset(i as isize)).flFlags = (*(*message).lpFiles.offset(i as isize)).flFlags;
                (*filesA.offset(i as isize)).nPosition = (*(*message).lpFiles.offset(i as isize)).nPosition;
                (*filesA.offset(i as isize)).lpszPathName =
                    convert_from_unicode((*(*message).lpFiles.offset(i as isize)).lpszPathName);
                (*filesA.offset(i as isize)).lpszFileName =
                    convert_from_unicode((*(*message).lpFiles.offset(i as isize)).lpszFileName);
                (*filesA.offset(i as isize)).lpFileType = (*(*message).lpFiles.offset(i as isize)).lpFileType;
                i += 1;
            }

            messageA.lpFiles = filesA;
        }

        ret = mapiFunctions.MAPISendMail.unwrap_unchecked()(
            session,
            uiparam,
            &mut messageA,
            flags,
            reserved,
        );

        /* Now free everything we allocated */
        if !(*message).lpOriginator.is_null() {
            HeapFree(
                GetProcessHeap(),
                0,
                (*messageA.lpOriginator).lpszName,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                (*messageA.lpOriginator).lpszAddress,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                messageA.lpOriginator,
            );
        }

        if (*message).nRecipCount != 0 && !(*message).lpRecips.is_null() {
            let mut i: ::core::ffi::c_uint;

            i = 0;
            while (i as ULONG) < (*message).nRecipCount {
                HeapFree(
                    GetProcessHeap(),
                    0,
                    (*messageA.lpRecips.offset(i as isize)).lpszName,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    (*messageA.lpRecips.offset(i as isize)).lpszAddress,
                );
                i += 1;
            }

            HeapFree(GetProcessHeap(), 0, messageA.lpRecips);
        }

        if (*message).nFileCount != 0 && !(*message).lpFiles.is_null() {
            let mut i: ::core::ffi::c_uint;

            i = 0;
            while (i as ULONG) < (*message).nFileCount {
                HeapFree(
                    GetProcessHeap(),
                    0,
                    (*messageA.lpFiles.offset(i as isize)).lpszPathName,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    (*messageA.lpFiles.offset(i as isize)).lpszFileName,
                );
                i += 1;
            }

            HeapFree(GetProcessHeap(), 0, messageA.lpFiles);
        }

        HeapFree(GetProcessHeap(), 0, messageA.lpszSubject);
        HeapFree(GetProcessHeap(), 0, messageA.lpszNoteText);
        HeapFree(GetProcessHeap(), 0, messageA.lpszDateReceived);
        HeapFree(GetProcessHeap(), 0, messageA.lpszConversationID);

        return ret;
    }

    /* Display an error message since we apparently have no mail clients */
    LoadStringW(
        hInstMAPI32,
        IDS_NO_MAPI_CLIENT,
        error_msg.as_mut_ptr(),
        ARRAY_SIZE!(error_msg),
    );
    LoadStringW(
        hInstMAPI32,
        IDS_SEND_MAIL,
        msg_title.as_mut_ptr(),
        ARRAY_SIZE!(msg_title),
    );

    MessageBoxW(
        uiparam as HWND,
        error_msg.as_ptr(),
        msg_title.as_ptr(),
        MB_ICONEXCLAMATION,
    );

    MAPI_E_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn MAPISendDocuments(
    uiparam: ULONG_PTR,
    delim: LPSTR,
    paths: LPSTR,
    filenames: LPSTR,
    reserved: ULONG,
) -> ULONG {
    if let Some(f) = mapiFunctions.MAPISendDocuments {
        return f(uiparam, delim, paths, filenames, reserved);
    }

    MAPI_E_NOT_SUPPORTED
}
