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

// Hand-ported from sendmail.c: the paid (thinking-off) body stopped after the column set-up,
// dropping ~220 lines (store/folder lookup, message build, attachments, the form).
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
    let mut unicode_aware: BOOL = FALSE as BOOL;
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

    TRACE!("Using Extended MAPI wrapper for MAPISendMail\n");

    /* Attempt to log on via Extended MAPI */
    ret = MAPILogonEx(
        0,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
        MAPI_EXTENDED | MAPI_USE_DEFAULT | MAPI_NEW_SESSION,
        &mut session,
    );
    TRACE!("MAPILogonEx: %lx\n", ret);

    'cleanup: {
        if ret != S_OK {
            retval = MAPI_E_LOGIN_FAILURE;
            break 'cleanup;
        }

        'logoff: {
            /* Open the default message store */
            if IMAPISession_GetMsgStoresTable(session, 0, &mut msg_table) == S_OK {
                /* We want the default store: SizedSPropTagArray(2, columns), which is laid
                 * out as cValues then aulPropTag[2], exactly as these three ULONGs. */
                let mut columns: [ULONG; 3] = [2, PR_ENTRYID, PR_DEFAULT_STORE];

                /* Set the columns we want */
                if IMAPITable_SetColumns(msg_table, columns.as_mut_ptr() as LPSPropTagArray, 0) == S_OK {
                    loop {
                        if IMAPITable_QueryRows(msg_table, 1, 0, &mut rows) != S_OK {
                            MAPIFreeBuffer(rows as LPVOID);
                            rows = ::core::ptr::null_mut();
                        } else if (*rows).cRows != 1 {
                            FreeProws(rows);
                            rows = ::core::ptr::null_mut();
                        } else {
                            /* If it's not the default store, try the next row */
                            if (*(*rows).aRow[0].lpProps.add(1)).Value.b == 0 {
                                FreeProws(rows);
                                continue;
                            }
                        }
                        break;
                    }
                }

                IMAPITable_Release(msg_table);
            }

            /* Did we manage to get the right store? */
            if rows.is_null() {
                break 'logoff;
            }

            /* Open the message store */
            let store_id = &(*(*rows).aRow[0].lpProps.add(0)).Value.bin;
            IMAPISession_OpenMsgStore(
                session,
                0,
                store_id.cb,
                store_id.lpb as *mut ENTRYID,
                ::core::ptr::null_mut(),
                MDB_NO_DIALOG | MAPI_BEST_ACCESS,
                &mut msg_store,
            );

            /* We don't need this any more */
            FreeProws(rows);

            /* Check if the message store supports Unicode */
            tags[1] = PR_STORE_SUPPORT_MASK;
            ret = IMsgStore_GetProps(msg_store, tags.as_mut_ptr() as LPSPropTagArray, 0, &mut values, &mut props);

            if ret == S_OK && ((*props.add(0)).Value.l as ULONG & STORE_UNICODE_OK) != 0 {
                unicode_aware = TRUE as BOOL;
            } else {
                /* Don't convert to ANSI */
                if flags & MAPI_FORCE_UNICODE != 0 {
                    WARN!("No Unicode-capable mail client, and MAPI_FORCE_UNICODE is specified. MAPISendMail failed.\n");
                    retval = MAPI_E_UNICODE_NOT_SUPPORTED;
                    IMsgStore_Release(msg_store);
                    break 'logoff;
                }
            }

            /* First open the inbox, from which the drafts folder can be opened */
            if IMsgStore_GetReceiveFolder(
                msg_store,
                ::core::ptr::null_mut(),
                0,
                &mut entry_len,
                &mut entry_id,
                ::core::ptr::null_mut(),
            ) == S_OK
            {
                IMsgStore_OpenEntry(
                    msg_store,
                    entry_len,
                    entry_id,
                    ::core::ptr::null_mut(),
                    0,
                    &mut obj_type,
                    &mut folder as *mut *mut IMAPIFolder as *mut LPUNKNOWN,
                );
                MAPIFreeBuffer(entry_id as LPVOID);
            }

            tags[1] = PR_IPM_DRAFTS_ENTRYID;

            /* Open the drafts folder, or failing that, try asking the message store for the outbox */
            if folder.is_null() || {
                ret = IMAPIFolder_GetProps(folder, tags.as_mut_ptr() as LPSPropTagArray, 0, &mut values, &mut props);
                ret != S_OK
            } {
                TRACE!("Unable to open Drafts folder; opening Outbox instead\n");
                tags[1] = PR_IPM_OUTBOX_ENTRYID;
                ret = IMsgStore_GetProps(msg_store, tags.as_mut_ptr() as LPSPropTagArray, 0, &mut values, &mut props);
            }

            if ret != S_OK {
                break 'logoff;
            }

            IMsgStore_OpenEntry(
                msg_store,
                (*props.add(0)).Value.bin.cb,
                (*props.add(0)).Value.bin.lpb as LPENTRYID,
                ::core::ptr::null_mut(),
                MAPI_MODIFY,
                &mut obj_type,
                &mut draft_folder as *mut *mut IMAPIFolder as *mut LPUNKNOWN,
            );

            /* Create a new message */
            if IMAPIFolder_CreateMessage(draft_folder, ::core::ptr::null_mut(), 0, &mut msg) == S_OK {
                let mut token: ULONG = 0;
                let mut p: SPropValue = ::core::mem::zeroed();

                /* Define message properties */
                p.ulPropTag = PR_MESSAGE_FLAGS;
                p.Value.l = (MSGFLAG_FROMME | MSGFLAG_UNSENT) as LONG;

                IMessage_SetProps(msg, 1, &mut p, ::core::ptr::null_mut());

                p.ulPropTag = PR_SENTMAIL_ENTRYID;
                p.Value.bin.cb = (*props.add(0)).Value.bin.cb;
                p.Value.bin.lpb = (*props.add(0)).Value.bin.lpb;
                IMessage_SetProps(msg, 1, &mut p, ::core::ptr::null_mut());

                /* Set message subject */
                if !(*message).lpszSubject.is_null() {
                    if unicode_aware != 0 {
                        p.ulPropTag = PR_SUBJECT_W;
                        p.Value.lpszW = (*message).lpszSubject;
                    } else {
                        subjectA = convert_from_unicode((*message).lpszSubject);

                        p.ulPropTag = PR_SUBJECT_A;
                        p.Value.lpszA = subjectA;
                    }

                    IMessage_SetProps(msg, 1, &mut p, ::core::ptr::null_mut());
                }

                /* Set message body */
                if !(*message).lpszNoteText.is_null() {
                    let mut stream: LPSTREAM = ::core::ptr::null_mut();

                    if IMessage_OpenProperty(
                        msg,
                        if unicode_aware != 0 { PR_BODY_W } else { PR_BODY_A },
                        &IID_IStream,
                        0,
                        MAPI_MODIFY | MAPI_CREATE,
                        &mut stream as *mut LPSTREAM as *mut LPUNKNOWN,
                    ) == S_OK
                    {
                        if unicode_aware != 0 {
                            IStream_Write(
                                stream,
                                (*message).lpszNoteText as *const c_void,
                                ((lstrlenW((*message).lpszNoteText) + 1) as ULONG)
                                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as ULONG),
                                ::core::ptr::null_mut(),
                            );
                        } else {
                            bodyA = convert_from_unicode((*message).lpszNoteText);
                            IStream_Write(
                                stream,
                                bodyA as *const c_void,
                                (strlen(bodyA) + 1) as ULONG,
                                ::core::ptr::null_mut(),
                            );
                        }

                        IStream_Release(stream);
                    }
                }

                /* Add message attachments */
                if (*message).nFileCount > 0 {
                    let mut num_attach: ULONG = 0;
                    let mut i: u32 = 0;

                    while i < (*message).nFileCount {
                        let file_desc = (*message).lpFiles.add(i as usize);
                        let mut attachment: *mut IAttach = ::core::ptr::null_mut();
                        let mut filenameA: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
                        let mut prop: [SPropValue; 4] = ::core::mem::zeroed();
                        let mut filename: LPCWSTR;
                        let file: HANDLE;

                        if (*file_desc).lpszPathName.is_null() {
                            i += 1;
                            continue;
                        }

                        /* Open the attachment for reading */
                        file = CreateFileW(
                            (*file_desc).lpszPathName,
                            GENERIC_READ,
                            FILE_SHARE_READ,
                            ::core::ptr::null_mut(),
                            OPEN_EXISTING,
                            FILE_ATTRIBUTE_NORMAL,
                            ::core::ptr::null_mut(),
                        );

                        if file == INVALID_HANDLE_VALUE {
                            i += 1;
                            continue;
                        }

                        /* Check if a display filename has been given; if not, get one ourselves from path name */
                        filename = (*file_desc).lpszFileName;

                        if filename.is_null() {
                            let path = (*file_desc).lpszPathName;
                            filename = path;

                            /* DIVERGES from the C, which indexes the path with the ATTACHMENT index
                             * `i` inside this `j` loop (`lpszPathName[i] == '\\'`) and so takes a
                             * wrong or no base name; this scans the path backwards with `j`, as the
                             * loop plainly intends. */
                            let mut j: i32 = lstrlenW(path) - 1;
                            while j >= 0 {
                                let c = *path.add(j as usize);
                                if c == b'\\' as WCHAR || c == b'/' as WCHAR {
                                    filename = path.add(j as usize + 1);
                                    break;
                                }
                                j -= 1;
                            }
                        }

                        TRACE!(
                            "Attachment %u path: '%s'; filename: '%s'\n",
                            i,
                            debugstr_w((*file_desc).lpszPathName),
                            debugstr_w(filename)
                        );

                        /* Create the attachment */
                        if IMessage_CreateAttach(msg, ::core::ptr::null_mut(), 0, &mut num_attach, &mut attachment) != S_OK {
                            TRACE!("Unable to create attachment\n");
                            CloseHandle(file);
                            i += 1;
                            continue;
                        }

                        /* Set the attachment properties */
                        prop = ::core::mem::zeroed();

                        prop[0].ulPropTag = PR_ATTACH_METHOD;
                        prop[0].Value.ul = ATTACH_BY_VALUE;

                        if unicode_aware != 0 {
                            prop[1].ulPropTag = PR_ATTACH_LONG_FILENAME_W;
                            prop[1].Value.lpszW = filename as LPWSTR;
                            prop[2].ulPropTag = PR_ATTACH_FILENAME_W;
                            prop[2].Value.lpszW = filename as LPWSTR;
                        } else {
                            filenameA = convert_from_unicode(filename);

                            prop[1].ulPropTag = PR_ATTACH_LONG_FILENAME_A;
                            prop[1].Value.lpszA = filenameA as LPSTR;
                            prop[2].ulPropTag = PR_ATTACH_FILENAME_A;
                            prop[2].Value.lpszA = filenameA as LPSTR;
                        }

                        prop[3].ulPropTag = PR_RENDERING_POSITION;
                        prop[3].Value.l = -1;

                        if IAttach_SetProps(attachment, 4, prop.as_mut_ptr(), ::core::ptr::null_mut()) == S_OK {
                            let mut stream: LPSTREAM = ::core::ptr::null_mut();

                            if IAttach_OpenProperty(
                                attachment,
                                PR_ATTACH_DATA_BIN,
                                &IID_IStream,
                                0,
                                MAPI_MODIFY | MAPI_CREATE,
                                &mut stream as *mut LPSTREAM as *mut LPUNKNOWN,
                            ) == S_OK
                            {
                                let mut data: [BYTE; READ_BUF_SIZE] = [0; READ_BUF_SIZE];
                                let mut size: DWORD = 0;
                                let mut read: DWORD = 0;
                                let mut written: DWORD = 0;

                                while ReadFile(
                                    file,
                                    data.as_mut_ptr() as LPVOID,
                                    READ_BUF_SIZE as DWORD,
                                    &mut read,
                                    ::core::ptr::null_mut(),
                                ) != 0
                                    && read != 0
                                {
                                    IStream_Write(stream, data.as_ptr() as *const c_void, read, &mut written);
                                    size = size.wrapping_add(read);
                                }

                                TRACE!("%ld bytes written of attachment\n", size);

                                IStream_Commit(stream, STGC_DEFAULT as DWORD);
                                IStream_Release(stream);

                                prop[0].ulPropTag = PR_ATTACH_SIZE;
                                prop[0].Value.ul = size;
                                IAttach_SetProps(attachment, 1, prop.as_mut_ptr(), ::core::ptr::null_mut());

                                IAttach_SaveChanges(attachment, KEEP_OPEN_READONLY);
                                num_attach += 1;
                            }
                        }

                        CloseHandle(file);
                        IAttach_Release(attachment);

                        HeapFree(GetProcessHeap(), 0, filenameA as LPVOID);
                        i += 1;
                    }
                }

                IMessage_SaveChanges(msg, KEEP_OPEN_READWRITE);

                /* Prepare the message form */
                if IMAPISession_PrepareForm(session, ::core::ptr::null_mut(), msg, &mut token) == S_OK {
                    let mut access: ULONG = 0;
                    let mut status: ULONG = 0;
                    let mut message_flags: ULONG = 0;
                    let mut pc: ULONG = 0;
                    let mut pT: [ULONG; 2] = [1, PR_MSG_STATUS];

                    /* Retrieve message status, flags, access rights and class */
                    if IMessage_GetProps(msg, pT.as_mut_ptr() as LPSPropTagArray, 0, &mut pc, &mut props) == S_OK {
                        status = (*props).Value.ul;
                        MAPIFreeBuffer(props as LPVOID);
                    }

                    pT[1] = PR_MESSAGE_FLAGS;

                    if IMessage_GetProps(msg, pT.as_mut_ptr() as LPSPropTagArray, 0, &mut pc, &mut props) == S_OK {
                        message_flags = (*props).Value.ul;
                        MAPIFreeBuffer(props as LPVOID);
                    }

                    pT[1] = PR_ACCESS;

                    if IMessage_GetProps(msg, pT.as_mut_ptr() as LPSPropTagArray, 0, &mut pc, &mut props) == S_OK {
                        access = (*props).Value.ul;
                        MAPIFreeBuffer(props as LPVOID);
                    }

                    pT[1] = PR_MESSAGE_CLASS_A;

                    if IMessage_GetProps(msg, pT.as_mut_ptr() as LPSPropTagArray, 0, &mut pc, &mut props) == S_OK {
                        /* Show the message form (edit window) */
                        ret = IMAPISession_ShowForm(
                            session,
                            0,
                            msg_store,
                            draft_folder as LPMAPIFOLDER,
                            ::core::ptr::null_mut(),
                            token,
                            ::core::ptr::null_mut(),
                            0,
                            status,
                            message_flags,
                            access,
                            (*props).Value.lpszA,
                        );

                        match ret {
                            S_OK => retval = SUCCESS_SUCCESS,
                            MAPI_E_USER_CANCEL => retval = MAPI_E_USER_ABORT,
                            _ => {
                                TRACE!("ShowForm failure: %lx\n", ret);
                            }
                        }
                    }
                }

                IMessage_Release(msg);
            }

            /* Free up the resources we've used */
            IMAPIFolder_Release(draft_folder);
            if !folder.is_null() {
                IMAPIFolder_Release(folder);
            }
            IMsgStore_Release(msg_store);

            HeapFree(GetProcessHeap(), 0, subjectA as LPVOID);
            HeapFree(GetProcessHeap(), 0, bodyA as LPVOID);
        }

        // logoff:
        IMAPISession_Logoff(session, 0, 0, 0);
        IMAPISession_Release(session);
    }

    // cleanup:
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
                (core::mem::size_of::<MapiFileDescW>() * ((*message).nFileCount) as usize) as SIZE_T,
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
        (ARRAY_SIZE!(error_msg)) as i32,
    );
    LoadStringW(
        hInstMAPI32,
        IDS_SEND_MAIL,
        msg_title.as_mut_ptr(),
        (ARRAY_SIZE!(msg_title)) as i32,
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
                (core::mem::size_of::<MapiRecipDesc>() * ((*message).nRecipCount) as usize) as SIZE_T,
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
                (core::mem::size_of::<MapiFileDesc>() * ((*message).nFileCount) as usize) as SIZE_T,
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
                ((*messageA.lpOriginator).lpszName).cast(),
            );
            HeapFree(
                GetProcessHeap(),
                0,
                ((*messageA.lpOriginator).lpszAddress).cast(),
            );
            HeapFree(
                GetProcessHeap(),
                0,
                (messageA.lpOriginator).cast(),
            );
        }

        if (*message).nRecipCount != 0 && !(*message).lpRecips.is_null() {
            let mut i: ::core::ffi::c_uint;

            i = 0;
            while (i as ULONG) < (*message).nRecipCount {
                HeapFree(
                    GetProcessHeap(),
                    0,
                    ((*messageA.lpRecips.offset(i as isize)).lpszName).cast(),
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    ((*messageA.lpRecips.offset(i as isize)).lpszAddress).cast(),
                );
                i += 1;
            }

            HeapFree(GetProcessHeap(), 0, (messageA.lpRecips).cast());
        }

        if (*message).nFileCount != 0 && !(*message).lpFiles.is_null() {
            let mut i: ::core::ffi::c_uint;

            i = 0;
            while (i as ULONG) < (*message).nFileCount {
                HeapFree(
                    GetProcessHeap(),
                    0,
                    ((*messageA.lpFiles.offset(i as isize)).lpszPathName).cast(),
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    ((*messageA.lpFiles.offset(i as isize)).lpszFileName).cast(),
                );
                i += 1;
            }

            HeapFree(GetProcessHeap(), 0, (messageA.lpFiles).cast());
        }

        HeapFree(GetProcessHeap(), 0, (messageA.lpszSubject).cast());
        HeapFree(GetProcessHeap(), 0, (messageA.lpszNoteText).cast());
        HeapFree(GetProcessHeap(), 0, (messageA.lpszDateReceived).cast());
        HeapFree(GetProcessHeap(), 0, (messageA.lpszConversationID).cast());

        return ret;
    }

    /* Display an error message since we apparently have no mail clients */
    LoadStringW(
        hInstMAPI32,
        IDS_NO_MAPI_CLIENT,
        error_msg.as_mut_ptr(),
        (ARRAY_SIZE!(error_msg)) as i32,
    );
    LoadStringW(
        hInstMAPI32,
        IDS_SEND_MAIL,
        msg_title.as_mut_ptr(),
        (ARRAY_SIZE!(msg_title)) as i32,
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
