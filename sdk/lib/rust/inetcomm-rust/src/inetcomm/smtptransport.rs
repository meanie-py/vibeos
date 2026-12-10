use crate::inetcomm::internettransport::InternetTransport_ChangeStatus;
use crate::inetcomm::internettransport::InternetTransport_Connect;
use crate::inetcomm::internettransport::InternetTransport_DoCommand;
use crate::inetcomm::internettransport::InternetTransport_DropConnection;
use crate::inetcomm::internettransport::InternetTransport_GetServerInfo;
use crate::inetcomm::internettransport::InternetTransport_GetStatus;
use crate::inetcomm::internettransport::InternetTransport_HandsOffCallback;
use crate::inetcomm::internettransport::InternetTransport_InetServerFromAccount;
use crate::inetcomm::internettransport::InternetTransport_Init;
use crate::inetcomm::internettransport::InternetTransport_ReadLine;
use crate::inetcomm::internettransport::InternetTransport_Write;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut SMTPTransportCF: *const IClassFactoryVtbl = unsafe { &raw const SMTPTransportCFVtbl };

pub type PSMTPTransport = *mut SMTPTransport;

unsafe extern "C" fn SMTPTransport_ParseResponse(
    This: *mut SMTPTransport,
    pszResponse: *mut ::core::ffi::c_char,
    pResponse: *mut SMTPRESPONSE,
) -> HRESULT {
    TRACE!("response: %s\n", debugstr_a(pszResponse));
    let mut hrServerError: HRESULT;
    let mut pszResponse = pszResponse;

    if isdigit(*pszResponse as ::core::ffi::c_int) == 0 {
        return IXP_E_SMTP_RESPONSE_ERROR;
    }
    (*pResponse).pTransport = &raw mut (*This).InetTransport.u.vtblSMTP2 as *mut ISMTPTransport;
    (*pResponse).rIxpResult.pszResponse = pszResponse as LPSTR;
    (*pResponse).rIxpResult.dwSocketError = 0;
    (*pResponse).rIxpResult.uiServerError =
        strtol(pszResponse, &raw mut pszResponse, 10) as UINT;
    (*pResponse).fDone = (*pszResponse as ::core::ffi::c_int != '-' as ::core::ffi::c_int) as BOOL;

    match (*pResponse).rIxpResult.uiServerError {
        211 => { hrServerError = IXP_E_SMTP_211_SYSTEM_STATUS; }
        214 => { hrServerError = IXP_E_SMTP_214_HELP_MESSAGE; }
        220 => { hrServerError = IXP_E_SMTP_220_READY; }
        221 => { hrServerError = IXP_E_SMTP_221_CLOSING; }
        245 => { hrServerError = IXP_E_SMTP_245_AUTH_SUCCESS; }
        250 => { hrServerError = IXP_E_SMTP_250_MAIL_ACTION_OKAY; }
        251 => { hrServerError = IXP_E_SMTP_251_FORWARDING_MAIL; }
        334 => { hrServerError = IXP_E_SMTP_334_AUTH_READY_RESPONSE; }
        354 => { hrServerError = IXP_E_SMTP_354_START_MAIL_INPUT; }
        421 => { hrServerError = IXP_E_SMTP_421_NOT_AVAILABLE; }
        450 => { hrServerError = IXP_E_SMTP_450_MAILBOX_BUSY; }
        451 => { hrServerError = IXP_E_SMTP_451_ERROR_PROCESSING; }
        452 => { hrServerError = IXP_E_SMTP_452_NO_SYSTEM_STORAGE; }
        454 => { hrServerError = IXP_E_SMTP_454_STARTTLS_FAILED; }
        500 => { hrServerError = IXP_E_SMTP_500_SYNTAX_ERROR; }
        501 => { hrServerError = IXP_E_SMTP_501_PARAM_SYNTAX; }
        502 => { hrServerError = IXP_E_SMTP_502_COMMAND_NOTIMPL; }
        503 => { hrServerError = IXP_E_SMTP_503_COMMAND_SEQ; }
        504 => { hrServerError = IXP_E_SMTP_504_COMMAND_PARAM_NOTIMPL; }
        530 => { hrServerError = IXP_E_SMTP_530_STARTTLS_REQUIRED; }
        550 => { hrServerError = IXP_E_SMTP_550_MAILBOX_NOT_FOUND; }
        551 => { hrServerError = IXP_E_SMTP_551_USER_NOT_LOCAL; }
        552 => { hrServerError = IXP_E_SMTP_552_STORAGE_OVERFLOW; }
        553 => { hrServerError = IXP_E_SMTP_553_MAILBOX_NAME_SYNTAX; }
        554 => { hrServerError = IXP_E_SMTP_554_TRANSACT_FAILED; }
        _ => {
            hrServerError = IXP_E_SMTP_RESPONSE_ERROR;
        }
    }
    (*pResponse).rIxpResult.hrResult = hrServerError;
    (*pResponse).rIxpResult.hrServerError = hrServerError;

    if !(*This).InetTransport.pCallback.is_null() && (*This).InetTransport.fCommandLogging != 0 {
        ITransportCallback_OnCommand(
            (*This).InetTransport.pCallback,
            CMD_RESP,
            (*pResponse).rIxpResult.pszResponse,
            hrServerError,
            &raw mut (*This).InetTransport.u.vtbl as *mut IInternetTransport,
        );
    }
    return S_OK;
}

unsafe extern "C" fn SMTPTransport_CallbackDoNothing(
    iface: *mut IInternetTransport,
    pBuffer: *mut i8,
    cbBuffer: i32,
) {
    TRACE!("\n");
}

unsafe extern "C" fn SMTPTransport_CallbackReadResponseDoNothing(
    iface: *mut IInternetTransport,
    pBuffer: *mut ::core::ffi::c_char,
    cbBuffer: ::core::ffi::c_int,
) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(SMTPTransport_CallbackDoNothing),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackProcessDATAResponse(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    response.command = SMTP_DATA;
    ISMTPCallback_OnResponse((*This).InetTransport.pCallback as *mut ISMTPCallback, &mut response);

    if response.rIxpResult.hrServerError < 0 {
        ERR!("server error: %s\n", debugstr_a(pBuffer));
        /* FIXME: handle error */
        return;
    }
}

unsafe extern "C" fn SMTPTransport_CallbackReadDATAResponse(
    iface: *mut IInternetTransport,
    pBuffer: *mut core::ffi::c_char,
    cbBuffer: core::ffi::c_int,
) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(SMTPTransport_CallbackProcessDATAResponse
            as unsafe extern "C" fn(*mut IInternetTransport, *mut core::ffi::c_char, core::ffi::c_int)),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackProcessMAILResponse(iface: *mut IInternetTransport, pBuffer: *mut CHAR, cbBuffer: i32) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    response.command = SMTP_MAIL;
    ISMTPCallback_OnResponse((*This).InetTransport.pCallback as *mut ISMTPCallback, &mut response);

    if response.rIxpResult.hrServerError < 0 {
        ERR!("server error: %s\n", debugstr_a(pBuffer));
        /* FIXME: handle error */
        return;
    }
}

unsafe extern "C" fn SMTPTransport_CallbackReadMAILResponse(
    iface: *mut IInternetTransport,
    pBuffer: *mut core::ffi::c_char,
    cbBuffer: core::ffi::c_int,
) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(SMTPTransport_CallbackProcessMAILResponse as unsafe extern "C" fn(*mut IInternetTransport, *mut core::ffi::c_char, core::ffi::c_int)),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackProcessRCPTResponse(iface: *mut IInternetTransport, pBuffer: *mut c_char, cbBuffer: c_int) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    HeapFree(GetProcessHeap(), 0, (*This).addrlist as LPVOID);
    (*This).addrlist = core::ptr::null_mut();

    hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        // FIXME: handle error
        return;
    }

    response.command = SMTP_RCPT;
    ISMTPCallback_OnResponse((*This).InetTransport.pCallback as *mut ISMTPCallback, &mut response);

    if response.rIxpResult.hrServerError < 0 {
        ERR!("server error: %s\n", debugstr_a(pBuffer));
        // FIXME: handle error
        return;
    }
}

unsafe extern "C" fn SMTPTransport_CallbackReadRCPTResponse(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        &raw mut (*This).InetTransport,
        Some(SMTPTransport_CallbackProcessRCPTResponse as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32)),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackProcessHelloResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    response.command = if (*This).fESMTP != 0 { SMTP_EHLO } else { SMTP_HELO };
    ISMTPCallback_OnResponse((*This).InetTransport.pCallback as *mut ISMTPCallback, &mut response);

    if response.rIxpResult.hrServerError < 0 {
        ERR!("server error: {}\n", debugstr_a(pBuffer));
        /* FIXME: handle error */
        return;
    }

    if response.fDone == 0 {
        InternetTransport_ReadLine(&mut (*This).InetTransport, Some(SMTPTransport_CallbackProcessHelloResp));
        return;
    }

    /* FIXME: try to authorize */

    /* always changed to this status, even if authorization not support on server */
    InternetTransport_ChangeStatus(&mut (*This).InetTransport, IXP_AUTHORIZED);
    InternetTransport_ChangeStatus(&mut (*This).InetTransport, IXP_CONNECTED);

    memset(&mut response as *mut _ as *mut core::ffi::c_void, 0, core::mem::size_of::<SMTPRESPONSE>());
    response.command = SMTP_CONNECTED;
    response.fDone = (TRUE as i32);
    ISMTPCallback_OnResponse((*This).InetTransport.pCallback as *mut ISMTPCallback, &mut response);
}

unsafe extern "C" fn SMTPTransport_CallbackRecvHelloResp(
    iface: *mut IInternetTransport,
    pBuffer: *mut i8,
    cbBuffer: i32,
) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        &raw mut (*This).InetTransport,
        Some(SMTPTransport_CallbackProcessHelloResp as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32)),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackSendHello(iface: *mut IInternetTransport, pBuffer: *mut c_char, cbBuffer: c_int) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut pszHello: *const c_char;
    let mut pszCommand: *mut c_char;
    static szHostName: [u8; 10] = *b"localhost\0";

    hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response as *mut SMTPRESPONSE);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    response.command = SMTP_BANNER;
    ISMTPCallback_OnResponse((*This).InetTransport.pCallback as *mut ISMTPCallback, &mut response as *mut SMTPRESPONSE);

    if response.rIxpResult.hrServerError < 0 {
        ERR!("server error: %s\n", debugstr_a(pBuffer));
        /* FIXME: handle error */
        return;
    }

    (*This).fESMTP = (!strstr(response.rIxpResult.pszResponse as *const c_char, b"ESMTP\0".as_ptr() as *const c_char).is_null()
        && (*This).InetTransport.ServerInfo.dwFlags & (ISF_SSLONSAMEPORT | ISF_QUERYDSNSUPPORT | ISF_QUERYAUTHSUPPORT) as DWORD != 0)
        as c_int as BOOL;

    if (*This).fESMTP != 0 {
        pszHello = b"EHLO \0".as_ptr() as *const c_char;
    } else {
        pszHello = b"HELO \0".as_ptr() as *const c_char;
    }

    pszCommand = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (strlen(pszHello) as SIZE_T)
            .wrapping_add(strlen(szHostName.as_ptr() as *const c_char) as SIZE_T)
            .wrapping_add(2 as SIZE_T),
    ) as *mut c_char;
    strcpy(pszCommand, pszHello);
    strcat(pszCommand, szHostName.as_ptr() as *const c_char);
    *pszCommand.offset((strlen(pszCommand) + 1) as isize) = b'\0' as c_char;
    *pszCommand.offset(strlen(pszCommand) as isize) = b'\n' as c_char;

    InternetTransport_DoCommand(
        &mut (*This).InetTransport as *mut InternetTransport,
        pszCommand as LPCSTR,
        Some(SMTPTransport_CallbackRecvHelloResp),
    );

    HeapFree(GetProcessHeap(), 0 as DWORD, pszCommand as LPVOID);
}

unsafe extern "C" fn SMTPTransport_CallbackDisconnect(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    if !pBuffer.is_null() {
        hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response);
        if hr < 0 {
            /* FIXME: handle error */
            return;
        }

        if response.rIxpResult.hrServerError < 0 {
            ERR!("server error: %s\n", debugstr_a(pBuffer));
            /* FIXME: handle error */
            return;
        }
    }
    InternetTransport_DropConnection(core::ptr::addr_of_mut!((*This).InetTransport));
}

unsafe extern "C" fn SMTPTransport_CallbackMessageProcessResponse(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    if response.rIxpResult.hrServerError < 0 {
        ERR!("server error: %s\n", debugstr_a(pBuffer));
        /* FIXME: handle error */
        return;
    }

    response.command = SMTP_SEND_MESSAGE;
    response.rIxpResult.hrResult = S_OK;
    ISMTPCallback_OnResponse((*This).InetTransport.pCallback as *mut ISMTPCallback, &mut response);
}

unsafe extern "C" fn SMTPTransport_CallbackMessageReadResponse(
    iface: *mut IInternetTransport,
    pBuffer: *mut ::core::ffi::c_char,
    cbBuffer: ::core::ffi::c_int,
) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(SMTPTransport_CallbackMessageProcessResponse),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackMessageSendDOT(
    iface: *mut IInternetTransport,
    pBuffer: *mut i8,
    cbBuffer: i32,
) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;

    IStream_Release((*This).pending_message.pstmMsg as *mut IStream);
    InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        b"\n.\n\0".as_ptr() as LPCSTR,
        Some(SMTPTransport_CallbackMessageReadResponse),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackMessageSendDataStream(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut pszBuffer: *mut i8;
    let mut cbSize: ULONG;

    hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    if response.rIxpResult.hrServerError < 0 {
        ERR!("server error: %s\n", debugstr_a(pBuffer));
        /* FIXME: handle error */
        return;
    }

    pszBuffer = HeapAlloc(GetProcessHeap(), 0, (*This).pending_message.cbSize as SIZE_T) as *mut i8;
    hr = IStream_Read((*This).pending_message.pstmMsg as *mut IStream, pszBuffer as *mut core::ffi::c_void, (*This).pending_message.cbSize, core::ptr::null_mut());
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }
    cbSize = (*This).pending_message.cbSize;

    /* FIXME: map "\n.\n" to "\n..\n", reallocate memory, update cbSize */

    /* FIXME: properly stream the message rather than writing it all at once */

    hr = InternetTransport_Write(core::ptr::addr_of_mut!((*This).InetTransport), pszBuffer, cbSize as i32, Some(SMTPTransport_CallbackMessageSendDOT));

    HeapFree(GetProcessHeap(), 0, pszBuffer as *mut core::ffi::c_void);
}

unsafe extern "C" fn SMTPTransport_CallbackMessageReadDataResponse(iface: *mut IInternetTransport, pBuffer: *mut core::ffi::c_char, cbBuffer: core::ffi::c_int) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(SMTPTransport_CallbackMessageSendDataStream),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackMessageReadToResponse(
    mut iface: *mut IInternetTransport,
    mut pBuffer: *mut ::core::ffi::c_char,
    mut cbBuffer: ::core::ffi::c_int,
) {
    let mut This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        &raw mut (*This).InetTransport,
        Some(
            SMTPTransport_CallbackMessageSendTo
                as unsafe extern "C" fn(
                    *mut IInternetTransport,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
}

unsafe extern "C" fn SMTPTransport_CallbackMessageSendTo(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut response: SMTPRESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = SMTPTransport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    if response.rIxpResult.hrServerError < 0 {
        ERR!("server error: %s\n", debugstr_a(pBuffer));
        /* FIXME: handle error */
        return;
    }

    while (*This).ulCurrentAddressIndex < (*This).pending_message.rAddressList.cAddress {
        if ((*(*This).pending_message.rAddressList.prgAddress.offset((*This).ulCurrentAddressIndex as isize)).addrtype & ADDR_TOFROM_MASK) == ADDR_TO {
            static szCommandFormat: [u8; 15] = *b"RCPT TO: <%s>\n\0";
            let mut szCommand: *mut i8;
            let len: i32 = (core::mem::size_of_val(&szCommandFormat) as i32) - 2 /* "%s" */
                + (strlen((*(*This).pending_message.rAddressList.prgAddress.offset((*This).ulCurrentAddressIndex as isize)).szEmail.as_mut_ptr())) as i32;

            szCommand = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
            if szCommand.is_null() {
                return;
            }

            sprintf(szCommand, szCommandFormat.as_ptr() as *const i8,
                (*(*This).pending_message.rAddressList.prgAddress.offset((*This).ulCurrentAddressIndex as isize)).szEmail.as_mut_ptr());

            (*This).ulCurrentAddressIndex += 1;
            hr = InternetTransport_DoCommand(&mut (*This).InetTransport, szCommand,
                Some(SMTPTransport_CallbackMessageReadToResponse));

            HeapFree(GetProcessHeap(), 0, szCommand as *mut core::ffi::c_void);
            return;
        }
        (*This).ulCurrentAddressIndex += 1;
    }

    hr = InternetTransport_DoCommand(&mut (*This).InetTransport, b"DATA\n\0".as_ptr() as *const i8,
        Some(SMTPTransport_CallbackMessageReadDataResponse));
}

unsafe extern "C" fn SMTPTransport_CallbackMessageReadFromResponse(
    mut iface: *mut IInternetTransport,
    mut pBuffer: *mut ::core::ffi::c_char,
    mut cbBuffer: ::core::ffi::c_int,
) {
    let mut This: *mut SMTPTransport = iface as *mut SMTPTransport;
    InternetTransport_ReadLine(
        &raw mut (*This).InetTransport,
        Some(
            SMTPTransport_CallbackMessageSendTo
                as unsafe extern "C" fn(
                    *mut IInternetTransport,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
}

unsafe extern "system" fn SMTPTransport_QueryInterface(iface: *mut ISMTPTransport2, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    TRACE!("(%s, %p)\n", debugstr_guid(riid), ppv);
    if (IsEqualIID!(riid, &raw const IID_IUnknown) != 0)
        || (IsEqualIID!(riid, &raw const IID_IInternetTransport) != 0)
        || (IsEqualIID!(riid, &raw const IID_ISMTPTransport) != 0)
        || (IsEqualIID!(riid, &raw const IID_ISMTPTransport2) != 0)
    {
        *ppv = iface as *mut core::ffi::c_void;
        ISMTPTransport2_AddRef(iface);
        return S_OK;
    }
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn SMTPTransport_AddRef(iface: *mut ISMTPTransport2) -> ULONG {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    return InterlockedIncrement(&raw mut (*This).refs as *mut LONG) as ULONG;
}

unsafe extern "system" fn SMTPTransport_Release(iface: *mut ISMTPTransport2) -> ULONG {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let refs: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refs) as *mut LONG) as ULONG;
    if refs == 0 {
        if (*This).InetTransport.Status != IXP_DISCONNECTED {
            InternetTransport_DropConnection(core::ptr::addr_of_mut!((*This).InetTransport));
        }

        if !(*This).InetTransport.pCallback.is_null() {
            ITransportCallback_Release((*This).InetTransport.pCallback);
        }
        HeapFree(GetProcessHeap(), 0, (*This).addrlist as LPVOID);
        HeapFree(GetProcessHeap(), 0, This as LPVOID);
    }
    return refs;
}

unsafe extern "system" fn SMTPTransport_GetServerInfo(
    iface: *mut ISMTPTransport2,
    pInetServer: LPINETSERVER,
) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    return InternetTransport_GetServerInfo(&raw mut (*This).InetTransport, pInetServer);
}
unsafe extern "system" fn SMTPTransport_GetIXPType(iface: *mut ISMTPTransport2) -> IXPTYPE {
    TRACE!("()\n");
    IXP_SMTP
}
unsafe extern "system" fn SMTPTransport_IsState(
    iface: *mut ISMTPTransport2,
    isstate: IXPISSTATE,
) -> HRESULT {
    FIXME!("(%d): stub\n", isstate);
    E_NOTIMPL
}

unsafe extern "system" fn SMTPTransport_InetServerFromAccount(
    iface: *mut ISMTPTransport2,
    pAccount: *mut IImnAccount,
    pInetServer: LPINETSERVER,
) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    return InternetTransport_InetServerFromAccount(&raw mut (*This).InetTransport, pAccount, pInetServer);
}

unsafe extern "system" fn SMTPTransport_Connect(
    iface: *mut ISMTPTransport2,
    pInetServer: LPINETSERVER,
    fAuthenticate: boolean,
    fCommandLogging: boolean,
) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut hr: HRESULT;

    hr = InternetTransport_Connect(
        &raw mut (*This).InetTransport,
        pInetServer,
        fAuthenticate,
        fCommandLogging,
    );
    if hr < 0 {
        return hr;
    }

    /* this starts the state machine, which continues in SMTPTransport_CallbackSendHELO */
    return InternetTransport_ReadLine(
        &raw mut (*This).InetTransport,
        Some(SMTPTransport_CallbackSendHello),
    );
}

unsafe extern "system" fn SMTPTransport_HandsOffCallback(iface: *mut ISMTPTransport2) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    return InternetTransport_HandsOffCallback(core::ptr::addr_of_mut!((*This).InetTransport));
}
unsafe extern "system" fn SMTPTransport_Disconnect(iface: *mut ISMTPTransport2) -> HRESULT {
    TRACE!("()\n");
    ISMTPTransport2_CommandQUIT(iface)
}

unsafe extern "system" fn SMTPTransport_DropConnection(iface: *mut ISMTPTransport2) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;

    return InternetTransport_DropConnection(core::ptr::addr_of_mut!((*This).InetTransport));
}

unsafe extern "system" fn SMTPTransport_GetStatus(iface: *mut ISMTPTransport2, pCurrentStatus: *mut IXPSTATUS) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    return InternetTransport_GetStatus(core::ptr::addr_of_mut!((*This).InetTransport), pCurrentStatus);
}

unsafe extern "system" fn SMTPTransport_InitNew(iface: *mut ISMTPTransport2, pszLogFilePath: LPSTR, pCallback: *mut ISMTPCallback) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;

    if pCallback.is_null() {
        return E_INVALIDARG;
    }

    if !pszLogFilePath.is_null() {
        FIXME!("not using log file of %s, use Wine debug logging instead\n",
            debugstr_a(pszLogFilePath));
    }

    ISMTPCallback_AddRef(pCallback);
    (*This).InetTransport.pCallback = pCallback as *mut ITransportCallback;
    (*This).InetTransport.fInitialised = (TRUE as u8);

    return S_OK;
}
unsafe extern "system" fn SMTPTransport_SendMessage(iface: *mut ISMTPTransport2, pMessage: LPSMTPMESSAGE) -> HRESULT {
    static szCommandFormat: [u8; 17] = *b"MAIL FROM: <%s>\n\0";
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut i: ULONG;
    let mut size: ULONG;
    let mut pszFromAddress: LPSTR = core::ptr::null_mut();
    let mut szCommand: *mut i8;
    let mut len: i32;
    let mut hr: HRESULT;

    (*This).pending_message = *pMessage;
    IStream_AddRef((*pMessage).pstmMsg);

    size = (*pMessage).rAddressList.cAddress * core::mem::size_of::<INETADDR>() as ULONG;
    (*This).addrlist = HeapAlloc(GetProcessHeap(), 0, (size) as SIZE_T) as *mut INETADDR;
    if (*This).addrlist.is_null() {
        return E_OUTOFMEMORY;
    }

    memcpy((*This).addrlist as *mut core::ffi::c_void, (*pMessage).rAddressList.prgAddress as *const core::ffi::c_void, size as usize);
    (*This).pending_message.rAddressList.prgAddress = (*This).addrlist;
    (*This).ulCurrentAddressIndex = 0;

    i = 0;
    while i < (*pMessage).rAddressList.cAddress {
        if ((*(*pMessage).rAddressList.prgAddress.add(i as usize)).addrtype as u32 & ADDR_TOFROM_MASK) == ADDR_FROM {
            pszFromAddress = (*(*pMessage).rAddressList.prgAddress.add(i as usize)).szEmail.as_mut_ptr();
        } else if ((*(*pMessage).rAddressList.prgAddress.add(i as usize)).addrtype as u32 & ADDR_TOFROM_MASK) == ADDR_TO {
        }
        i += 1;
    }

    if pszFromAddress.is_null() {
        let mut response: SMTPRESPONSE = core::mem::zeroed();
        memset(&mut response as *mut SMTPRESPONSE as *mut core::ffi::c_void, 0, core::mem::size_of::<SMTPRESPONSE>());
        response.command = SMTP_SEND_MESSAGE;
        response.fDone = (TRUE as i32);
        response.pTransport = &mut (*This).InetTransport.u.vtblSMTP2 as *mut _ as *mut ISMTPTransport;
        response.rIxpResult.hrResult = IXP_E_SMTP_NO_SENDER;
        ISMTPCallback_OnResponse((*This).InetTransport.pCallback as *mut ISMTPCallback, &mut response);
        return S_OK;
    }

    len = (core::mem::size_of_val(&szCommandFormat) - 2 + strlen(pszFromAddress as *const i8)) as i32;

    szCommand = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if szCommand.is_null() {
        return E_OUTOFMEMORY;
    }

    sprintf(szCommand, szCommandFormat.as_ptr() as *const i8, pszFromAddress);

    hr = InternetTransport_DoCommand(&mut (*This).InetTransport, szCommand, Some(SMTPTransport_CallbackMessageReadFromResponse));

    hr
}

unsafe extern "system" fn SMTPTransport_CommandMAIL(iface: *mut ISMTPTransport2, pszEmailFrom: LPSTR) -> HRESULT {
    static szCommandFormat: [u8; 17] = *b"MAIL FROM: <%s>\n\0";
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut szCommand: *mut i8;
    let mut len: i32;
    let mut hr: HRESULT;

    if pszEmailFrom.is_null() {
        return E_INVALIDARG;
    }

    len = (core::mem::size_of_val(&szCommandFormat) as i32) - 2 + strlen(pszEmailFrom as *const i8) as i32;
    szCommand = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if szCommand.is_null() {
        return E_OUTOFMEMORY;
    }

    sprintf(szCommand, szCommandFormat.as_ptr() as *const i8, pszEmailFrom);

    hr = InternetTransport_DoCommand(
        core::ptr::addr_of_mut!((*This).InetTransport),
        szCommand as LPCSTR,
        Some(SMTPTransport_CallbackReadMAILResponse),
    );

    HeapFree(GetProcessHeap(), 0, szCommand as LPVOID);
    return hr;
}
unsafe extern "system" fn SMTPTransport_CommandRCPT(iface: *mut ISMTPTransport2, pszEmailTo: LPSTR) -> HRESULT {
    static szCommandFormat: [u8; 15] = *b"RCPT TO: <%s>\n\0";
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut szCommand: *mut i8;
    let mut len: i32;
    let mut hr: HRESULT;

    if pszEmailTo.is_null() {
        return E_INVALIDARG;
    }

    len = (core::mem::size_of_val(&szCommandFormat) as i32) - 2 + strlen(pszEmailTo as *const i8) as i32;
    szCommand = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if szCommand.is_null() {
        return E_OUTOFMEMORY;
    }

    sprintf(szCommand, szCommandFormat.as_ptr() as *const i8, pszEmailTo);

    hr = InternetTransport_DoCommand(core::ptr::addr_of_mut!((*This).InetTransport), szCommand as LPSTR,
        Some(SMTPTransport_CallbackReadRCPTResponse as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32)));

    HeapFree(GetProcessHeap(), 0, szCommand as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn SMTPTransport_CommandEHLO(iface: *mut ISMTPTransport2) -> HRESULT {
    static szCommandFormat: [u8; 9] = *b"EHLO %s\n\0";
    static szHostname: [u8; 10] = *b"localhost\0";
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut szCommand: *mut i8;
    let len: i32 = (core::mem::size_of_val(&szCommandFormat) - 2 + core::mem::size_of_val(&szHostname)) as i32;
    let mut hr: HRESULT;

    szCommand = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if szCommand.is_null() {
        return E_OUTOFMEMORY;
    }

    sprintf(szCommand, szCommandFormat.as_ptr() as *const i8, szHostname.as_ptr() as *const i8);

    hr = InternetTransport_DoCommand(
        core::ptr::addr_of_mut!((*This).InetTransport),
        szCommand as LPCSTR,
        Some(SMTPTransport_CallbackReadResponseDoNothing),
    );

    HeapFree(GetProcessHeap(), 0, szCommand as LPVOID);
    return hr;
}

unsafe extern "system" fn SMTPTransport_CommandHELO(iface: *mut ISMTPTransport2) -> HRESULT {
    static szCommandFormat: [u8; 9] = *b"HELO %s\n\0";
    static szHostname: [u8; 10] = *b"localhost\0";
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut szCommand: *mut i8 = core::ptr::null_mut();
    let len: i32 = (core::mem::size_of_val(&szCommandFormat) - 2 + core::mem::size_of_val(&szHostname)) as i32;
    let mut hr: HRESULT;

    szCommand = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if szCommand.is_null() {
        return E_OUTOFMEMORY;
    }

    sprintf(szCommand, szCommandFormat.as_ptr() as *const i8, szHostname.as_ptr() as *const i8);

    hr = InternetTransport_DoCommand(
        core::ptr::addr_of_mut!((*This).InetTransport),
        szCommand as *const i8,
        Some(SMTPTransport_CallbackReadResponseDoNothing),
    );

    HeapFree(GetProcessHeap(), 0, szCommand as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn SMTPTransport_CommandAUTH(iface: *mut ISMTPTransport2, pszAuthType: LPSTR) -> HRESULT {
    static szCommandFormat: [u8; 9] = *b"AUTH %s\n\0";
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;
    let mut szCommand: *mut i8;
    let mut len: i32;
    let mut hr: HRESULT;

    if pszAuthType.is_null() {
        return E_INVALIDARG;
    }

    len = (core::mem::size_of_val(&szCommandFormat) as i32) - 2 + strlen(pszAuthType) as i32;
    szCommand = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if szCommand.is_null() {
        return E_OUTOFMEMORY;
    }

    sprintf(szCommand, szCommandFormat.as_ptr() as *const i8, pszAuthType);

    hr = InternetTransport_DoCommand(&mut (*This).InetTransport, szCommand as LPSTR,
        Some(SMTPTransport_CallbackReadResponseDoNothing));

    HeapFree(GetProcessHeap(), 0, szCommand as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn SMTPTransport_CommandQUIT(iface: *mut ISMTPTransport2) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;

    InternetTransport_ChangeStatus(&raw mut (*This).InetTransport, IXP_DISCONNECTING);
    return InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        b"QUIT\n\0".as_ptr() as LPCSTR,
        Some(SMTPTransport_CallbackDisconnect),
    );
}

unsafe extern "system" fn SMTPTransport_CommandRSET(iface: *mut ISMTPTransport2) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;

    return InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        b"RSET\n\0" as *const u8 as LPCSTR,
        Some(
            SMTPTransport_CallbackReadResponseDoNothing
                as unsafe extern "C" fn(
                    *mut IInternetTransport,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
}

unsafe extern "system" fn SMTPTransport_CommandDATA(iface: *mut ISMTPTransport2) -> HRESULT {
    let This: *mut SMTPTransport = iface as *mut SMTPTransport;

    return InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        b"DATA\n\0".as_ptr() as LPCSTR,
        Some(SMTPTransport_CallbackReadDATAResponse
            as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32) -> ()),
    );
}
unsafe extern "system" fn SMTPTransport_CommandDOT(iface: *mut ISMTPTransport2) -> HRESULT {
    FIXME!("()\n");
    E_NOTIMPL
}
unsafe extern "system" fn SMTPTransport_SendDataStream(
    iface: *mut ISMTPTransport2,
    pStream: *mut IStream,
    cbSize: ULONG,
) -> HRESULT {
    FIXME!("(%p, %ld)\n", pStream, cbSize);
    E_NOTIMPL
}
unsafe extern "system" fn SMTPTransport_SetWindow(iface: *mut ISMTPTransport2) -> HRESULT {
    FIXME!("()\n");
    E_NOTIMPL
}
unsafe extern "system" fn SMTPTransport_ResetWindow(iface: *mut ISMTPTransport2) -> HRESULT {
    FIXME!("()\n");
    E_NOTIMPL
}
unsafe extern "system" fn SMTPTransport_SendMessage2(
    iface: *mut ISMTPTransport2,
    pMessage: LPSMTPMESSAGE2,
) -> HRESULT {
    FIXME!("(%p)\n", pMessage);
    E_NOTIMPL
}
unsafe extern "system" fn SMTPTransport_CommandRCPT2(
    iface: *mut ISMTPTransport2,
    pszEmailTo: LPSTR,
    atDSN: INETADDRTYPE,
) -> HRESULT {
    FIXME!("(%s, %u)\n", pszEmailTo, atDSN);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CreateSMTPTransport(ppTransport: *mut *mut ISMTPTransport) -> HRESULT {
    let mut hr: HRESULT;
    let This: *mut SMTPTransport = HeapAlloc(GetProcessHeap(), 0, (core::mem::size_of::<SMTPTransport>()) as SIZE_T) as *mut SMTPTransport;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).InetTransport.u.vtblSMTP2 = &SMTPTransport2Vtbl;
    (*This).refs = 0;
    (*This).fESMTP = (FALSE as i32);
    hr = InternetTransport_Init(&mut (*This).InetTransport);
    if hr < 0 {
        HeapFree(GetProcessHeap(), 0, This as LPVOID);
        return hr;
    }

    *ppTransport = &mut (*This).InetTransport.u.vtblSMTP2 as *mut _ as *mut ISMTPTransport;
    ISMTPTransport_AddRef(*ppTransport);

    return S_OK;
}

unsafe extern "system" fn SMTPTransportCF_QueryInterface(iface: LPCLASSFACTORY, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != 0 {
        *ppv = iface as LPVOID;
        IClassFactory_AddRef(iface);
        return S_OK;
    }
    E_NOINTERFACE
}
unsafe extern "system" fn SMTPTransportCF_AddRef(iface: LPCLASSFACTORY) -> ULONG {
    2
}
unsafe extern "system" fn SMTPTransportCF_Release(iface: LPCLASSFACTORY) -> ULONG {
    1
}
unsafe extern "system" fn SMTPTransportCF_CreateInstance(
    iface: LPCLASSFACTORY,
    pUnk: LPUNKNOWN,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut pSmtpTransport: *mut ISMTPTransport = core::ptr::null_mut();

    WINE_TRACE!("(%p, %s, %p)\n", pUnk, debugstr_guid(riid as *const _GUID), ppv);

    *ppv = core::ptr::null_mut();

    if !pUnk.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    hr = CreateSMTPTransport(core::ptr::addr_of_mut!(pSmtpTransport));
    if hr < 0 {
        return hr;
    }

    hr = ISMTPTransport_QueryInterface(pSmtpTransport, riid, ppv);
    ISMTPTransport_Release(pSmtpTransport);

    return hr;
}
unsafe extern "system" fn SMTPTransportCF_LockServer(
    iface: LPCLASSFACTORY,
    fLock: BOOL,
) -> HRESULT {
    FIXME!("(%d)\n", fLock);
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn SMTPTransportCF_Create(riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    return IClassFactory_QueryInterface(
        &raw mut SMTPTransportCF as *mut IClassFactory,
        riid,
        ppv as *mut *mut ::core::ffi::c_void,
    );
}

// COM vtable tables — generated from smtptransport.c by vtbl_gen.py
/// smtptransport.c:923 `static const ISMTPTransport2Vtbl SMTPTransport2Vtbl`  (slot order: rust:types_amd64.rs)
pub static SMTPTransport2Vtbl: ISMTPTransport2Vtbl = ISMTPTransport2Vtbl {
    QueryInterface: Some(SMTPTransport_QueryInterface),
    AddRef: Some(SMTPTransport_AddRef),
    Release: Some(SMTPTransport_Release),
    GetServerInfo: Some(SMTPTransport_GetServerInfo),
    GetIXPType: Some(SMTPTransport_GetIXPType),
    IsState: Some(SMTPTransport_IsState),
    InetServerFromAccount: Some(SMTPTransport_InetServerFromAccount),
    Connect: Some(SMTPTransport_Connect),
    HandsOffCallback: Some(SMTPTransport_HandsOffCallback),
    Disconnect: Some(SMTPTransport_Disconnect),
    DropConnection: Some(SMTPTransport_DropConnection),
    GetStatus: Some(SMTPTransport_GetStatus),
    InitNew: Some(SMTPTransport_InitNew),
    SendMessage: Some(SMTPTransport_SendMessage),
    CommandMAIL: Some(SMTPTransport_CommandMAIL),
    CommandRCPT: Some(SMTPTransport_CommandRCPT),
    CommandEHLO: Some(SMTPTransport_CommandEHLO),
    CommandHELO: Some(SMTPTransport_CommandHELO),
    CommandAUTH: Some(SMTPTransport_CommandAUTH),
    CommandQUIT: Some(SMTPTransport_CommandQUIT),
    CommandRSET: Some(SMTPTransport_CommandRSET),
    CommandDATA: Some(SMTPTransport_CommandDATA),
    CommandDOT: Some(SMTPTransport_CommandDOT),
    SendDataStream: Some(SMTPTransport_SendDataStream),
    SetWindow: Some(SMTPTransport_SetWindow),
    ResetWindow: Some(SMTPTransport_ResetWindow),
    SendMessage2: Some(SMTPTransport_SendMessage2),
    CommandRCPT2: Some(SMTPTransport_CommandRCPT2),
};

/// smtptransport.c:1031 `static const IClassFactoryVtbl SMTPTransportCFVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static SMTPTransportCFVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(SMTPTransportCF_QueryInterface),
    AddRef: Some(SMTPTransportCF_AddRef),
    Release: Some(SMTPTransportCF_Release),
    CreateInstance: Some(SMTPTransportCF_CreateInstance),
    LockServer: Some(SMTPTransportCF_LockServer),
};
