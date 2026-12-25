use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut g_startedEvent: HANDLE = NULL;

#[no_mangle]
pub static mut g_rgSCardT0Pci: SCARD_IO_REQUEST = _SCARD_IO_REQUEST {
    dwProtocol: SCARD_PROTOCOL_T0 as DWORD,
    cbPciLength: 8 as DWORD,
};

#[no_mangle]
pub static mut g_rgSCardT1Pci: SCARD_IO_REQUEST = _SCARD_IO_REQUEST {
    dwProtocol: SCARD_PROTOCOL_T1 as DWORD,
    cbPciLength: 8 as DWORD,
};

#[no_mangle]
pub static mut g_rgSCardRawPci: SCARD_IO_REQUEST = _SCARD_IO_REQUEST {
    dwProtocol: SCARD_PROTOCOL_RAW as DWORD,
    cbPciLength: 8 as DWORD,
};

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            /* FIXME: for now, we act as if the pcsc daemon is always started */
            g_startedEvent = CreateEventA(
                core::ptr::null_mut(),
                (TRUE) as BOOL,
                (TRUE) as BOOL,
                core::ptr::null(),
            );
        }
        DLL_PROCESS_DETACH => {
            if lpvReserved.is_null() {
                CloseHandle(g_startedEvent);
            }
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SCardAccessStartedEvent() -> HANDLE {
    return g_startedEvent;
}

#[no_mangle]
pub unsafe extern "system" fn SCardAddReaderToGroupA(
    context: SCARDCONTEXT,
    reader: LPCSTR,
    group: LPCSTR,
) -> LONG {
    let mut retval: LONG = 0;
    let mut readerW: _UNICODE_STRING = core::mem::zeroed();
    let mut groupW: _UNICODE_STRING = core::mem::zeroed();

    if !reader.is_null() {
        RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(readerW), reader);
    } else {
        readerW.Buffer = core::ptr::null_mut();
    }
    if !group.is_null() {
        RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(groupW), group);
    } else {
        groupW.Buffer = core::ptr::null_mut();
    }

    retval = SCardAddReaderToGroupW(context, readerW.Buffer as LPCWSTR, groupW.Buffer as LPCWSTR);

    RtlFreeUnicodeString(core::ptr::addr_of_mut!(readerW));
    RtlFreeUnicodeString(core::ptr::addr_of_mut!(groupW));

    return retval;
}

#[no_mangle]
pub unsafe extern "system" fn SCardAddReaderToGroupW(
    context: SCARDCONTEXT,
    reader: LPCWSTR,
    group: LPCWSTR,
) -> LONG {
    FIXME!("%x %s %s\n", context as u32, debugstr_w(reader), debugstr_w(group));
    (SCARD_S_SUCCESS as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SCardEstablishContext(
    mut dwScope: DWORD,
    mut pvReserved1: LPCVOID,
    mut pvReserved2: LPCVOID,
    mut phContext: LPSCARDCONTEXT,
) -> LONG {
    WINE_FIXME!("(%x,%p,%p,%p) stub\n", dwScope, pvReserved1, pvReserved2, phContext);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return SCARD_F_INTERNAL_ERROR;
}

#[no_mangle]
pub unsafe extern "system" fn SCardIsValidContext(context: SCARDCONTEXT) -> LONG {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return SCARD_F_INTERNAL_ERROR;
}

#[no_mangle]
pub unsafe extern "system" fn SCardListCardsA(
    hContext: SCARDCONTEXT,
    pbAtr: LPCBYTE,
    rgguidInterfaces: LPCGUID,
    cguidInterfaceCount: DWORD,
    mszCards: LPSTR,
    pcchCards: LPDWORD,
) -> LONG {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return SCARD_F_INTERNAL_ERROR;
}

#[no_mangle]
pub unsafe extern "system" fn SCardReleaseContext(context: SCARDCONTEXT) -> LONG {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return SCARD_F_INTERNAL_ERROR;
}

#[no_mangle]
pub unsafe extern "system" fn SCardStatusA(
    context: SCARDHANDLE,
    szReaderName: LPSTR,
    pcchReaderLen: LPDWORD,
    pdwState: LPDWORD,
    pdwProtocol: LPDWORD,
    pbAtr: LPBYTE,
    pcbAtrLen: LPDWORD,
) -> LONG {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return SCARD_F_INTERNAL_ERROR;
}

#[no_mangle]
pub unsafe extern "system" fn SCardStatusW(
    context: SCARDHANDLE,
    szReaderName: LPWSTR,
    pcchReaderLen: LPDWORD,
    pdwState: LPDWORD,
    pdwProtocol: LPDWORD,
    pbAtr: LPBYTE,
    pcbArtLen: LPDWORD,
) -> LONG {
    WINE_FIXME!("(%lx) stub\n", context);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return SCARD_F_INTERNAL_ERROR;
}

#[no_mangle]
pub unsafe extern "system" fn SCardReleaseStartedEvent() {
    FIXME!("stub\n");
}

#[no_mangle]
pub unsafe extern "system" fn SCardListReadersA(
    context: SCARDCONTEXT,
    groups: *const CHAR,
    readers: *mut CHAR,
    buflen: *mut DWORD,
) -> LONG {
    FIXME!("(%lx, %s, %p, %p) stub\n", context, debugstr_a(groups), readers, buflen);
    SCARD_E_NO_READERS_AVAILABLE
}

#[no_mangle]
pub unsafe extern "system" fn SCardListReadersW(
    context: SCARDCONTEXT,
    groups: *const WCHAR,
    readers: *mut WCHAR,
    buflen: *mut DWORD,
) -> LONG {
    FIXME!("(%lx, %s, %p, %p) stub\n", context, debugstr_w(groups), readers, buflen);
    SCARD_E_NO_READERS_AVAILABLE
}

#[no_mangle]
pub unsafe extern "system" fn SCardCancel(context: SCARDCONTEXT) -> LONG {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return SCARD_F_INTERNAL_ERROR;
}
