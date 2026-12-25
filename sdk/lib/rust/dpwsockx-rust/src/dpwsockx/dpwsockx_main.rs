// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_B545AAF7E3D4: [u16; 9] = [0x0064u16, 0x0070, 0x0077, 0x0073, 0x006F, 0x0063, 0x006B, 0x0078, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dplay): debug-channel registration macro, no Rust equivalent emitted.
// static void DPWS_MessageBodyReceiveCompleted(DPWS_IN_CONNECTION *connection): forward prototype, omitted (function, not a declaration to emit here).

pub const DPWS_PORT: i32 = 47624;
pub const DPWS_START_TCP_PORT: i32 = 2300;
pub const DPWS_END_TCP_PORT: i32 = 2350;
pub const DPWS_START_UDP_PORT: i32 = 2350;
pub const DPWS_END_UDP_PORT: i32 = 2400;

unsafe extern "C" fn DPWS_CompareConnections(
    key: *const core::ffi::c_void,
    entry: *const rb_entry,
) -> core::ffi::c_int {
    let connection: *mut DPWS_OUT_CONNECTION =
        RB_ENTRY_VALUE!(entry, DPWS_OUT_CONNECTION, entry) as *mut DPWS_OUT_CONNECTION;
    let connection_key: *mut DPWS_CONNECTION_KEY = key as *mut DPWS_CONNECTION_KEY;

    if ((*connection_key).addr.sin_port as core::ffi::c_int)
        < (*connection).key.addr.sin_port as core::ffi::c_int
    {
        return -1;
    }
    if ((*connection_key).addr.sin_port as core::ffi::c_int)
        > (*connection).key.addr.sin_port as core::ffi::c_int
    {
        return 1;
    }

    if (*connection_key).addr.sin_addr.S_un.S_addr < (*connection).key.addr.sin_addr.S_un.S_addr {
        return -1;
    }
    if (*connection_key).addr.sin_addr.S_un.S_addr > (*connection).key.addr.sin_addr.S_un.S_addr {
        return 1;
    }

    if (*connection_key).guaranteed < (*connection).key.guaranteed {
        return -1;
    }
    if (*connection_key).guaranteed > (*connection).key.guaranteed {
        return 1;
    }

    return 0;
}

unsafe extern "C" fn DPWS_CompareConnectionRefs(
    key: *const ::core::ffi::c_void,
    entry: *const rb_entry,
) -> ::core::ffi::c_int {
    let connectionRef: *mut DPWS_CONNECTION_REF = RB_ENTRY_VALUE!(entry, DPWS_CONNECTION_REF, entry);

    return DPWS_CompareConnections(key, core::ptr::addr_of!((*(*connectionRef).connection).entry));
}

unsafe extern "C" fn DPWS_BindToFreePort(
    mut sock: SOCKET,
    mut addr: *mut SOCKADDR_IN,
    mut startPort: ::core::ffi::c_int,
    mut endPort: ::core::ffi::c_int,
) -> HRESULT {
    let mut port: ::core::ffi::c_int = 0;
    memset(
        addr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<SOCKADDR_IN>() as size_t,
    );
    (*addr).sin_family = AF_INET as ::core::ffi::c_short;
    (*addr).sin_addr.S_un.S_addr = htonl(INADDR_ANY as u32) as ULONG;
    port = startPort;
    while port < endPort {
        (*addr).sin_port = htons(port as u_short) as USHORT;
        if SOCKET_ERROR
            != bind(
                sock,
                addr as *mut SOCKADDR,
                ::core::mem::size_of::<SOCKADDR_IN>() as ::core::ffi::c_int,
            )
        {
            return DP_OK;
        }
        if WSAGetLastError() as ::core::ffi::c_long == (WSAEADDRINUSE as i32) {
            port += 1;
        } else {
            ERR!("bind() failed\n");
            return DPERR_UNAVAILABLE;
        }
    }
    ERR!("no free ports\n");
    return DPERR_UNAVAILABLE;
}

unsafe extern "C" fn DPWS_RemoveInConnection(connection: *mut DPWS_IN_CONNECTION) {
    list_remove(core::ptr::addr_of_mut!((*connection).entry));
    closesocket((*connection).tcpSock);
    free((*connection).buffer as *mut ::core::ffi::c_void);
    free(connection as *mut ::core::ffi::c_void);
}

unsafe extern "system" fn DPWS_TcpReceiveCompleted(
    mut error: DWORD,
    mut transferred: DWORD,
    mut overlapped: *mut WSAOVERLAPPED,
    mut flags: DWORD,
) {
    let mut connection: *mut DPWS_IN_CONNECTION = (*overlapped).hEvent as *mut DPWS_IN_CONNECTION;

    if error != ERROR_SUCCESS {
        ERR!("WSARecv() failed\n");
        DPWS_RemoveInConnection(connection);
        return;
    }

    if transferred == 0 {
        DPWS_RemoveInConnection(connection);
        return;
    }

    if transferred < (*connection).wsaBuffer.len {
        (*connection).wsaBuffer.len = (*connection).wsaBuffer.len.wrapping_sub(transferred);
        (*connection).wsaBuffer.buf = (*connection).wsaBuffer.buf.offset(transferred as isize);

        if SOCKET_ERROR
            == WSARecv(
                (*connection).tcpSock,
                core::ptr::addr_of_mut!((*connection).wsaBuffer),
                1,
                core::ptr::addr_of_mut!(transferred),
                core::ptr::addr_of_mut!(flags),
                core::ptr::addr_of_mut!((*connection).overlapped),
                Some(
                    DPWS_TcpReceiveCompleted
                        as unsafe extern "system" fn(DWORD, DWORD, *mut WSAOVERLAPPED, DWORD),
                ),
            )
        {
            if WSAGetLastError() != (WSA_IO_PENDING as i32) {
                ERR!("WSARecv() failed\n");
                DPWS_RemoveInConnection(connection);
                return;
            }
        }
        return;
    }

    (*connection)
        .completionRoutine
        .unwrap_unchecked()(connection);
}

unsafe extern "C" fn DPWS_TcpReceive(
    connection: *mut DPWS_IN_CONNECTION,
    data: *mut core::ffi::c_void,
    size: DWORD,
    completionRoutine: DPWS_COMPLETION_ROUTINE,
) -> HRESULT {
    let mut transferred: DWORD = 0;
    let mut flags: DWORD = 0;

    (*connection).wsaBuffer.len = size as ULONG;
    (*connection).wsaBuffer.buf = data as *mut CHAR;

    (*connection).completionRoutine = completionRoutine;

    if SOCKET_ERROR
        == WSARecv(
            (*connection).tcpSock,
            &raw mut (*connection).wsaBuffer,
            1 as DWORD,
            &raw mut transferred,
            &raw mut flags,
            &raw mut (*connection).overlapped,
            Some(DPWS_TcpReceiveCompleted),
        )
    {
        if WSAGetLastError() != (WSA_IO_PENDING as i32) {
            ERR!("WSARecv() failed\n");
            return DPERR_UNAVAILABLE;
        }
    }

    return DP_OK;
}

unsafe extern "C" fn DPWS_HeaderReceiveCompleted(connection: *mut DPWS_IN_CONNECTION) {
    let mut messageBodySize: ::core::ffi::c_int = 0;
    let mut messageSize: ::core::ffi::c_int = 0;

    messageSize = DPSP_MSG_SIZE!((*connection).header.mixed) as ::core::ffi::c_int;
    if (messageSize as usize) < core::mem::size_of::<DPSP_MSG_HEADER>() as usize {
        ERR!("message is too short: %d\n", messageSize);
        DPWS_RemoveInConnection(connection);
        return;
    }
    messageBodySize = messageSize - core::mem::size_of::<DPSP_MSG_HEADER>() as ::core::ffi::c_int;

    if messageBodySize > DPWS_GUARANTEED_MAXBUFFERSIZE as ::core::ffi::c_int {
        ERR!("message is too long: %d\n", messageSize);
        DPWS_RemoveInConnection(connection);
        return;
    }

    if ((*connection).bufferSize as i64) < messageBodySize as i64 {
        let mut newSize: ::core::ffi::c_int = max!(
            (*connection).bufferSize.wrapping_mul(2 as DWORD) as i64,
            messageBodySize as i64,
        ) as ::core::ffi::c_int;
        let mut newBuffer: *mut ::core::ffi::c_char =
            malloc(newSize as size_t) as *mut ::core::ffi::c_char;
        if newBuffer.is_null() {
            ERR!("failed to allocate required memory.\n");
            DPWS_RemoveInConnection(connection);
            return;
        }
        free((*connection).buffer as *mut ::core::ffi::c_void);
        (*connection).buffer = newBuffer;
        (*connection).bufferSize = newSize as DWORD;
    }

    if DPWS_TcpReceive(
        connection,
        (*connection).buffer as *mut ::core::ffi::c_void,
        messageBodySize as DWORD,
        Some(DPWS_MessageBodyReceiveCompleted as unsafe extern "C" fn(*mut DPWS_IN_CONNECTION) -> ()),
    ) < 0 as HRESULT
    {
        DPWS_RemoveInConnection(connection);
        return;
    }
}

unsafe extern "C" fn DPWS_MessageBodyReceiveCompleted(connection: *mut DPWS_IN_CONNECTION) {
    let mut messageBodySize: ::core::ffi::c_int = 0;
    let mut messageSize: ::core::ffi::c_int = 0;

    if (*connection).header.SockAddr.sin_addr.S_un.S_addr == INADDR_ANY {
        (*connection).header.SockAddr.sin_addr = (*connection).addr.sin_addr;
    }

    messageSize = (DPSP_MSG_SIZE!((*connection).header.mixed)) as i32;
    messageBodySize = (messageSize as usize)
        .wrapping_sub(core::mem::size_of::<DPSP_MSG_HEADER>())
        as ::core::ffi::c_int;

    IDirectPlaySP_HandleMessage(
        (*connection).sp,
        ((*connection).buffer).cast(),
        (messageBodySize) as DWORD,
        (core::ptr::addr_of_mut!((*connection).header)).cast(),
    );

    if (DPWS_TcpReceive(
        connection,
        core::ptr::addr_of_mut!((*connection).header) as *mut ::core::ffi::c_void,
        core::mem::size_of::<DPSP_MSG_HEADER>() as DWORD,
        Some(DPWS_HeaderReceiveCompleted as unsafe extern "C" fn(*mut DPWS_IN_CONNECTION) -> ()),
    )) < 0
    {
        DPWS_RemoveInConnection(connection);
        return;
    }
}

unsafe extern "system" fn DPWS_UdpReceiveCompleted(
    error: DWORD,
    mut transferred: DWORD,
    overlapped: *mut WSAOVERLAPPED,
    mut flags: DWORD,
) {
    let dpwsData: *mut DPWS_DATA = (*overlapped).hEvent as *mut DPWS_DATA;
    let mut header: *mut DPSP_MSG_HEADER;
    let mut messageBodySize: i32;
    let mut messageBody: *mut i8;

    if error != ERROR_SUCCESS {
        ERR!("WSARecv() failed\n");
        return;
    }

    messageBody = &raw mut (*dpwsData).buffer as *mut i8;
    messageBodySize = transferred as i32;
    header = core::ptr::null_mut();

    if transferred as usize
        >= core::mem::size_of::<DPSP_MSG_HEADER>() + core::mem::size_of::<DWORD>()
    {
        let signature: DWORD = *((&raw mut (*dpwsData).buffer as *mut i8)
            .add(core::mem::size_of::<DPSP_MSG_HEADER>()) as *mut DWORD);
        if signature == 0x79616c70 {
            let mut messageSize: i32;

            header = &raw mut (*dpwsData).buffer as *mut i8 as *mut DPSP_MSG_HEADER;
            messageSize = DPSP_MSG_SIZE!((*header).mixed) as i32;

            if (messageSize as usize) < core::mem::size_of::<DPSP_MSG_HEADER>() {
                ERR!("message is too short: %d\n", messageSize);
                return;
            }
            if messageSize as DWORD > transferred {
                ERR!("truncated message\n");
                return;
            }

            messageBody = (&raw mut (*dpwsData).buffer as *mut i8)
                .add(core::mem::size_of::<DPSP_MSG_HEADER>());
            messageBodySize = (messageSize as usize)
                .wrapping_sub(core::mem::size_of::<DPSP_MSG_HEADER>())
                as i32;
        }
    }

    IDirectPlaySP_HandleMessage(
        (*dpwsData).lpISP,
        messageBody as LPVOID,
        messageBodySize as DWORD,
        header as LPVOID,
    );

    if SOCKET_ERROR
        == WSARecv(
            (*dpwsData).udpSock,
            &raw mut (*dpwsData).wsaBuffer,
            1,
            &raw mut transferred,
            &raw mut flags,
            &raw mut (*dpwsData).overlapped,
            Some(
                DPWS_UdpReceiveCompleted
                    as unsafe extern "system" fn(DWORD, DWORD, *mut WSAOVERLAPPED, DWORD),
            ),
        )
    {
        if WSAGetLastError() != (WSA_IO_PENDING as i32) {
            ERR!("WSARecv() failed\n");
            return;
        }
    }
}

unsafe extern "system" fn DPWS_ThreadProc(param: *mut ::core::ffi::c_void) -> DWORD {
    let dpwsData: *mut DPWS_DATA = param as *mut DPWS_DATA;
    let mut transferred: DWORD = 0;
    let mut flags: DWORD = 0 as DWORD;

    SetThreadDescription(GetCurrentThread(), RUSTCONV_WSTR_B545AAF7E3D4.as_ptr());

    if SOCKET_ERROR == WSARecv(
        (*dpwsData).udpSock,
        core::ptr::addr_of_mut!((*dpwsData).wsaBuffer),
        1 as DWORD,
        core::ptr::addr_of_mut!(transferred),
        core::ptr::addr_of_mut!(flags),
        core::ptr::addr_of_mut!((*dpwsData).overlapped),
        Some(DPWS_UdpReceiveCompleted),
    ) {
        if WSAGetLastError() != (WSA_IO_PENDING as i32) {
            ERR!("WSARecv() failed\n");
            return 0 as DWORD;
        }
    }

    loop {
        let mut connection: *mut DPWS_IN_CONNECTION = core::ptr::null_mut::<DPWS_IN_CONNECTION>();
        let mut networkEvents: WSANETWORKEVENTS = core::mem::zeroed::<WSANETWORKEVENTS>();
        let mut events: [WSAEVENT; 2] =
            [core::ptr::null_mut::<::core::ffi::c_void>(); 2];
        let mut addr: SOCKADDR_IN = core::mem::zeroed::<SOCKADDR_IN>();
        let mut waitResult: DWORD = 0;
        let mut addrSize: ::core::ffi::c_int = 0;
        let mut sock: SOCKET = 0;

        events[0 as usize] = (*dpwsData).stopEvent;
        events[1 as usize] = (*dpwsData).acceptEvent;
        waitResult = WSAWaitForMultipleEvents(
            ARRAYSIZE!(events),
            events.as_mut_ptr(),
            (FALSE as DWORD) as BOOL,
            WSA_INFINITE as DWORD,
            (TRUE as DWORD) as BOOL,
        );
        if waitResult == WSA_WAIT_FAILED as DWORD {
            ERR!("WSAWaitForMultipleEvents() failed\n");
            break;
        }
        if waitResult == WSA_WAIT_IO_COMPLETION as DWORD {
            continue;
        }
        if waitResult == WSA_WAIT_EVENT_0 as DWORD {
            break;
        }

        if SOCKET_ERROR == WSAEnumNetworkEvents(
            (*dpwsData).tcpSock,
            (*dpwsData).acceptEvent,
            core::ptr::addr_of_mut!(networkEvents),
        ) {
            ERR!("WSAEnumNetworkEvents() failed\n");
            break;
        }

        addrSize = ::core::mem::size_of::<SOCKADDR_IN>() as ::core::ffi::c_int;
        sock = accept(
            (*dpwsData).tcpSock,
            core::ptr::addr_of_mut!(addr) as *mut SOCKADDR,
            core::ptr::addr_of_mut!(addrSize),
        );
        if sock == INVALID_SOCKET as SOCKET {
            if (WSAGetLastError()) as u32 == WSAEWOULDBLOCK as DWORD {
                continue;
            }
            ERR!("accept() failed\n");
            break;
        }

        connection = calloc(
            1 as usize,
            ::core::mem::size_of::<DPWS_IN_CONNECTION>() as usize,
        ) as *mut DPWS_IN_CONNECTION;
        if connection.is_null() {
            ERR!("failed to allocate required memory.\n");
            closesocket(sock);
            continue;
        }

        (*connection).addr = addr;
        (*connection).tcpSock = sock;
        (*connection).overlapped.hEvent = connection as HANDLE;
        (*connection).sp = (*dpwsData).lpISP as *mut IDirectPlaySP;

        list_add_tail(
            core::ptr::addr_of_mut!((*dpwsData).inConnections),
            core::ptr::addr_of_mut!((*connection).entry),
        );

        if (DPWS_TcpReceive(
            connection,
            core::ptr::addr_of_mut!((*connection).header) as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<DPSP_MSG_HEADER>() as DWORD,
            Some(DPWS_HeaderReceiveCompleted as unsafe extern "C" fn(*mut DPWS_IN_CONNECTION) -> ()),
        ) < 0 as HRESULT)
        {
            DPWS_RemoveInConnection(connection);
            continue;
        }
    }

    return 0 as DWORD;
}

unsafe extern "C" fn DPWS_Start(dpwsData: *mut DPWS_DATA) -> HRESULT {
    let mut hr: HRESULT;

    if (*dpwsData).started != 0 {
        return S_OK;
    }

    (*dpwsData).tcpSock = socket((AF_INET as i32), (SOCK_STREAM as i32), (IPPROTO_TCP) as i32);
    if (*dpwsData).tcpSock == INVALID_SOCKET {
        ERR!("socket() failed\n");
        return DPERR_UNAVAILABLE;
    }

    hr = DPWS_BindToFreePort(
        (*dpwsData).tcpSock,
        core::ptr::addr_of_mut!((*dpwsData).tcpAddr),
        DPWS_START_TCP_PORT,
        DPWS_END_TCP_PORT,
    );
    if hr < 0 {
        closesocket((*dpwsData).tcpSock);
        return hr;
    }

    if SOCKET_ERROR == listen((*dpwsData).tcpSock, (SOMAXCONN as i32)) {
        ERR!("listen() failed\n");
        closesocket((*dpwsData).tcpSock);
        return DPERR_UNAVAILABLE;
    }

    (*dpwsData).acceptEvent = WSACreateEvent();
    if (*dpwsData).acceptEvent.is_null() {
        ERR!("WSACreateEvent() failed\n");
        closesocket((*dpwsData).tcpSock);
        return DPERR_UNAVAILABLE;
    }

    if SOCKET_ERROR == WSAEventSelect((*dpwsData).tcpSock, (*dpwsData).acceptEvent, (FD_ACCEPT as i32)) {
        ERR!("WSAEventSelect() failed\n");
        WSACloseEvent((*dpwsData).acceptEvent);
        closesocket((*dpwsData).tcpSock);
        return DPERR_UNAVAILABLE;
    }

    list_init(core::ptr::addr_of_mut!((*dpwsData).inConnections));

    (*dpwsData).udpSock = socket((AF_INET as i32), (SOCK_DGRAM as i32), (IPPROTO_UDP) as i32);
    if (*dpwsData).udpSock == INVALID_SOCKET {
        ERR!("socket() failed\n");
        WSACloseEvent((*dpwsData).acceptEvent);
        closesocket((*dpwsData).tcpSock);
        return DPERR_UNAVAILABLE;
    }

    hr = DPWS_BindToFreePort(
        (*dpwsData).udpSock,
        core::ptr::addr_of_mut!((*dpwsData).udpAddr),
        DPWS_START_UDP_PORT,
        DPWS_END_UDP_PORT,
    );
    if hr < 0 {
        closesocket((*dpwsData).udpSock);
        WSACloseEvent((*dpwsData).acceptEvent);
        closesocket((*dpwsData).tcpSock);
        return hr;
    }

    (*dpwsData).overlapped.hEvent = dpwsData as HANDLE;
    (*dpwsData).wsaBuffer.len = core::mem::size_of::<[i8; 65536]>() as ULONG;
    (*dpwsData).wsaBuffer.buf = core::ptr::addr_of_mut!((*dpwsData).buffer) as *mut CHAR;

    rb_init(
        core::ptr::addr_of_mut!((*dpwsData).connections),
        Some(DPWS_CompareConnections as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int),
    );

    (*dpwsData).stopEvent = WSACreateEvent();
    if (*dpwsData).stopEvent.is_null() {
        ERR!("WSACreateEvent() failed\n");
        closesocket((*dpwsData).udpSock);
        WSACloseEvent((*dpwsData).acceptEvent);
        closesocket((*dpwsData).tcpSock);
        return DPERR_UNAVAILABLE;
    }

    InitializeCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));

    (*dpwsData).thread = CreateThread(
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        0,
        Some(DPWS_ThreadProc),
        dpwsData as PVOID,
        0,
        core::ptr::null_mut::<DWORD>(),
    );
    if (*dpwsData).thread.is_null() {
        ERR!("CreateThread() failed\n");
        DeleteCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));
        WSACloseEvent((*dpwsData).stopEvent);
        closesocket((*dpwsData).udpSock);
        WSACloseEvent((*dpwsData).acceptEvent);
        closesocket((*dpwsData).tcpSock);
        return DPERR_UNAVAILABLE;
    }

    (*dpwsData).started = (TRUE as i32);

    return S_OK;
}

unsafe extern "C" fn DPWS_Stop(dpwsData: *mut DPWS_DATA) {
    let mut outConnection2: *mut DPWS_OUT_CONNECTION = core::ptr::null_mut();
    let mut outConnection: *mut DPWS_OUT_CONNECTION = core::ptr::null_mut();
    let mut inConnection2: *mut DPWS_IN_CONNECTION = core::ptr::null_mut();
    let mut inConnection: *mut DPWS_IN_CONNECTION = core::ptr::null_mut();

    if (*dpwsData).started == 0 {
        return;
    }

    (*dpwsData).started = (FALSE as i32);

    WSASetEvent((*dpwsData).stopEvent);
    WaitForSingleObject((*dpwsData).thread, INFINITE);
    CloseHandle((*dpwsData).thread);

    outConnection = (rb_postorder_head((*dpwsData).connections.root) as *mut u8)
        .sub(core::mem::offset_of!(DPWS_OUT_CONNECTION, entry))
        as *mut DPWS_OUT_CONNECTION;
    loop {
        if outConnection.is_null() {
            break;
        }
        outConnection2 = (rb_postorder_next(core::ptr::addr_of_mut!((*outConnection).entry))
            as *mut u8)
            .sub(core::mem::offset_of!(DPWS_OUT_CONNECTION, entry))
            as *mut DPWS_OUT_CONNECTION;

        rb_remove(
            core::ptr::addr_of_mut!((*dpwsData).connections),
            core::ptr::addr_of_mut!((*outConnection).entry),
        );
        if (*outConnection).tcpSock != INVALID_SOCKET {
            closesocket((*outConnection).tcpSock);
        }
        free(outConnection as *mut core::ffi::c_void);

        outConnection = outConnection2;
    }

    inConnection = ((*dpwsData).inConnections.next as *mut u8)
        .sub(core::mem::offset_of!(DPWS_IN_CONNECTION, entry))
        as *mut DPWS_IN_CONNECTION;
    inConnection2 = ((*inConnection).entry.next as *mut u8)
        .sub(core::mem::offset_of!(DPWS_IN_CONNECTION, entry))
        as *mut DPWS_IN_CONNECTION;
    while core::ptr::addr_of_mut!((*inConnection).entry)
        != core::ptr::addr_of_mut!((*dpwsData).inConnections)
    {
        DPWS_RemoveInConnection(inConnection);
        inConnection = inConnection2;
        inConnection2 = ((*inConnection).entry.next as *mut u8)
            .sub(core::mem::offset_of!(DPWS_IN_CONNECTION, entry))
            as *mut DPWS_IN_CONNECTION;
    }

    DeleteCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));
    WSACloseEvent((*dpwsData).stopEvent);
    closesocket((*dpwsData).udpSock);
    WSACloseEvent((*dpwsData).acceptEvent);
    closesocket((*dpwsData).tcpSock);
}

unsafe extern "system" fn DPWSCB_EnumSessions(data: LPDPSP_ENUMSESSIONSDATA) -> HRESULT {
    let mut header: *mut DPSP_MSG_HEADER = (*data).lpMessage as *mut DPSP_MSG_HEADER;
    let mut dpwsData: *mut DPWS_DATA = core::ptr::null_mut();
    let mut dpwsDataSize: DWORD = 0;
    let mut addr: SOCKADDR_IN = core::mem::zeroed();
    let mut trueflag: BOOL = (TRUE) as BOOL;
    let mut sock: SOCKET = 0;
    let mut hr: HRESULT;

    hr = IDirectPlaySP_GetSPData(
        (*data).lpISP,
        &raw mut dpwsData as *mut LPVOID,
        &raw mut dpwsDataSize,
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    hr = DPWS_Start(dpwsData);
    if hr < 0 {
        return hr;
    }

    sock = socket((AF_INET as i32), (SOCK_DGRAM as i32), (IPPROTO_UDP) as i32);
    if sock == INVALID_SOCKET {
        ERR!("socket() failed\n");
        return DPERR_UNAVAILABLE;
    }

    if SOCKET_ERROR
        == setsockopt(
            sock,
            (SOL_SOCKET as i32),
            (SO_BROADCAST as i32),
            &raw mut trueflag as *const i8,
            core::mem::size_of::<BOOL>() as i32,
        )
    {
        ERR!("setsockopt() failed\n");
        closesocket(sock);
        return DPERR_UNAVAILABLE;
    }

    memset(
        header as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<DPSP_MSG_HEADER>() as size_t,
    );
    (*header).mixed = DPSP_MSG_MAKE_MIXED!((*data).dwMessageSize, DPSP_MSG_TOKEN_REMOTE);
    (*header).SockAddr.sin_family = (AF_INET as i16);
    (*header).SockAddr.sin_port = (*dpwsData).tcpAddr.sin_port;

    memset(
        &raw mut addr as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<SOCKADDR_IN>() as size_t,
    );
    addr.sin_family = (AF_INET as i16);
    addr.sin_addr.S_un.S_addr = htonl(INADDR_BROADCAST) as ULONG;
    addr.sin_port = htons((DPWS_PORT as u16)) as USHORT;

    if SOCKET_ERROR
        == sendto(
            sock,
            (*data).lpMessage as *const i8,
            (*data).dwMessageSize as i32,
            0,
            &raw mut addr as *mut SOCKADDR,
            core::mem::size_of::<SOCKADDR_IN>() as i32,
        )
    {
        ERR!("sendto() failed\n");
        closesocket(sock);
        return DPERR_UNAVAILABLE;
    }

    closesocket(sock);

    return DP_OK;
}
unsafe extern "system" fn DPWSCB_Reply(
    data: LPDPSP_REPLYDATA,
) -> HRESULT {
    // FIXME( "(%p,%p,%ld,%ld,%p) stub\n", data->lpSPMessageHeader, data->lpMessage, data->dwMessageSize, data->idNameServer, data->lpISP );
    DPERR_UNSUPPORTED
}
unsafe extern "system" fn DPWSCB_Send(
    data: LPDPSP_SENDDATA,
) -> HRESULT {
    // FIXME( "(0x%08lx,%ld,%ld,%p,%ld,%u,%p) stub\n", data->dwFlags, data->idPlayerTo, data->idPlayerFrom, data->lpMessage, data->dwMessageSize, data->bSystemMessage, data->lpISP );
    DPERR_UNSUPPORTED
}

unsafe extern "system" fn DPWSCB_AddPlayerToGroup(mut data: *mut DPSP_ADDPLAYERTOGROUPDATA) -> HRESULT {
    let mut playerConnectionRef: *mut DPWS_CONNECTION_REF = core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut groupConnectionRef: *mut DPWS_CONNECTION_REF = core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut entry: *mut rb_entry = core::ptr::null_mut::<rb_entry>();
    let mut player: *mut DPWS_PLAYER = core::ptr::null_mut::<DPWS_PLAYER>();
    let mut group: *mut DPWS_PLAYER = core::ptr::null_mut::<DPWS_PLAYER>();
    let mut playerSize: DWORD = 0;
    let mut groupSize: DWORD = 0;
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%ld,%ld,%p)\n", (*data).idPlayer, (*data).idGroup, (*data).lpISP);

    hr = IDirectPlaySP_GetSPPlayerData(
        (*data).lpISP,
        (*data).idPlayer,
        core::ptr::addr_of_mut!(player) as *mut LPVOID,
        core::ptr::addr_of_mut!(playerSize),
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirectPlaySP_GetSPPlayerData(
        (*data).lpISP,
        (*data).idGroup,
        core::ptr::addr_of_mut!(group) as *mut LPVOID,
        core::ptr::addr_of_mut!(groupSize),
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    // RB_FOR_EACH_ENTRY(playerConnectionRef, &player->connectionRefs, COMMENT_TOKEN_ECHO____, entry)
    playerConnectionRef = (rb_head((*player).connectionRefs.root) as *mut u8)
        .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
        as *mut DPWS_CONNECTION_REF;
    while playerConnectionRef
        != (core::ptr::null_mut::<u8>()
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry)))
            as *mut DPWS_CONNECTION_REF
    {
        'body: {
            entry = rb_get(
                core::ptr::addr_of_mut!((*group).connectionRefs),
                core::ptr::addr_of_mut!((*(*playerConnectionRef).connection).key) as *const ::core::ffi::c_void,
            );
            if !entry.is_null() {
                groupConnectionRef = RB_ENTRY_VALUE!(entry, DPWS_CONNECTION_REF, entry) as *mut DPWS_CONNECTION_REF;
                (*groupConnectionRef).ref_ = (*groupConnectionRef).ref_.wrapping_add(1);
                break 'body;
            }
            groupConnectionRef = calloc(
                1,
                core::mem::size_of::<DPWS_CONNECTION_REF>() as size_t,
            ) as *mut DPWS_CONNECTION_REF;
            if groupConnectionRef.is_null() {
                return DPERR_OUTOFMEMORY;
            }
            (*groupConnectionRef).ref_ = 1;
            (*groupConnectionRef).connection = (*playerConnectionRef).connection;
            rb_put(
                core::ptr::addr_of_mut!((*group).connectionRefs),
                core::ptr::addr_of_mut!((*(*groupConnectionRef).connection).key) as *const ::core::ffi::c_void,
                core::ptr::addr_of_mut!((*groupConnectionRef).entry),
            );
        }
        playerConnectionRef = (rb_next(core::ptr::addr_of_mut!((*playerConnectionRef).entry))
            as *mut u8)
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
            as *mut DPWS_CONNECTION_REF;
    }

    return DP_OK;
}
unsafe extern "system" fn DPWSCB_CreateGroup(data: *mut DPSP_CREATEGROUPDATA) -> HRESULT {
    let mut groupPlaceholder: DPWS_PLAYER = core::mem::zeroed();
    let mut group: *mut DPWS_PLAYER = core::ptr::null_mut();
    let mut groupSize: DWORD = 0;
    let mut hr: HRESULT = 0;

    hr = IDirectPlaySP_SetSPPlayerData((*data).lpISP, (*data).idGroup,
        core::ptr::addr_of_mut!(groupPlaceholder) as LPVOID,
        core::mem::size_of::<DPWS_PLAYER>() as DWORD,
        DPSET_LOCAL);
    if hr < 0 {
        return hr;
    }

    hr = IDirectPlaySP_GetSPPlayerData((*data).lpISP, (*data).idGroup,
        core::ptr::addr_of_mut!(group) as *mut LPVOID,
        core::ptr::addr_of_mut!(groupSize),
        DPSET_LOCAL);
    if hr < 0 {
        return hr;
    }

    rb_init(core::ptr::addr_of_mut!((*group).connectionRefs),
        Some(DPWS_CompareConnectionRefs as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int));

    return DP_OK;
}

unsafe extern "C" fn DPWS_GetConnection(
    dpwsData: *mut DPWS_DATA,
    addr: *mut SOCKADDR_IN,
    guaranteed: BOOL,
    connection: *mut *mut DPWS_OUT_CONNECTION,
) -> HRESULT {
    let mut key: DPWS_CONNECTION_KEY = core::mem::zeroed();
    let mut entry: *mut rb_entry;

    key.addr = *addr;
    key.guaranteed = guaranteed;

    entry = rb_get(
        core::ptr::addr_of_mut!((*dpwsData).connections),
        core::ptr::addr_of_mut!(key) as *const core::ffi::c_void,
    );
    if !entry.is_null() {
        *connection = RB_ENTRY_VALUE!(entry, DPWS_OUT_CONNECTION, entry) as *mut DPWS_OUT_CONNECTION;
        return DP_OK;
    }

    *connection = calloc(
        1,
        core::mem::size_of::<DPWS_OUT_CONNECTION>() as size_t,
    ) as *mut DPWS_OUT_CONNECTION;
    if (*connection).is_null() {
        return DPERR_OUTOFMEMORY;
    }

    (**connection).key = key;
    (**connection).tcpSock = INVALID_SOCKET;

    rb_put(
        core::ptr::addr_of_mut!((*dpwsData).connections),
        core::ptr::addr_of_mut!((**connection).key) as *const core::ffi::c_void,
        core::ptr::addr_of_mut!((**connection).entry),
    );

    return DP_OK;
}

unsafe extern "system" fn DPWSCB_CreatePlayer(data: LPDPSP_CREATEPLAYERDATA) -> HRESULT {
    let mut tcpConnectionRef: *mut DPWS_CONNECTION_REF = core::ptr::null_mut();
    let mut udpConnectionRef: *mut DPWS_CONNECTION_REF = core::ptr::null_mut();
    let mut playerPlaceholder: DPWS_PLAYER = core::mem::zeroed();
    let mut playerData: *mut DPWS_PLAYERDATA = core::ptr::null_mut();
    let mut playerDataSize: DWORD = 0;
    let mut player: *mut DPWS_PLAYER = core::ptr::null_mut();
    let mut dpwsData: *mut DPWS_DATA = core::ptr::null_mut();
    let mut dpwsDataSize: DWORD = 0;
    let mut playerSize: DWORD = 0;
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%ld,0x%08lx,%p,%p)\n", (*data).idPlayer, (*data).dwFlags, (*data).lpSPMessageHeader, (*data).lpISP);

    hr = IDirectPlaySP_GetSPData(
        (*data).lpISP,
        &raw mut dpwsData as *mut LPVOID,
        &raw mut dpwsDataSize,
        DPSET_LOCAL as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    if (*data).lpSPMessageHeader.is_null() {
        let mut playerDataPlaceholder: DPWS_PLAYERDATA = core::mem::zeroed();
        hr = IDirectPlaySP_SetSPPlayerData(
            (*data).lpISP,
            (*data).idPlayer,
            &raw mut playerDataPlaceholder as LPVOID,
            core::mem::size_of::<DPWS_PLAYERDATA>() as DWORD,
            DPSET_REMOTE as DWORD,
        );
        if hr < 0 {
            return hr;
        }
    }

    hr = IDirectPlaySP_GetSPPlayerData(
        (*data).lpISP,
        (*data).idPlayer,
        &raw mut playerData as *mut LPVOID,
        &raw mut playerDataSize,
        DPSET_REMOTE as DWORD,
    );
    if hr < 0 {
        return hr;
    }
    if playerDataSize as usize != core::mem::size_of::<DPWS_PLAYERDATA>() as usize {
        return DPERR_GENERIC;
    }

    if !(*data).lpSPMessageHeader.is_null() {
        let header: *mut DPSP_MSG_HEADER = (*data).lpSPMessageHeader as *mut DPSP_MSG_HEADER;
        if (*playerData).tcpAddr.sin_addr.S_un.S_addr == 0 {
            (*playerData).tcpAddr.sin_addr = (*header).SockAddr.sin_addr;
        }
        if (*playerData).udpAddr.sin_addr.S_un.S_addr == 0 {
            (*playerData).udpAddr.sin_addr = (*header).SockAddr.sin_addr;
        }
    } else {
        (*playerData).tcpAddr.sin_family = AF_INET as ::core::ffi::c_short;
        (*playerData).tcpAddr.sin_port = (*dpwsData).tcpAddr.sin_port;
        (*playerData).udpAddr.sin_family = AF_INET as ::core::ffi::c_short;
        (*playerData).udpAddr.sin_port = (*dpwsData).udpAddr.sin_port;
    }

    hr = IDirectPlaySP_SetSPPlayerData(
        (*data).lpISP,
        (*data).idPlayer,
        &raw mut playerPlaceholder as LPVOID,
        core::mem::size_of::<DPWS_PLAYER>() as DWORD,
        DPSET_LOCAL as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirectPlaySP_GetSPPlayerData(
        (*data).lpISP,
        (*data).idPlayer,
        &raw mut player as *mut LPVOID,
        &raw mut playerSize,
        DPSET_LOCAL as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    rb_init(
        &raw mut (*player).connectionRefs,
        Some(
            DPWS_CompareConnectionRefs
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const rb_entry,
                ) -> ::core::ffi::c_int,
        ),
    );

    if (*data).dwFlags & (DPLAYI_PLAYER_PLAYERLOCAL as DWORD) != 0 {
        return DP_OK;
    }

    tcpConnectionRef = calloc(
        1 as size_t,
        core::mem::size_of::<DPWS_CONNECTION_REF>() as size_t,
    ) as *mut DPWS_CONNECTION_REF;
    if tcpConnectionRef.is_null() {
        free(player as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }

    (*tcpConnectionRef).ref_ = 1 as ULONG;

    hr = DPWS_GetConnection(
        dpwsData,
        &raw mut (*playerData).tcpAddr,
        TRUE as BOOL,
        &raw mut (*tcpConnectionRef).connection,
    );
    if hr < 0 {
        free(tcpConnectionRef as *mut ::core::ffi::c_void);
        free(player as *mut ::core::ffi::c_void);
        return hr;
    }

    udpConnectionRef = calloc(
        1 as size_t,
        core::mem::size_of::<DPWS_CONNECTION_REF>() as size_t,
    ) as *mut DPWS_CONNECTION_REF;
    if udpConnectionRef.is_null() {
        free(tcpConnectionRef as *mut ::core::ffi::c_void);
        free(player as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }

    (*udpConnectionRef).ref_ = 1 as ULONG;

    hr = DPWS_GetConnection(
        dpwsData,
        &raw mut (*playerData).udpAddr,
        FALSE as BOOL,
        &raw mut (*udpConnectionRef).connection,
    );
    if hr < 0 {
        free(udpConnectionRef as *mut ::core::ffi::c_void);
        free(tcpConnectionRef as *mut ::core::ffi::c_void);
        free(player as *mut ::core::ffi::c_void);
        return hr;
    }

    rb_put(
        &raw mut (*player).connectionRefs,
        &raw mut (*(*tcpConnectionRef).connection).key as *const ::core::ffi::c_void,
        &raw mut (*tcpConnectionRef).entry,
    );
    rb_put(
        &raw mut (*player).connectionRefs,
        &raw mut (*(*udpConnectionRef).connection).key as *const ::core::ffi::c_void,
        &raw mut (*udpConnectionRef).entry,
    );

    return DP_OK;
}

unsafe extern "system" fn DPWSCB_DeleteGroup(data: *mut DPSP_DELETEGROUPDATA) -> HRESULT {
    let mut connectionRef2: *mut DPWS_CONNECTION_REF =
        ::core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut connectionRef: *mut DPWS_CONNECTION_REF =
        ::core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut group: *mut DPWS_PLAYER = ::core::ptr::null_mut::<DPWS_PLAYER>();
    let mut groupSize: DWORD = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%ld,0x%08lx,%p)\n", (*data).idGroup, (*data).dwFlags, (*data).lpISP);
    hr = IDirectPlaySP_GetSPPlayerData(
        (*data).lpISP,
        (*data).idGroup,
        &raw mut group as *mut LPVOID,
        &raw mut groupSize,
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }
    connectionRef = (rb_postorder_head((*group).connectionRefs.root) as *mut ::core::ffi::c_char)
        .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
        as *mut DPWS_CONNECTION_REF;
    while connectionRef
        != ::core::ptr::null_mut::<::core::ffi::c_char>()
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
            as *mut DPWS_CONNECTION_REF
        && {
            connectionRef2 = (rb_postorder_next(&raw mut (*connectionRef).entry)
                as *mut ::core::ffi::c_char)
                .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
                as *mut DPWS_CONNECTION_REF;
            !connectionRef2.is_null() || 1 as ::core::ffi::c_int != 0
        }
    {
        rb_remove(
            &raw mut (*group).connectionRefs,
            &raw mut (*connectionRef).entry,
        );
        free(connectionRef as *mut ::core::ffi::c_void);
        connectionRef = connectionRef2;
    }
    return DP_OK;
}
unsafe extern "system" fn DPWSCB_DeletePlayer(mut data: LPDPSP_DELETEPLAYERDATA) -> HRESULT {
    let mut connectionRef2: *mut DPWS_CONNECTION_REF =
        ::core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut connectionRef: *mut DPWS_CONNECTION_REF =
        ::core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut player: *mut DPWS_PLAYER = ::core::ptr::null_mut::<DPWS_PLAYER>();
    let mut playerSize: DWORD = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%ld,0x%08lx,%p)\n", (*data).idPlayer, (*data).dwFlags, (*data).lpISP);
    hr = (*(*(*data).lpISP).lpVtbl)
        .GetSPPlayerData
        .unwrap_unchecked()(
        (*data).lpISP,
        (*data).idPlayer,
        &raw mut player as *mut LPVOID,
        &raw mut playerSize,
        DPSET_LOCAL as DWORD,
    );
    if hr < 0 {
        return hr;
    }
    let __sentinel: *mut DPWS_CONNECTION_REF = ::core::ptr::null_mut::<u8>()
        .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
        as *mut DPWS_CONNECTION_REF;
    connectionRef = (rb_postorder_head((*player).connectionRefs.root) as *mut u8)
        .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
        as *mut DPWS_CONNECTION_REF;
    while connectionRef != __sentinel {
        connectionRef2 = (rb_postorder_next(&raw mut (*connectionRef).entry) as *mut u8)
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
            as *mut DPWS_CONNECTION_REF;
        rb_remove(
            &raw mut (*player).connectionRefs,
            &raw mut (*connectionRef).entry,
        );
        free(connectionRef as *mut ::core::ffi::c_void);
        connectionRef = connectionRef2;
    }
    return DP_OK;
}
unsafe extern "system" fn DPWSCB_GetAddress(
    data: LPDPSP_GETADDRESSDATA,
) -> HRESULT {
    // FIXME( "(%ld,0x%08lx,%p,%p,%p) stub\n", data->idPlayer, data->dwFlags, data->lpAddress, data->lpdwAddressSize, data->lpISP );
    DPERR_UNSUPPORTED
}
unsafe extern "system" fn DPWSCB_GetCaps(mut data: LPDPSP_GETCAPSDATA) -> HRESULT {
    WINE_TRACE!("(%ld,%p,0x%08lx,%p)\n", (*data).idPlayer, (*data).lpCaps, (*data).dwFlags, (*data).lpISP);

    (*(*data).lpCaps).dwFlags = (DPCAPS_ASYNCSUPPORTED
        | DPCAPS_GUARANTEEDOPTIMIZED
        | DPCAPS_GUARANTEEDSUPPORTED) as DWORD;

    (*(*data).lpCaps).dwMaxQueueSize = DPWS_MAXQUEUESIZE as DWORD;
    (*(*data).lpCaps).dwHundredBaud = DPWS_HUNDREDBAUD as DWORD;
    (*(*data).lpCaps).dwLatency = DPWS_LATENCY as DWORD;
    (*(*data).lpCaps).dwMaxLocalPlayers = DPWS_MAXLOCALPLAYERS as DWORD;
    (*(*data).lpCaps).dwHeaderLength = ::core::mem::size_of::<DPSP_MSG_HEADER>() as DWORD;
    (*(*data).lpCaps).dwTimeout = DPWS_TIMEOUT as DWORD;

    if (*data).dwFlags & DPGETCAPS_GUARANTEED as DWORD != 0 {
        (*(*data).lpCaps).dwMaxBufferSize = DPWS_GUARANTEED_MAXBUFFERSIZE as DWORD;
        (*(*data).lpCaps).dwMaxPlayers = DPWS_GUARANTEED_MAXPLAYERS as DWORD;
    } else {
        (*(*data).lpCaps).dwMaxBufferSize = DPWS_MAXBUFFERSIZE as DWORD;
        (*(*data).lpCaps).dwMaxPlayers = DPWS_MAXPLAYERS as DWORD;
    }

    return DP_OK as HRESULT;
}
unsafe extern "system" fn DPWSCB_Open(data: LPDPSP_OPENDATA) -> HRESULT {
    let header: *mut DPSP_MSG_HEADER = (*data).lpSPMessageHeader as *mut DPSP_MSG_HEADER;
    let mut nameserverAddr: SOCKADDR_IN = core::mem::zeroed();
    let mut dpwsData: *mut DPWS_DATA = core::ptr::null_mut();
    let mut dpwsDataSize: DWORD = 0;
    let mut hr: HRESULT;

    if (*data).bCreate != 0 {
        return DPERR_UNSUPPORTED;
    }

    hr = IDirectPlaySP_GetSPData(
        (*data).lpISP,
        core::ptr::addr_of_mut!(dpwsData) as *mut LPVOID,
        core::ptr::addr_of_mut!(dpwsDataSize),
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    hr = DPWS_Start(dpwsData);
    if hr < 0 {
        return hr;
    }

    memset(
        core::ptr::addr_of_mut!(nameserverAddr) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<SOCKADDR_IN>(),
    );
    nameserverAddr.sin_family = (AF_INET as u16) as i16;
    nameserverAddr.sin_addr = (*header).SockAddr.sin_addr;
    nameserverAddr.sin_port = (*header).SockAddr.sin_port;

    rb_init(
        core::ptr::addr_of_mut!((*dpwsData).nameserver.connectionRefs),
        Some(
            DPWS_CompareConnectionRefs
                as unsafe extern "C" fn(
                    *const core::ffi::c_void,
                    *const rb_entry,
                ) -> core::ffi::c_int,
        ),
    );

    hr = DPWS_GetConnection(
        dpwsData,
        core::ptr::addr_of_mut!(nameserverAddr),
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!((*dpwsData).nameserverConnectionRef.connection),
    );
    if hr < 0 {
        return hr;
    }

    rb_put(
        core::ptr::addr_of_mut!((*dpwsData).nameserver.connectionRefs),
        core::ptr::addr_of_mut!((*(*dpwsData).nameserverConnectionRef.connection).key)
            as *const core::ffi::c_void,
        core::ptr::addr_of_mut!((*dpwsData).nameserverConnectionRef.entry),
    );

    return DP_OK;
}

unsafe extern "system" fn DPWSCB_RemovePlayerFromGroup(
    mut data: *mut DPSP_REMOVEPLAYERFROMGROUPDATA,
) -> HRESULT {
    let mut playerConnectionRef: *mut DPWS_CONNECTION_REF =
        ::core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut groupConnectionRef: *mut DPWS_CONNECTION_REF =
        ::core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut entry: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    let mut player: *mut DPWS_PLAYER = ::core::ptr::null_mut::<DPWS_PLAYER>();
    let mut group: *mut DPWS_PLAYER = ::core::ptr::null_mut::<DPWS_PLAYER>();
    let mut playerSize: DWORD = 0;
    let mut groupSize: DWORD = 0;
    let mut hr: HRESULT = 0;

    hr = IDirectPlaySP_GetSPPlayerData(
        (*data).lpISP,
        (*data).idPlayer,
        &raw mut player as *mut LPVOID,
        &raw mut playerSize,
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirectPlaySP_GetSPPlayerData(
        (*data).lpISP,
        (*data).idGroup,
        &raw mut group as *mut LPVOID,
        &raw mut groupSize,
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    playerConnectionRef = (rb_head((*player).connectionRefs.root) as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulonglong as isize))
        as *mut DPWS_CONNECTION_REF;
    while !playerConnectionRef.is_null() {
        'body: {
            entry = rb_get(
                &raw mut (*group).connectionRefs,
                &raw mut (*(*playerConnectionRef).connection).key as *const ::core::ffi::c_void,
            );
            if entry.is_null() {
                break 'body;
            }
            groupConnectionRef = (entry as *mut ::core::ffi::c_char)
                .offset(-(0 as ::core::ffi::c_ulonglong as isize))
                as *mut DPWS_CONNECTION_REF;
            (*groupConnectionRef).ref_ = (*groupConnectionRef).ref_.wrapping_sub(1);
            if (*groupConnectionRef).ref_ != 0 {
                break 'body;
            }
            // Diverges from the C, which removes the ref from `player->connectionRefs`: it
            // was found by rb_get in the GROUP's tree two statements up, so unlinking it from
            // the player's tree -- the tree this very loop walks -- rewires nodes the entry is
            // not part of, and the ref stays dangling in the group's tree after the free.
            rb_remove(
                &raw mut (*group).connectionRefs,
                &raw mut (*groupConnectionRef).entry,
            );
            free(groupConnectionRef as *mut ::core::ffi::c_void);
        }
        playerConnectionRef = (rb_next(
            &raw mut (*playerConnectionRef).entry,
        ) as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulonglong as isize))
            as *mut DPWS_CONNECTION_REF;
    }

    return DP_OK;
}

unsafe extern "system" fn DPWSCB_CloseEx(data: LPDPSP_CLOSEDATA) -> HRESULT {
    let mut dpwsData: *mut DPWS_DATA = core::ptr::null_mut();
    let mut dpwsDataSize: DWORD = 0;
    let mut hr: HRESULT = 0;

    hr = IDirectPlaySP_GetSPData(
        (*data).lpISP,
        core::ptr::addr_of_mut!(dpwsData) as *mut LPVOID,
        core::ptr::addr_of_mut!(dpwsDataSize),
        DPSET_LOCAL,
    );
    if (hr) < 0 {
        return hr;
    }

    DPWS_Stop(dpwsData);

    return DP_OK;
}

unsafe extern "system" fn DPWSCB_ShutdownEx(data: LPDPSP_SHUTDOWNDATA) -> HRESULT {
    let mut dpwsData: *mut DPWS_DATA = core::ptr::null_mut();
    let mut dpwsDataSize: DWORD = 0;
    let mut hr: HRESULT;

    hr = IDirectPlaySP_GetSPData(
        (*data).lpISP,
        core::ptr::addr_of_mut!(dpwsData) as *mut LPVOID,
        core::ptr::addr_of_mut!(dpwsDataSize),
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    DPWS_Stop(dpwsData);

    WSACleanup();

    return DP_OK;
}
unsafe extern "system" fn DPWSCB_GetAddressChoices(
    data: LPDPSP_GETADDRESSCHOICESDATA,
) -> HRESULT {
    // FIXME( "(%p,%p,%p) stub\n", data->lpAddress, data->lpdwAddressSize, data->lpISP );
    DPERR_UNSUPPORTED
}

unsafe extern "C" fn DPWS_SendImpl(
    mut dpwsData: *mut DPWS_DATA,
    mut player: *mut DPWS_PLAYER,
    mut buffers: *mut SGBUFFER,
    mut bufferCount: DWORD,
    mut messageSize: DWORD,
    mut guaranteed: BOOL,
    mut system: BOOL,
) -> HRESULT {
    let mut connectionRef: *mut DPWS_CONNECTION_REF = core::ptr::null_mut::<DPWS_CONNECTION_REF>();
    let mut header: DPSP_MSG_HEADER = core::mem::zeroed();
    let mut sendResult: HRESULT = 0;
    let reactos_build: bool = true;

    if guaranteed != 0 || system != 0 {
        header.mixed = DPSP_MSG_MAKE_MIXED!(messageSize, DPSP_MSG_TOKEN_REMOTE);
        header.SockAddr.sin_family = (AF_INET as i16);
        header.SockAddr.sin_port = (*dpwsData).tcpAddr.sin_port;

        (*buffers.offset(0 as isize)).pData =
            core::ptr::addr_of_mut!(header) as *mut ::core::ffi::c_uchar as PUCHAR;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));

    if guaranteed != 0 {
        connectionRef = (rb_head((*player).connectionRefs.root) as *mut ::core::ffi::c_char)
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
            as *mut DPWS_CONNECTION_REF;
        while connectionRef
            != ::core::ptr::null_mut::<::core::ffi::c_char>()
                .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
                as *mut DPWS_CONNECTION_REF
        {
            let mut connection: *mut DPWS_OUT_CONNECTION = (*connectionRef).connection;
            if !((*connection).key.guaranteed == 0) {
                if !((*connection).tcpSock != INVALID_SOCKET) {
                    (*connection).tcpSock = socket(
                        (AF_INET as i32),
                        (SOCK_STREAM as i32),
                        (IPPROTO_TCP) as i32,
                    );
                    if (*connection).tcpSock == INVALID_SOCKET {
                        ERR!("socket() failed\n");
                        LeaveCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));
                        return DPERR_UNAVAILABLE;
                    }
                    if SOCKET_ERROR
                        == connect(
                            (*connection).tcpSock,
                            core::ptr::addr_of_mut!((*connection).key.addr) as *mut SOCKADDR,
                            core::mem::size_of::<SOCKADDR_IN>() as ::core::ffi::c_int,
                        )
                    {
                        ERR!("connect() failed\n");
                        closesocket((*connection).tcpSock);
                        (*connection).tcpSock = INVALID_SOCKET;
                        LeaveCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));
                        return DPERR_UNAVAILABLE;
                    }
                }
            }
            connectionRef = (rb_next(core::ptr::addr_of_mut!((*connectionRef).entry))
                as *mut ::core::ffi::c_char)
                .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
                as *mut DPWS_CONNECTION_REF;
        }
    }

    sendResult = DP_OK;

    connectionRef = (rb_head((*player).connectionRefs.root) as *mut ::core::ffi::c_char)
        .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
        as *mut DPWS_CONNECTION_REF;
    while connectionRef
        != ::core::ptr::null_mut::<::core::ffi::c_char>()
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
            as *mut DPWS_CONNECTION_REF
    {
        let mut connection_0: *mut DPWS_OUT_CONNECTION = (*connectionRef).connection;
        let mut transferred: DWORD = 0;
        if !((*connection_0).key.guaranteed != guaranteed) {
            if guaranteed != 0 {
                if SOCKET_ERROR
                    == WSASend(
                        (*connection_0).tcpSock,
                        buffers as LPWSABUF,
                        bufferCount,
                        core::ptr::addr_of_mut!(transferred),
                        0,
                        core::ptr::addr_of_mut!((*connection_0).overlapped),
                        None,
                    )
                {
                    if WSAGetLastError() != (WSA_IO_PENDING as i32) {
                        ERR!("WSASend() failed\n");
                        LeaveCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));
                        return DPERR_UNAVAILABLE;
                    }
                }
            } else if SOCKET_ERROR
                == WSASendTo(
                    (*dpwsData).udpSock,
                    buffers as LPWSABUF,
                    bufferCount,
                    core::ptr::addr_of_mut!(transferred),
                    0,
                    core::ptr::addr_of_mut!((*connection_0).key.addr) as *mut SOCKADDR,
                    core::mem::size_of::<SOCKADDR_IN>() as ::core::ffi::c_int,
                    core::ptr::addr_of_mut!((*connection_0).overlapped),
                    None,
                )
            {
                if WSAGetLastError() != (WSA_IO_PENDING as i32) {
                    ERR!("WSASendTo() failed\n");
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));
                    return DPERR_UNAVAILABLE;
                }
            }
        }
        connectionRef = (rb_next(core::ptr::addr_of_mut!((*connectionRef).entry))
            as *mut ::core::ffi::c_char)
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
            as *mut DPWS_CONNECTION_REF;
    }

    connectionRef = (rb_head((*player).connectionRefs.root) as *mut ::core::ffi::c_char)
        .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
        as *mut DPWS_CONNECTION_REF;
    while connectionRef
        != ::core::ptr::null_mut::<::core::ffi::c_char>()
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
            as *mut DPWS_CONNECTION_REF
    {
        let mut connection_1: *mut DPWS_OUT_CONNECTION = (*connectionRef).connection;
        let mut transferred_0: DWORD = 0;
        let mut flags: DWORD = 0;
        let mut sock: SOCKET = 0;
        if !((*connection_1).key.guaranteed != guaranteed) {
            sock = if guaranteed != 0 {
                (*connection_1).tcpSock
            } else {
                (*dpwsData).udpSock
            };
            let ok: BOOL = if reactos_build {
                WSAGetOverlappedResult(
                    sock,
                    core::ptr::addr_of_mut!((*connection_1).overlapped),
                    core::ptr::addr_of_mut!(transferred_0),
                    (TRUE) as BOOL,
                    core::ptr::addr_of_mut!(flags),
                )
            } else {
                WSAGetOverlappedResult(
                    sock,
                    core::ptr::addr_of_mut!((*connection_1).overlapped),
                    core::ptr::addr_of_mut!(transferred_0),
                    (TRUE) as BOOL,
                    core::ptr::null_mut(),
                )
            };
            if ok == 0 {
                ERR!("WSAGetOverlappedResult() failed\n");
                sendResult = DPERR_UNAVAILABLE;
            } else if guaranteed != 0 && transferred_0 < messageSize {
                ERR!("lost connection\n");
                closesocket((*connection_1).tcpSock);
                (*connection_1).tcpSock = INVALID_SOCKET;
                sendResult = DPERR_CONNECTIONLOST;
            }
        }
        connectionRef = (rb_next(core::ptr::addr_of_mut!((*connectionRef).entry))
            as *mut ::core::ffi::c_char)
            .wrapping_sub(core::mem::offset_of!(DPWS_CONNECTION_REF, entry))
            as *mut DPWS_CONNECTION_REF;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*dpwsData).sendCs));

    return sendResult;
}

unsafe extern "system" fn DPWSCB_SendEx(data: LPDPSP_SENDEXDATA) -> HRESULT {
    let mut player: *mut DPWS_PLAYER = core::ptr::null_mut();
    let mut dpwsData: *mut DPWS_DATA = core::ptr::null_mut();
    let mut dpwsDataSize: DWORD = 0;
    let mut hr: HRESULT = 0;

    TRACE!(
        "(%p,0x%08lx,%ld,%ld,%p,%ld,%ld,%ld,%ld,%p,%p,%u)\n",
        (*data).lpISP,
        (*data).dwFlags,
        (*data).idPlayerTo,
        (*data).idPlayerFrom,
        (*data).lpSendBuffers,
        (*data).cBuffers,
        (*data).dwMessageSize,
        (*data).dwPriority,
        (*data).dwTimeout,
        (*data).lpDPContext,
        (*data).lpdwSPMsgID,
        (*data).bSystemMessage
    );

    if ((*data).dwFlags & DPSEND_ASYNC) != 0 {
        FIXME!("asynchronous send is not yet supported\n");
        return DPERR_UNSUPPORTED;
    }

    hr = IDirectPlaySP_GetSPData(
        (*data).lpISP,
        core::ptr::addr_of_mut!(dpwsData) as *mut LPVOID,
        core::ptr::addr_of_mut!(dpwsDataSize),
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    if (*data).idPlayerTo != 0 {
        let mut playerSize: DWORD = 0;
        hr = IDirectPlaySP_GetSPPlayerData(
            (*data).lpISP,
            (*data).idPlayerTo,
            core::ptr::addr_of_mut!(player) as *mut LPVOID,
            core::ptr::addr_of_mut!(playerSize),
            DPSET_LOCAL,
        );
        if hr < 0 {
            return hr;
        }
    } else {
        player = core::ptr::addr_of_mut!((*dpwsData).nameserver);
    }

    return DPWS_SendImpl(
        dpwsData,
        player,
        (*data).lpSendBuffers as *mut SGBUFFER,
        (*data).cBuffers,
        (*data).dwMessageSize,
        (((*data).dwFlags & DPSEND_GUARANTEED) != 0) as BOOL,
        (*data).bSystemMessage,
    );
}

unsafe extern "system" fn DPWSCB_SendToGroupEx(data: LPDPSP_SENDTOGROUPEXDATA) -> HRESULT {
    let mut dpwsData: *mut DPWS_DATA = core::ptr::null_mut();
    let mut group: *mut DPWS_PLAYER = core::ptr::null_mut();
    let mut dpwsDataSize: DWORD = 0;
    let mut groupSize: DWORD = 0;
    let mut hr: HRESULT = 0;

    if ((*data).dwFlags & DPSEND_ASYNC) != 0 {
        return DPERR_UNSUPPORTED;
    }

    hr = IDirectPlaySP_GetSPData(
        (*data).lpISP,
        core::ptr::addr_of_mut!(dpwsData) as *mut LPVOID,
        core::ptr::addr_of_mut!(dpwsDataSize),
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirectPlaySP_GetSPPlayerData(
        (*data).lpISP,
        (*data).idGroupTo,
        core::ptr::addr_of_mut!(group) as *mut LPVOID,
        core::ptr::addr_of_mut!(groupSize),
        DPSET_LOCAL,
    );
    if hr < 0 {
        return hr;
    }

    return DPWS_SendImpl(
        dpwsData,
        group,
        (*data).lpSendBuffers as *mut SGBUFFER,
        (*data).cBuffers,
        (*data).dwMessageSize,
        (((*data).dwFlags & DPSEND_GUARANTEED) != 0) as BOOL,
        (FALSE) as BOOL,
    );
}
unsafe extern "system" fn DPWSCB_Cancel(
    data: LPDPSP_CANCELDATA,
) -> HRESULT {
    // FIXME( "(%p,0x%08lx,%p,%ld,0x%08lx,0x%08lx) stub\n", data->lpISP, data->dwFlags, data->lprglpvSPMsgID, data->cSPMsgID, data->dwMinPriority, data->dwMaxPriority );
    DPERR_UNSUPPORTED
}
unsafe extern "system" fn DPWSCB_GetMessageQueue(
    data: LPDPSP_GETMESSAGEQUEUEDATA,
) -> HRESULT {
    // FIXME( "(%p,0x%08lx,%ld,%ld,%p,%p) stub\n", data->lpISP, data->dwFlags, data->idFrom, data->idTo, data->lpdwNumMsgs, data->lpdwNumBytes );
    DPERR_UNSUPPORTED
}

unsafe extern "C" fn setup_callbacks(lpCB: LPDPSP_SPCALLBACKS) {
    (*lpCB).EnumSessions = Some(DPWSCB_EnumSessions);
    (*lpCB).Reply = Some(DPWSCB_Reply);
    (*lpCB).Send = Some(DPWSCB_Send);
    (*lpCB).AddPlayerToGroup = Some(DPWSCB_AddPlayerToGroup);
    (*lpCB).CreateGroup = Some(DPWSCB_CreateGroup);
    (*lpCB).CreatePlayer = Some(DPWSCB_CreatePlayer);
    (*lpCB).DeleteGroup = Some(DPWSCB_DeleteGroup);
    (*lpCB).DeletePlayer = Some(DPWSCB_DeletePlayer);
    (*lpCB).GetAddress = Some(DPWSCB_GetAddress);
    (*lpCB).GetCaps = Some(DPWSCB_GetCaps);
    (*lpCB).Open = Some(DPWSCB_Open);
    (*lpCB).RemovePlayerFromGroup = Some(DPWSCB_RemovePlayerFromGroup);
    (*lpCB).CloseEx = Some(DPWSCB_CloseEx);
    (*lpCB).ShutdownEx = Some(DPWSCB_ShutdownEx);
    (*lpCB).GetAddressChoices = Some(DPWSCB_GetAddressChoices);
    (*lpCB).SendEx = Some(DPWSCB_SendEx);
    (*lpCB).SendToGroupEx = Some(DPWSCB_SendToGroupEx);
    (*lpCB).Cancel = Some(DPWSCB_Cancel);
    (*lpCB).GetMessageQueue = Some(DPWSCB_GetMessageQueue);
    (*lpCB).Close = None;
    (*lpCB).SendToGroup = None;
    (*lpCB).Shutdown = None;
}

#[no_mangle]
pub unsafe extern "system" fn SPInit(lpspData: LPSPINITDATA) -> HRESULT {
    let mut wsaData: WSADATA = core::mem::zeroed();
    let mut dpwsData: DPWS_DATA = core::mem::zeroed();

    /* We only support TCP/IP service */
    if IsEqualGUID!((*lpspData).lpGuid, core::ptr::addr_of!(DPSPGUID_TCPIP)) == false {
        return DPERR_UNAVAILABLE;
    }

    /* Assign callback functions */
    setup_callbacks((*lpspData).lpCB);

    /* Load Winsock 2.0 DLL */
    if WSAStartup(
        MAKEWORD!(2, 0),
        core::ptr::addr_of_mut!(wsaData),
    ) != 0
    {
        ERR!("WSAStartup() failed\n");
        return DPERR_UNAVAILABLE;
    }

    /* Initialize internal data */
    memset(
        core::ptr::addr_of_mut!(dpwsData) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<DPWS_DATA>() as size_t,
    );
    dpwsData.lpISP = (*lpspData).lpISP;
    IDirectPlaySP_SetSPData(
        (*lpspData).lpISP,
        (core::ptr::addr_of_mut!(dpwsData)).cast(),
        core::mem::size_of::<DPWS_DATA>() as DWORD,
        DPSET_LOCAL,
    );

    /* dplay needs to know the size of the header */
    (*lpspData).dwSPHeaderSize = core::mem::size_of::<DPSP_MSG_HEADER>() as DWORD;

    return DP_OK;
}
