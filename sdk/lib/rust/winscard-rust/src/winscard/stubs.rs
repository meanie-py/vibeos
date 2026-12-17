use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn SCardBeginTransaction(hCard: SCARDHANDLE) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardConnectA(
    hContext: SCARDCONTEXT,
    szReader: LPCSTR,
    dwShareMode: DWORD,
    dwPreferredProtocols: DWORD,
    phCard: LPSCARDHANDLE,
    pdwActiveProtocol: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardConnectW(
    hContext: SCARDCONTEXT,
    szReader: LPCWSTR,
    dwShareMode: DWORD,
    dwPreferredProtocols: DWORD,
    phCard: LPSCARDHANDLE,
    pdwActiveProtocol: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardControl(
    hCard: SCARDHANDLE,
    dwControlCode: DWORD,
    lpInBuffer: LPCVOID,
    nInBufferSize: DWORD,
    lpOutBuffer: LPVOID,
    nOutBufferSize: DWORD,
    lpBytesReturned: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardDisconnect(
    hCard: SCARDHANDLE,
    dwDisposition: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardEndTransaction(
    hCard: SCARDHANDLE,
    dwDisposition: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardForgetCardTypeA(
    hContext: SCARDCONTEXT,
    szCardName: LPCSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardForgetCardTypeW(
    hContext: SCARDCONTEXT,
    szCardName: LPCWSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardForgetReaderA(
    hContext: SCARDCONTEXT,
    szReaderName: LPCSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardForgetReaderW(
    hContext: SCARDCONTEXT,
    szReaderName: LPCWSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardForgetReaderGroupA(
    hContext: SCARDCONTEXT,
    szGroupName: LPCSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardForgetReaderGroupW(
    hContext: SCARDCONTEXT,
    szGroupName: LPCWSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardFreeMemory(hContext: SCARDCONTEXT, pvMem: LPCVOID) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardGetAttrib(
    hCard: SCARDHANDLE,
    dwAttrId: DWORD,
    pbAttr: LPBYTE,
    pcbAttrLen: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardGetCardTypeProviderNameA(
    hContext: SCARDCONTEXT,
    szCardName: LPCSTR,
    dwProviderId: DWORD,
    szProvider: LPSTR,
    pcchProvider: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardGetCardTypeProviderNameW(
    hContext: SCARDCONTEXT,
    szCardName: LPCWSTR,
    dwProviderId: DWORD,
    szProvider: LPWSTR,
    pcchProvider: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardGetProviderIdA(
    hContext: SCARDCONTEXT,
    szCard: LPCSTR,
    pguidProviderId: LPGUID,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardGetProviderIdW(
    hContext: SCARDCONTEXT,
    szCard: LPCWSTR,
    pguidProviderId: LPGUID,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardGetStatusChangeA(
    hContext: SCARDCONTEXT,
    dwTimeout: DWORD,
    rgReaderState: LPSCARD_READERSTATEA,
    cReaders: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardGetStatusChangeW(
    hContext: SCARDCONTEXT,
    dwTimeout: DWORD,
    rgReaderState: LPSCARD_READERSTATEW,
    cReaders: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardIntroduceCardTypeA(
    hContext: SCARDCONTEXT,
    szCardName: LPCSTR,
    pguidPrimaryProvider: LPCGUID,
    rgguidInterfaces: LPCGUID,
    dwInterfaceCount: DWORD,
    pbAtr: LPCBYTE,
    pbAtrMask: LPCBYTE,
    cbAtrLen: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardIntroduceCardTypeW(
    hContext: SCARDCONTEXT,
    szCardName: LPCWSTR,
    pguidPrimaryProvider: LPCGUID,
    rgguidInterfaces: LPCGUID,
    dwInterfaceCount: DWORD,
    pbAtr: LPCBYTE,
    pbAtrMask: LPCBYTE,
    cbAtrLen: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardIntroduceReaderA(
    hContext: SCARDCONTEXT,
    szReaderName: LPCSTR,
    szDeviceName: LPCSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardIntroduceReaderW(
    hContext: SCARDCONTEXT,
    szReaderName: LPCWSTR,
    szDeviceName: LPCWSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardIntroduceReaderGroupA(
    hContext: SCARDCONTEXT,
    szGroupName: LPCSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardIntroduceReaderGroupW(
    hContext: SCARDCONTEXT,
    szGroupName: LPCWSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardListCardsW(
    hContext: SCARDCONTEXT,
    pbAtr: LPCBYTE,
    rgguidInterface: LPCGUID,
    cguidInterfaceCount: DWORD,
    mszCards: LPWSTR,
    pcchCards: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardListInterfacesA(
    hContext: SCARDCONTEXT,
    szCard: LPCSTR,
    pguidInterfaces: LPGUID,
    pcguidInteraces: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardListInterfacesW(
    hContext: SCARDCONTEXT,
    szCard: LPCWSTR,
    pguidInterfaces: LPGUID,
    pcguidInteraces: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardListReaderGroupsA(
    hContext: SCARDCONTEXT,
    mszGroups: LPSTR,
    pcchGroups: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardListReaderGroupsW(
    hContext: SCARDCONTEXT,
    mszGroups: LPWSTR,
    pcchGroups: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardLocateCardsA(
    hContext: SCARDCONTEXT,
    mszCards: LPCSTR,
    rgReaderStates: LPSCARD_READERSTATEA,
    cReaders: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardLocateCardsW(
    hContext: SCARDCONTEXT,
    mszCards: LPCWSTR,
    rgReaderStates: LPSCARD_READERSTATEW,
    cReaders: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardLocateCardsByATRA(
    hContext: SCARDCONTEXT,
    rgAtrMasks: LPSCARD_ATRMASK,
    cAtrs: DWORD,
    rgReaderStates: LPSCARD_READERSTATEA,
    cReaders: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardLocateCardsByATRW(
    hContext: SCARDCONTEXT,
    rgAtrMasks: LPSCARD_ATRMASK,
    cAtrs: DWORD,
    rgReaderStates: LPSCARD_READERSTATEW,
    cReaders: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardReconnect(
    hCard: SCARDHANDLE,
    dwShareMode: DWORD,
    dwPreferredProtocols: DWORD,
    dwInitialization: DWORD,
    pdwActiveProtocol: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardRemoveReaderFromGroupA(
    hContext: SCARDCONTEXT,
    szReaderName: LPCSTR,
    szGroupname: LPCSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardRemoveReaderFromGroupW(
    hContext: SCARDCONTEXT,
    szReaderName: LPCWSTR,
    szGroupname: LPCWSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardSetAttrib(
    hCard: SCARDHANDLE,
    dwAttrId: DWORD,
    pbAttr: LPCBYTE,
    cbAttrLen: DWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardSetCardTypeProviderNameA(
    hContext: SCARDCONTEXT,
    szCardName: LPCSTR,
    dwProviderId: DWORD,
    szProvider: LPCSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardSetCardTypeProviderNameW(
    hContext: SCARDCONTEXT,
    szCardName: LPCWSTR,
    dwProviderId: DWORD,
    szProvider: LPCWSTR,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardState(
    hCard: SCARDHANDLE,
    pdwState: LPDWORD,
    pdwProtocol: LPDWORD,
    pbAtr: LPBYTE,
    pcbAtrlen: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}

#[no_mangle]
pub unsafe extern "system" fn SCardTransmit(
    hCard: SCARDHANDLE,
    pioSendPci: LPCSCARD_IO_REQUEST,
    pbSendBuffer: LPCBYTE,
    cbSendLength: DWORD,
    pioRecvPci: LPSCARD_IO_REQUEST,
    pbRecvBuffer: LPBYTE,
    pcbRecvLength: LPDWORD,
) -> LONG {
    // UNIMPLEMENTED;
    SCARD_F_UNKNOWN_ERROR
}
