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
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut POP3TransportCF: *const IClassFactoryVtbl = unsafe { &raw const POP3TransportCFVtbl };

pub const COBJMACROS: () = ();

pub const STATE_NONE: i32 = 0;
pub const STATE_OK: i32 = 1;
pub const STATE_MULTILINE: i32 = 2;
pub const STATE_DONE: i32 = 3;

pub type parse_state = i32;

#[repr(C)]
pub struct POP3Transport {
    pub InetTransport: InternetTransport,
    pub refs: ULONG,
    pub command: POP3COMMAND,
    pub type_: POP3CMDTYPE,
    pub response: *mut i8,
    pub ptr: *mut i8,
    pub state: parse_state,
    pub valid_info: BOOL,
    pub msgid: DWORD,
    pub preview_lines: DWORD,
}
pub type PPOP3Transport = *mut POP3Transport;

unsafe extern "C" fn parse_response(This: *mut POP3Transport) -> HRESULT {
    match (*This).state {
        STATE_NONE => {
            if strlen((*This).response) < 3 {
                WARN!("parse error\n");
                (*This).state = STATE_DONE;
                return S_FALSE;
            }
            if !(memcmp((*This).response as *const core::ffi::c_void, b"+OK\0".as_ptr() as *const core::ffi::c_void, 3) == 0) {
                (*This).ptr = (*This).response.offset(3 as isize);
                (*This).state = STATE_OK;
                return S_OK;
            }
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
        _ => return S_OK,
    }
}

unsafe extern "C" fn parse_uidl_response(This: *mut POP3Transport, uidl: *mut POP3UIDL) -> HRESULT {
    let mut p: *mut ::core::ffi::c_char = core::ptr::null_mut::<::core::ffi::c_char>();
    (*uidl).dwPopId = 0;
    (*uidl).pszUidl = core::ptr::null_mut::<CHAR>();
    match ((*This).state as u32) as i32 {
        STATE_OK => {
            if (*This).type_ == POP3CMD_GET_POPID {
                p = strchr((*This).ptr, ' ' as i32);
                if !p.is_null() {
                    while *p as i32 == ' ' as i32 {
                        p = p.offset(1);
                    }
                    sscanf(
                        p,
                        b"%lu\0".as_ptr() as *const ::core::ffi::c_char,
                        &raw mut (*uidl).dwPopId,
                    );
                    p = strchr(p, ' ' as i32);
                    if !p.is_null() {
                        while *p as i32 == ' ' as i32 {
                            p = p.offset(1);
                        }
                        (*uidl).pszUidl = p as LPSTR;
                        (*This).valid_info = (TRUE as i32);
                    }
                }
                (*This).state = STATE_DONE;
                return S_OK;
            }
            (*This).state = STATE_MULTILINE;
            return S_OK;
        }
        STATE_MULTILINE => {
            if *(*This).response.offset(0) as i32 == '.' as i32
                && *(*This).response.offset(1) == 0
            {
                (*This).valid_info = (FALSE as i32);
                (*This).state = STATE_DONE;
                return S_OK;
            }
            sscanf(
                (*This).response,
                b"%lu\0".as_ptr() as *const ::core::ffi::c_char,
                &raw mut (*uidl).dwPopId,
            );
            p = strchr((*This).response, ' ' as i32);
            if !p.is_null() {
                while *p as i32 == ' ' as i32 {
                    p = p.offset(1);
                }
                (*uidl).pszUidl = p as LPSTR;
                (*This).valid_info = (TRUE as i32);
                return S_OK;
            }
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
        _ => {
            WARN!("parse error\n");
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
    }
}

unsafe extern "C" fn parse_stat_response(This: *mut POP3Transport, stat: *mut POP3STAT) -> HRESULT {
    let mut p: *mut ::core::ffi::c_char = core::ptr::null_mut();
    (*stat).cMessages = 0;
    (*stat).cbMessages = 0;
    match ((*This).state as ::core::ffi::c_uint) as i32 {
        STATE_OK => {
            p = strchr((*This).ptr, ' ' as i32);
            if !p.is_null() {
                while *p as ::core::ffi::c_int == ' ' as i32 {
                    p = p.offset(1);
                }
                sscanf(
                    p,
                    b"%lu %lu\0".as_ptr() as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!((*stat).cMessages),
                    core::ptr::addr_of_mut!((*stat).cbMessages),
                );
                (*This).valid_info = (TRUE as i32);
                (*This).state = STATE_DONE;
                return S_OK;
            }
            // fall through to default
            WARN!("parse error\n");
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
        _ => {
            WARN!("parse error\n");
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
    }
}

unsafe extern "C" fn parse_list_response(This: *mut POP3Transport, list: *mut POP3LIST) -> HRESULT {
    let mut p: *mut c_char;

    (*list).dwPopId = 0;
    (*list).cbSize = 0;
    match (*This).state {
        STATE_OK => {
            if (*This).type_ == POP3CMD_GET_POPID {
                p = strchr((*This).ptr, ' ' as c_int);
                if !p.is_null() {
                    while *p == b' ' as c_char {
                        p = p.add(1);
                    }
                    sscanf(
                        p,
                        b"%lu %lu\0".as_ptr() as *const c_char,
                        &mut (*list).dwPopId as *mut DWORD,
                        &mut (*list).cbSize as *mut DWORD,
                    );
                    (*This).valid_info = (TRUE as i32);
                }
                (*This).state = STATE_DONE;
                return S_OK;
            }
            (*This).state = STATE_MULTILINE;
            return S_OK;
        }

        STATE_MULTILINE => {
            if *(*This).response.add(0) == b'.' as c_char
                && *(*This).response.add(1) == 0
            {
                (*This).valid_info = (FALSE as i32);
                (*This).state = STATE_DONE;
                return S_OK;
            }
            sscanf(
                (*This).response,
                b"%lu\0".as_ptr() as *const c_char,
                &mut (*list).dwPopId as *mut DWORD,
            );
            p = strchr((*This).response, ' ' as c_int);
            if !p.is_null() {
                while *p == b' ' as c_char {
                    p = p.add(1);
                }
                sscanf(
                    p,
                    b"%lu\0".as_ptr() as *const c_char,
                    &mut (*list).cbSize as *mut DWORD,
                );
                (*This).valid_info = (TRUE as i32);
                return S_OK;
            }
            // fall through to default
            WARN!("parse error\n");
            (*This).state = STATE_DONE;
            return S_FALSE;
        }

        _ => {
            WARN!("parse error\n");
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
    }
}

unsafe extern "C" fn parse_dele_response(This: *mut POP3Transport, dwPopId: *mut DWORD) -> HRESULT {
    match ((*This).state as u32) as i32 {
        STATE_OK => {
            *dwPopId = 0; /* FIXME */
            (*This).state = STATE_DONE;
            return S_OK;
        }
        _ => {
            WARN!("parse error\n");
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
    }
}

unsafe extern "C" fn parse_retr_response(This: *mut POP3Transport, retr: *mut POP3RETR) -> HRESULT {
    match (*This).state {
        STATE_OK => {
            (*retr).fHeader = (FALSE as i32);
            (*retr).fBody = (FALSE as i32);
            (*retr).dwPopId = (*This).msgid;
            (*retr).cbSoFar = 0;
            (*retr).pszLines = (*This).response;
            (*retr).cbLines = 0;

            (*This).state = STATE_MULTILINE;
            (*This).valid_info = (FALSE as i32);
            return S_OK;
        }

        STATE_MULTILINE => {
            let mut len: i32;

            if *(*This).response.offset(0 as isize) == b'.' as i8
                && *(*This).response.offset(1 as isize) == 0
            {
                (*retr).cbLines = (*retr).cbSoFar;
                (*This).state = STATE_DONE;
                return S_OK;
            }
            (*retr).fHeader = (TRUE as i32);
            if *(*This).response.offset(0 as isize) == 0 {
                (*retr).fBody = (TRUE as i32);
            }

            len = strlen((*This).response) as i32;
            (*retr).cbSoFar += len as DWORD;
            (*retr).pszLines = (*This).response;
            (*retr).cbLines = len as ULONG;

            (*This).valid_info = (TRUE as i32);
            return S_OK;
        }

        _ => {
            WARN!("parse error\n");
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
    }
}

unsafe extern "C" fn parse_top_response(This: *mut POP3Transport, top: *mut POP3TOP) -> HRESULT {
    match (*This).state {
        STATE_OK => {
            (*top).fHeader = (FALSE as i32);
            (*top).fBody = (FALSE as i32);
            (*top).dwPopId = (*This).msgid;
            (*top).cPreviewLines = (*This).preview_lines;
            (*top).cbSoFar = 0;
            (*top).pszLines = (*This).response;
            (*top).cbLines = 0;

            (*This).state = STATE_MULTILINE;
            (*This).valid_info = (FALSE as i32);
            return S_OK;
        }

        STATE_MULTILINE => {
            let mut len: i32;

            if *(*This).response.offset(0) == b'.' as _
                && *(*This).response.offset(1) == 0
            {
                (*top).cbLines = (*top).cbSoFar;
                (*This).state = STATE_DONE;
                return S_OK;
            }
            (*top).fHeader = (TRUE as i32);
            if *(*This).response.offset(0) == 0 {
                (*top).fBody = (TRUE as i32);
            }

            len = strlen((*This).response) as i32;
            (*top).cbSoFar += len as DWORD;
            (*top).pszLines = (*This).response;
            (*top).cbLines = len as ULONG;

            (*This).valid_info = (TRUE as i32);
            return S_OK;
        }

        _ => {
            WARN!("parse error\n");
            (*This).state = STATE_DONE;
            return S_FALSE;
        }
    }
}

unsafe extern "C" fn init_parser(This: *mut POP3Transport, command: POP3COMMAND) {
    (*This).state = STATE_NONE;
    (*This).command = command;
}

unsafe extern "C" fn POP3Transport_ParseResponse(
    This: *mut POP3Transport,
    pszResponse: *mut ::core::ffi::c_char,
    pResponse: *mut POP3RESPONSE,
) -> HRESULT {
    TRACE!("response: %s\n", debugstr_a(pszResponse));
    let mut hr: HRESULT;

    (*This).response = pszResponse;
    (*This).valid_info = (FALSE as i32);

    hr = parse_response(This);
    if hr >= 0 {
        match (*This).command {
            POP3_UIDL => {
                hr = parse_uidl_response(This, &raw mut (*pResponse).__bindgen_anon_1.rUidlInfo);
            }
            POP3_STAT => {
                hr = parse_stat_response(This, &raw mut (*pResponse).__bindgen_anon_1.rStatInfo);
            }
            POP3_LIST => {
                hr = parse_list_response(This, &raw mut (*pResponse).__bindgen_anon_1.rListInfo);
            }
            POP3_DELE => {
                hr = parse_dele_response(This, &raw mut (*pResponse).__bindgen_anon_1.dwPopId);
            }
            POP3_RETR => {
                hr = parse_retr_response(This, &raw mut (*pResponse).__bindgen_anon_1.rRetrInfo);
            }
            POP3_TOP => {
                hr = parse_top_response(This, &raw mut (*pResponse).__bindgen_anon_1.rTopInfo);
            }
            _ => {
                (*This).state = STATE_DONE;
            }
        }
    }
    (*pResponse).command = (*This).command;
    (*pResponse).fDone = ((*This).state == STATE_DONE) as BOOL;
    (*pResponse).fValidInfo = (*This).valid_info;
    (*pResponse).rIxpResult.hrResult = hr;
    (*pResponse).rIxpResult.pszResponse = pszResponse as LPSTR;
    (*pResponse).rIxpResult.uiServerError = 0;
    (*pResponse).rIxpResult.hrServerError = (*pResponse).rIxpResult.hrResult;
    (*pResponse).rIxpResult.dwSocketError = (WSAGetLastError()) as u32;
    (*pResponse).rIxpResult.pszProblem = ::core::ptr::null_mut();
    (*pResponse).pTransport = &raw mut (*This).InetTransport.u.vtblPOP3 as *mut IPOP3Transport;

    if !(*This).InetTransport.pCallback.is_null() && (*This).InetTransport.fCommandLogging != 0 {
        ITransportCallback_OnCommand(
            (*This).InetTransport.pCallback,
            CMD_RESP,
            (*pResponse).rIxpResult.pszResponse,
            (*pResponse).rIxpResult.hrServerError,
            &raw mut (*This).InetTransport.u.vtbl as *mut IInternetTransport,
        );
    }
    S_OK
}

unsafe extern "C" fn POP3Transport_CallbackProcessDELEResp(iface: *mut IInternetTransport, pBuffer: *mut ::core::ffi::c_char, cbBuffer: ::core::ffi::c_int) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &raw mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &raw mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvDELEResp(
    mut iface: *mut IInternetTransport,
    mut pBuffer: *mut ::core::ffi::c_char,
    mut cbBuffer: ::core::ffi::c_int,
) {
    let mut This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(
        &raw mut (*This).InetTransport,
        Some(
            POP3Transport_CallbackProcessDELEResp
                as unsafe extern "C" fn(
                    *mut IInternetTransport,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
}

unsafe extern "C" fn POP3Transport_CallbackProcessNOOPResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvNOOPResp(
    iface: *mut IInternetTransport,
    pBuffer: *mut i8,
    cbBuffer: i32,
) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(POP3Transport_CallbackProcessNOOPResp),
    );
}

unsafe extern "C" fn POP3Transport_CallbackProcessRSETResp(iface: *mut IInternetTransport, pBuffer: *mut ::core::ffi::c_char, cbBuffer: ::core::ffi::c_int) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvRSETResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(&raw mut (*This).InetTransport, Some(POP3Transport_CallbackProcessRSETResp));
}

unsafe extern "C" fn POP3Transport_CallbackProcessRETRResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);

    if response.fDone == 0 {
        InternetTransport_ReadLine(
            &mut (*This).InetTransport,
            Some(POP3Transport_CallbackProcessRETRResp),
        );
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvRETRResp(
    iface: *mut IInternetTransport,
    pBuffer: *mut i8,
    cbBuffer: i32,
) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(
        &raw mut (*This).InetTransport,
        Some(
            POP3Transport_CallbackProcessRETRResp
                as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32) -> (),
        ),
    );
}

unsafe extern "C" fn POP3Transport_CallbackProcessTOPResp(iface: *mut IInternetTransport, pBuffer: *mut c_char, cbBuffer: c_int) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);

    if response.fDone == 0 {
        InternetTransport_ReadLine(&mut (*This).InetTransport, Some(POP3Transport_CallbackProcessTOPResp));
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvTOPResp(
    iface: *mut IInternetTransport,
    pBuffer: *mut i8,
    cbBuffer: i32,
) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(POP3Transport_CallbackProcessTOPResp),
    );
}

unsafe extern "C" fn POP3Transport_CallbackProcessLISTResp(
    iface: *mut IInternetTransport,
    pBuffer: *mut ::core::ffi::c_char,
    cbBuffer: ::core::ffi::c_int,
) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &raw mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &raw mut response);

    if response.fDone == 0 {
        InternetTransport_ReadLine(
            &raw mut (*This).InetTransport,
            Some(POP3Transport_CallbackProcessLISTResp),
        );
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &raw mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvLISTResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(POP3Transport_CallbackProcessLISTResp as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32)),
    );
}

unsafe extern "C" fn POP3Transport_CallbackProcessUIDLResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);

    if response.fDone == 0 {
        InternetTransport_ReadLine(&mut (*This).InetTransport, Some(POP3Transport_CallbackProcessUIDLResp));
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvUIDLResp(
    iface: *mut IInternetTransport,
    pBuffer: *mut i8,
    cbBuffer: i32,
) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(POP3Transport_CallbackProcessUIDLResp as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32)),
    );
}

unsafe extern "C" fn POP3Transport_CallbackProcessSTATResp(iface: *mut IInternetTransport, pBuffer: *mut ::core::ffi::c_char, cbBuffer: ::core::ffi::c_int) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvSTATResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(&raw mut (*This).InetTransport, Some(POP3Transport_CallbackProcessSTATResp));
}

unsafe extern "C" fn POP3Transport_CallbackProcessPASSResp(iface: *mut IInternetTransport, pBuffer: *mut ::core::ffi::c_char, cbBuffer: ::core::ffi::c_int) {
    let mut This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    InternetTransport_ChangeStatus(&mut (*This).InetTransport, IXP_AUTHORIZED);
    InternetTransport_ChangeStatus(&mut (*This).InetTransport, IXP_CONNECTED);

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);
}

unsafe extern "C" fn POP3Transport_CallbackRecvPASSResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(&raw mut (*This).InetTransport, Some(POP3Transport_CallbackProcessPASSResp));
}

unsafe extern "C" fn POP3Transport_CallbackProcessUSERResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    static pass: [u8; 6] = *b"PASS \0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = core::mem::zeroed();
    let mut command: *mut i8;
    let mut len: i32;
    let mut hr: HRESULT;

    hr = POP3Transport_ParseResponse(This, pBuffer, &mut response);
    if hr < 0 {
        /* FIXME: handle error */
        return;
    }

    IPOP3Callback_OnResponse((*This).InetTransport.pCallback as *mut IPOP3Callback, &mut response);

    len = (core::mem::size_of::<[u8; 6]>() as i32)
        + strlen((*This).InetTransport.ServerInfo.szPassword.as_ptr() as *const i8) as i32
        + 2; /* "\r\n" */
    command = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;

    strcpy(command, pass.as_ptr() as *const i8);
    strcat(command, (*This).InetTransport.ServerInfo.szPassword.as_ptr() as *const i8);
    strcat(command, b"\r\n\0".as_ptr() as *const i8);

    init_parser(This, POP3_PASS);

    InternetTransport_DoCommand(&mut (*This).InetTransport, command, Some(POP3Transport_CallbackRecvPASSResp));
    HeapFree(GetProcessHeap(), 0, command as *mut core::ffi::c_void);
}

unsafe extern "C" fn POP3Transport_CallbackRecvUSERResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(&raw mut (*This).InetTransport, Some(POP3Transport_CallbackProcessUSERResp));
}

unsafe extern "C" fn POP3Transport_CallbackSendUSERCmd(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    static user: [u8; 6] = *b"USER \0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut command: *mut i8;
    let mut len: i32;

    len = (core::mem::size_of::<[i8; 6]>() as i32)
        + strlen(core::ptr::addr_of_mut!((*This).InetTransport.ServerInfo.szUserName) as *mut i8) as i32
        + 2;
    command = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;

    strcpy(command, user.as_ptr() as *const i8);
    strcat(command, core::ptr::addr_of_mut!((*This).InetTransport.ServerInfo.szUserName) as *mut i8);
    strcat(command, b"\r\n\0".as_ptr() as *const i8);
    InternetTransport_DoCommand(
        core::ptr::addr_of_mut!((*This).InetTransport),
        command as *const i8,
        Some(POP3Transport_CallbackRecvUSERResp),
    );

    HeapFree(GetProcessHeap(), 0, command as *mut core::ffi::c_void);
}

unsafe extern "C" fn POP3Transport_CallbackProcessQUITResponse(
    mut iface: *mut IInternetTransport,
    mut pBuffer: *mut ::core::ffi::c_char,
    mut cbBuffer: ::core::ffi::c_int,
) {
    let mut This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut response: POP3RESPONSE = tagPOP3RESPONSE {
        command: POP3_NONE,
        fDone: 0,
        rIxpResult: tagIXPRESULT {
            hrResult: 0,
            pszResponse: ::core::ptr::null_mut::<CHAR>(),
            uiServerError: 0,
            hrServerError: 0,
            dwSocketError: 0,
            pszProblem: ::core::ptr::null_mut::<CHAR>(),
        },
        pTransport: ::core::ptr::null_mut::<IPOP3Transport>(),
        fValidInfo: 0,
        __bindgen_anon_1: tagPOP3RESPONSE__bindgen_ty_1 { rUidlInfo: tagPOP3UIDL {
                dwPopId: 0,
                pszUidl: ::core::ptr::null_mut::<CHAR>(),
            },
        },
    };
    let mut hr: HRESULT = 0;
    hr = POP3Transport_ParseResponse(This, pBuffer, &raw mut response);
    if hr < 0 {
        return;
    }
    IPOP3Callback_OnResponse(
        (*This).InetTransport.pCallback as *mut IPOP3Callback,
        &raw mut response,
    );
    InternetTransport_DropConnection(&raw mut (*This).InetTransport);
}

unsafe extern "C" fn POP3Transport_CallbackRecvQUITResp(iface: *mut IInternetTransport, pBuffer: *mut i8, cbBuffer: i32) {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_ReadLine(
        &raw mut (*This).InetTransport,
        Some(POP3Transport_CallbackProcessQUITResponse as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32)),
    );
}
unsafe extern "system" fn POP3Transport_QueryInterface(iface: *mut IPOP3Transport, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    TRACE!("(%s, %p)\n", debugstr_guid(riid), ppv);
    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0
        || IsEqualIID!(riid, &raw const IID_IInternetTransport) != 0
        || IsEqualIID!(riid, &raw const IID_IPOP3Transport) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
        IPOP3Transport_AddRef(iface);
        return S_OK;
    }
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn POP3Transport_AddRef(iface: *mut IPOP3Transport) -> ULONG {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refs) as *mut LONG) as ULONG;
}
unsafe extern "system" fn POP3Transport_Release(iface: *mut IPOP3Transport) -> ULONG {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let refs: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refs) as *mut LONG) as ULONG;
    if refs == 0 {
        if (*This).InetTransport.Status != IXP_DISCONNECTED {
            InternetTransport_DropConnection(core::ptr::addr_of_mut!((*This).InetTransport));
        }
        if !(*This).InetTransport.pCallback.is_null() {
            ITransportCallback_Release((*This).InetTransport.pCallback);
        }
        HeapFree(GetProcessHeap(), 0, This as *mut core::ffi::c_void);
    }
    return refs;
}

unsafe extern "system" fn POP3Transport_GetServerInfo(iface: *mut IPOP3Transport, pInetServer: LPINETSERVER) -> HRESULT {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    return InternetTransport_GetServerInfo(&raw mut (*This).InetTransport, pInetServer);
}
unsafe extern "system" fn POP3Transport_GetIXPType(iface: *mut IPOP3Transport) -> IXPTYPE {
    TRACE!("()\n");
    IXP_POP3
}
unsafe extern "system" fn POP3Transport_IsState(
    iface: *mut IPOP3Transport,
    isstate: IXPISSTATE,
) -> HRESULT {
    FIXME!("(%u)\n", isstate);
    E_NOTIMPL
}

unsafe extern "system" fn POP3Transport_InetServerFromAccount(
    iface: *mut IPOP3Transport,
    pAccount: *mut IImnAccount,
    pInetServer: LPINETSERVER,
) -> HRESULT {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    return InternetTransport_InetServerFromAccount(
        core::ptr::addr_of_mut!((*This).InetTransport),
        pAccount,
        pInetServer,
    );
}
unsafe extern "system" fn POP3Transport_Connect(
    iface: *mut IPOP3Transport,
    pInetServer: LPINETSERVER,
    fAuthenticate: boolean,
    fCommandLogging: boolean,
) -> HRESULT {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut hr: HRESULT;

    hr = InternetTransport_Connect(
        core::ptr::addr_of_mut!((*This).InetTransport),
        pInetServer,
        fAuthenticate,
        fCommandLogging,
    );
    if ((hr) < 0) {
        return hr;
    }

    init_parser(This, POP3_USER);
    return InternetTransport_ReadLine(
        core::ptr::addr_of_mut!((*This).InetTransport),
        Some(POP3Transport_CallbackSendUSERCmd),
    );
}

unsafe extern "system" fn POP3Transport_HandsOffCallback(iface: *mut IPOP3Transport) -> HRESULT {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    InternetTransport_HandsOffCallback(core::ptr::addr_of_mut!((*This).InetTransport))
}
unsafe extern "system" fn POP3Transport_Disconnect(iface: *mut IPOP3Transport) -> HRESULT {
    TRACE!("()\n");
    IPOP3Transport_CommandQUIT(iface)
}

unsafe extern "system" fn POP3Transport_DropConnection(iface: *mut IPOP3Transport) -> HRESULT {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    return InternetTransport_DropConnection(core::ptr::addr_of_mut!((*This).InetTransport));
}

unsafe extern "system" fn POP3Transport_GetStatus(
    iface: *mut IPOP3Transport,
    pCurrentStatus: *mut IXPSTATUS,
) -> HRESULT {
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    return InternetTransport_GetStatus(core::ptr::addr_of_mut!((*This).InetTransport), pCurrentStatus);
}
unsafe extern "system" fn POP3Transport_InitNew(
    iface: *mut IPOP3Transport,
    pszLogFilePath: LPSTR,
    pCallback: *mut IPOP3Callback,
) -> HRESULT {
    let This: *mut POP3Transport = iface as *mut POP3Transport;

    if pCallback.is_null() {
        return E_INVALIDARG;
    }

    if !pszLogFilePath.is_null() {
        FIXME!(
            "not using log file of %s, use Wine debug logging instead\n",
            debugstr_a(pszLogFilePath)
        );
    }

    IPOP3Callback_AddRef(pCallback);
    (*This).InetTransport.pCallback = pCallback as *mut ITransportCallback;
    (*This).InetTransport.fInitialised = (TRUE as u8);

    return S_OK;
}
unsafe extern "system" fn POP3Transport_MarkItem(
    iface: *mut IPOP3Transport,
    marktype: POP3MARKTYPE,
    dwPopId: DWORD,
    fMarked: boolean,
) -> HRESULT {
    FIXME!("(%u, %lu, %d)\n", marktype, dwPopId, fMarked as core::ffi::c_uint);
    E_NOTIMPL
}
unsafe extern "system" fn POP3Transport_CommandAUTH(
    iface: *mut IPOP3Transport,
    pszAuthType: LPSTR,
) -> HRESULT {
    FIXME!("(%s)\n", pszAuthType);
    E_NOTIMPL
}
unsafe extern "system" fn POP3Transport_CommandUSER(iface: *mut IPOP3Transport, username: LPSTR) -> HRESULT {
    static user: [u8; 6] = *b"USER \0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut command: *mut i8 = core::ptr::null_mut();
    let mut len: i32;

    len = (core::mem::size_of::<[u8; 6]>() as i32)
        .wrapping_add(strlen(username as *const i8) as i32)
        .wrapping_add(2);
    command = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if command.is_null() {
        return S_FALSE;
    }

    strcpy(command, user.as_ptr() as *const i8);
    strcat(command, username as *const i8);
    strcat(command, b"\r\n\0".as_ptr() as *const i8);

    init_parser(This, POP3_USER);
    InternetTransport_DoCommand(
        &mut (*This).InetTransport,
        command as LPCSTR,
        Some(POP3Transport_CallbackRecvUSERResp),
    );

    HeapFree(GetProcessHeap(), 0, command as LPVOID);
    return S_OK;
}

unsafe extern "system" fn POP3Transport_CommandPASS(iface: *mut IPOP3Transport, password: LPSTR) -> HRESULT {
    static pass: [u8; 6] = *b"PASS \0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut command: *mut c_char = core::ptr::null_mut();
    let mut len: c_int = 0;

    len = (core::mem::size_of::<[u8; 6]>()
        + strlen(password as *const c_char) as usize
        + 2 as usize) as c_int;
    command = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        len as SIZE_T,
    ) as *mut c_char;
    if command.is_null() {
        return S_FALSE;
    }

    strcpy(command, pass.as_ptr() as *const c_char);
    strcat(command, password as *const c_char);
    strcat(command, b"\r\n\0".as_ptr() as *const c_char);

    init_parser(This, POP3_PASS);
    InternetTransport_DoCommand(
        core::ptr::addr_of_mut!((*This).InetTransport),
        command as LPCSTR,
        Some(
            POP3Transport_CallbackRecvPASSResp
                as unsafe extern "C" fn(*mut IInternetTransport, *mut c_char, c_int) -> (),
        ),
    );

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        command as PVOID,
    );
    return S_OK;
}

unsafe extern "system" fn POP3Transport_CommandLIST(
    iface: *mut IPOP3Transport,
    cmdtype: POP3CMDTYPE,
    dwPopId: DWORD,
) -> HRESULT {
    static LIST: [u8; 11] = *b"LIST %lu\r\n\0";
    static LIST_ALL: [u8; 7] = *b"LIST\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut command: *mut i8;
    let mut len: i32;

    if dwPopId != 0 {
        len = (LIST.len() as i32) + 10 + 2;
        command = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
        if command.is_null() {
            return S_FALSE;
        }
        sprintf(command, LIST.as_ptr() as *const i8, dwPopId);
    } else {
        command = LIST_ALL.as_ptr() as *mut i8;
    }

    init_parser(This, POP3_LIST);
    (*This).type_ = cmdtype;
    InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        command as LPCSTR,
        Some(POP3Transport_CallbackRecvLISTResp),
    );

    if dwPopId != 0 {
        HeapFree(GetProcessHeap(), 0, command as LPVOID);
    }
    S_OK
}
unsafe extern "system" fn POP3Transport_CommandTOP(
    iface: *mut IPOP3Transport,
    cmdtype: POP3CMDTYPE,
    dwPopId: DWORD,
    cPreviewLines: DWORD,
) -> HRESULT {
    static top: [u8; 14] = *b"TOP %lu %lu\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut command: *mut i8 = core::ptr::null_mut();
    let mut len: i32;

    len = (core::mem::size_of::<[u8; 14]>() as usize)
        .wrapping_add(20 as usize)
        .wrapping_add(2 as usize) as i32;
    command = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if command.is_null() {
        return S_FALSE;
    }
    sprintf(command, top.as_ptr() as *const i8, dwPopId, cPreviewLines);

    (*This).preview_lines = cPreviewLines;
    init_parser(This, POP3_TOP);
    (*This).type_ = cmdtype;
    InternetTransport_DoCommand(
        core::ptr::addr_of_mut!((*This).InetTransport),
        command as LPCSTR,
        Some(POP3Transport_CallbackRecvTOPResp as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32)),
    );

    HeapFree(GetProcessHeap(), 0, command as PVOID);
    return S_OK;
}
unsafe extern "system" fn POP3Transport_CommandQUIT(iface: *mut IPOP3Transport) -> HRESULT {
    static command: [u8; 7] = *b"QUIT\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;

    InternetTransport_ChangeStatus(&raw mut (*This).InetTransport, IXP_DISCONNECTING);

    init_parser(This, POP3_QUIT);
    return InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        command.as_ptr() as LPCSTR,
        Some(POP3Transport_CallbackRecvQUITResp
            as unsafe extern "C" fn(*mut IInternetTransport, *mut i8, i32)),
    );
}

unsafe extern "system" fn POP3Transport_CommandSTAT(iface: *mut IPOP3Transport) -> HRESULT {
    static stat: [u8; 7] = *b"STAT\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;

    init_parser(This, POP3_STAT);
    InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        stat.as_ptr() as LPCSTR,
        Some(POP3Transport_CallbackRecvSTATResp),
    );
    return S_OK;
}
unsafe extern "system" fn POP3Transport_CommandNOOP(iface: *mut IPOP3Transport) -> HRESULT {
    static noop: [u8; 7] = *b"NOOP\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;

    init_parser(This, POP3_NOOP);
    InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        noop.as_ptr() as LPCSTR,
        Some(POP3Transport_CallbackRecvNOOPResp),
    );
    return S_OK;
}

unsafe extern "system" fn POP3Transport_CommandRSET(iface: *mut IPOP3Transport) -> HRESULT {
    static rset: &[u8] = b"RSET\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;

    init_parser(This, POP3_RSET);
    InternetTransport_DoCommand(
        &raw mut (*This).InetTransport,
        rset.as_ptr() as LPCSTR,
        Some(POP3Transport_CallbackRecvRSETResp),
    );
    return S_OK;
}
unsafe extern "system" fn POP3Transport_CommandUIDL(
    iface: *mut IPOP3Transport,
    cmdtype: POP3CMDTYPE,
    dwPopId: DWORD,
) -> HRESULT {
    static UIDL: [u8; 11] = *b"UIDL %lu\r\n\0";
    static mut UIDL_ALL: [u8; 7] = *b"UIDL\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut command: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut len: core::ffi::c_int;

    if dwPopId != 0 {
        len = (core::mem::size_of::<[u8; 11]>() as usize)
            .wrapping_add(10 as usize)
            .wrapping_add(2 as usize) as core::ffi::c_int;
        command = HeapAlloc(GetProcessHeap(), 0, len as SIZE_T) as *mut core::ffi::c_char;
        if command.is_null() {
            return S_FALSE;
        }
        sprintf(command, UIDL.as_ptr() as *const core::ffi::c_char, dwPopId);
    } else {
        command = core::ptr::addr_of_mut!(UIDL_ALL) as *mut core::ffi::c_char;
    }

    init_parser(This, POP3_UIDL);
    (*This).type_ = cmdtype;
    InternetTransport_DoCommand(
        core::ptr::addr_of_mut!((*This).InetTransport),
        command as LPCSTR,
        Some(POP3Transport_CallbackRecvUIDLResp),
    );

    if dwPopId != 0 {
        HeapFree(GetProcessHeap(), 0, command as PVOID);
    }
    S_OK
}
unsafe extern "system" fn POP3Transport_CommandDELE(iface: *mut IPOP3Transport, cmdtype: POP3CMDTYPE, dwPopId: DWORD) -> HRESULT {
    static dele: [u8; 11] = *b"DELE %lu\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut command: *mut i8 = core::ptr::null_mut();
    let mut len: i32;

    len = (core::mem::size_of::<[u8; 11]>() as i32) + 10 + 2;
    command = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if command.is_null() {
        return S_FALSE;
    }
    sprintf(command, dele.as_ptr() as *const i8, dwPopId);

    init_parser(This, POP3_DELE);
    (*This).type_ = cmdtype;
    InternetTransport_DoCommand(&raw mut (*This).InetTransport, command as LPCSTR, Some(POP3Transport_CallbackRecvDELEResp));

    HeapFree(GetProcessHeap(), 0, command as PVOID);
    return S_OK;
}
unsafe extern "system" fn POP3Transport_CommandRETR(
    iface: *mut IPOP3Transport,
    cmdtype: POP3CMDTYPE,
    dwPopId: DWORD,
) -> HRESULT {
    static retr: [u8; 11] = *b"RETR %lu\r\n\0";
    let This: *mut POP3Transport = iface as *mut POP3Transport;
    let mut command: *mut i8;
    let mut len: i32;

    len = (core::mem::size_of::<[u8; 11]>() as i32)
        + 10
        + 2;
    command = HeapAlloc(GetProcessHeap(), 0, (len) as SIZE_T) as *mut i8;
    if command.is_null() {
        return S_FALSE;
    }
    sprintf(command, retr.as_ptr() as *const i8, dwPopId);

    init_parser(This, POP3_RETR);
    (*This).type_ = cmdtype;
    InternetTransport_DoCommand(
        core::ptr::addr_of_mut!((*This).InetTransport),
        command,
        Some(POP3Transport_CallbackRecvRETRResp),
    );

    HeapFree(GetProcessHeap(), 0, command as *mut core::ffi::c_void);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreatePOP3Transport(ppTransport: *mut *mut IPOP3Transport) -> HRESULT {
    let mut hr: HRESULT;
    let This: *mut POP3Transport = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<POP3Transport>() as SIZE_T) as *mut POP3Transport;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).InetTransport.u.vtblPOP3 = &raw const POP3TransportVtbl;
    (*This).refs = 0;
    hr = InternetTransport_Init(&raw mut (*This).InetTransport);
    if hr < 0 {
        HeapFree(GetProcessHeap(), 0, This as PVOID);
        return hr;
    }

    *ppTransport = &raw mut (*This).InetTransport.u.vtblPOP3 as *mut IPOP3Transport;
    IPOP3Transport_AddRef(*ppTransport);

    return S_OK;
}
unsafe extern "system" fn POP3TransportCF_QueryInterface(
    iface: LPCLASSFACTORY,
    riid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if (IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0) || (IsEqualIID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != 0) {
        *ppv = iface as LPVOID;
        IClassFactory_AddRef(iface);
        return S_OK;
    }
    E_NOINTERFACE
}
unsafe extern "system" fn POP3TransportCF_AddRef(iface: LPCLASSFACTORY) -> ULONG {
    2
}
unsafe extern "system" fn POP3TransportCF_Release(iface: LPCLASSFACTORY) -> ULONG {
    1
}

unsafe extern "system" fn POP3TransportCF_CreateInstance(
    iface: LPCLASSFACTORY,
    pUnk: LPUNKNOWN,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", pUnk, debugstr_guid(riid), ppv);
    let mut hr: HRESULT;
    let mut pPop3Transport: *mut IPOP3Transport = core::ptr::null_mut();

    *ppv = core::ptr::null_mut();

    if !pUnk.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    hr = CreatePOP3Transport(&mut pPop3Transport);
    if hr < 0 {
        return hr;
    }

    hr = IPOP3Transport_QueryInterface(pPop3Transport, riid, ppv);
    IPOP3Transport_Release(pPop3Transport);

    return hr;
}
unsafe extern "system" fn POP3TransportCF_LockServer(
    iface: LPCLASSFACTORY,
    fLock: BOOL,
) -> HRESULT {
    FIXME!("(%d)\n", fLock);
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn POP3TransportCF_Create(riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    return IClassFactory_QueryInterface(
        core::ptr::addr_of_mut!(POP3TransportCF) as *mut IClassFactory,
        riid,
        ppv,
    );
}

// COM vtable tables — generated from pop3transport.c by vtbl_gen.py
/// pop3transport.c:1086 `static const IPOP3TransportVtbl POP3TransportVtbl`  (slot order: rust:types_amd64.rs)
pub static POP3TransportVtbl: IPOP3TransportVtbl = IPOP3TransportVtbl {
    QueryInterface: Some(POP3Transport_QueryInterface),
    AddRef: Some(POP3Transport_AddRef),
    Release: Some(POP3Transport_Release),
    GetServerInfo: Some(POP3Transport_GetServerInfo),
    GetIXPType: Some(POP3Transport_GetIXPType),
    IsState: Some(POP3Transport_IsState),
    InetServerFromAccount: Some(POP3Transport_InetServerFromAccount),
    Connect: Some(POP3Transport_Connect),
    HandsOffCallback: Some(POP3Transport_HandsOffCallback),
    Disconnect: Some(POP3Transport_Disconnect),
    DropConnection: Some(POP3Transport_DropConnection),
    GetStatus: Some(POP3Transport_GetStatus),
    InitNew: Some(POP3Transport_InitNew),
    MarkItem: Some(POP3Transport_MarkItem),
    CommandAUTH: Some(POP3Transport_CommandAUTH),
    CommandUSER: Some(POP3Transport_CommandUSER),
    CommandPASS: Some(POP3Transport_CommandPASS),
    CommandLIST: Some(POP3Transport_CommandLIST),
    CommandTOP: Some(POP3Transport_CommandTOP),
    CommandQUIT: Some(POP3Transport_CommandQUIT),
    CommandSTAT: Some(POP3Transport_CommandSTAT),
    CommandNOOP: Some(POP3Transport_CommandNOOP),
    CommandRSET: Some(POP3Transport_CommandRSET),
    CommandUIDL: Some(POP3Transport_CommandUIDL),
    CommandDELE: Some(POP3Transport_CommandDELE),
    CommandRETR: Some(POP3Transport_CommandRETR),
};

/// pop3transport.c:1190 `static const IClassFactoryVtbl POP3TransportCFVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static POP3TransportCFVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(POP3TransportCF_QueryInterface),
    AddRef: Some(POP3TransportCF_AddRef),
    Release: Some(POP3TransportCF_Release),
    CreateInstance: Some(POP3TransportCF_CreateInstance),
    LockServer: Some(POP3TransportCF_LockServer),
};
