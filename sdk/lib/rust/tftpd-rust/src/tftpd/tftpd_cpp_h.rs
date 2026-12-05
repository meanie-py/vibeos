use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static mut serviceName: [i8; 11] = unsafe { core::mem::transmute::<[u8; 11], [i8; 11]>(*b"TFTPServer\0") };
pub static mut displayName: [i8; 32] = unsafe { core::mem::transmute::<[u8; 32], [i8; 32]>(*b"Open TFTP Server, MultiThreaded\0") };
pub static mut sVersion: [i8; 63] = unsafe { core::mem::transmute::<[u8; 63], [i8; 63]>(*b"Open TFTP Server MultiThreaded Version 1.64 Windows Built 2001\0") };
pub static mut iniFile: [i8; 260] = [0; 260];
pub static mut logFile: [i8; 260] = [0; 260];
pub static mut lnkFile: [i8; 260] = [0; 260];
pub static mut tempbuff: [i8; 256] = [0; 256];
pub static mut extbuff: [i8; 260] = [0; 260];
pub static mut logBuff: [i8; 512] = [0; 512];
pub static mut fileSep: i8 = b'\\' as i8;
pub static mut notFileSep: i8 = b'/' as i8;
pub static mut blksize: u16 = 65464;
pub static mut verbatim: i8 = 0;
pub static mut timeout: u16 = 3;
pub static mut loggingDay: u16 = 0;
pub static mut tEvent: HANDLE = core::ptr::null_mut();
pub static mut cEvent: HANDLE = core::ptr::null_mut();
pub static mut sEvent: HANDLE = core::ptr::null_mut();
pub static mut lEvent: HANDLE = core::ptr::null_mut();
pub static mut currentServer: u8 = u8::MAX;
pub static mut totalThreads: u16 = 0;
pub static mut minThreads: u16 = 1;
pub static mut activeThreads: u16 = 0;
pub static mut serviceStatus: SERVICE_STATUS = unsafe { core::mem::zeroed() };
pub static mut serviceStatusHandle: SERVICE_STATUS_HANDLE = core::ptr::null_mut();
pub static mut stopServiceEvent: HANDLE = core::ptr::null_mut();
#[no_mangle]
pub unsafe extern "system" fn ServiceControlHandler(controlCode: DWORD) {
    'sw: {
        if controlCode == SERVICE_CONTROL_INTERROGATE {
            break 'sw;
        } else if controlCode == SERVICE_CONTROL_SHUTDOWN || controlCode == SERVICE_CONTROL_STOP {
            serviceStatus.dwCurrentState = SERVICE_STOP_PENDING;
            SetServiceStatus(serviceStatusHandle, core::ptr::addr_of_mut!(serviceStatus));

            SetEvent(stopServiceEvent);
            return;
        } else if controlCode == SERVICE_CONTROL_PAUSE {
            break 'sw;
        } else if controlCode == SERVICE_CONTROL_CONTINUE {
            break 'sw;
        } else {
            if controlCode >= 128 && controlCode <= 255 {
                break 'sw;
            } else {
                break 'sw;
            }
        }
    }

    SetServiceStatus(serviceStatusHandle, core::ptr::addr_of_mut!(serviceStatus));
}
#[no_mangle]
pub unsafe extern "system" fn ServiceMain(arg0: DWORD, arg1: *mut *mut TCHAR) {
    serviceStatus.dwServiceType = SERVICE_WIN32;
    serviceStatus.dwCurrentState = SERVICE_STOPPED;
    serviceStatus.dwControlsAccepted = 0;
    serviceStatus.dwWin32ExitCode = NO_ERROR;
    serviceStatus.dwServiceSpecificExitCode = NO_ERROR;
    serviceStatus.dwCheckPoint = 0;
    serviceStatus.dwWaitHint = 0;

    serviceStatusHandle = RegisterServiceCtrlHandler(addr_of_mut!(serviceName) as *mut i8, Some(ServiceControlHandler));

    if !serviceStatusHandle.is_null() {
        serviceStatus.dwCurrentState = SERVICE_START_PENDING;
        SetServiceStatus(serviceStatusHandle, addr_of_mut!(serviceStatus));

        // init
        verbatim = false as _;

        if _beginthread(Some(init), 0, core::ptr::null_mut()) == 0 {
            if cfig.logLevel != 0 {
                sprintf(addr_of_mut!(logBuff) as *mut i8, b"Thread Creation Failed\0".as_ptr() as *const i8);
                logMess__1(addr_of_mut!(logBuff) as *mut i8, 1);
            }
            exit(-1);
        }

        let mut readfds: fd_set = core::mem::zeroed();
        let mut tv: timeval = core::mem::zeroed();
        tv.tv_sec = 20;
        tv.tv_usec = 0;

        stopServiceEvent = CreateEvent(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null());

        serviceStatus.dwControlsAccepted |= (SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN);
        serviceStatus.dwCurrentState = SERVICE_RUNNING;
        SetServiceStatus(serviceStatusHandle, addr_of_mut!(serviceStatus));

        loop {
            'body: {
                network.busy = false as _;

                if network.tftpConn[0 as usize].ready == false || network.ready == false {
                    Sleep(1000);
                    break 'body;
                }

                FD_ZERO!(addr_of_mut!(readfds));

                let mut i: i32 = 0;
                while i < (MAX_SERVERS as i32) && network.tftpConn[i as usize].ready != false {
                    FD_SET!(network.tftpConn[i as usize].sock, addr_of_mut!(readfds));
                    i += 1;
                }

                let mut fdsReady: i32 = select((network.maxFD) as i32, addr_of_mut!(readfds), core::ptr::null_mut(), core::ptr::null_mut(), addr_of_mut!(tv));

                let mut i: i32 = 0;
                while fdsReady > 0 && i < (MAX_SERVERS as i32) && network.tftpConn[i as usize].ready != false {
                    if network.ready != false {
                        network.busy = true as _;

                        if FD_ISSET!(network.tftpConn[i as usize].sock, addr_of_mut!(readfds)) != 0 {
                            WaitForSingleObject(sEvent, INFINITE);

                            currentServer = i as _;

                            if totalThreads == 0 || activeThreads >= totalThreads {
                                _beginthread(
                                    Some(processRequest),                 // thread function
                                    0,         // default security attributes
                                    core::ptr::null_mut()           // argument to thread function
                                );
                            }

                            SetEvent(tEvent);
                            WaitForSingleObject(sEvent, INFINITE);
                            fdsReady -= 1;
                            SetEvent(sEvent);
                        }
                    }
                    i += 1;
                }
            }
            if !(WaitForSingleObject(stopServiceEvent, 0) == WAIT_TIMEOUT) {
                break;
            }
        }

        serviceStatus.dwCurrentState = SERVICE_STOP_PENDING;
        SetServiceStatus(serviceStatusHandle, addr_of_mut!(serviceStatus));

        sprintf(addr_of_mut!(logBuff) as *mut i8, b"Closing Network Connections...\0".as_ptr() as *const i8);
        logMess__1(addr_of_mut!(logBuff) as *mut i8, 1);

        closeConn();

        WSACleanup();

        sprintf(addr_of_mut!(logBuff) as *mut i8, b"TFTP Server Stopped !\n\0".as_ptr() as *const i8);
        logMess__1(addr_of_mut!(logBuff) as *mut i8, 1);

        if !cfig.logfile.is_null() {
            fclose(cfig.logfile);
            cfig.logfile = core::ptr::null_mut();
        }

        serviceStatus.dwControlsAccepted &= !(SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN);
        serviceStatus.dwCurrentState = SERVICE_STOPPED;
        SetServiceStatus(serviceStatusHandle, addr_of_mut!(serviceStatus));
        CloseHandle(stopServiceEvent);
        stopServiceEvent = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn runService() {
    let mut serviceTable: [SERVICE_TABLE_ENTRY; 2] = [
        SERVICE_TABLE_ENTRY {
            lpServiceName: core::ptr::addr_of_mut!(serviceName) as *mut i8 as LPTSTR,
            lpServiceProc: Some(ServiceMain),
        },
        SERVICE_TABLE_ENTRY {
            lpServiceName: core::ptr::null_mut(),
            lpServiceProc: None,
        },
    ];

    StartServiceCtrlDispatcher(serviceTable.as_mut_ptr());
}
#[no_mangle]
pub unsafe extern "C" fn stopService(service: SC_HANDLE) -> bool {
    if !service.is_null() {
        let mut serviceStatus_local: SERVICE_STATUS = core::mem::zeroed();
        QueryServiceStatus(service, core::ptr::addr_of_mut!(serviceStatus_local));
        if serviceStatus_local.dwCurrentState != SERVICE_STOPPED {
            ControlService(service, SERVICE_CONTROL_STOP, core::ptr::addr_of_mut!(serviceStatus_local));
            printf(b"Stopping Service.\0".as_ptr() as *const i8);
            let mut i = 0;
            while i < 100 {
                QueryServiceStatus(service, core::ptr::addr_of_mut!(serviceStatus_local));
                if serviceStatus_local.dwCurrentState == SERVICE_STOPPED {
                    printf(b"Stopped\n\0".as_ptr() as *const i8);
                    return true;
                } else {
                    Sleep(500);
                    printf(b".\0".as_ptr() as *const i8);
                }
                i += 1;
            }
            printf(b"Failed\n\0".as_ptr() as *const i8);
            return false;
        }
    }
    return true;
}

#[no_mangle]
pub unsafe extern "C" fn installService() {
    let serviceControlManager: SC_HANDLE = OpenSCManager(core::ptr::null(), core::ptr::null(), SC_MANAGER_CREATE_SERVICE);

    if !serviceControlManager.is_null() {
        let service: SC_HANDLE = OpenService(serviceControlManager,
                                        serviceName.as_ptr() as _, SERVICE_QUERY_STATUS);
        if !service.is_null() {
            printf(b"Service Already Exists..\n\0".as_ptr() as *const i8);
            StartService(service, 0, core::ptr::null_mut());
            CloseServiceHandle(service);
        } else {
            let mut path: [TCHAR; (_MAX_PATH + 1) as usize] = core::mem::zeroed();
            if GetModuleFileName(core::ptr::null_mut(), path.as_mut_ptr(), (core::mem::size_of_val(&path) / core::mem::size_of_val(&path[0])) as _) > 0 {
                let service: SC_HANDLE = CreateService(serviceControlManager,
                                                  serviceName.as_ptr() as _, displayName.as_ptr() as _,
                                                  SERVICE_ALL_ACCESS, SERVICE_WIN32_OWN_PROCESS,
                                                  SERVICE_AUTO_START, SERVICE_ERROR_IGNORE, path.as_ptr(),
                                                  core::ptr::null(), core::ptr::null_mut(), core::ptr::null(), core::ptr::null(), core::ptr::null());
                if !service.is_null() {
                    printf(b"Successfully installed.. !\n\0".as_ptr() as *const i8);
                    StartService(service, 0, core::ptr::null_mut());
                    CloseServiceHandle(service);
                } else {
                    printf(b"Installation Failed..\n\0".as_ptr() as *const i8);
                }
            }
        }
        CloseServiceHandle(serviceControlManager);
    } else {
        printWindowsError();
    }
}
#[no_mangle]
pub unsafe extern "C" fn uninstallService() {
    let serviceControlManager: SC_HANDLE = OpenSCManager(core::ptr::null(), core::ptr::null(), SC_MANAGER_CONNECT);

    if !serviceControlManager.is_null() {
        let service: SC_HANDLE = OpenService(serviceControlManager,
                                        core::ptr::addr_of_mut!(serviceName) as *mut i8, SERVICE_QUERY_STATUS | SERVICE_STOP | DELETE);
        if !service.is_null() {
            if stopService(service) {
                DeleteService(service);
                printf(b"Successfully Removed !\n\0".as_ptr() as *const i8);
            }
            else {
                printf(b"Failed to Stop Service..\n\0".as_ptr() as *const i8);
            }

            CloseServiceHandle(service);
        }

        CloseServiceHandle(serviceControlManager);
    }
    else {
        printWindowsError();
    }
}
#[no_mangle]
pub unsafe extern "C" fn printWindowsError() {
    let dw: MYDWORD = GetLastError();

    if dw != 0 {
        let mut lpMsgBuf: LPVOID = core::ptr::null_mut();

        FormatMessage(
            FORMAT_MESSAGE_ALLOCATE_BUFFER |
            FORMAT_MESSAGE_FROM_SYSTEM |
            FORMAT_MESSAGE_IGNORE_INSERTS,
            core::ptr::null_mut(),
            dw,
            (MAKELANGID!(LANG_NEUTRAL, SUBLANG_DEFAULT)) as DWORD,
            core::ptr::addr_of_mut!(lpMsgBuf) as LPTSTR,
            0,
            core::ptr::null_mut(),
        );

        printf(
            b"Error: %s\nPress Enter..\n\0".as_ptr() as *const i8,
            lpMsgBuf as LPTSTR,
        );
        getchar();
    }
}

#[no_mangle]
pub unsafe extern "C" fn main(argc: i32, argv: *mut *mut TCHAR) -> i32 {
    let mut osvi: OSVERSIONINFO = core::mem::zeroed();
    osvi.dwOSVersionInfoSize = core::mem::size_of::<OSVERSIONINFO>() as u32;
    let result: bool = GetVersionEx(core::ptr::addr_of_mut!(osvi)) != 0;

    if result && osvi.dwPlatformId >= VER_PLATFORM_WIN32_NT {
        if argc > 1 && lstrcmpi(*argv.offset(1 as isize), TEXT!("-i\0").as_ptr() as *const i8) == 0 {
            installService();
        } else if argc > 1 && lstrcmpi(*argv.offset(1 as isize), TEXT!("-u\0").as_ptr() as *const i8) == 0 {
            uninstallService();
        } else if argc > 1 && lstrcmpi(*argv.offset(1 as isize), TEXT!("-v\0").as_ptr() as *const i8) == 0 {
            let serviceControlManager: SC_HANDLE = OpenSCManager(core::ptr::null(), core::ptr::null(), SC_MANAGER_CONNECT);
            let mut serviceStopped: bool = true;

            if !serviceControlManager.is_null() {
                let service: SC_HANDLE = OpenService(serviceControlManager,
                                                core::ptr::addr_of!(serviceName) as *const i8, SERVICE_QUERY_STATUS | SERVICE_STOP);
                if !service.is_null() {
                    serviceStopped = stopService(service);
                    CloseServiceHandle(service);
                }
                CloseServiceHandle(serviceControlManager);
            } else {
                printWindowsError();
            }

            if serviceStopped {
                runProg();
            } else {
                printf(b"Failed to Stop Service\n\0".as_ptr() as *const i8);
            }
        } else {
            runService();
        }
    } else if argc == 1 || lstrcmpi(*argv.offset(1 as isize), TEXT!("-v\0").as_ptr() as *const i8) == 0 {
        runProg();
    } else {
        printf(b"This option is not available on Windows95/98/ME\n\0".as_ptr() as *const i8);
    }

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn runProg() {
    verbatim = true as i8;

    if _beginthread(Some(init), 0, core::ptr::null_mut()) == 0 {
        if cfig.logLevel != 0 {
            sprintf(addr_of_mut!(logBuff) as *mut i8, b"Thread Creation Failed\0".as_ptr() as *const i8);
            logMess__1(addr_of_mut!(logBuff) as *mut i8, 1);
        }
        exit(-1);
    }

    let mut readfds: fd_set = core::mem::zeroed();
    let mut tv: timeval = core::mem::zeroed();
    let mut fdsReady: i32 = 0;
    tv.tv_sec = 20;
    tv.tv_usec = 0;

    printf(b"\naccepting requests..\n\0".as_ptr() as *const i8);

    loop {
        network.busy = false;

        //printf("Active=%u Total=%u\n",activeThreads, totalThreads);

        if !network.tftpConn[0 as usize].ready || !network.ready {
            Sleep(1000);
            continue;
        }

        FD_ZERO!(core::ptr::addr_of_mut!(readfds));

        let mut i: i32 = 0;
        while i < (MAX_SERVERS as i32) && network.tftpConn[i as usize].ready {
            FD_SET!(network.tftpConn[i as usize].sock, core::ptr::addr_of_mut!(readfds));
            i += 1;
        }

        fdsReady = select(
            (network.maxFD) as i32,
            core::ptr::addr_of_mut!(readfds),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(tv),
        );

        if !network.ready {
            continue;
        }

        //errno = WSAGetLastError();

        //if ((*_errno()))
        //    printf("%d\n", (*_errno()));

        let mut i: i32 = 0;
        while fdsReady > 0 && i < (MAX_SERVERS as i32) && network.tftpConn[i as usize].ready {
            if network.ready {
                network.busy = true;

                if FD_ISSET!(network.tftpConn[i as usize].sock, core::ptr::addr_of_mut!(readfds)) != 0 {
                    //printf("%d Requests Waiting\n", fdsReady);

                    WaitForSingleObject(sEvent, INFINITE);

                    currentServer = i as u8;

                    if totalThreads == 0 || activeThreads >= totalThreads {
                        _beginthread(
                            Some(processRequest),                 // thread function
                            0,         // default security attributes
                            core::ptr::null_mut(),          // argument to thread function
                        );
                    }
                    SetEvent(tEvent);

                    //printf("thread signalled=%u\n",SetEvent(tEvent));

                    WaitForSingleObject(sEvent, INFINITE);
                    fdsReady -= 1;
                    SetEvent(sEvent);
                }
            }
            i += 1;
        }
    }

    closeConn();

    WSACleanup();
}
#[no_mangle]
pub unsafe extern "C" fn closeConn() {
    let mut i: i32 = 0;
    while i < (MAX_SERVERS as i32) && (*core::ptr::addr_of_mut!(network)).tftpConn[i as usize].loaded != false {
        if (*core::ptr::addr_of_mut!(network)).tftpConn[i as usize].ready != false {
            closesocket((*core::ptr::addr_of_mut!(network)).tftpConn[i as usize].sock);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn processRequest(lpParam: *mut core::ffi::c_void) {
    let mut req: request = request__make_0();

    WaitForSingleObject(cEvent, INFINITE);
    totalThreads += 1;
    SetEvent(cEvent);

    'outer: loop {
        'body: loop {
            WaitForSingleObject(tEvent, INFINITE);

            WaitForSingleObject(cEvent, INFINITE);
            activeThreads += 1;
            SetEvent(cEvent);

            if currentServer >= (MAX_SERVERS as u8) || (*network.tftpConn.as_mut_ptr().add(currentServer as usize)).port == 0 {
                SetEvent(sEvent);
                req.attempt = (UCHAR_MAX as u8);
                break 'body;
            }

            memset(&mut req as *mut request as *mut core::ffi::c_void, 0, core::mem::size_of::<request>());
            req.sock = INVALID_SOCKET;

            req.clientsize = core::mem::size_of_val(&req.client) as socklen_t;
            req.sockInd = currentServer;
            currentServer = (UCHAR_MAX as u8);
            req.knock = (*network.tftpConn.as_mut_ptr().add(req.sockInd as usize)).sock;

            if req.knock == INVALID_SOCKET {
                SetEvent(sEvent);
                req.attempt = (UCHAR_MAX as u8);
                break 'body;
            }

            (*_errno()) = 0;
            req.bytesRecd = recvfrom(req.knock, &mut req.__bindgen_anon_2.mesin as *mut message as *mut i8, core::mem::size_of::<message>() as i32, 0, &mut req.client as *mut sockaddr_in as *mut sockaddr, &mut req.clientsize);
            (*_errno()) = WSAGetLastError();

            SetEvent(sEvent);

            if (*_errno()) == 0 && req.bytesRecd > 0 {
                if (*cfig.hostRanges.as_ptr().add(0 as usize)).rangeStart != 0 {
                    let iip: MYDWORD = ntohl(req.client.sin_addr.S_un.S_addr);
                    let mut allowed = false;

                    let mut j: MYWORD = 0;
                    while (j as usize) < _countof!(cfig.hostRanges) as usize && (*cfig.hostRanges.as_ptr().add(j as usize)).rangeStart != 0 {
                        if iip >= (*cfig.hostRanges.as_ptr().add(j as usize)).rangeStart && iip <= (*cfig.hostRanges.as_ptr().add(j as usize)).rangeEnd {
                            allowed = true;
                            break;
                        }
                        j += 1;
                    }

                    if !allowed {
                        req.__bindgen_anon_1.serverError.opcode = htons(5);
                        req.__bindgen_anon_1.serverError.errorcode = htons(2);
                        strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Access Denied\0".as_ptr() as *const i8);
                        logMess__0(&mut req, 1);
                        sendto(req.knock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0, &mut req.client as *mut sockaddr_in as *mut sockaddr, req.clientsize);
                        req.attempt = (UCHAR_MAX as u8);
                        break 'body;
                    }
                }

                if htons(req.__bindgen_anon_2.mesin.opcode) == 5 {
                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Error Code %i at Client, %s\0".as_ptr() as *const i8, ntohs(req.__bindgen_anon_2.clientError.errorcode) as core::ffi::c_uint, req.__bindgen_anon_2.clientError.errormessage.as_ptr());
                    logMess__0(&mut req, 2);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                } else if htons(req.__bindgen_anon_2.mesin.opcode) != 1 && htons(req.__bindgen_anon_2.mesin.opcode) != 2 {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(5);
                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Unknown Transfer Id\0".as_ptr() as *const i8);
                    logMess__0(&mut req, 2);
                    sendto(req.knock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0, &mut req.client as *mut sockaddr_in as *mut sockaddr, req.clientsize);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }
            } else {
                sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                logMess__0(&mut req, 1);
                req.attempt = (UCHAR_MAX as u8);
                break 'body;
            }

            req.blksize = 512;
            req.timeout = timeout;
            req.expiry = time(core::ptr::null_mut()) + req.timeout as time_t;
            let mut fetchAck = false;

            req.sock = socket((PF_INET as i32), (SOCK_DGRAM as i32), (IPPROTO_UDP as i32));

            if req.sock == INVALID_SOCKET {
                req.__bindgen_anon_1.serverError.opcode = htons(5);
                req.__bindgen_anon_1.serverError.errorcode = htons(0);
                strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Thread Socket Creation Error\0".as_ptr() as *const i8);
                sendto(req.knock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0, &mut req.client as *mut sockaddr_in as *mut sockaddr, req.clientsize);
                logMess__0(&mut req, 1);
                req.attempt = (UCHAR_MAX as u8);
                break 'body;
            }

            let mut service: sockaddr_in = core::mem::zeroed();
            service.sin_family = (AF_INET as i16);
            service.sin_addr.S_un.S_addr = (*network.tftpConn.as_mut_ptr().add(req.sockInd as usize)).server;

            if cfig.minport != 0 {
                let mut comport: MYWORD = (cfig.minport) as MYWORD;
                loop {
                    service.sin_port = htons(comport);

                    if (comport) as i32 > cfig.maxport {
                        req.__bindgen_anon_1.serverError.opcode = htons(5);
                        req.__bindgen_anon_1.serverError.errorcode = htons(0);
                        strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"No port is free\0".as_ptr() as *const i8);
                        sendto(req.knock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0, &mut req.client as *mut sockaddr_in as *mut sockaddr, req.clientsize);
                        logMess__0(&mut req, 1);
                        req.attempt = (UCHAR_MAX as u8);
                        break;
                    } else if bind(req.sock, &service as *const sockaddr_in as *const sockaddr, core::mem::size_of::<sockaddr_in>() as i32) == -1 {
                        comport += 1;
                        continue;
                    } else {
                        break;
                    }
                }
            } else {
                service.sin_port = 0;

                if bind(req.sock, &service as *const sockaddr_in as *const sockaddr, core::mem::size_of::<sockaddr_in>() as i32) == -1 {
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Thread failed to bind\0".as_ptr() as *const i8);
                    sendto(req.knock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0, &mut req.client as *mut sockaddr_in as *mut sockaddr, req.clientsize);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                }
            }

            if req.attempt >= 3 {
                break 'body;
            }

            if connect(req.sock, &mut req.client as *mut sockaddr_in as *mut sockaddr, req.clientsize) == -1 {
                req.__bindgen_anon_1.serverError.opcode = htons(5);
                req.__bindgen_anon_1.serverError.errorcode = htons(0);
                strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Connect Failed\0".as_ptr() as *const i8);
                sendto(req.knock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0, &mut req.client as *mut sockaddr_in as *mut sockaddr, req.clientsize);
                logMess__0(&mut req, 1);
                req.attempt = (UCHAR_MAX as u8);
                break 'body;
            }

            let mut inPtr: *mut i8 = req.__bindgen_anon_2.mesin.buffer.as_mut_ptr();
            *inPtr.offset((req.bytesRecd - 3) as isize) = 0;
            req.filename = inPtr;

            if strlen(req.filename) == 0 || strlen(req.filename) > (UCHAR_MAX as _) {
                req.__bindgen_anon_1.serverError.opcode = htons(5);
                req.__bindgen_anon_1.serverError.errorcode = htons(4);
                strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Malformed Request, Invalid/Missing Filename\0".as_ptr() as *const i8);
                send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                req.attempt = (UCHAR_MAX as u8);
                logMess__0(&mut req, 1);
                break 'body;
            }

            inPtr = inPtr.offset((strlen(inPtr) + 1) as isize);
            req.mode = inPtr;

            if strlen(req.mode) == 0 || strlen(req.mode) > 25 {
                req.__bindgen_anon_1.serverError.opcode = htons(5);
                req.__bindgen_anon_1.serverError.errorcode = htons(4);
                strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Malformed Request, Invalid/Missing Mode\0".as_ptr() as *const i8);
                send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                req.attempt = (UCHAR_MAX as u8);
                logMess__0(&mut req, 1);
                break 'body;
            }

            inPtr = inPtr.offset((strlen(inPtr) + 1) as isize);

            let mut i: MYDWORD = 0;
            while i < (strlen(req.filename)) as _ {
                if *req.filename.offset(i as isize) == notFileSep {
                    *req.filename.offset(i as isize) = fileSep;
                }
                i += 1;
            }

            tempbuff[0] = b'.' as i8;
            tempbuff[1] = b'.' as i8;
            tempbuff[2] = fileSep;
            tempbuff[3] = 0;

            if strstr(req.filename, tempbuff.as_ptr()) != core::ptr::null() {
                req.__bindgen_anon_1.serverError.opcode = htons(5);
                req.__bindgen_anon_1.serverError.errorcode = htons(2);
                strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Access violation\0".as_ptr() as *const i8);
                send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                logMess__0(&mut req, 1);
                req.attempt = (UCHAR_MAX as u8);
                break 'body;
            }

            if *req.filename.offset(0 as isize) == fileSep {
                req.filename = req.filename.offset(1);
            }

            if cfig.homes[0 as usize].alias[0 as usize] == 0 {
                if strlen(cfig.homes[0 as usize].target.as_ptr()) + strlen(req.filename) >= core::mem::size_of_val(&req.path) {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(4);
                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Filename too large\0".as_ptr() as *const i8);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                strcpy(req.path.as_mut_ptr(), cfig.homes[0 as usize].target.as_ptr());
                strcat(req.path.as_mut_ptr(), req.filename);
            } else {
                let mut bname: *mut i8 = strchr(req.filename, fileSep as i32) as *mut i8;

                if !bname.is_null() {
                    *bname = 0;
                    bname = bname.offset(1);
                } else {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Missing directory/alias\0".as_ptr() as *const i8);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                let mut i: i32 = 0;
                while i < (MAX_SERVERS as i32) {
                    if cfig.homes[i as usize].alias[0 as usize] != 0 && _stricmp(req.filename, cfig.homes[i as usize].alias.as_ptr()) == 0 {
                        if strlen(cfig.homes[i as usize].target.as_ptr()) + strlen(bname) >= core::mem::size_of_val(&req.path) {
                            req.__bindgen_anon_1.serverError.opcode = htons(5);
                            req.__bindgen_anon_1.serverError.errorcode = htons(4);
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Filename too large\0".as_ptr() as *const i8);
                            send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        }

                        strcpy(req.path.as_mut_ptr(), cfig.homes[i as usize].target.as_ptr());
                        strcat(req.path.as_mut_ptr(), bname);
                        break;
                    } else if i == 7 || cfig.homes[i as usize].alias[0 as usize] == 0 {
                        req.__bindgen_anon_1.serverError.opcode = htons(5);
                        req.__bindgen_anon_1.serverError.errorcode = htons(2);
                        sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"No such directory/alias %s\0".as_ptr() as *const i8, req.filename);
                        send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                        logMess__0(&mut req, 1);
                        req.attempt = (UCHAR_MAX as u8);
                        break;
                    }
                    i += 1;
                }
            }

            if req.attempt >= 3 {
                break 'body;
            }

            if ntohs(req.__bindgen_anon_2.mesin.opcode) == 1 {
                if cfig.fileRead == 0 {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"GET Access Denied\0".as_ptr() as *const i8);
                    logMess__0(&mut req, 1);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                if *inPtr != 0 {
                    let mut tmp: *mut i8 = inPtr;

                    while *tmp != 0 {
                        if _stricmp(tmp, b"blksize\0".as_ptr() as *const i8) == 0 {
                            tmp = tmp.offset((strlen(tmp) + 1) as isize);
                            let mut val: MYDWORD = (atol(tmp)) as MYDWORD;

                            if val < 512 {
                                val = 512;
                            } else if val > blksize as MYDWORD {
                                val = blksize as MYDWORD;
                            }

                            req.blksize = val as u16;
                            break;
                        }

                        tmp = tmp.offset((strlen(tmp) + 1) as isize);
                    }
                }

                (*_errno()) = 0;

                if _stricmp(req.mode, b"netascii\0".as_ptr() as *const i8) != 0 || _stricmp(req.mode, b"ascii\0".as_ptr() as *const i8) != 0 {
                    req.file = fopen(req.path.as_ptr(), b"rt\0".as_ptr() as *const i8);
                } else {
                    req.file = fopen(req.path.as_ptr(), b"rb\0".as_ptr() as *const i8);
                }

                if (*_errno()) != 0 || req.file.is_null() {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(1);
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"File not found or No Access\0".as_ptr() as *const i8);
                    logMess__0(&mut req, 1);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }
            } else {
                if cfig.fileWrite == 0 && cfig.fileOverwrite == 0 {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"PUT Access Denied\0".as_ptr() as *const i8);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                req.file = fopen(req.path.as_ptr(), b"rb\0".as_ptr() as *const i8);

                if !req.file.is_null() {
                    fclose(req.file);
                    req.file = core::ptr::null_mut();

                    if cfig.fileOverwrite == 0 {
                        req.__bindgen_anon_1.serverError.opcode = htons(5);
                        req.__bindgen_anon_1.serverError.errorcode = htons(6);
                        strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"File already exists\0".as_ptr() as *const i8);
                        send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                        logMess__0(&mut req, 1);
                        req.attempt = (UCHAR_MAX as u8);
                        break 'body;
                    }
                } else if cfig.fileWrite == 0 {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Create File Access Denied\0".as_ptr() as *const i8);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                (*_errno()) = 0;

                if _stricmp(req.mode, b"netascii\0".as_ptr() as *const i8) != 0 || _stricmp(req.mode, b"ascii\0".as_ptr() as *const i8) != 0 {
                    req.file = fopen(req.path.as_ptr(), b"wt\0".as_ptr() as *const i8);
                } else {
                    req.file = fopen(req.path.as_ptr(), b"wb\0".as_ptr() as *const i8);
                }

                if (*_errno()) != 0 || req.file.is_null() {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Invalid Path or No Access\0".as_ptr() as *const i8);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }
            }

            setvbuf(req.file, core::ptr::null_mut(), (_IOFBF as i32), (5 * req.blksize as i32) as usize);

            if *inPtr != 0 {
                fetchAck = true;
                let mut outPtr: *mut i8 = req.__bindgen_anon_1.mesout.buffer.as_mut_ptr();
                req.__bindgen_anon_1.mesout.opcode = htons(6);
                let mut val: MYDWORD;
                while *inPtr != 0 {
                    if _stricmp(inPtr, b"blksize\0".as_ptr() as *const i8) == 0 {
                        strcpy(outPtr, inPtr);
                        outPtr = outPtr.offset((strlen(outPtr) + 1) as isize);
                        inPtr = inPtr.offset((strlen(inPtr) + 1) as isize);
                        val = (atol(inPtr)) as MYDWORD;

                        if val < 512 {
                            val = 512;
                        } else if val > blksize as MYDWORD {
                            val = blksize as MYDWORD;
                        }

                        req.blksize = val as u16;
                        sprintf(outPtr, b"%u\0".as_ptr() as *const i8, val);
                        outPtr = outPtr.offset((strlen(outPtr) + 1) as isize);
                    } else if _stricmp(inPtr, b"tsize\0".as_ptr() as *const i8) == 0 {
                        strcpy(outPtr, inPtr);
                        outPtr = outPtr.offset((strlen(outPtr) + 1) as isize);
                        inPtr = inPtr.offset((strlen(inPtr) + 1) as isize);

                        if ntohs(req.__bindgen_anon_2.mesin.opcode) == 1 {
                            if fseek(req.file, 0, (SEEK_END as i32)) == 0 {
                                if ftell((req.file).cast()) >= 0 {
                                    req.tsize = ftell((req.file).cast()) as u32;
                                    sprintf(outPtr, b"%u\0".as_ptr() as *const i8, req.tsize);
                                    outPtr = outPtr.offset((strlen(outPtr) + 1) as isize);
                                } else {
                                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Invalid Path or No Access\0".as_ptr() as *const i8);
                                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                                    logMess__0(&mut req, 1);
                                    req.attempt = (UCHAR_MAX as u8);
                                    break 'body;
                                }
                            } else {
                                req.__bindgen_anon_1.serverError.opcode = htons(5);
                                req.__bindgen_anon_1.serverError.errorcode = htons(2);
                                strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Invalid Path or No Access\0".as_ptr() as *const i8);
                                send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                                logMess__0(&mut req, 1);
                                req.attempt = (UCHAR_MAX as u8);
                                break 'body;
                            }
                        } else {
                            req.tsize = 0;
                            sprintf(outPtr, b"%u\0".as_ptr() as *const i8, req.tsize);
                            outPtr = outPtr.offset((strlen(outPtr) + 1) as isize);
                        }
                    } else if _stricmp(inPtr, b"timeout\0".as_ptr() as *const i8) == 0 {
                        strcpy(outPtr, inPtr);
                        outPtr = outPtr.offset((strlen(outPtr) + 1) as isize);
                        inPtr = inPtr.offset((strlen(inPtr) + 1) as isize);
                        val = (atoi(inPtr)) as MYDWORD;

                        if val < 1 {
                            val = 1;
                        } else if val > UCHAR_MAX {
                            val = UCHAR_MAX;
                        }

                        req.timeout = val as u16;
                        req.expiry = time(core::ptr::null_mut()) + req.timeout as time_t;
                        sprintf(outPtr, b"%u\0".as_ptr() as *const i8, val);
                        outPtr = outPtr.offset((strlen(outPtr) + 1) as isize);
                    }

                    inPtr = inPtr.offset((strlen(inPtr) + 1) as isize);
                }

                if req.attempt >= 3 {
                    break 'body;
                }

                (*_errno()) = 0;
                req.bytesReady = (outPtr as isize - &req.__bindgen_anon_1.mesout as *const _ as isize) as i32;
                send(req.sock, &req.__bindgen_anon_1.mesout as *const _ as *const i8, req.bytesReady, 0);
                (*_errno()) = WSAGetLastError();
            } else if htons(req.__bindgen_anon_2.mesin.opcode) == 2 {
                req.__bindgen_anon_1.acout.opcode = htons(4);
                req.__bindgen_anon_1.acout.block = htons(0);
                (*_errno()) = 0;
                req.bytesReady = 4;
                send(req.sock, &req.__bindgen_anon_1.mesout as *const _ as *const i8, req.bytesReady, 0);
                (*_errno()) = WSAGetLastError();
            }

            if (*_errno()) != 0 {
                sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                logMess__0(&mut req, 1);
                req.attempt = (UCHAR_MAX as u8);
                break 'body;
            } else if ntohs(req.__bindgen_anon_2.mesin.opcode) == 1 {
                (*_errno()) = 0;
                req.pkt[0 as usize] = calloc(1, (req.blksize as usize + 4) as _) as *mut packet;
                req.pkt[1 as usize] = calloc(1, (req.blksize as usize + 4) as _) as *mut packet;

                if (*_errno()) != 0 || req.pkt[0 as usize].is_null() || req.pkt[1 as usize].is_null() {
                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Memory Error\0".as_ptr() as *const i8);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                let ftellLoc: i64 = ftell((req.file).cast()) as i64;

                if ftellLoc > 0 {
                    if fseek(req.file, 0, (SEEK_SET as i32)) != 0 {
                        req.__bindgen_anon_1.serverError.opcode = htons(5);
                        req.__bindgen_anon_1.serverError.errorcode = htons(2);
                        strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"File Access Error\0".as_ptr() as *const i8);
                        send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                        logMess__0(&mut req, 1);
                        req.attempt = (UCHAR_MAX as u8);
                        break 'body;
                    }
                } else if ftellLoc < 0 {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"File Access Error\0".as_ptr() as *const i8);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                (*_errno()) = 0;
                (*req.pkt[0 as usize]).opcode = htons(3);
                (*req.pkt[0 as usize]).block = htons(1);
                req.bytesRead[0 as usize] = fread(&mut (*req.pkt[0 as usize]).buffer as *mut i8 as *mut core::ffi::c_void, 1, req.blksize as usize, req.file) as i32;

                if (*_errno()) != 0 {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Invalid Path or No Access\0".as_ptr() as *const i8);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                if req.bytesRead[0 as usize] == req.blksize as i32 {
                    (*req.pkt[1 as usize]).opcode = htons(3);
                    (*req.pkt[1 as usize]).block = htons(2);
                    req.bytesRead[1 as usize] = fread(&mut (*req.pkt[1 as usize]).buffer as *mut i8 as *mut core::ffi::c_void, 1, req.blksize as usize, req.file) as i32;
                    if req.bytesRead[1 as usize] < req.blksize as i32 {
                        fclose(req.file);
                        req.file = core::ptr::null_mut();
                    }
                } else {
                    fclose(req.file);
                    req.file = core::ptr::null_mut();
                }

                if (*_errno()) != 0 {
                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                    req.__bindgen_anon_1.serverError.errorcode = htons(2);
                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Invalid Path or No Access\0".as_ptr() as *const i8);
                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                while req.attempt <= 3 {
                    if fetchAck {
                        FD_ZERO!(&mut req.readfds);
                        req.tv.tv_sec = 1;
                        req.tv.tv_usec = 0;
                        FD_SET!(req.sock, &mut req.readfds);
                        select((req.sock + 1) as i32, &mut req.readfds, core::ptr::null_mut(), core::ptr::null_mut(), &mut req.tv);

                        if ((FD_ISSET!(req.sock, &mut req.readfds)) != 0) {
                            (*_errno()) = 0;
                            req.bytesRecd = recv(req.sock, &mut req.__bindgen_anon_2.mesin as *mut message as *mut i8, core::mem::size_of::<message>() as i32, 0);
                            (*_errno()) = WSAGetLastError();
                            if req.bytesRecd <= 0 || (*_errno()) != 0 {
                                sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                                logMess__0(&mut req, 1);
                                req.attempt = (UCHAR_MAX as u8);
                                break;
                            } else if req.bytesRecd >= 4 && ntohs(req.__bindgen_anon_2.mesin.opcode) == 4 {
                                if ntohs(req.__bindgen_anon_2.acin.block) == req.block {
                                    req.block += 1;
                                    req.fblock += 1;
                                    req.attempt = 0;
                                } else if req.expiry > time(core::ptr::null_mut()) {
                                    continue;
                                } else {
                                    req.attempt += 1;
                                }
                            } else if ntohs(req.__bindgen_anon_2.mesin.opcode) == 5 {
                                sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Client %s:%u, Error Code %i at Client, %s\0".as_ptr() as *const i8, inet_ntoa(req.client.sin_addr), ntohs(req.client.sin_port) as core::ffi::c_uint, ntohs(req.__bindgen_anon_2.clientError.errorcode) as core::ffi::c_uint, req.__bindgen_anon_2.clientError.errormessage.as_ptr());
                                logMess__0(&mut req, 1);
                                req.attempt = (UCHAR_MAX as u8);
                                break;
                            } else {
                                req.__bindgen_anon_1.serverError.opcode = htons(5);
                                req.__bindgen_anon_1.serverError.errorcode = htons(4);
                                sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Unexpected Option Code %i\0".as_ptr() as *const i8, ntohs(req.__bindgen_anon_2.mesin.opcode) as core::ffi::c_uint);
                                send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                                logMess__0(&mut req, 1);
                                req.attempt = (UCHAR_MAX as u8);
                                break;
                            }
                        } else if req.expiry > time(core::ptr::null_mut()) {
                            continue;
                        } else {
                            req.attempt += 1;
                        }
                    } else {
                        fetchAck = true;
                        req.__bindgen_anon_2.acin.block = 1;
                        req.block = 1;
                        req.fblock = 1;
                    }

                    if req.attempt >= 3 {
                        req.__bindgen_anon_1.serverError.opcode = htons(5);
                        req.__bindgen_anon_1.serverError.errorcode = htons(0);

                        if req.fblock != 0 && req.block == 0 {
                            strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Large File, Block# Rollover not supported by Client\0".as_ptr() as *const i8);
                        } else {
                            strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Timeout\0".as_ptr() as *const i8);
                        }

                        logMess__0(&mut req, 1);
                        send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                        req.attempt = (UCHAR_MAX as u8);
                        break;
                    } else if req.fblock == 0 {
                        (*_errno()) = 0;
                        send(req.sock, &req.__bindgen_anon_1.mesout as *const _ as *const i8, req.bytesReady, 0);
                        (*_errno()) = WSAGetLastError();
                        if (*_errno()) != 0 {
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        }
                        req.expiry = time(core::ptr::null_mut()) + req.timeout as time_t;
                    } else if ntohs((*req.pkt[0 as usize]).block) == req.block {
                        (*_errno()) = 0;
                        send(req.sock, req.pkt[0 as usize] as *const i8, req.bytesRead[0 as usize] + 4, 0);
                        (*_errno()) = WSAGetLastError();
                        if (*_errno()) != 0 {
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        }
                        req.expiry = time(core::ptr::null_mut()) + req.timeout as time_t;

                        if !req.file.is_null() {
                            req.tblock = ntohs((*req.pkt[1 as usize]).block) + 1;
                            if req.tblock == req.block {
                                req.tblock += 1;
                                (*req.pkt[1 as usize]).block = htons(req.tblock);
                                req.bytesRead[1 as usize] = fread(&mut (*req.pkt[1 as usize]).buffer as *mut i8 as *mut core::ffi::c_void, 1, req.blksize as usize, req.file) as i32;

                                if (*_errno()) != 0 {
                                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                                    req.__bindgen_anon_1.serverError.errorcode = htons(4);
                                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), strerror((*_errno())));
                                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                                    logMess__0(&mut req, 1);
                                    req.attempt = (UCHAR_MAX as u8);
                                    break;
                                } else if req.bytesRead[1 as usize] < req.blksize as i32 {
                                    fclose(req.file);
                                    req.file = core::ptr::null_mut();
                                }
                            }
                        }
                    } else if ntohs((*req.pkt[1 as usize]).block) == req.block {
                        (*_errno()) = 0;
                        send(req.sock, req.pkt[1 as usize] as *const i8, req.bytesRead[1 as usize] + 4, 0);
                        (*_errno()) = WSAGetLastError();
                        if (*_errno()) != 0 {
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        }

                        req.expiry = time(core::ptr::null_mut()) + req.timeout as time_t;

                        if !req.file.is_null() {
                            req.tblock = ntohs((*req.pkt[0 as usize]).block) + 1;
                            if req.tblock == req.block {
                                req.tblock += 1;
                                (*req.pkt[0 as usize]).block = htons(req.tblock);
                                req.bytesRead[0 as usize] = fread(&mut (*req.pkt[0 as usize]).buffer as *mut i8 as *mut core::ffi::c_void, 1, req.blksize as usize, req.file) as i32;
                                if (*_errno()) != 0 {
                                    req.__bindgen_anon_1.serverError.opcode = htons(5);
                                    req.__bindgen_anon_1.serverError.errorcode = htons(4);
                                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), strerror((*_errno())));
                                    send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                                    logMess__0(&mut req, 1);
                                    req.attempt = (UCHAR_MAX as u8);
                                    break;
                                } else if req.bytesRead[0 as usize] < req.blksize as i32 {
                                    fclose(req.file);
                                    req.file = core::ptr::null_mut();
                                }
                            }
                        }
                    } else {
                        sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"%u Blocks Served\0".as_ptr() as *const i8, req.fblock - 1);
                        logMess__0(&mut req, 2);
                        req.attempt = (UCHAR_MAX as u8);
                        break;
                    }
                }
            } else if ntohs(req.__bindgen_anon_2.mesin.opcode) == 2 {
                (*_errno()) = 0;
                req.pkt[0 as usize] = calloc(1, (req.blksize as usize + 4) as _) as *mut packet;

                if (*_errno()) != 0 || req.pkt[0 as usize].is_null() {
                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Memory Error\0".as_ptr() as *const i8);
                    logMess__0(&mut req, 1);
                    req.attempt = (UCHAR_MAX as u8);
                    break 'body;
                }

                while req.attempt <= 3 {
                    FD_ZERO!(&mut req.readfds);
                    req.tv.tv_sec = 1;
                    req.tv.tv_usec = 0;
                    FD_SET!(req.sock, &mut req.readfds);
                    select((req.sock + 1) as i32, &mut req.readfds, core::ptr::null_mut(), core::ptr::null_mut(), &mut req.tv);

                    if ((FD_ISSET!(req.sock, &mut req.readfds)) != 0) {
                        (*_errno()) = 0;
                        req.bytesRecd = recv(req.sock, req.pkt[0 as usize] as *mut i8, req.blksize as i32 + 4, 0);
                        (*_errno()) = WSAGetLastError();

                        if (*_errno()) != 0 {
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        }
                    } else {
                        req.bytesRecd = 0;
                    }

                    if req.bytesRecd >= 4 {
                        if ntohs((*req.pkt[0 as usize]).opcode) == 3 {
                            req.tblock = req.block + 1;

                            if ntohs((*req.pkt[0 as usize]).block) == req.tblock {
                                req.__bindgen_anon_1.acout.opcode = htons(4);
                                req.__bindgen_anon_1.acout.block = (*req.pkt[0 as usize]).block;
                                req.block += 1;
                                req.fblock += 1;
                                req.bytesReady = 4;
                                req.expiry = time(core::ptr::null_mut()) + req.timeout as time_t;

                                (*_errno()) = 0;
                                send(req.sock, &req.__bindgen_anon_1.mesout as *const _ as *const i8, req.bytesReady, 0);
                                (*_errno()) = WSAGetLastError();

                                if (*_errno()) != 0 {
                                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                                    logMess__0(&mut req, 1);
                                    req.attempt = (UCHAR_MAX as u8);
                                    break;
                                }

                                if req.bytesRecd > 4 {
                                    (*_errno()) = 0;
                                    if fwrite(&mut (*req.pkt[0 as usize]).buffer as *mut i8 as *mut core::ffi::c_void, (req.bytesRecd - 4) as usize, 1, (req.file).cast()) != 1 as usize || (*_errno()) != 0 {
                                        req.__bindgen_anon_1.serverError.opcode = htons(5);
                                        req.__bindgen_anon_1.serverError.errorcode = htons(3);
                                        strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Disk full or allocation exceeded\0".as_ptr() as *const i8);
                                        send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                                        logMess__0(&mut req, 1);
                                        req.attempt = (UCHAR_MAX as u8);
                                        break;
                                    } else {
                                        req.attempt = 0;
                                    }
                                } else {
                                    req.attempt = 0;
                                }

                                if (req.bytesRecd as MYWORD) < req.blksize + 4 {
                                    fclose(req.file);
                                    req.file = core::ptr::null_mut();
                                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"%u Blocks Received\0".as_ptr() as *const i8, req.fblock);
                                    logMess__0(&mut req, 2);
                                    req.attempt = (UCHAR_MAX as u8);
                                    break;
                                }
                            } else if req.expiry > time(core::ptr::null_mut()) {
                                continue;
                            } else if req.attempt >= 3 {
                                req.__bindgen_anon_1.serverError.opcode = htons(5);
                                req.__bindgen_anon_1.serverError.errorcode = htons(0);

                                if req.fblock != 0 && req.block == 0 {
                                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Large File, Block# Rollover not supported by Client\0".as_ptr() as *const i8);
                                } else {
                                    strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Timeout\0".as_ptr() as *const i8);
                                }

                                logMess__0(&mut req, 1);
                                send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                                req.attempt = (UCHAR_MAX as u8);
                                break;
                            } else {
                                req.expiry = time(core::ptr::null_mut()) + req.timeout as time_t;
                                (*_errno()) = 0;
                                send(req.sock, &req.__bindgen_anon_1.mesout as *const _ as *const i8, req.bytesReady, 0);
                                (*_errno()) = WSAGetLastError();
                                req.attempt += 1;

                                if (*_errno()) != 0 {
                                    sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                                    logMess__0(&mut req, 1);
                                    req.attempt = (UCHAR_MAX as u8);
                                    break;
                                }
                            }
                        } else if req.bytesRecd > core::mem::size_of::<message>() as i32 {
                            req.__bindgen_anon_1.serverError.opcode = htons(5);
                            req.__bindgen_anon_1.serverError.errorcode = htons(4);
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Error: Incoming Packet too large\0".as_ptr() as *const i8);
                            send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        } else if ntohs((*req.pkt[0 as usize]).opcode) == 5 {
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Error Code %i at Client, %s\0".as_ptr() as *const i8, ntohs((*req.pkt[0 as usize]).block) as core::ffi::c_uint, &mut (*req.pkt[0 as usize]).buffer as *mut i8);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        } else {
                            req.__bindgen_anon_1.serverError.opcode = htons(5);
                            req.__bindgen_anon_1.serverError.errorcode = htons(4);
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Unexpected Option Code %i\0".as_ptr() as *const i8, ntohs((*req.pkt[0 as usize]).opcode) as core::ffi::c_uint);
                            send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        }
                    } else if req.expiry > time(core::ptr::null_mut()) {
                        continue;
                    } else if req.attempt >= 3 {
                        req.__bindgen_anon_1.serverError.opcode = htons(5);
                        req.__bindgen_anon_1.serverError.errorcode = htons(0);

                        if req.fblock != 0 && req.block == 0 {
                            strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Large File, Block# Rollover not supported by Client\0".as_ptr() as *const i8);
                        } else {
                            strcpy(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Timeout\0".as_ptr() as *const i8);
                        }

                        logMess__0(&mut req, 1);
                        send(req.sock, &req.__bindgen_anon_1.serverError as *const _ as *const i8, strlen(req.__bindgen_anon_1.serverError.errormessage.as_ptr()) as i32 + 5, 0);
                        req.attempt = (UCHAR_MAX as u8);
                        break;
                    } else {
                        req.expiry = time(core::ptr::null_mut()) + req.timeout as time_t;
                        (*_errno()) = 0;
                        send(req.sock, &req.__bindgen_anon_1.mesout as *const _ as *const i8, req.bytesReady, 0);
                        (*_errno()) = WSAGetLastError();
                        req.attempt += 1;

                        if (*_errno()) != 0 {
                            sprintf(req.__bindgen_anon_1.serverError.errormessage.as_mut_ptr(), b"Communication Error\0".as_ptr() as *const i8);
                            logMess__0(&mut req, 1);
                            req.attempt = (UCHAR_MAX as u8);
                            break;
                        }
                    }
                }
            }
            break 'body;
        }
        // The C's run-once `do { .. } while (0)` ends here (the bought body tested its `0` and
        // left 'outer, never reaching cleanReq); only the real condition is tested.
        if !(cleanReq(&mut req)) {
            break 'outer;
        }
    }

    WaitForSingleObject(cEvent, INFINITE);
    totalThreads -= 1;
    SetEvent(cEvent);

    _endthread();
    return;
}
#[no_mangle]
pub unsafe extern "C" fn cleanReq(this_: *mut request) -> bool {
    //printf("cleaning\n");

    if !(*this_).file.is_null() {
        fclose((*this_).file);
    }

    if !((*this_).sock == INVALID_SOCKET) {
        //printf("Here\n");
        closesocket((*this_).sock);
    }

    if !(*this_).pkt[0 as usize].is_null() {
        free(((*this_).pkt[0 as usize]).cast());
    }

    if !(*this_).pkt[1 as usize].is_null() {
        free(((*this_).pkt[1 as usize]).cast());
    }

    WaitForSingleObject(cEvent, INFINITE);
    activeThreads = activeThreads.wrapping_sub(1);
    SetEvent(cEvent);

    //printf("cleaned\n");

    return totalThreads <= minThreads;
}
#[no_mangle]
pub unsafe extern "C" fn getSection(sectionName: *const i8, mut buffer: *mut i8, serial: MYBYTE, fileName: *mut i8) -> bool {
    //printf("%s=%s\n",fileName,sectionName);
    let mut section = [0 as i8; 128];
    let sp = section.as_mut_ptr();
    sprintf(sp, b"[%s]\0".as_ptr() as *const i8, sectionName);
    myUpper(sp);
    let f: *mut FILE = fopen(fileName, b"rt\0".as_ptr() as *const i8);
    let mut buff = [0 as i8; 512];
    let bp = buff.as_mut_ptr();
    let mut found: MYBYTE = 0 as MYBYTE;

    if !f.is_null() {
        while !fgets(bp, 511 as i32, f).is_null() {
            myUpper(bp);
            myTrim(bp, bp);

            if strstr(bp, sp) == bp {
                found += 1;
                if found == serial {
                    //printf("%s=%s\n",fileName,sectionName);
                    while !fgets(bp, 511 as i32, f).is_null() {
                        myTrim(bp, bp);

                        if strstr(bp, b"[\0".as_ptr() as *const i8) == bp {
                            break;
                        }

                        if ((*bp) >= b'0' as i8 && (*bp) <= b'9' as i8)
                            || ((*bp) >= b'A' as i8 && (*bp) <= b'Z' as i8)
                            || ((*bp) >= b'a' as i8 && (*bp) <= b'z' as i8)
                            || ((*bp) != 0
                                && !strchr(b"/\\?*\0".as_ptr() as *const i8, (*bp) as i32).is_null())
                        {
                            buffer = buffer.offset(sprintf(buffer, b"%s\0".as_ptr() as *const i8, bp) as isize);
                            buffer = buffer.offset(1);
                        }
                    }
                    break;
                }
            }
        }
        fclose(f);
    }

    *buffer = 0 as i8;
    *buffer.offset(1 as isize) = 0 as i8;
    return found == serial;
}
#[no_mangle]
pub unsafe extern "C" fn openSection(sectionName: *const i8, serial: MYBYTE, fileName: *mut i8) -> *mut FILE {
    //printf("%s=%s\n",fileName,sectionName);
    let mut section = [0i8; 128];
    sprintf(section.as_mut_ptr(), b"[%s]\0".as_ptr() as *const i8, sectionName);
    myUpper(section.as_mut_ptr());
    let f: *mut FILE = fopen(fileName, b"rt\0".as_ptr() as *const i8);
    let mut buff = [0i8; 512];
    let mut found: MYBYTE = 0;

    if !f.is_null() {
        while !fgets(buff.as_mut_ptr(), 511, f).is_null() {
            myUpper(buff.as_mut_ptr());
            myTrim(buff.as_mut_ptr(), buff.as_mut_ptr());

            if strstr(buff.as_mut_ptr(), section.as_mut_ptr()) == buff.as_mut_ptr() {
                found = found.wrapping_add(1);

                if found == serial {
                    return f;
                }
            }
        }
        fclose(f);
    }
    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn readSection(buff: *mut i8, f: *mut FILE) -> *mut i8 {
    while fgets(buff, 511 as i32, f) != core::ptr::null_mut() {
        myTrim(buff, buff);

        if *buff == b'[' as i8 {
            break;
        }

        if (*buff >= b'0' as i8 && *buff <= b'9' as i8)
            || (*buff >= b'A' as i8 && *buff <= b'Z' as i8)
            || (*buff >= b'a' as i8 && *buff <= b'z' as i8)
            || (*buff != 0
                && !strchr(b"/\\?*\0".as_ptr() as *const i8, *buff as i32).is_null())
        {
            return buff;
        }
    }

    fclose(f);
    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn myGetToken(buff: *mut i8, index: u8) -> *mut i8 {
    let mut buff = buff;
    let mut index = index;
    while *buff != 0 {
        if index != 0 {
            index -= 1;
        } else {
            break;
        }

        buff = buff.add(strlen(buff) + 1 as usize);
    }

    return buff;
}
#[no_mangle]
pub unsafe extern "C" fn myTokenize(target: *mut i8, mut source: *mut i8, sep: *mut i8, whiteSep: bool) -> MYWORD {
    let mut found: bool = true;
    let mut dp: *mut i8 = target;
    let mut kount: MYWORD = 0 as MYWORD;

    while *source != 0 {
        if !sep.is_null() && *sep.add(0 as usize) != 0 && !strchr(sep, *source as i32).is_null() {
            found = true;
            source = source.add(1);
            continue;
        } else if whiteSep && *source <= (32 as i8) {
            found = true;
            source = source.add(1);
            continue;
        }

        if found {
            if target != dp {
                *dp = 0 as i8;
                dp = dp.add(1);
            }
            kount += 1;
        }

        found = false;
        *dp = *source;
        dp = dp.add(1);
        source = source.add(1);
    }

    *dp = 0 as i8;
    dp = dp.add(1);
    *dp = 0 as i8;

    //printf("%s\n", target);

    return kount;
}
#[no_mangle]
pub unsafe extern "C" fn myTrim(target: *mut i8, mut source: *mut i8) -> *mut i8 {
    while (*source != 0) && (*source) <= 32 {
        source = source.add(1);
    }

    let mut i: i32 = 0;

    while i < 511 && *source.offset(i as isize) != 0 {
        *target.offset(i as isize) = *source.offset(i as isize);
        i += 1;
    }

    *target.offset(i as isize) = *source.offset(i as isize);
    i -= 1;

    while i >= 0 && *target.offset(i as isize) <= 32 {
        *target.offset(i as isize) = 0;
        i -= 1;
    }

    target
}
#[no_mangle]
pub unsafe extern "C" fn mySplit(name: *mut i8, value: *mut i8, source: *mut i8, splitChar: i8) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut k: i32 = 0;

    while *source.offset(i as isize) != 0 && j <= 510 && *source.offset(i as isize) != splitChar {
        *name.offset(j as isize) = *source.offset(i as isize);
        i += 1;
        j += 1;
    }

    if *source.offset(i as isize) != 0 {
        i += 1;
        while k <= 510 && *source.offset(i as isize) != 0 {
            *value.offset(k as isize) = *source.offset(i as isize);
            i += 1;
            k += 1;
        }
    }

    *name.offset(j as isize) = 0;
    *value.offset(k as isize) = 0;

    myTrim(name, name);
    myTrim(value, value);
}
#[no_mangle]
pub unsafe extern "C" fn IP2String(target: *mut i8, ip: MYDWORD) -> *mut i8 {
    let mut inaddr: data15 = data15__make_0();
    inaddr.__bindgen_anon_1.set_ip((ip) as _);
    sprintf(target, b"%u.%u.%u.%u\0".as_ptr() as *const i8, inaddr.__bindgen_anon_1.octate[0] as u32, inaddr.__bindgen_anon_1.octate[1] as u32, inaddr.__bindgen_anon_1.octate[2] as u32, inaddr.__bindgen_anon_1.octate[3] as u32);
    return target;
}
#[no_mangle]
pub unsafe extern "C" fn isIP(mut string: *mut i8) -> bool {
    let mut j = 0;

    while *string != 0 {
        if *string == b'.' as i8 && *string.offset(1) != b'.' as i8 {
            j += 1;
        } else if *string < b'0' as i8 || *string > b'9' as i8 {
            return false;
        }
        string = string.add(1);
    }

    if j == 3 {
        return true;
    } else {
        return false;
    }
}
#[no_mangle]
pub unsafe extern "C" fn myUpper(string: *mut i8) -> *mut i8 {
    let diff: i8 = (b'a' - b'A') as i8;
    let len: MYWORD = strlen(string) as MYWORD;
    let mut i: i32 = 0 as i32;
    while i < len as i32 {
        if *string.offset(i as isize) >= b'a' as i8 && *string.offset(i as isize) <= b'z' as i8 {
            *string.offset(i as isize) -= diff;
        }
        i += 1;
    }
    return string;
}
#[no_mangle]
pub unsafe extern "C" fn myLower(string: *mut i8) -> *mut i8 {
    let diff: i8 = b'a' as i8 - b'A' as i8;
    let len: MYWORD = strlen(string) as MYWORD;
    let mut i = 0;
    while i < len {
        if *string.offset(i as isize) >= b'A' as i8 && *string.offset(i as isize) <= b'Z' as i8 {
            *string.offset(i as isize) += diff;
        }
        i += 1;
    }
    string
}
#[no_mangle]
pub unsafe extern "C" fn init(lpParam: *mut core::ffi::c_void) {
    memset((core::ptr::addr_of_mut!(cfig)).cast(), 0, core::mem::size_of_val(&*core::ptr::addr_of!(cfig)));

    GetModuleFileName(core::ptr::null_mut(), core::ptr::addr_of_mut!(extbuff) as *mut i8, _MAX_PATH);
    let mut fileExt: *mut i8 = strrchr(core::ptr::addr_of_mut!(extbuff) as *mut i8, (b'.' as i8) as _) as *mut i8;
    *fileExt = 0;
    sprintf(core::ptr::addr_of_mut!(iniFile) as *mut i8, b"%s.ini\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(extbuff) as *mut i8);
    sprintf(core::ptr::addr_of_mut!(lnkFile) as *mut i8, b"%s.url\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(extbuff) as *mut i8);
    fileExt = strrchr(core::ptr::addr_of_mut!(extbuff) as *mut i8, (b'\\' as i8) as _) as *mut i8;
    *fileExt = 0;
    fileExt = fileExt.add(1);
    sprintf(core::ptr::addr_of_mut!(logFile) as *mut i8, b"%s\\log\\%s%%Y%%m%%d.log\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(extbuff) as *mut i8, fileExt);

    let mut f: *mut FILE = core::ptr::null_mut();
    let mut raw = [0i8; 512];
    let mut name = [0i8; 512];
    let mut value = [0i8; 512];

    if verbatim != 0 {
        cfig.logLevel = 2;
        printf(b"%s\n\n\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(sVersion) as *mut i8);
    } else {
        f = openSection(b"LOGGING\0".as_ptr() as *const i8, 1, core::ptr::addr_of_mut!(iniFile) as *mut i8);
        if !f.is_null() {
            cfig.logLevel = 1;
            tempbuff[0] = 0;

            while !readSection(raw.as_mut_ptr(), f).is_null() {
                if _stricmp(raw.as_mut_ptr(), b"None\0".as_ptr() as *const i8) == 0 {
                    cfig.logLevel = 0;
                } else if _stricmp(raw.as_mut_ptr(), b"Errors\0".as_ptr() as *const i8) == 0 {
                    cfig.logLevel = 1;
                } else if _stricmp(raw.as_mut_ptr(), b"All\0".as_ptr() as *const i8) == 0 {
                    cfig.logLevel = 2;
                } else {
                    sprintf(core::ptr::addr_of_mut!(tempbuff) as *mut i8, b"Section [LOGGING], Invalid LogLevel: %s\0".as_ptr() as *const i8, raw.as_mut_ptr());
                }
            }
        }
    }

    if verbatim == 0 && cfig.logLevel != 0 && logFile[0] != 0 {
        let mut t: time_t = (time(core::ptr::null_mut())) as time_t;
        let ttm: *mut tm = localtime(core::ptr::addr_of_mut!(t));
        loggingDay = (*ttm).tm_yday as u16;
        strftime(core::ptr::addr_of_mut!(extbuff) as *mut i8, core::mem::size_of_val(&*core::ptr::addr_of!(extbuff)), core::ptr::addr_of_mut!(logFile) as *mut i8, ttm);

        cfig.logfile = fopen(core::ptr::addr_of_mut!(extbuff) as *mut i8, b"at\0".as_ptr() as *const i8);

        if !cfig.logfile.is_null() {
            WritePrivateProfileString(b"InternetShortcut\0".as_ptr() as *const i8, b"URL\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(extbuff) as *mut i8, core::ptr::addr_of_mut!(lnkFile) as *mut i8);
            WritePrivateProfileString(b"InternetShortcut\0".as_ptr() as *const i8, b"IconIndex\0".as_ptr() as *const i8, b"0\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(lnkFile) as *mut i8);
            WritePrivateProfileString(b"InternetShortcut\0".as_ptr() as *const i8, b"IconFile\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(extbuff) as *mut i8, core::ptr::addr_of_mut!(lnkFile) as *mut i8);
            sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"%s Starting..\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(sVersion) as *mut i8);
            logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);

            if tempbuff[0] != 0 {
                logMess__1(core::ptr::addr_of_mut!(tempbuff) as *mut i8, 0);
            }
        }
    }

    let wVersionRequested: MYWORD = MAKEWORD!(1, 1);
    WSAStartup(wVersionRequested, core::ptr::addr_of_mut!(cfig.wsaData));

    if cfig.wsaData.wVersion != wVersionRequested {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"WSAStartup Error\0".as_ptr() as *const i8);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    }

    f = openSection(b"HOME\0".as_ptr() as *const i8, 1, core::ptr::addr_of_mut!(iniFile) as *mut i8);
    if !f.is_null() {
        while !readSection(raw.as_mut_ptr(), f).is_null() {
            mySplit(name.as_mut_ptr(), value.as_mut_ptr(), raw.as_mut_ptr(), b'=' as i8);

            if ((strlen(value.as_mut_ptr())) != 0) {
                if cfig.homes[0].alias[0] == 0 && cfig.homes[0].target[0] != 0 {
                    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Section [HOME], alias and bare path mixup, entry %s ignored\0".as_ptr() as *const i8, raw.as_mut_ptr());
                    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                } else if !strchr(name.as_mut_ptr(), (notFileSep) as _).is_null() || !strchr(name.as_mut_ptr(), (fileSep) as _).is_null() || !strchr(name.as_mut_ptr(), (b'>' as i8) as _).is_null() || !strchr(name.as_mut_ptr(), (b'<' as i8) as _).is_null() || !strchr(name.as_mut_ptr(), (b'.' as i8) as _).is_null() {
                    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Section [HOME], invalid chars in alias %s, entry ignored\0".as_ptr() as *const i8, name.as_mut_ptr());
                    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                } else if name[0] != 0 && strlen(name.as_mut_ptr()) < 64 && value[0] != 0 {
                    let mut i: usize = 0;
                    while i < (MAX_SERVERS as _) {
                        if cfig.homes[i].alias[0] != 0 && _stricmp(name.as_mut_ptr(), core::ptr::addr_of_mut!(cfig.homes[i].alias) as *mut i8) == 0 {
                            sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Section [HOME], Duplicate Entry: %s ignored\0".as_ptr() as *const i8, raw.as_mut_ptr());
                            logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                            break;
                        } else if cfig.homes[i].alias[0] == 0 {
                            strcpy(core::ptr::addr_of_mut!(cfig.homes[i].alias) as *mut i8, name.as_mut_ptr());
                            strcpy(core::ptr::addr_of_mut!(cfig.homes[i].target) as *mut i8, value.as_mut_ptr());

                            if cfig.homes[i].target[strlen(core::ptr::addr_of_mut!(cfig.homes[i].target) as *mut i8) - 1] != fileSep {
                                tempbuff[0] = fileSep;
                                tempbuff[1] = 0;
                                strcat(core::ptr::addr_of_mut!(cfig.homes[i].target) as *mut i8, core::ptr::addr_of_mut!(tempbuff) as *mut i8);
                            }

                            break;
                        }
                        i += 1;
                    }
                } else {
                    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Section [HOME], alias %s too large\0".as_ptr() as *const i8, name.as_mut_ptr());
                    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                }
            } else if cfig.homes[0].alias[0] == 0 && cfig.homes[0].target[0] == 0 {
                strcpy(core::ptr::addr_of_mut!(cfig.homes[0].target) as *mut i8, name.as_mut_ptr());

                if cfig.homes[0].target[strlen(core::ptr::addr_of_mut!(cfig.homes[0].target) as *mut i8) - 1] != fileSep {
                    tempbuff[0] = fileSep;
                    tempbuff[1] = 0;
                    strcat(core::ptr::addr_of_mut!(cfig.homes[0].target) as *mut i8, core::ptr::addr_of_mut!(tempbuff) as *mut i8);
                }
            } else if cfig.homes[0].alias[0] != 0 {
                sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Section [HOME], alias and bare path mixup, entry %s ignored\0".as_ptr() as *const i8, raw.as_mut_ptr());
                logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
            } else if cfig.homes[0].target[0] != 0 {
                sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Section [HOME], Duplicate Path: %s ignored\0".as_ptr() as *const i8, raw.as_mut_ptr());
                logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
            } else {
                sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Section [HOME], missing = sign, Invalid Entry: %s ignored\0".as_ptr() as *const i8, raw.as_mut_ptr());
                logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
            }
        }
    }

    if cfig.homes[0].target[0] == 0 {
        GetModuleFileName(core::ptr::null_mut(), core::ptr::addr_of_mut!(cfig.homes[0].target) as *mut i8, UCHAR_MAX);
        let mut iniFileExt: *mut i8 = strrchr(core::ptr::addr_of_mut!(cfig.homes[0].target) as *mut i8, (fileSep) as _) as *mut i8;
        iniFileExt = iniFileExt.add(1);
        *iniFileExt = 0;
    }

    cfig.fileRead = (true) as i8;

    f = openSection(b"TFTP-OPTIONS\0".as_ptr() as *const i8, 1, core::ptr::addr_of_mut!(iniFile) as *mut i8);
    if !f.is_null() {
        while !readSection(raw.as_mut_ptr(), f).is_null() {
            mySplit(name.as_mut_ptr(), value.as_mut_ptr(), raw.as_mut_ptr(), b'=' as i8);

            if ((strlen(value.as_mut_ptr())) != 0) {
                if _stricmp(name.as_mut_ptr(), b"blksize\0".as_ptr() as *const i8) == 0 {
                    let tblksize: MYDWORD = atol(value.as_mut_ptr()) as MYDWORD;

                    if tblksize < 512 {
                        blksize = 512;
                    } else if tblksize > USHRT_MAX - 32 {
                        blksize = (USHRT_MAX - 32) as u16;
                    } else {
                        blksize = tblksize as u16;
                    }
                } else if _stricmp(name.as_mut_ptr(), b"threadpoolsize\0".as_ptr() as *const i8) == 0 {
                    minThreads = atol(value.as_mut_ptr()) as u16;
                    if minThreads < 1 {
                        minThreads = 0;
                    } else if minThreads > 100 {
                        minThreads = 100;
                    }
                } else if _stricmp(name.as_mut_ptr(), b"timeout\0".as_ptr() as *const i8) == 0 {
                    timeout = atol(value.as_mut_ptr()) as u16;
                    if timeout < 1 {
                        timeout = 1;
                    } else if timeout > (UCHAR_MAX as u16) {
                        timeout = (UCHAR_MAX as u16);
                    }
                } else if _stricmp(name.as_mut_ptr(), b"Read\0".as_ptr() as *const i8) == 0 {
                    if !strchr(b"Yy\0".as_ptr() as *const i8, (*value.as_mut_ptr()) as _).is_null() {
                        cfig.fileRead = (true) as i8;
                    } else {
                        cfig.fileRead = (false) as i8;
                    }
                } else if _stricmp(name.as_mut_ptr(), b"Write\0".as_ptr() as *const i8) == 0 {
                    if !strchr(b"Yy\0".as_ptr() as *const i8, (*value.as_mut_ptr()) as _).is_null() {
                        cfig.fileWrite = (true) as i8;
                    } else {
                        cfig.fileWrite = (false) as i8;
                    }
                } else if _stricmp(name.as_mut_ptr(), b"Overwrite\0".as_ptr() as *const i8) == 0 {
                    if !strchr(b"Yy\0".as_ptr() as *const i8, (*value.as_mut_ptr()) as _).is_null() {
                        cfig.fileOverwrite = (true) as i8;
                    } else {
                        cfig.fileOverwrite = (false) as i8;
                    }
                } else if _stricmp(name.as_mut_ptr(), b"port-range\0".as_ptr() as *const i8) == 0 {
                    let mut ptr: *mut i8 = strchr(value.as_mut_ptr(), (b'-' as i8) as _) as *mut i8;
                    if !ptr.is_null() {
                        *ptr = 0;
                        cfig.minport = (atol(value.as_mut_ptr()) as u16) as _;
                        ptr = ptr.add(1);
                        cfig.maxport = (atol(ptr) as u16) as _;

                        if cfig.minport < 1024 || cfig.minport >= (USHRT_MAX as i32) || cfig.maxport < 1024 || cfig.maxport >= (USHRT_MAX as i32) || cfig.minport > cfig.maxport {
                            cfig.minport = 0;
                            cfig.maxport = 0;

                            sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Invalid port range %s\0".as_ptr() as *const i8, value.as_mut_ptr());
                            logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                        }
                    } else {
                        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Invalid port range %s\0".as_ptr() as *const i8, value.as_mut_ptr());
                        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                    }
                } else {
                    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Warning: unknown option %s, ignored\0".as_ptr() as *const i8, name.as_mut_ptr());
                    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                }
            }
        }
    }

    f = openSection(b"ALLOWED-CLIENTS\0".as_ptr() as *const i8, 1, core::ptr::addr_of_mut!(iniFile) as *mut i8);
    if !f.is_null() {
        let mut i: MYWORD = 0;

        while !readSection(raw.as_mut_ptr(), f).is_null() {
            if (i as usize) < _countof!(cfig.hostRanges) as usize {
                let mut rs: MYDWORD = 0;
                let mut re: MYDWORD = 0;
                mySplit(name.as_mut_ptr(), value.as_mut_ptr(), raw.as_mut_ptr(), b'-' as i8);
                rs = htonl(my_inet_addr(name.as_mut_ptr()));

                if ((strlen(value.as_mut_ptr())) != 0) {
                    re = htonl(my_inet_addr(value.as_mut_ptr()));
                } else {
                    re = rs;
                }

                if rs != 0 && rs != INADDR_NONE && re != 0 && re != INADDR_NONE && rs <= re {
                    cfig.hostRanges[i as usize].rangeStart = rs;
                    cfig.hostRanges[i as usize].rangeEnd = re;
                    i += 1;
                } else {
                    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Section [ALLOWED-CLIENTS] Invalid entry %s in ini file, ignored\0".as_ptr() as *const i8, raw.as_mut_ptr());
                    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                }
            }
        }
    }

    if verbatim != 0 {
        printf(b"starting TFTP...\n\0".as_ptr() as *const i8);
    } else {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"starting TFTP service\0".as_ptr() as *const i8);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    }

    let mut i: usize = 0;
    while i < (MAX_SERVERS as _) {
        if cfig.homes[i].target[0] != 0 {
            sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"alias /%s is mapped to %s\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(cfig.homes[i].alias) as *mut i8, core::ptr::addr_of_mut!(cfig.homes[i].target) as *mut i8);
            logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
        }
        i += 1;
    }

    if cfig.hostRanges[0].rangeStart != 0 {
        let mut temp = [0i8; 128];

        let mut i: MYWORD = 0;
        while (i as usize) < _countof!(cfig.hostRanges) as usize && cfig.hostRanges[i as usize].rangeStart != 0 {
            sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"%s\0".as_ptr() as *const i8, b"permitted clients: \0".as_ptr() as *const i8);
            sprintf(temp.as_mut_ptr(), b"%s-\0".as_ptr() as *const i8, IP2String(core::ptr::addr_of_mut!(tempbuff) as *mut i8, htonl(cfig.hostRanges[i as usize].rangeStart)));
            strcat(core::ptr::addr_of_mut!(logBuff) as *mut i8, temp.as_mut_ptr());
            sprintf(temp.as_mut_ptr(), b"%s\0".as_ptr() as *const i8, IP2String(core::ptr::addr_of_mut!(tempbuff) as *mut i8, htonl(cfig.hostRanges[i as usize].rangeEnd)));
            strcat(core::ptr::addr_of_mut!(logBuff) as *mut i8, temp.as_mut_ptr());
            logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
            i += 1;
        }
    } else {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"%s\0".as_ptr() as *const i8, b"permitted clients: all\0".as_ptr() as *const i8);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    }

    if cfig.minport != 0 {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"server port range: %u-%u\0".as_ptr() as *const i8, cfig.minport, cfig.maxport);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    } else {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"server port range: all\0".as_ptr() as *const i8);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    }

    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"max blksize: %u\0".as_ptr() as *const i8, blksize as core::ffi::c_uint);
    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"default blksize: %u\0".as_ptr() as *const i8, 512);
    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"default timeout: %u\0".as_ptr() as *const i8, timeout as core::ffi::c_uint);
    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"file read allowed: %s\0".as_ptr() as *const i8, if ((cfig.fileRead) != 0) { b"Yes\0".as_ptr() as *const i8 } else { b"No\0".as_ptr() as *const i8 });
    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"file create allowed: %s\0".as_ptr() as *const i8, if ((cfig.fileWrite) != 0) { b"Yes\0".as_ptr() as *const i8 } else { b"No\0".as_ptr() as *const i8 });
    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"file overwrite allowed: %s\0".as_ptr() as *const i8, if ((cfig.fileOverwrite) != 0) { b"Yes\0".as_ptr() as *const i8 } else { b"No\0".as_ptr() as *const i8 });
    logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);

    if verbatim == 0 {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"logging: %s\0".as_ptr() as *const i8, if cfig.logLevel > 1 { b"all\0".as_ptr() as *const i8 } else { b"errors\0".as_ptr() as *const i8 });
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    }

    lEvent = CreateEvent(
        core::ptr::null_mut(),                  // default security descriptor
        (FALSE) as BOOL,                 // ManualReset
        (TRUE) as BOOL,                  // Signalled
        TEXT!(['A' as u16, 'c' as u16, 'h' as u16, 'a' as u16, 'l' as u16, 'T' as u16, 'F' as u16, 'T' as u16, 'S' as u16, 'e' as u16, 'r' as u16, 'v' as u16, 'e' as u16, 'r' as u16, 'L' as u16, 'o' as u16, 'g' as u16, 'E' as u16, 'v' as u16, 'e' as u16, 'n' as u16, 't' as u16, 0].as_ptr()) as *const i8);  // object name

    if lEvent.is_null() {
        printf(b"CreateEvent error: %lu\n\0".as_ptr() as *const i8, GetLastError());
        exit(-1);
    } else if GetLastError() == ERROR_ALREADY_EXISTS {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"CreateEvent opened an existing Event\nServer May already be Running\0".as_ptr() as *const i8);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 0);
        exit(-1);
    }

    tEvent = CreateEvent(
        core::ptr::null_mut(),                  // default security descriptor
        (FALSE) as BOOL,                 // ManualReset
        (FALSE) as BOOL,                 // Signalled
        TEXT!(['A' as u16, 'c' as u16, 'h' as u16, 'a' as u16, 'l' as u16, 'T' as u16, 'F' as u16, 'T' as u16, 'S' as u16, 'e' as u16, 'r' as u16, 'v' as u16, 'e' as u16, 'r' as u16, 'T' as u16, 'h' as u16, 'r' as u16, 'e' as u16, 'a' as u16, 'd' as u16, 'E' as u16, 'v' as u16, 'e' as u16, 'n' as u16, 't' as u16, 0].as_ptr()) as *const i8);  // object name

    if tEvent.is_null() {
        printf(b"CreateEvent error: %lu\n\0".as_ptr() as *const i8, GetLastError());
        exit(-1);
    } else if GetLastError() == ERROR_ALREADY_EXISTS {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"CreateEvent opened an existing Event\nServer May already be Running\0".as_ptr() as *const i8);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 0);
        exit(-1);
    }

    sEvent = CreateEvent(
        core::ptr::null_mut(),                  // default security descriptor
        (FALSE) as BOOL,                 // ManualReset
        (TRUE) as BOOL,                  // Signalled
        TEXT!(['A' as u16, 'c' as u16, 'h' as u16, 'a' as u16, 'l' as u16, 'T' as u16, 'F' as u16, 'T' as u16, 'S' as u16, 'e' as u16, 'r' as u16, 'v' as u16, 'e' as u16, 'r' as u16, 'S' as u16, 'o' as u16, 'c' as u16, 'k' as u16, 'e' as u16, 't' as u16, 'E' as u16, 'v' as u16, 'e' as u16, 'n' as u16, 't' as u16, 0].as_ptr()) as *const i8);  // object name

    if sEvent.is_null() {
        printf(b"CreateEvent error: %lu\n\0".as_ptr() as *const i8, GetLastError());
        exit(-1);
    } else if GetLastError() == ERROR_ALREADY_EXISTS {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"CreateEvent opened an existing Event\nServer May already be Running\0".as_ptr() as *const i8);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 0);
        exit(-1);
    }

    cEvent = CreateEvent(
        core::ptr::null_mut(),                  // default security descriptor
        (FALSE) as BOOL,                 // ManualReset
        (TRUE) as BOOL,                  // Signalled
        TEXT!(['A' as u16, 'c' as u16, 'h' as u16, 'a' as u16, 'l' as u16, 'T' as u16, 'F' as u16, 'T' as u16, 'S' as u16, 'e' as u16, 'r' as u16, 'v' as u16, 'e' as u16, 'r' as u16, 'C' as u16, 'o' as u16, 'u' as u16, 'n' as u16, 't' as u16, 'E' as u16, 'v' as u16, 'e' as u16, 'n' as u16, 't' as u16, 0].as_ptr()) as *const i8);  // object name

    if cEvent.is_null() {
        printf(b"CreateEvent error: %lu\n\0".as_ptr() as *const i8, GetLastError());
        exit(-1);
    } else if GetLastError() == ERROR_ALREADY_EXISTS {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"CreateEvent opened an existing Event\nServer May already be Running\0".as_ptr() as *const i8);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 0);
        exit(-1);
    }

    if minThreads != 0 {
        let mut i: i32 = 0;
        while i < minThreads as i32 {
            _beginthread(
                Some(processRequest),                 // thread function
                0,         // default security attributes
                core::ptr::null_mut());         // argument to thread function
            i += 1;
        }

        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"thread pool size: %u\0".as_ptr() as *const i8, minThreads as core::ffi::c_uint);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    }

    let mut i: usize = 0;
    while i < (MAX_SERVERS as _) && network.tftpConn[i].port != 0 {
        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"listening on: %s:%i\0".as_ptr() as *const i8, IP2String(core::ptr::addr_of_mut!(tempbuff) as *mut i8, network.tftpConn[i].server), network.tftpConn[i].port as core::ffi::c_uint);
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
        i += 1;
    }

    loop {
        'body: {
            memset((core::ptr::addr_of_mut!(newNetwork)).cast(), 0, core::mem::size_of::<data1>());

            let mut bindfailed: bool = false;

            f = openSection(b"LISTEN-ON\0".as_ptr() as *const i8, 1, core::ptr::addr_of_mut!(iniFile) as *mut i8);
            if !f.is_null() {
                let mut i: MYBYTE = 0;

                while !readSection(raw.as_mut_ptr(), f).is_null() {
                    let mut port: MYWORD = 69;

                    cfig.ifspecified = true;
                    mySplit(name.as_mut_ptr(), value.as_mut_ptr(), raw.as_mut_ptr(), b':' as i8);

                    if value[0] != 0 {
                        port = atoi(value.as_mut_ptr()) as MYWORD;
                    }

                    if i < (MAX_SERVERS as MYBYTE) {
                        if isIP(name.as_mut_ptr()) {
                            let addr: MYDWORD = my_inet_addr(name.as_mut_ptr());

                            if addr == 0 {
                                newNetwork.listenServers[0 as usize] = 0;
                                newNetwork.listenPorts[0 as usize] = port;
                                fclose(f);
                                break;
                            } else if findServer(core::ptr::addr_of_mut!(newNetwork.listenServers) as *mut MYDWORD, addr).is_null() {
                                newNetwork.listenServers[i as usize] = addr;
                                newNetwork.listenPorts[i as usize] = port;
                                i += 1;
                            }
                        } else {
                            sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Warning: Section [LISTEN-ON], Invalid Interface Address %s, ignored\0".as_ptr() as *const i8, raw.as_mut_ptr());
                            logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                        }
                    }
                }
            }

            if !cfig.ifspecified {
                sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"detecting Interfaces..\0".as_ptr() as *const i8);
                logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                getInterfaces(core::ptr::addr_of_mut!(newNetwork));

                let mut n: MYBYTE = 0;
                while n < (MAX_SERVERS as MYBYTE) && newNetwork.staticServers[n as usize] != 0 {
                    newNetwork.listenServers[n as usize] = newNetwork.staticServers[n as usize];
                    newNetwork.listenPorts[n as usize] = 69;
                    n += 1;
                }
            }

            let mut i: MYBYTE = 0;

            let mut j: usize = 0;
            while j < (MAX_SERVERS as _) && newNetwork.listenPorts[j] != 0 {
                let mut k: usize = 0;

                while k < (MAX_SERVERS as _) && network.tftpConn[k].loaded {
                    if network.tftpConn[k].ready && network.tftpConn[k].server == newNetwork.listenServers[j] && network.tftpConn[k].port == newNetwork.listenPorts[j] {
                        break;
                    }
                    k += 1;
                }

                if network.tftpConn[k].ready && network.tftpConn[k].server == newNetwork.listenServers[j] && network.tftpConn[k].port == newNetwork.listenPorts[j] {
                    memcpy((core::ptr::addr_of_mut!(newNetwork.tftpConn[i as usize])).cast(), core::ptr::addr_of_mut!(network.tftpConn[k]) as *const core::ffi::c_void, core::mem::size_of::<tftpConnType>());

                    if newNetwork.maxFD < newNetwork.tftpConn[i as usize].sock {
                        newNetwork.maxFD = newNetwork.tftpConn[i as usize].sock;
                    }

                    network.tftpConn[k].ready = false;
                    //printf("%d, %s found\n", i, IP2String(tempbuff, newNetwork.tftpConn[i].server));
                    i += 1;
                    j += 1;
                    continue;
                } else {
                    newNetwork.tftpConn[i as usize].sock = socket((PF_INET as i32), (SOCK_DGRAM as i32), (IPPROTO_UDP as i32));

                    if newNetwork.tftpConn[i as usize].sock == INVALID_SOCKET {
                        bindfailed = true;
                        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Failed to Create Socket\0".as_ptr() as *const i8);
                        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                        j += 1;
                        continue;
                    }

                    //printf("Socket %u\n", newNetwork.tftpConn[i].sock);

                    (*_errno()) = 0;
                    newNetwork.tftpConn[i as usize].addr.sin_family = (AF_INET as i16);
                    newNetwork.tftpConn[i as usize].addr.sin_addr.S_un.S_addr = newNetwork.listenServers[j];
                    newNetwork.tftpConn[i as usize].addr.sin_port = htons(newNetwork.listenPorts[j]);
                    let nRet: i32 = bind(newNetwork.tftpConn[i as usize].sock, core::ptr::addr_of_mut!(newNetwork.tftpConn[i as usize].addr) as *mut sockaddr, core::mem::size_of::<sockaddr_in>() as i32);

                    if nRet == SOCKET_ERROR || (*_errno()) != 0 {
                        bindfailed = true;
                        closesocket(newNetwork.tftpConn[i as usize].sock);
                        sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"%s Port %i bind failed\0".as_ptr() as *const i8, IP2String(core::ptr::addr_of_mut!(tempbuff) as *mut i8, newNetwork.listenServers[j]), newNetwork.listenPorts[j] as core::ffi::c_uint);
                        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                        j += 1;
                        continue;
                    }

                    network.tftpConn[i as usize].loaded = true;
                    newNetwork.tftpConn[i as usize].loaded = true;
                    newNetwork.tftpConn[i as usize].ready = true;
                    newNetwork.tftpConn[i as usize].server = newNetwork.listenServers[j];
                    newNetwork.tftpConn[i as usize].port = newNetwork.listenPorts[j];

                    //printf("%d, %s created\n", i, IP2String(tempbuff, newNetwork.tftpConn[i].server));

                    if newNetwork.maxFD < newNetwork.tftpConn[i as usize].sock {
                        newNetwork.maxFD = newNetwork.tftpConn[i as usize].sock;
                    }

                    if newNetwork.listenServers[j] == 0 {
                        break;
                    }

                    i += 1;
                }
                j += 1;
            }

            if bindfailed {
                cfig.failureCount += 1;
            } else {
                cfig.failureCount = 0;
            }

            closeConn();
            memcpy((core::ptr::addr_of_mut!(network)).cast(), core::ptr::addr_of_mut!(newNetwork) as *const core::ffi::c_void, core::mem::size_of::<data1>());

            //printf("%i %i %i\n", network.tftpConn[0].ready, network.dnsUdpConn[0].ready, network.dnsTcpConn[0].ready);

            if !network.tftpConn[0 as usize].ready {
                sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"No Static Interface ready, Waiting...\0".as_ptr() as *const i8);
                logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                break 'body;
            }

            let mut i: usize = 0;
            while i < (MAX_SERVERS as _) && network.tftpConn[i].loaded {
                sprintf(core::ptr::addr_of_mut!(logBuff) as *mut i8, b"Listening On: %s:%d\0".as_ptr() as *const i8, IP2String(core::ptr::addr_of_mut!(tempbuff) as *mut i8, network.tftpConn[i].server), network.tftpConn[i].port as core::ffi::c_uint);
                logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
                i += 1;
            }

            network.ready = true;
        }
        if !detectChange() {
            break;
        }
    }

    //printf("Exiting Init\n");

    _endthread();
    return;
}
#[no_mangle]
pub unsafe extern "C" fn detectChange() -> bool {
    if cfig.failureCount == 0 {
        if cfig.ifspecified {
            return false;
        }
    }

    let mut eventWait: MYDWORD = UINT_MAX;

    if cfig.failureCount != 0 {
        eventWait = 10000 * (1 << cfig.failureCount);
    }

    let mut overlap: OVERLAPPED = core::mem::zeroed();
    let mut ret: MYDWORD;
    let mut hand: HANDLE = core::ptr::null_mut();
    overlap.hEvent = WSACreateEvent();

    ret = NotifyAddrChange(core::ptr::addr_of_mut!(hand), core::ptr::addr_of_mut!(overlap));

    if ret != NO_ERROR {
        if WSAGetLastError() != (WSA_IO_PENDING as i32) {
            printf(
                b"NotifyAddrChange error...%d\n\0".as_ptr() as *const i8,
                WSAGetLastError(),
            );
            return true;
        }
    }

    if WaitForSingleObject(overlap.hEvent, eventWait) == WAIT_OBJECT_0 {
        WSACloseEvent(overlap.hEvent);
    }

    network.ready = false;

    while network.busy {
        Sleep(1000);
    }

    if cfig.failureCount != 0 {
        sprintf(
            core::ptr::addr_of_mut!(logBuff) as *mut i8,
            b"Retrying failed Listening Interfaces..\0".as_ptr() as *const i8,
        );
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    } else {
        sprintf(
            core::ptr::addr_of_mut!(logBuff) as *mut i8,
            b"Network changed, re-detecting Interfaces..\0".as_ptr() as *const i8,
        );
        logMess__1(core::ptr::addr_of_mut!(logBuff) as *mut i8, 1);
    }

    return true;
}
#[no_mangle]
pub unsafe extern "C" fn getInterfaces(network_local: *mut data1) {
    memset(network_local as *mut core::ffi::c_void, 0 as i32, core::mem::size_of::<data1>());

    let sd: SOCKET = WSASocket((PF_INET as i32), (SOCK_DGRAM as i32), 0, core::ptr::null_mut(), 0, 0);

    if sd == INVALID_SOCKET {
        return;
    }

    let mut InterfaceList: [INTERFACE_INFO; MAX_SERVERS as usize] = core::mem::zeroed();
    let mut nBytesReturned: u32 = 0;

    if WSAIoctl(sd, SIO_GET_INTERFACE_LIST, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(InterfaceList) as *mut core::ffi::c_void,
                 core::mem::size_of::<[INTERFACE_INFO; MAX_SERVERS as usize]>() as u32, core::ptr::addr_of_mut!(nBytesReturned), core::ptr::null_mut(), None) == SOCKET_ERROR
    {
        return;
    }

    let nNumInterfaces: i32 = (nBytesReturned as usize / core::mem::size_of::<INTERFACE_INFO>()) as i32;

    let mut i: i32 = 0;
    while i < nNumInterfaces {
        let pAddress: *mut sockaddr_in = core::ptr::addr_of_mut!(InterfaceList[i as usize].iiAddress) as *mut sockaddr_in;
        let nFlags: u32 = InterfaceList[i as usize].iiFlags;

        if (*pAddress).sin_addr.S_un.S_addr != 0 {
            addServer((*network_local).allServers.as_mut_ptr(), (*pAddress).sin_addr.S_un.S_addr);

            if (nFlags & IFF_POINTTOPOINT) == 0 && (nFlags & IFF_UP) != 0 {
                addServer((*network_local).staticServers.as_mut_ptr(), (*pAddress).sin_addr.S_un.S_addr);
            }
        }

        i += 1;
    }

    closesocket(sd);
}
#[no_mangle]
pub unsafe extern "C" fn addServer(array: *mut MYDWORD, ip: MYDWORD) -> bool {
    let mut i: MYBYTE = 0;
    while i < (MAX_SERVERS as MYBYTE) {
        if ip == 0 || *array.add(i as usize) == ip {
            return false;
        } else if *array.add(i as usize) == 0 {
            *array.add(i as usize) = ip;
            return true;
        }
        i += 1;
    }
    return false;
}
#[no_mangle]
pub unsafe extern "C" fn findServer(array: *mut MYDWORD, ip: MYDWORD) -> *mut MYDWORD {
    if ip != 0 {
        let mut i: MYBYTE = 0;
        while i < (MAX_SERVERS as MYBYTE) && *array.add(i as usize) != 0 {
            if *array.add(i as usize) == ip {
                return array.add(i as usize);
            }
            i = i.wrapping_add(1);
        }
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn logMess__1(logBuff_local: *mut i8, logLevel: MYBYTE) {
    WaitForSingleObject(lEvent, INFINITE);

    if verbatim != 0 {
        printf(b"%s\n\0".as_ptr() as *const i8, logBuff_local);
    } else if !cfig.logfile.is_null() && logLevel <= cfig.logLevel {
        let mut t: time_t = (time(core::ptr::null_mut())) as time_t;
        let ttm: *mut tm = localtime(core::ptr::addr_of_mut!(t));

        if (*ttm).tm_yday != loggingDay as i32 {
            loggingDay = (*ttm).tm_yday as u16;
            strftime(
                core::ptr::addr_of_mut!(extbuff) as *mut i8,
                core::mem::size_of::<[i8; 260]>(),
                core::ptr::addr_of!(logFile) as *const i8,
                ttm,
            );
            fprintf(
                cfig.logfile,
                b"Logging Continued on file %s\n\0".as_ptr() as *const i8,
                core::ptr::addr_of!(extbuff) as *const i8,
            );
            fclose(cfig.logfile);
            cfig.logfile = fopen(
                core::ptr::addr_of!(extbuff) as *const i8,
                b"at\0".as_ptr() as *const i8,
            );

            if !cfig.logfile.is_null() {
                fprintf(
                    cfig.logfile,
                    b"%s\n\n\0".as_ptr() as *const i8,
                    core::ptr::addr_of!(sVersion) as *const i8,
                );
                WritePrivateProfileString(
                    b"InternetShortcut\0".as_ptr() as *const i8,
                    b"URL\0".as_ptr() as *const i8,
                    core::ptr::addr_of!(extbuff) as *const i8,
                    core::ptr::addr_of!(lnkFile) as *const i8,
                );
                WritePrivateProfileString(
                    b"InternetShortcut\0".as_ptr() as *const i8,
                    b"IconIndex\0".as_ptr() as *const i8,
                    b"0\0".as_ptr() as *const i8,
                    core::ptr::addr_of!(lnkFile) as *const i8,
                );
                WritePrivateProfileString(
                    b"InternetShortcut\0".as_ptr() as *const i8,
                    b"IconFile\0".as_ptr() as *const i8,
                    core::ptr::addr_of!(extbuff) as *const i8,
                    core::ptr::addr_of!(lnkFile) as *const i8,
                );
            } else {
                return;
            }
        }

        strftime(
            core::ptr::addr_of_mut!(extbuff) as *mut i8,
            core::mem::size_of::<[i8; 260]>(),
            b"%d-%b-%y %X\0".as_ptr() as *const i8,
            ttm,
        );
        fprintf(
            cfig.logfile,
            b"[%s] %s\n\0".as_ptr() as *const i8,
            core::ptr::addr_of!(extbuff) as *const i8,
            logBuff_local,
        );
        fflush(cfig.logfile);
    }
    SetEvent(lEvent);
}
#[no_mangle]
pub unsafe extern "C" fn logMess__0(req: *mut request, logLevel: MYBYTE) {
    WaitForSingleObject(lEvent, INFINITE);

    let mut tempbuff_local: [i8; 256 as usize] = [0i8; 256 as usize];

    if verbatim != 0 {
        if (*req).__bindgen_anon_1.serverError.errormessage[0 as usize] == 0 {
            sprintf(
                addr_of_mut!((*req).__bindgen_anon_1.serverError.errormessage) as *mut i8,
                strerror((*_errno())),
            );
        }

        if (*req).path[0 as usize] != 0 {
            printf(
                b"Client %s:%u %s, %s\n\0".as_ptr() as *const i8,
                IP2String(
                    addr_of_mut!(tempbuff_local) as *mut i8,
                    (*req).client.sin_addr.S_un.S_addr,
                ),
                ntohs((*req).client.sin_port) as core::ffi::c_uint,
                addr_of_mut!((*req).path) as *mut i8,
                addr_of_mut!((*req).__bindgen_anon_1.serverError.errormessage) as *mut i8,
            );
        } else {
            printf(
                b"Client %s:%u, %s\n\0".as_ptr() as *const i8,
                IP2String(
                    addr_of_mut!(tempbuff_local) as *mut i8,
                    (*req).client.sin_addr.S_un.S_addr,
                ),
                ntohs((*req).client.sin_port) as core::ffi::c_uint,
                addr_of_mut!((*req).__bindgen_anon_1.serverError.errormessage) as *mut i8,
            );
        }
    } else if !cfig.logfile.is_null() && logLevel <= cfig.logLevel {
        let mut t: time_t = (time(core::ptr::null_mut())) as time_t;
        let ttm: *mut tm = localtime(addr_of_mut!(t));

        if (*ttm).tm_yday != loggingDay as i32 {
            loggingDay = (*ttm).tm_yday as u16;
            strftime(
                addr_of_mut!(extbuff) as *mut i8,
                core::mem::size_of::<[i8; 260]>(),
                addr_of_mut!(logFile) as *mut i8,
                ttm,
            );
            fprintf(
                cfig.logfile,
                b"Logging Continued on file %s\n\0".as_ptr() as *const i8,
                addr_of_mut!(extbuff) as *mut i8,
            );
            fclose(cfig.logfile);
            cfig.logfile = fopen(
                addr_of_mut!(extbuff) as *mut i8,
                b"at\0".as_ptr() as *const i8,
            );

            if !cfig.logfile.is_null() {
                fprintf(
                    cfig.logfile,
                    b"%s\n\n\0".as_ptr() as *const i8,
                    addr_of!(sVersion) as *const i8,
                );
                WritePrivateProfileString(
                    b"InternetShortcut\0".as_ptr() as *const i8,
                    b"URL\0".as_ptr() as *const i8,
                    addr_of_mut!(extbuff) as *mut i8,
                    addr_of_mut!(lnkFile) as *mut i8,
                );
                WritePrivateProfileString(
                    b"InternetShortcut\0".as_ptr() as *const i8,
                    b"IconIndex\0".as_ptr() as *const i8,
                    b"0\0".as_ptr() as *const i8,
                    addr_of_mut!(lnkFile) as *mut i8,
                );
                WritePrivateProfileString(
                    b"InternetShortcut\0".as_ptr() as *const i8,
                    b"IconFile\0".as_ptr() as *const i8,
                    addr_of_mut!(extbuff) as *mut i8,
                    addr_of_mut!(lnkFile) as *mut i8,
                );
            } else {
                return;
            }
        }

        strftime(
            addr_of_mut!(extbuff) as *mut i8,
            core::mem::size_of::<[i8; 260]>(),
            b"%d-%b-%y %X\0".as_ptr() as *const i8,
            ttm,
        );

        if (*req).path[0 as usize] != 0 {
            fprintf(
                cfig.logfile,
                b"[%s] Client %s:%u %s, %s\n\0".as_ptr() as *const i8,
                addr_of_mut!(extbuff) as *mut i8,
                IP2String(
                    addr_of_mut!(tempbuff_local) as *mut i8,
                    (*req).client.sin_addr.S_un.S_addr,
                ),
                ntohs((*req).client.sin_port) as core::ffi::c_uint,
                addr_of_mut!((*req).path) as *mut i8,
                addr_of_mut!((*req).__bindgen_anon_1.serverError.errormessage) as *mut i8,
            );
        } else {
            fprintf(
                cfig.logfile,
                b"[%s] Client %s:%u, %s\n\0".as_ptr() as *const i8,
                addr_of_mut!(extbuff) as *mut i8,
                IP2String(
                    addr_of_mut!(tempbuff_local) as *mut i8,
                    (*req).client.sin_addr.S_un.S_addr,
                ),
                ntohs((*req).client.sin_port) as core::ffi::c_uint,
                addr_of_mut!((*req).__bindgen_anon_1.serverError.errormessage) as *mut i8,
            );
        }

        fflush(cfig.logfile);
    }
    SetEvent(lEvent);
}
