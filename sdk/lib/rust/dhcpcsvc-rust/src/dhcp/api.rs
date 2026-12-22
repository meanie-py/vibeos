use crate::prelude::*;
use core::ffi::c_void;
use crate::dhcp::adapter::{FindAdapterKey, LoadAlternateConfiguration};
use crate::dhcpcsvc::dhcpcsvc::{MIDL_user_allocate, MIDL_user_free};

// ---- file-scope preamble (translated) ----
static mut ApiCriticalSection: CRITICAL_SECTION = unsafe { core::mem::zeroed() };

extern "C" {
    pub static mut hAdapterStateChangedEvent: HANDLE;
}

// ---- ApiInit ----
#[no_mangle]
pub unsafe extern "system" fn ApiInit() {
    InitializeCriticalSection(&mut ApiCriticalSection);
}

// ---- ApiLock ----
/// Who holds ApiCriticalSection: the `ApiLock()` call site, the thread, when it took the lock,
/// and (set by the dispatch loop) the timeout or protocol handler it is running under it.
/// Diagnostic only -- written by the holder, read racily by a stalled waiter.
static mut API_HOLDER_FILE: &str = "";
static mut API_HOLDER_LINE: u32 = 0;
static mut API_HOLDER_TID: DWORD = 0;
static mut API_HOLDER_TICK: DWORD = 0;
pub static mut API_HOLDER_ACTIVITY: usize = 0;

/// How long a waiter tries before naming the holder. Well under rtl-sync's CS timeout, so the
/// line lands before the STATUS_POSSIBLE_DEADLOCK reports and says WHERE the lock was taken.
const API_STALL_REPORT_MS: DWORD = 30_000;

/// api.c's ApiLock is a bare EnterCriticalSection. Divergence, diagnostic only: the lock
/// records its holder, and a waiter stalled for 30s prints that holder before it blocks. The
/// dhcp service deadlocked on this lock (2026-11-22 --no-net and 2026-11-28 net-on, chrome
/// sweeps) with the owner never identified -- rtl-sync's Deadlock line names a thread id, not
/// what that thread was doing. Not exported (api.c's is not in dhcpcsvc.spec either), so
/// `#[track_caller]` can carry the site.
///
/// [unguarded-lock] The RPC routines go through `with_api_lock`. Only the service's own threads
/// (dispatch.rs, adapter.rs) call this directly, and a fault there ends the process.
#[track_caller]
pub unsafe fn ApiLock() {
    let cs = core::ptr::addr_of_mut!(ApiCriticalSection);
    if TryEnterCriticalSection(cs) == 0 {
        let start = GetTickCount();
        loop {
            Sleep(10);
            if TryEnterCriticalSection(cs) != 0 {
                break;
            }
            let waited = GetTickCount().wrapping_sub(start);
            if waited >= API_STALL_REPORT_MS {
                let file = API_HOLDER_FILE;
                DbgPrint(
                    b"DHCPCSVC: ApiLock stalled %lu ms at %.*s:%u (tid 0x%lx): held by tid 0x%lx since %.*s:%u, %lu ms ago, activity %p\n\0"
                        .as_ptr() as *const i8,
                    waited,
                    core::panic::Location::caller().file().len() as i32,
                    core::panic::Location::caller().file().as_ptr(),
                    core::panic::Location::caller().line(),
                    GetCurrentThreadId(),
                    API_HOLDER_TID,
                    file.len() as i32,
                    file.as_ptr(),
                    API_HOLDER_LINE,
                    GetTickCount().wrapping_sub(API_HOLDER_TICK),
                    API_HOLDER_ACTIVITY as *const c_void,
                );
                EnterCriticalSection(cs);
                break;
            }
        }
    }
    if (*cs).RecursionCount == 1 {
        let site = core::panic::Location::caller();
        API_HOLDER_FILE = site.file();
        API_HOLDER_LINE = site.line();
        API_HOLDER_TID = GetCurrentThreadId();
        API_HOLDER_TICK = GetTickCount();
        API_HOLDER_ACTIVITY = 0;
    }
}

// ---- ApiUnlock ----
pub unsafe fn ApiUnlock() {
    LeaveCriticalSection(core::ptr::addr_of_mut!(ApiCriticalSection));
}

/// `body` with the API lock held, released even if `body` faults (see `ntdll_sys::seh::locked`,
/// which would hide the caller's location from the stall report).
#[track_caller]
unsafe fn with_api_lock<R>(body: impl FnOnce() -> R) -> R {
    let mut out = None;
    ApiLock();
    ntdll_sys::seh::try_finally(&mut out, |o| *o = Some(body()), |_, _| ApiUnlock());
    // An exception unwinds through this frame, so getting here means the body returned.
    out.unwrap_unchecked()
}

// ---- ApiFree ----
unsafe fn ApiFree() {
    DeleteCriticalSection(core::ptr::addr_of_mut!(ApiCriticalSection));
}

// ---- RpcThreadRoutine ----
#[no_mangle]
pub unsafe extern "system" fn RpcThreadRoutine(lpParameter: *mut core::ffi::c_void) -> u32 {
    let protseq: [u16; 9] = [
        0x006e, 0x0063, 0x0061, 0x0063, 0x006e, 0x005f, 0x006e, 0x0070, 0x0000,
    ];
    let pipe: [u16; 15] = [
        0x005c, 0x0070, 0x0069, 0x0070, 0x0065, 0x005c, 0x0064, 0x0068, 0x0063,
        0x0070, 0x0063, 0x0073, 0x0076, 0x0063, 0x0000,
    ];

    let mut Status: u32;

    Status = (RpcServerUseProtseqEpW(protseq.as_ptr() as *mut u16, 20, pipe.as_ptr() as *mut u16, core::ptr::null_mut())) as u32;
    if Status != (RPC_S_OK) as u32 {
        // DPRINT1!("RpcServerUseProtseqEpW() failed (Status %lx)\n", Status);
        return 0;
    }

    Status = RpcServerRegisterIf(
        Server_dhcpcsvc_v0_0_s_ifspec,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if Status != (RPC_S_OK) as u32 {
        // DPRINT1!("RpcServerRegisterIf() failed (Status %lx)\n", Status);
        return 0;
    }

    Status = (RpcServerListen(1, RPC_C_LISTEN_MAX_CALLS_DEFAULT, 0)) as u32;
    if Status != (RPC_S_OK) as u32 {
        // DPRINT1!("RpcServerListen() failed (Status %lx)\n", Status);
    }

    0
}

// ---- InitRpc ----
#[no_mangle]
pub unsafe extern "system" fn InitRpc() -> HANDLE {
    CreateThread(
        core::ptr::null_mut(),
        0,
        Some(RpcThreadRoutine),
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
    )
}

// ---- ShutdownRpc ----
pub unsafe fn ShutdownRpc() {
    RpcMgmtStopServerListening(core::ptr::null_mut());
}

// ---- GetVendorOption ----
// Finds `OptionId` in a DHCP vendor-encapsulated option blob (option 43): a run of
// [id][len][len bytes] records. Returns the record (its id byte), or null.
//
// Divergence from the C: the C reads each record's length byte and returns a record without
// checking either against `Length`, so a short or lying blob from the DHCP server walks off
// the end of the lease's option buffer, and a found record can claim more data than the blob
// holds. Here a record is only examined, or returned, when it lies entirely inside the blob.
unsafe fn GetVendorOption(Data: PBYTE, Length: ULONG, OptionId: ULONG) -> PBYTE {
    let mut Offset: DWORD = 0;
    while Offset.saturating_add(2) <= Length {
        let Ptr = Data.add(Offset as usize);
        let OptionLength = *Ptr.add(1) as DWORD;
        if Offset + 2 + OptionLength > Length {
            break;
        }
        if *Ptr as DWORD == OptionId {
            return Ptr;
        }
        Offset += OptionLength + 2;
    }
    core::ptr::null_mut()
}

// ---- Server_EnableDhcp ----
// Function 0 (upstream ed5124b7a86): turn DHCP on or off for one adapter, the server half of
// DhcpNotifyConfigChangeEx's enable/disable actions.
#[no_mangle]
pub unsafe extern "system" fn Server_EnableDhcp(
    ServerName: PDHCP_SERVER_NAME,
    AdapterName: LPWSTR,
    Enable: BOOL,
) -> DWORD {
    let mut ret: DWORD = ERROR_SUCCESS;

    DPRINT1!("Server_EnableDhcp(%S %u)\n", AdapterName, Enable);

    with_api_lock(|| {

        'done: {
            let Adapter = AdapterFindName(AdapterName);
            if Adapter.is_null() {
                ret = ERROR_FILE_NOT_FOUND;
                break 'done;
            }

            DPRINT1!("Adapter: %p\n", Adapter);

            if Enable != 0 {
                DPRINT1!("Enable DHCP for Adapter: %p\n", Adapter);

                if (*Adapter).DhclientState.state != S_STATIC {
                    DPRINT1!("The Adapter is already enabled!\n");
                    break 'done;
                }

                add_protocol(
                    (*Adapter).DhclientInfo.name.as_mut_ptr(),
                    (*Adapter).DhclientInfo.rfdesc,
                    got_one,
                    core::ptr::addr_of_mut!((*Adapter).DhclientInfo) as *mut c_void,
                );

                (*(*Adapter).DhclientInfo.client).state = S_INIT;
                state_reboot(core::ptr::addr_of_mut!((*Adapter).DhclientInfo) as *mut c_void);
            } else {
                DPRINT1!("Disable DHCP for Adapter: %p\n", Adapter);

                if (*Adapter).DhclientState.state == S_STATIC {
                    DPRINT1!("The Adapter is already disabled!\n");
                    break 'done;
                }

                (*Adapter).DhclientState.state = S_STATIC;
                let proto = find_protocol_by_adapter(core::ptr::addr_of_mut!((*Adapter).DhclientInfo));
                if !proto.is_null() {
                    remove_protocol(proto);
                }
            }

            if !hAdapterStateChangedEvent.is_null() {
                SetEvent(hAdapterStateChangedEvent);
            }
        }

    });

    ret
}

// ---- Server_RemoveDNSRegistrations ----
#[no_mangle]
pub unsafe extern "system" fn Server_RemoveDNSRegistrations(
    ServerName: PDHCP_SERVER_NAME,
) -> u32 {
    // DPRINT1!("Server_RemoveDNSRegistrations()\n");
    /* FIXME: Call dnsapi.DnsRemoveRegistrations() */
    return ERROR_SUCCESS;
}

// ---- Server_AcquireParameters ----
#[no_mangle]
pub unsafe extern "system" fn Server_AcquireParameters(
    ServerName: PDHCP_SERVER_NAME,
    AdapterName: LPWSTR,
) -> DWORD {
    let mut Adapter: PDHCP_ADAPTER = core::ptr::null_mut();
    let mut proto: *mut protocol = core::ptr::null_mut();
    let mut ret: DWORD = ERROR_SUCCESS;

    DPRINT!("Server_AcquireParameters(%S)\n", AdapterName);

    with_api_lock(|| {

        'done: {
        Adapter = AdapterFindName(AdapterName);
        if Adapter.is_null() || (*Adapter).DhclientState.state == S_STATIC {
            ret = ERROR_FILE_NOT_FOUND;
            break 'done;
        }

        proto = find_protocol_by_adapter(&mut (*Adapter).DhclientInfo);
        if !proto.is_null() {
            remove_protocol(proto);
        }

        add_protocol(
            (*Adapter).DhclientInfo.name.as_mut_ptr(),
            (*Adapter).DhclientInfo.rfdesc,
            got_one,
            core::ptr::addr_of_mut!((*Adapter).DhclientInfo) as *mut c_void,
        );

        (*(*Adapter).DhclientInfo.client).state = S_INIT;
        state_reboot(core::ptr::addr_of_mut!((*Adapter).DhclientInfo) as *mut c_void);

        if !hAdapterStateChangedEvent.is_null() {
            SetEvent(hAdapterStateChangedEvent);
        }

        }
        // C `done:` handler (fall-through target of `goto done`)
    });

    ret
}

// ---- Server_AcquireParametersByBroadcast ----
// Function 2 (upstream cbfc755c2f8): a stub upstream too.
#[no_mangle]
pub unsafe extern "system" fn Server_AcquireParametersByBroadcast(
    ServerName: PDHCP_SERVER_NAME,
    AdapterName: LPWSTR,
) -> DWORD {
    DPRINT1!("Server_AcquireParametersByBroadcast(%S) is unimplemented!\n", AdapterName);
    ERROR_SUCCESS
}

// ---- Server_ReleaseParameters ----
#[no_mangle]
pub unsafe extern "system" fn Server_ReleaseParameters(
    ServerName: PDHCP_SERVER_NAME,
    AdapterName: LPWSTR,
) -> u32 {
    let mut Adapter: PDHCP_ADAPTER = core::ptr::null_mut();
    let mut proto: *mut protocol = core::ptr::null_mut();
    let mut ret: u32 = ERROR_SUCCESS;

    DPRINT!("Server_ReleaseParameters(%S)\n", AdapterName);

    with_api_lock(|| {

        Adapter = AdapterFindName(AdapterName);
        if Adapter.is_null() {
            ret = ERROR_FILE_NOT_FOUND;
            // goto done
        } else {
            // DPRINT!("Adapter: %p\n", Adapter);

            state_release((core::ptr::addr_of_mut!((*Adapter).DhclientInfo)) as *mut c_void);

            proto = find_protocol_by_adapter(core::ptr::addr_of_mut!((*Adapter).DhclientInfo));
            if !proto.is_null() {
                remove_protocol(proto);
            }

            if !hAdapterStateChangedEvent.is_null() {
                SetEvent(hAdapterStateChangedEvent);
            }
        }

    });

    ret
}

// ---- Server_FallbackRefreshParams ----
// Function 4 (upstream 4b9adaa971f / 10092f84660): reload the adapter's alternate
// configuration from the registry, replacing the one it had. Replaces QueryHWInfo, which
// upstream removed from the interface (cbfc755c2f8).
#[no_mangle]
pub unsafe extern "system" fn Server_FallbackRefreshParams(
    ServerName: PDHCP_SERVER_NAME,
    AdapterName: LPWSTR,
) -> DWORD {
    let mut ret: DWORD = ERROR_SUCCESS;

    DPRINT!("Server_FallbackRefreshParams(%S)\n", AdapterName);

    with_api_lock(|| {

        let Adapter = AdapterFindName(AdapterName);
        if Adapter.is_null() {
            ret = ERROR_FILE_NOT_FOUND;
        } else {
            if !(*Adapter).AlternateConfiguration.is_null() {
                free((*Adapter).AlternateConfiguration as *mut c_void);
                (*Adapter).AlternateConfiguration = core::ptr::null_mut();
            }

            let hAdapterKey = FindAdapterKey(Adapter);
            if !hAdapterKey.is_null() {
                ret = LoadAlternateConfiguration(Adapter, hAdapterKey);
                RegCloseKey(hAdapterKey);
            }
        }

    });

    ret
}

// ---- Server_StaticRefreshParams ----
#[no_mangle]
pub unsafe extern "system" fn Server_StaticRefreshParams(
    ServerName: PDHCP_SERVER_NAME,
    AdapterIndex: DWORD,
    Address: DWORD,
    Netmask: DWORD,
) -> DWORD {
    let mut ret = ERROR_SUCCESS;

    with_api_lock(|| {

        let Adapter = AdapterFindIndex(AdapterIndex);
        if Adapter.is_null() {
            ret = ERROR_FILE_NOT_FOUND;
        } else {
            if (*Adapter).NteContext != 0 {
                DeleteIPAddress((*Adapter).NteContext);
                (*Adapter).NteContext = 0;
            }
            if (*Adapter).RouterMib.dwForwardNextHop != 0 {
                DeleteIpForwardEntry(addr_of_mut!((*Adapter).RouterMib));
                (*Adapter).RouterMib.dwForwardNextHop = 0;
            }

            (*Adapter).DhclientState.state = _DHCPState_S_STATIC;
            let proto = find_protocol_by_adapter(addr_of_mut!((*Adapter).DhclientInfo));
            if !proto.is_null() {
                remove_protocol(proto);
            }

            ret = AddIPAddress(
                Address,
                Netmask,
                AdapterIndex,
                addr_of_mut!((*Adapter).NteContext),
                addr_of_mut!((*Adapter).NteInstance),
            );

            if !hAdapterStateChangedEvent.is_null() {
                SetEvent(hAdapterStateChangedEvent);
            }
        }

    });

    ret
}

// ---- RequestedOption ----
// The lease data one RequestParams entry asks for: a standard option from the lease's option
// table, or a sub-option of the vendor-encapsulated option (43). (data, len), or None when the
// lease does not carry it. Both passes of Server_RequestParams resolve through this, so the
// sizing pass and the copy pass cannot disagree.
//
// Divergence from the C: the C indexes `Options[OptionId]` with the caller's OptionId as is.
// The table has 256 entries and the id comes off the RPC wire, so any local caller could make
// the service read past it. An id outside the table is simply not present.
unsafe fn RequestedOption(Options: *mut option_data, Param: *const DHCPAPI_PARAMS) -> Option<(PBYTE, DWORD)> {
    let OptionId = (*Param).OptionId;
    if (*Param).IsVendor == 0 {
        if OptionId >= 256 {
            return None;
        }
        let opt = &*Options.add(OptionId as usize);
        DPRINT!("Option %u: Length %d \n", OptionId, opt.len);
        if opt.len > 0 {
            return Some((opt.data, opt.len as DWORD));
        }
        return None;
    }

    let vendor = &*Options.add(DHO_VENDOR_ENCAPSULATED_OPTIONS as usize);
    if vendor.len <= 0 {
        return None;
    }
    DPRINT!("Have vendor options!\n");
    let OptionPtr = GetVendorOption(vendor.data, vendor.len as ULONG, OptionId);
    if OptionPtr.is_null() {
        return None;
    }
    let DataSize = *OptionPtr.add(1) as DWORD;
    DPRINT!("Vendor option %lu: Length %lu\n", OptionId, DataSize);
    Some((OptionPtr.add(2), DataSize))
}

// ---- Server_RequestParams ----
// Function 7 (upstream c00b0a40358, 1d6dae3bb24): answer DhcpRequestParams from the
// adapter's active lease. The result array and its data are MIDL-allocated; the client stub
// marshals them back and DhcpRequestParams frees them.
//
// Divergence from the C beyond RequestedOption's bound: when the second or third allocation
// fails, the C returns ERROR_NOT_ENOUGH_MEMORY and leaks what it had allocated. Freed here.
#[no_mangle]
pub unsafe extern "system" fn Server_RequestParams(
    ServerName: PDHCP_SERVER_NAME,
    AdapterName: LPWSTR,
    ClassId: *mut DHCPCAPI_CLASSID,
    SendParams: *mut DHCPCAPI_PARAMS_ARRAY,
    RecdParams: *mut DHCPCAPI_PARAMS_ARRAY,
    RecdResults: *mut LPDHCPCAPI_RESULT_ARRAY,
) -> DWORD {
    let mut ret: DWORD = ERROR_SUCCESS;

    DPRINT!("Server_RequestParams(%S %p %p %p %p)\n", AdapterName, ClassId, SendParams, RecdParams, RecdResults);

    with_api_lock(|| {

        'done: {
            let Adapter = AdapterFindName(AdapterName);
            if Adapter.is_null() {
                DPRINT1!("Adapter not found\n");
                ret = ERROR_FILE_NOT_FOUND;
                break 'done;
            }

            DPRINT!("Adapter: %p\n", Adapter);

            if (*Adapter).DhclientState.state != S_BOUND {
                DPRINT1!("Adapter is not in S_BOUND state!\n");
                ret = ERROR_FILE_NOT_FOUND;
                break 'done;
            }

            DPRINT!("ActiveLease: %p \n", (*Adapter).DhclientState.active);
            let active = (*Adapter).DhclientState.active;
            if active.is_null() || RecdParams.is_null() {
                break 'done;
            }

            let Options = (*active).options.as_mut_ptr();
            let nParams = (*RecdParams).nParams as usize;
            let Params = (*RecdParams).Params;

            let mut dwReturnCount: DWORD = 0;
            let mut dwReturnLength: DWORD = 0;
            for i in 0..nParams {
                if let Some((_, DataSize)) = RequestedOption(Options, Params.add(i)) {
                    dwReturnLength += DataSize;
                    dwReturnCount += 1;
                }
            }

            DPRINT!("Return count: %lu  Return length: %lu\n", dwReturnCount, dwReturnLength);

            let Results = MIDL_user_allocate(core::mem::size_of::<DHCPCAPI_RESULT_ARRAY>()) as LPDHCPCAPI_RESULT_ARRAY;
            if Results.is_null() {
                DPRINT1!("Result allocation failed!\n");
                ret = ERROR_NOT_ENOUGH_MEMORY;
                break 'done;
            }

            (*Results).ResultsCount = dwReturnCount;
            (*Results).Results =
                MIDL_user_allocate(dwReturnCount as usize * core::mem::size_of::<DHCPCAPI_RESULTS>()) as LPDHCPCAPI_RESULTS;
            if (*Results).Results.is_null() {
                DPRINT1!("Results allocation failed!\n");
                MIDL_user_free(Results as *mut c_void);
                ret = ERROR_NOT_ENOUGH_MEMORY;
                break 'done;
            }

            (*Results).DataSize = dwReturnLength;
            (*Results).Data = MIDL_user_allocate(dwReturnLength as usize) as LPBYTE;
            if (*Results).Data.is_null() {
                DPRINT1!("Data allocation failed!\n");
                MIDL_user_free((*Results).Results as *mut c_void);
                MIDL_user_free(Results as *mut c_void);
                ret = ERROR_NOT_ENOUGH_MEMORY;
                break 'done;
            }

            let mut Offset: DWORD = 0;
            let mut Index: usize = 0;
            for i in 0..nParams {
                let Param = Params.add(i);
                if let Some((Data, DataSize)) = RequestedOption(Options, Param) {
                    let r = &mut *(*Results).Results.add(Index);
                    r.OptionId = (*Param).OptionId;
                    r.IsVendor = ((*Param).IsVendor != 0) as BOOL;
                    r.DataSize = DataSize;
                    r.DataOffset = Offset;

                    core::ptr::copy_nonoverlapping(Data, (*Results).Data.add(Offset as usize), DataSize as usize);

                    Index += 1;
                    Offset += DataSize;
                }
            }

            *RecdResults = Results;
        }

    });

    ret
}
