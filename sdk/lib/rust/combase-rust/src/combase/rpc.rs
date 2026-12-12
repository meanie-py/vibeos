use crate::combase::combase::CoGetCurrentLogicalThreadId;
use crate::combase::marshal::CoUnmarshalInterface;
use crate::combase::combase::CoWaitForMultipleHandles;
use crate::combase::hglobalstream::CreateStreamOnHGlobal;
use crate::combase::hglobalstream::GetHGlobalFromStream;
use crate::combase::combase::StringFromGUID2;
use crate::combase::apartment::apartment_get_current_or_mta;
use crate::combase::apartment::apartment_getoxid;
use crate::combase::apartment::apartment_getwindow;
use crate::combase::apartment::apartment_release;
use crate::combase::apartment::enter_apartment;
use crate::combase::stubmanager::ipid_get_dispatch_params;
use crate::combase::apartment::leave_apartment;
use crate::combase::combase::open_appidkey_from_clsid;
use crate::combase::combase::open_key_for_clsid;
use crate::combase::stubmanager::start_apartment_remote_unknown;
use crate::combase::stubmanager::stub_manager_int_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
// irot.h's client types: rpc.c's own island (lib.rs says why there are two).
use crate::types_1::{
    InterfaceData, IrotContextHandle, IrotCookie, IrotHandle, MonikerComparisonData, PInterfaceData,
    PInterfaceList,
};
pub static RUSTCONV_WSTR_3C9F13EA37EC: [u16; 14] = [
    0x0053u16, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063, 0x0065, 0x0050, 0x0061, 0x0072,
    0x0061, 0x006D, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_413A38B4D781: [u16; 19] = [
    0x005Cu16, 0x0070, 0x0069, 0x0070, 0x0065, 0x005C, 0x004F, 0x004C, 0x0045, 0x005F,
    0x0025, 0x0030, 0x0031, 0x0036, 0x0049, 0x0036, 0x0034, 0x0078, 0x0000,
];
pub static RUSTCONV_WSTR_51F7120F8A98: [u16; 13] = [
    0x0044u16, 0x006C, 0x006C, 0x0053, 0x0075, 0x0072, 0x0072, 0x006F, 0x0067, 0x0061,
    0x0074, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_78F82EADBB07: [u16; 13] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0053, 0x0065, 0x0072, 0x0076, 0x0069,
    0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_B0A6CAB9EF21: [u16; 13] = [
    0x005Cu16, 0x0064, 0x006C, 0x006C, 0x0068, 0x006F, 0x0073, 0x0074, 0x002E, 0x0065,
    0x0078, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_BA65D0F5BA9D: [u16; 6] = [0x0052u16, 0x0070, 0x0063, 0x0053, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_DCA411ABD74B: [u16; 14] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0053, 0x0065, 0x0072, 0x0076, 0x0065,
    0x0072, 0x0033, 0x0032, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_10 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_11,
}

static mut rpc_dispatch_table: [RPC_DISPATCH_FUNCTION; 1] = unsafe {
    [Some(
        dispatch_rpc,
    )]
};

static mut rpc_dispatch: RPC_DISPATCH_TABLE = unsafe {
    RPC_DISPATCH_TABLE {
        DispatchTableCount: 1 as ::core::ffi::c_uint,
        DispatchTable: &raw const rpc_dispatch_table as *mut RPC_DISPATCH_FUNCTION,
        Reserved: 0,
    }
};

static mut registered_interfaces: list = unsafe {
    list {
        next: &raw const registered_interfaces as *mut list,
        prev: &raw const registered_interfaces as *mut list,
    }
};

static mut csRegIf_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut csRegIf,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut csRegIf_debug.ProcessLocksList,
            Blink: &raw mut csRegIf_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        // C: `{ (DWORD_PTR)(__FILE__ ": cs") }` (WineDebugString); a pointer-to-integer cast is not
        // const-evaluable in Rust, so the debug name is left zero. Only debug output reads it.
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut csRegIf: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const csRegIf_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut channel_hooks: list = unsafe {
    list {
        next: &raw const channel_hooks as *mut list,
        prev: &raw const channel_hooks as *mut list,
    }
};

static mut csChannelHook_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut csChannelHook,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut csChannelHook_debug.ProcessLocksList,
            Blink: &raw mut csChannelHook_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        // C: `{ (DWORD_PTR)(__FILE__ ": cs") }` (WineDebugString); a pointer-to-integer cast is not
        // const-evaluable in Rust, so the debug name is left zero. Only debug output reads it.
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut csChannelHook: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const csChannelHook_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut rpctransportW: [WCHAR; 8] =
    unsafe { ::core::mem::transmute::<[u8; 16], [WCHAR; 8]>(*b"n\0c\0a\0l\0r\0p\0c\0\0\0") };

#[repr(C)]
#[derive(Copy, Clone)]
pub struct registered_if {
    pub entry: list,
    pub refs: DWORD,
    pub If: RPC_SERVER_INTERFACE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct RpcChannelBuffer {
    pub IRpcChannelBuffer_iface: IRpcChannelBuffer,
    pub refs: LONG,
    pub dest_context: DWORD,
    pub dest_context_data: LPVOID,
}
pub type PRpcChannelBuffer = *mut RpcChannelBuffer;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ClientRpcChannelBuffer {
    pub super_: RpcChannelBuffer,
    pub bind: RPC_BINDING_HANDLE,
    pub oxid: OXID,
    pub server_pid: DWORD,
    pub event: HANDLE,
    pub iid: IID,
}
pub type PClientRpcChannelBuffer = *mut ClientRpcChannelBuffer;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dispatch_params {
    pub msg: *mut RPCOLEMESSAGE,
    pub stub: *mut IRpcStubBuffer,
    pub chan: *mut IRpcChannelBuffer,
    pub iid: IID,
    pub iface: *mut IUnknown,
    pub handle: HANDLE,
    pub bypass_rpcrt: BOOL,
    pub status: RPC_STATUS,
    pub hr: HRESULT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct message_state {
    pub binding_handle: RPC_BINDING_HANDLE,
    pub prefix_data_len: ULONG,
    pub channel_hook_info: SChannelHookCallInfo,
    pub bypass_rpcrt: BOOL,
    pub target_hwnd: HWND,
    pub target_tid: DWORD,
    pub params: dispatch_params,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WIRE_ORPC_EXTENT {
    pub conformance: ULONG,
    pub id: GUID,
    pub size: ULONG,
    pub data: [core::ffi::c_uchar; 1],
}
pub type PWIRE_ORPC_EXTENT = *mut WIRE_ORPC_EXTENT;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WIRE_ORPC_EXTENT_ARRAY {
    pub size: ULONG,
    pub reserved: ULONG,
    pub extent: [core::ffi::c_uchar; 1],
}
pub type PWIRE_ORPC_EXTENT_ARRAY = *mut WIRE_ORPC_EXTENT_ARRAY;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WIRE_ORPCTHIS {
    pub version: ULONG,
    pub flags: ULONG,
    pub reserved1: ULONG,
    pub cid: GUID,
    pub extensions: [core::ffi::c_uchar; 1],
}
pub type PWIRE_ORPCTHIS = *mut WIRE_ORPCTHIS;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct WIRE_ORPCTHAT {
    pub flags: ULONG,
    pub extensions: [core::ffi::c_uchar; 1],
}
pub type PWIRE_ORPCTHAT = *mut WIRE_ORPCTHAT;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct channel_hook_entry {
    pub entry: list,
    pub id: GUID,
    pub hook: *mut IChannelHook,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct channel_hook_buffer_data {
    pub id: GUID,
    pub extension_size: ULONG,
}
unsafe extern "C" fn get_rpc_endpoint(mut endpoint: LPWSTR, mut oxid: *const OXID) {
    wsprintfW(endpoint, RUSTCONV_WSTR_413A38B4D781.as_ptr() as LPCWSTR, *oxid);
}
#[no_mangle]
pub unsafe extern "system" fn MIDL_user_allocate(size: SIZE_T) -> *mut core::ffi::c_void {
    malloc((size) as _)
}

#[no_mangle]
pub unsafe extern "system" fn MIDL_user_free(p: *mut core::ffi::c_void) {
    free(p);
}

unsafe extern "system" fn rpc_filter(eptr: *mut EXCEPTION_POINTERS) -> LONG {
    return I_RpcExceptionFilter((*(*eptr).ExceptionRecord).ExceptionCode as ULONG) as LONG;
}

unsafe extern "C" fn start_rpcss() -> BOOL {
    let mut status: SERVICE_STATUS_PROCESS = _SERVICE_STATUS_PROCESS {
        dwServiceType: 0,
        dwCurrentState: 0,
        dwControlsAccepted: 0,
        dwWin32ExitCode: 0,
        dwServiceSpecificExitCode: 0,
        dwCheckPoint: 0,
        dwWaitHint: 0,
        dwProcessId: 0,
        dwServiceFlags: 0,
    };
    let mut scm: SC_HANDLE = ::core::ptr::null_mut::<SC_HANDLE__>();
    let mut service: SC_HANDLE = ::core::ptr::null_mut::<SC_HANDLE__>();
    let mut ret: BOOL = (FALSE) as BOOL;

    scm = OpenSCManagerW(
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        0 as DWORD,
    );
    if scm.is_null() {
        ERR!("Failed to open service manager\n");
        return (FALSE) as BOOL;
    }

    service = OpenServiceW(
        scm,
        RUSTCONV_WSTR_BA65D0F5BA9D.as_ptr() as LPCWSTR,
        (SERVICE_START | SERVICE_QUERY_STATUS) as DWORD,
    );
    if service.is_null() {
        ERR!("Failed to open RpcSs service\n");
        CloseServiceHandle(scm);
        return (FALSE) as BOOL;
    }

    if StartServiceW(service, 0 as DWORD, ::core::ptr::null_mut::<LPCWSTR>()) != 0
        || GetLastError() == ERROR_SERVICE_ALREADY_RUNNING as DWORD
    {
        let mut start_time: ULONGLONG = GetTickCount64();
        loop {
            let mut dummy: DWORD = 0;

            if QueryServiceStatusEx(
                service,
                _SC_STATUS_TYPE_SC_STATUS_PROCESS_INFO as DWORD,
                &raw mut status as LPBYTE,
                ::core::mem::size_of::<SERVICE_STATUS_PROCESS>() as DWORD,
                &raw mut dummy,
            ) == 0
            {
                break;
            }
            if status.dwCurrentState == SERVICE_RUNNING as DWORD {
                ret = TRUE as BOOL;
                break;
            }
            if GetTickCount64().wrapping_sub(start_time) > 30000 as ULONGLONG {
                break;
            }
            Sleep(100 as DWORD);

            if !(status.dwCurrentState == SERVICE_START_PENDING as DWORD) {
                break;
            }
        }

        if status.dwCurrentState != SERVICE_RUNNING as DWORD {
            WARN!("RpcSs failed to start %lu\n", status.dwCurrentState);
        }
    } else {
        ERR!("Failed to start RpcSs service\n");
    }

    CloseServiceHandle(service);
    CloseServiceHandle(scm);
    return ret;
}

unsafe extern "C" fn get_rpc_handle(
    mut protseq: *mut ::core::ffi::c_ushort,
    mut endpoint: *mut ::core::ffi::c_ushort,
) -> RPC_BINDING_HANDLE {
    let mut handle: RPC_BINDING_HANDLE = core::ptr::null_mut();
    let mut status: RPC_STATUS = 0;
    let mut binding: RPC_WSTR = core::ptr::null_mut();
    status = RpcStringBindingComposeW(
        core::ptr::null_mut(),
        protseq as RPC_WSTR,
        core::ptr::null_mut(),
        endpoint as RPC_WSTR,
        core::ptr::null_mut(),
        &raw mut binding,
    );
    if status == RPC_S_OK {
        status = RpcBindingFromStringBindingW(binding, &raw mut handle);
        RpcStringFreeW(&raw mut binding);
    }
    return handle;
}

unsafe extern "C" fn get_irpcss_handle() -> RPC_BINDING_HANDLE {
    static mut irpcss_handle: RPC_BINDING_HANDLE = core::ptr::null_mut();

    if irpcss_handle.is_null() {
        let mut protseq: [u16; 8] = IRPCSS_PROTSEQ;
        let mut endpoint: [u16; 7] = IRPCSS_ENDPOINT;

        let mut new_handle: RPC_BINDING_HANDLE = get_rpc_handle(
            protseq.as_mut_ptr(),
            endpoint.as_mut_ptr(),
        );
        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(irpcss_handle) as *mut *mut core::ffi::c_void,
            new_handle as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            /* another thread beat us to it */
            RpcBindingFree(core::ptr::addr_of_mut!(new_handle));
        }
    }
    return irpcss_handle;
}

unsafe extern "C" fn get_irot_handle() -> RPC_BINDING_HANDLE {
    static mut irot_handle: RPC_BINDING_HANDLE =
        ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;
    if irot_handle.is_null() {
        let mut protseq: [::core::ffi::c_ushort; 8] = IROT_PROTSEQ;
        let mut endpoint: [::core::ffi::c_ushort; 5] = IROT_ENDPOINT;
        let mut new_handle: RPC_BINDING_HANDLE = get_rpc_handle(
            &raw mut protseq as *mut ::core::ffi::c_ushort,
            &raw mut endpoint as *mut ::core::ffi::c_ushort,
        );
        if !InterlockedCompareExchangePointer(
            &raw mut irot_handle as *mut *mut ::core::ffi::c_void,
            new_handle as *mut ::core::ffi::c_void,
            NULL,
        )
        .is_null()
        {
            RpcBindingFree(&raw mut new_handle);
        }
    }
    return irot_handle;
}
/// `RPCSS_CALL_START` / `RPCSS_CALL_END`: the call runs under `__TRY/__EXCEPT(rpc_filter)`
/// (an RPC client stub reports failure by RAISING, e.g. RPC_S_SERVER_UNAVAILABLE before rpcss
/// is up), the caught code becomes `HRESULT_FROM_WIN32(GetExceptionCode())`, and an
/// unavailable server is started and the call retried. Rust has no `__try`, so the guard is
/// ntdll's `RtlSehTryExcept` (ntdll_sys::seh), a real frame on every arch. The translation
/// had kept `RPCSS_CALL_END` as a bare token and dropped the guard: an RPC raise would have
/// killed the caller instead of returning an error it can retry on.
unsafe fn rpcss_call(mut call: impl FnMut() -> HRESULT) -> HRESULT {
    loop {
        let mut hr: HRESULT = 0;
        let guarded = ntdll_sys::seh::try_except(
            &mut hr,
            |hr| *hr = call(),
            |_, pointers| rpc_filter(pointers as *mut EXCEPTION_POINTERS),
        );
        if let Err(code) = guarded {
            hr = __ros_HRESULT_FROM_WIN32(code as u32 as ::core::ffi::c_ulong);
        }
        if hr == __ros_HRESULT_FROM_WIN32(RPC_S_SERVER_UNAVAILABLE as ::core::ffi::c_ulong) && start_rpcss() != 0 {
            continue;
        }
        return hr;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rpcss_get_next_seqid(id: *mut DWORD) -> HRESULT {
    rpcss_call(|| irpcss_get_thread_seq_id(get_irpcss_handle(), id))
}

#[no_mangle]
pub unsafe extern "system" fn InternalIrotRegister(
    moniker_data: *const MonikerComparisonData,
    object: *const InterfaceData,
    moniker: *const InterfaceData,
    time: *const FILETIME,
    flags: DWORD,
    cookie: *mut IrotCookie,
    ctxt_handle: *mut IrotContextHandle,
) -> HRESULT {
    rpcss_call(|| {
        IrotRegister(get_irot_handle(), moniker_data, object, moniker, time, flags, cookie, ctxt_handle)
    })
}

#[no_mangle]
pub unsafe extern "system" fn InternalIrotIsRunning(moniker_data: *const MonikerComparisonData) -> HRESULT {
    rpcss_call(|| IrotIsRunning(get_irot_handle(), moniker_data))
}

#[no_mangle]
pub unsafe extern "system" fn InternalIrotGetObject(
    moniker_data: *const MonikerComparisonData,
    obj: *mut PInterfaceData,
    cookie: *mut IrotCookie,
) -> HRESULT {
    rpcss_call(|| IrotGetObject(get_irot_handle(), moniker_data, obj, cookie))
}

#[no_mangle]
pub unsafe extern "system" fn InternalIrotNoteChangeTime(cookie: IrotCookie, time: *const FILETIME) -> HRESULT {
    rpcss_call(|| IrotNoteChangeTime(get_irot_handle(), cookie, time))
}

#[no_mangle]
pub unsafe extern "system" fn InternalIrotGetTimeOfLastChange(
    moniker_data: *const MonikerComparisonData,
    time: *mut FILETIME,
) -> HRESULT {
    rpcss_call(|| IrotGetTimeOfLastChange(get_irot_handle(), moniker_data, time))
}

#[no_mangle]
pub unsafe extern "system" fn InternalIrotEnumRunning(list: *mut PInterfaceList) -> HRESULT {
    rpcss_call(|| IrotEnumRunning(get_irot_handle(), list))
}

#[no_mangle]
pub unsafe extern "system" fn InternalIrotRevoke(
    cookie: IrotCookie,
    ctxt_handle: *mut IrotContextHandle,
    object: *mut PInterfaceData,
    moniker: *mut PInterfaceData,
) -> HRESULT {
    rpcss_call(|| IrotRevoke(get_irot_handle(), cookie, ctxt_handle, object, moniker))
}

unsafe extern "C" fn rpcss_server_register(
    clsid: *const CLSID,
    flags: DWORD,
    obj: *mut MInterfacePointer,
    cookie: *mut ::core::ffi::c_uint,
) -> HRESULT {
    rpcss_call(|| irpcss_server_register(get_irpcss_handle(), clsid, flags, obj, cookie))
}

#[no_mangle]
pub unsafe extern "C" fn rpc_revoke_local_server(cookie: ::core::ffi::c_uint) -> HRESULT {
    rpcss_call(|| irpcss_server_revoke(get_irpcss_handle(), cookie))
}

unsafe extern "C" fn rpcss_get_class_object(rclsid: *const CLSID, objref: *mut PMInterfacePointer) -> HRESULT {
    rpcss_call(|| irpcss_get_class_object(get_irpcss_handle(), rclsid, objref))
}

unsafe extern "C" fn start_local_service(name: *const WCHAR, num: DWORD, params: *mut LPCWSTR) -> DWORD {
    let mut handle: SC_HANDLE = core::ptr::null_mut();
    let mut hsvc: SC_HANDLE = core::ptr::null_mut();
    let mut r: DWORD = ERROR_FUNCTION_FAILED;

    handle = OpenSCManagerW(core::ptr::null_mut(), core::ptr::null_mut(), SC_MANAGER_CONNECT);
    if handle.is_null() {
        return r;
    }
    hsvc = OpenServiceW(handle, name, SERVICE_START);
    if !hsvc.is_null() {
        if StartServiceW(hsvc, num, params) != 0 {
            r = ERROR_SUCCESS;
        } else {
            r = GetLastError();
        }
        if r == ERROR_SERVICE_ALREADY_RUNNING {
            r = ERROR_SUCCESS;
        }
        CloseServiceHandle(hsvc);
    } else {
        r = GetLastError();
    }
    CloseServiceHandle(handle);

    return r;
}

unsafe extern "C" fn create_local_service(rclsid: REFCLSID) -> HRESULT {
    let mut hr: HRESULT;
    let mut buf: [WCHAR; (CHARS_IN_GUID as _)] = [0; (CHARS_IN_GUID as _)];
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut r: LONG;
    let mut type_: DWORD = core::mem::zeroed();
    let mut sz: DWORD;

    hr = open_appidkey_from_clsid(rclsid, KEY_READ, &mut hkey);
    if hr < 0 {
        return hr;
    }

    /* read the LocalService and ServiceParameters values from the AppID key */
    sz = core::mem::size_of_val(&buf) as DWORD;
    r = RegQueryValueExW(
        hkey,
        RUSTCONV_WSTR_78F82EADBB07.as_ptr(),
        core::ptr::null_mut(),
        &mut type_,
        buf.as_mut_ptr() as LPBYTE,
        &mut sz,
    );
    if r == (ERROR_SUCCESS as LONG) && type_ == REG_SZ {
        let mut num_args: DWORD = 0;
        let mut args: [LPWSTR; 1] = [core::ptr::null_mut(); 1];

        /*
         * FIXME: I'm not really sure how to deal with the service parameters.
         *        I suspect that the string returned from RegQueryValueExW
         *        should be split into a number of arguments by spaces.
         *        It would make more sense if ServiceParams contained a
         *        REG_MULTI_SZ here, but it's a REG_SZ for the services
         *        that I'm interested in for the moment.
         */
        r = RegQueryValueExW(
            hkey,
            RUSTCONV_WSTR_3C9F13EA37EC.as_ptr(),
            core::ptr::null_mut(),
            &mut type_,
            core::ptr::null_mut(),
            &mut sz,
        );
        if r == (ERROR_SUCCESS as LONG) && type_ == REG_SZ && sz != 0 {
            args[0] = (calloc(1, (sz) as _)).cast();
            num_args += 1;
            RegQueryValueExW(
                hkey,
                RUSTCONV_WSTR_3C9F13EA37EC.as_ptr(),
                core::ptr::null_mut(),
                &mut type_,
                args[0] as LPBYTE,
                &mut sz,
            );
        }
        r = (start_local_service(buf.as_mut_ptr(), num_args, args.as_mut_ptr() as *mut LPCWSTR)) as LONG;
        if r != (ERROR_SUCCESS as LONG) {
            hr = REGDB_E_CLASSNOTREG; /* FIXME: check retval */
        }
        free((args[0]).cast());
    } else {
        WARN!("No LocalService value\n");
        hr = REGDB_E_CLASSNOTREG; /* FIXME: check retval */
    }
    RegCloseKey(hkey);

    hr
}

unsafe extern "C" fn create_server(rclsid: *const CLSID, process: *mut HANDLE) -> HRESULT {
    let embeddingW: [WCHAR; 12] = [
    0x0020u16, 0x002D, 0x0045, 0x006D, 0x0062, 0x0065, 0x0064, 0x0064, 0x0069, 0x006E,
    0x0067, 0x0000,
];
    let mut key: HKEY = core::ptr::null_mut();
    let arch: core::ffi::c_int = if core::mem::size_of::<*mut core::ffi::c_void>()
        > core::mem::size_of::<core::ffi::c_int>()
    {
        64
    } else {
        32
    };
    let opposite: REGSAM = (if arch == 64 {
        KEY_WOW64_32KEY
    } else {
        KEY_WOW64_64KEY
    }) as REGSAM;
    let mut is_wow64: BOOL = (FALSE) as BOOL;
    let mut is_opposite: BOOL = (FALSE) as BOOL;
    let mut hr: HRESULT;
    let mut command: [WCHAR; (MAX_PATH + 12) as _] = [0; (MAX_PATH + 12) as _];
    let mut size: DWORD = ((MAX_PATH + 1) as usize
        * core::mem::size_of::<WCHAR>()) as DWORD;
    let mut sinfo: STARTUPINFOW = core::mem::zeroed();
    let mut pinfo: PROCESS_INFORMATION = core::mem::zeroed();
    let mut ret: LONG;

    hr = open_key_for_clsid(rclsid, RUSTCONV_WSTR_DCA411ABD74B.as_ptr(), KEY_READ, &mut key);
    if hr < 0
        && (arch == 64
            || (IsWow64Process(GetCurrentProcess(), &mut is_wow64) != 0 && is_wow64 != 0))
    {
        hr = open_key_for_clsid(rclsid, RUSTCONV_WSTR_DCA411ABD74B.as_ptr(), opposite | KEY_READ, &mut key);
        is_opposite = (TRUE) as BOOL;
    }
    if hr < 0 {
        ERR!("class %s not registered\n", debugstr_guid(rclsid));
        return hr;
    }

    ret = RegQueryValueExW(
        key,
        core::ptr::null(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        command.as_mut_ptr() as LPBYTE,
        &mut size,
    ) as LONG;
    RegCloseKey(key);
    if ret != 0 {
        WARN!("No default value for LocalServer32 key\n");
        return REGDB_E_CLASSNOTREG;
    }

    memset(&mut sinfo as *mut _ as *mut core::ffi::c_void, 0, core::mem::size_of::<STARTUPINFOW>());
    sinfo.cb = core::mem::size_of::<STARTUPINFOW>() as DWORD;

    lstrcatW(command.as_mut_ptr(), embeddingW.as_ptr());

    if is_opposite != 0 {
        let mut cookie: *mut core::ffi::c_void = core::ptr::null_mut();
        Wow64DisableWow64FsRedirection(&mut cookie);
        if CreateProcessW(
            core::ptr::null(),
            command.as_mut_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            (FALSE) as BOOL,
            DETACHED_PROCESS as DWORD,
            core::ptr::null_mut(),
            core::ptr::null(),
            &mut sinfo,
            &mut pinfo,
        ) == 0
        {
            WARN!("failed to run local server %s\n", debugstr_w(command.as_mut_ptr()));
            hr = HRESULT_FROM_WIN32!(GetLastError());
        }
        Wow64RevertWow64FsRedirection(cookie);
        if hr < 0 {
            return hr;
        }
    } else if CreateProcessW(
        core::ptr::null(),
        command.as_mut_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        DETACHED_PROCESS as DWORD,
        core::ptr::null_mut(),
        core::ptr::null(),
        &mut sinfo,
        &mut pinfo,
    ) == 0
    {
        WARN!("failed to run local server %s\n", debugstr_w(command.as_mut_ptr()));
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    *process = pinfo.hProcess;
    CloseHandle(pinfo.hThread);

    S_OK
}

unsafe extern "C" fn create_surrogate_server(rclsid: REFCLSID, process: *mut HANDLE) -> HRESULT {
    static processidW: [u16; 13] = [
    0x0020u16, 0x002F, 0x0050, 0x0052, 0x004F, 0x0043, 0x0045, 0x0053, 0x0053, 0x0049,
    0x0044, 0x003A, 0x0000,
];
    let mut key: HKEY = core::ptr::null_mut();
    let arch: i32 = if core::mem::size_of::<*mut core::ffi::c_void>() > core::mem::size_of::<i32>() { 64 } else { 32 };
    let opposite: REGSAM = if arch == 64 { KEY_WOW64_32KEY } else { KEY_WOW64_64KEY };
    let mut is_wow64: BOOL = (FALSE) as BOOL;
    let mut is_opposite: BOOL = (FALSE) as BOOL;
    let mut hr: HRESULT;
    let mut command: [u16; (MAX_PATH + 13 + CHARS_IN_GUID) as _] = [0; (MAX_PATH + 13 + CHARS_IN_GUID) as _];
    let mut size: DWORD;
    let mut si: STARTUPINFOW = core::mem::zeroed();
    let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
    let mut ret: LONG;

    hr = open_key_for_clsid(rclsid, core::ptr::null(), KEY_READ, &mut key);
    if (hr) < 0 && (arch == 64 || (IsWow64Process(GetCurrentProcess(), &mut is_wow64) != 0 && is_wow64 != 0)) {
        hr = open_key_for_clsid(rclsid, core::ptr::null(), opposite | KEY_READ, &mut key);
    }
    if (hr) < 0 {
        return hr;
    }
    RegCloseKey(key);

    hr = open_appidkey_from_clsid(rclsid, KEY_READ, &mut key);
    if (hr) < 0 && (arch == 64 || (IsWow64Process(GetCurrentProcess(), &mut is_wow64) != 0 && is_wow64 != 0)) {
        hr = open_appidkey_from_clsid(rclsid, opposite | KEY_READ, &mut key);
        if (hr) < 0 {
            return hr;
        }
        is_opposite = (TRUE) as BOOL;
    }

    size = ((MAX_PATH + 1) as usize * core::mem::size_of::<u16>()) as DWORD;
    ret = RegQueryValueExW(key, RUSTCONV_WSTR_51F7120F8A98.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), command.as_mut_ptr() as LPBYTE, &mut size);
    RegCloseKey(key);
    if ret != 0 || size == 0 || command[0] == 0 {
        if (core::mem::size_of::<*mut core::ffi::c_void>() == 8 || is_wow64 != 0) && opposite == KEY_WOW64_32KEY {
            GetSystemWow64DirectoryW(command.as_mut_ptr(), (MAX_PATH - ARRAY_SIZE!(RUSTCONV_WSTR_B0A6CAB9EF21)) as UINT);
        } else {
            GetSystemDirectoryW(command.as_mut_ptr(), (MAX_PATH - ARRAY_SIZE!(RUSTCONV_WSTR_B0A6CAB9EF21)) as UINT);
        }
        wcscat(command.as_mut_ptr(), RUSTCONV_WSTR_B0A6CAB9EF21.as_ptr());
    }

    /* Surrogate EXE servers are started with the /PROCESSID:{GUID} switch. */
    wcscat(command.as_mut_ptr(), processidW.as_ptr());
    StringFromGUID2(rclsid, command.as_mut_ptr().add(wcslen(command.as_mut_ptr())), (CHARS_IN_GUID) as INT);

    memset(&mut si as *mut _ as *mut core::ffi::c_void, 0, core::mem::size_of::<STARTUPINFOW>());
    si.cb = core::mem::size_of::<STARTUPINFOW>() as DWORD;

    if is_opposite != 0 {
        let mut cookie: *mut core::ffi::c_void = core::ptr::null_mut();
        Wow64DisableWow64FsRedirection(&mut cookie);
        if CreateProcessW(core::ptr::null(), command.as_mut_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), (FALSE) as BOOL, DETACHED_PROCESS, core::ptr::null_mut(), core::ptr::null(), &mut si, &mut pi) == 0 {
            WARN!("failed to run surrogate local server %s\n", debugstr_w(command.as_mut_ptr()));
            hr = (GetLastError()) as HRESULT;
        }
        Wow64RevertWow64FsRedirection(cookie);
    } else if CreateProcessW(core::ptr::null(), command.as_mut_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), (FALSE) as BOOL, DETACHED_PROCESS, core::ptr::null_mut(), core::ptr::null(), &mut si, &mut pi) == 0 {
        WARN!("failed to run surrogate local server %s\n", debugstr_w(command.as_mut_ptr()));
        hr = (GetLastError()) as HRESULT;
    }

    if (hr) < 0 {
        return hr;
    }

    *process = pi.hProcess;
    CloseHandle(pi.hThread);

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn rpc_get_local_class_object(rclsid: REFCLSID, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut objref: PMInterfacePointer = core::ptr::null_mut();
    let mut local_server: *mut IServiceProvider = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut newpos: ULARGE_INTEGER = core::mem::zeroed();
    let mut seekto: LARGE_INTEGER = core::mem::zeroed();
    let mut tries: i32 = 0;
    let mut length: ULONG = 0;
    let mut hr: HRESULT;
    static MAXTRIES: i32 = 30;

    while {
        let cur = tries;
        tries += 1;
        cur < MAXTRIES
    } {
        let mut index: DWORD = 0;
        let mut start_ticks: DWORD;
        let mut process: HANDLE = core::ptr::null_mut();

        hr = rpcss_get_class_object(rclsid, &mut objref);
        if hr >= 0 {
            break;
        }

        if tries == 1 {
            hr = create_local_service(rclsid);
            if hr != 0 {
                hr = create_server(rclsid, &mut process);
                if hr != 0 {
                    hr = create_surrogate_server(rclsid, &mut process);
                    if hr != 0 {
                        return hr;
                    }
                }
            }
        }

        /* Wait for one second, even if messages arrive. */
        start_ticks = GetTickCount();
        loop {
            if CoWaitForMultipleHandles(
                0,
                1000,
                (process != core::ptr::null_mut()) as ULONG,
                &mut process,
                &mut index,
            ) >= 0
                && !process.is_null()
                && index == 0
            {
                WARN!("Server for %s failed to start.\n", debugstr_guid(rclsid));
                CloseHandle(process);
                return E_NOINTERFACE;
            }
            if !(GetTickCount().wrapping_sub(start_ticks) < 1000) {
                break;
            }
        }

        if !process.is_null() {
            CloseHandle(process);
        }
    }

    if objref.is_null() || tries >= MAXTRIES {
        return E_NOINTERFACE;
    }

    hr = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, &mut stream);
    if hr >= 0 {
        hr = IStream_Write(
            stream,
            (*objref).abData.as_mut_ptr() as *const core::ffi::c_void,
            (*objref).ulCntData,
            &mut length,
        );
    }

    MIDL_user_free(objref as *mut core::ffi::c_void);

    if hr >= 0 {
        seekto.QuadPart = 0;
        IStream_Seek(stream, seekto, STREAM_SEEK_SET, &mut newpos);

        hr = CoUnmarshalInterface(stream, &IID_IServiceProvider, &mut local_server as *mut _ as *mut *mut core::ffi::c_void);
        if hr >= 0 {
            hr = IServiceProvider_QueryService(local_server, rclsid, riid, obj);
            IServiceProvider_Release(local_server);
        }
    }

    if !stream.is_null() {
        IStream_Release(stream);
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn rpc_register_local_server(clsid: REFCLSID, stream: *mut IStream, flags: DWORD, cookie: *mut u32) -> HRESULT {
    let mut obj: *mut MInterfacePointer;
    let mut ptr: *const core::ffi::c_void;
    let mut hmem: HGLOBAL = core::ptr::null_mut();
    let mut size: SIZE_T;
    let mut hr: HRESULT;

    hr = GetHGlobalFromStream(stream, &mut hmem);
    if hr < 0 {
        return hr;
    }

    size = GlobalSize(hmem);
    obj = malloc(FIELD_OFFSET!(MInterfacePointer, abData[size]) as usize) as *mut MInterfacePointer;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).ulCntData = size as ULONG;
    ptr = GlobalLock(hmem);
    memcpy(
        core::ptr::addr_of_mut!((*obj).abData) as *mut core::ffi::c_void,
        ptr,
        size as usize,
    );
    GlobalUnlock(hmem);

    hr = rpcss_server_register(clsid, flags, obj, cookie);

    free(obj as *mut core::ffi::c_void);

    hr
}

unsafe extern "C" fn ChannelHooks_ClientGetSize(
    info: *mut SChannelHookCallInfo,
    data: *mut *mut channel_hook_buffer_data,
    hook_count: *mut ::core::ffi::c_uint,
    extension_count: *mut ULONG,
) -> ULONG {
    let mut entry: *mut channel_hook_entry = ::core::ptr::null_mut::<channel_hook_entry>();
    let mut total_size: ULONG = 0 as ULONG;
    let mut hook_index: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;

    *hook_count = 0 as ::core::ffi::c_uint;
    *extension_count = 0 as ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    entry = (channel_hooks.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
    ) as *mut channel_hook_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(channel_hooks) {
        *hook_count = (*hook_count).wrapping_add(1);
        entry = ((*entry).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
        ) as *mut channel_hook_entry;
    }

    if *hook_count != 0 {
        *data = malloc(
            (*hook_count as size_t)
                .wrapping_mul(core::mem::size_of::<channel_hook_buffer_data>() as size_t),
        ) as *mut channel_hook_buffer_data;
    } else {
        *data = ::core::ptr::null_mut::<channel_hook_buffer_data>();
    }

    entry = (channel_hooks.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
    ) as *mut channel_hook_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(channel_hooks) {
        let mut extension_size: ULONG = 0 as ULONG;

        IChannelHook_ClientGetSize(
            (*entry).hook,
            core::ptr::addr_of_mut!((*entry).id),
            core::ptr::addr_of_mut!((*info).iid),
            core::ptr::addr_of_mut!(extension_size),
        );

        extension_size = (extension_size.wrapping_add(7 as ULONG))
            & !(7 as ULONG);
        (*(*data).offset(hook_index as isize)).id = (*entry).id;
        (*(*data).offset(hook_index as isize)).extension_size = extension_size;

        /* an extension is only put onto the wire if it has data to write */
        if extension_size != 0 {
            total_size = total_size.wrapping_add(
                core::mem::offset_of!(WIRE_ORPC_EXTENT, data) as ULONG
                    + extension_size as ULONG,
            );
            *extension_count = (*extension_count).wrapping_add(1);
        }

        hook_index = hook_index.wrapping_add(1);
        entry = ((*entry).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
        ) as *mut channel_hook_entry;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    total_size
}

unsafe extern "C" fn ChannelHooks_ClientFillBuffer(
    info: *mut SChannelHookCallInfo,
    mut buffer: *mut u8,
    data: *mut channel_hook_buffer_data,
    hook_count: u32,
) -> *mut u8 {
    let mut entry: *mut channel_hook_entry = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    entry = ((*core::ptr::addr_of_mut!(channel_hooks)).next as *mut u8)
        .offset(-(core::mem::offset_of!(channel_hook_entry, entry) as isize))
        as *mut channel_hook_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(channel_hooks) {
        let mut i: u32;
        let mut extension_size: ULONG = 0;
        let mut wire_orpc_extent: *mut WIRE_ORPC_EXTENT = buffer as *mut WIRE_ORPC_EXTENT;

        i = 0;
        while i < hook_count {
            if IsEqualGUID!(
                core::ptr::addr_of_mut!((*entry).id),
                core::ptr::addr_of_mut!((*data.offset(i as isize)).id),
            ) != false
            {
                extension_size = (*data.offset(i as isize)).extension_size;
            }
            i += 1;
        }

        if extension_size == 0 {
            entry = ((*entry).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(channel_hook_entry, entry) as isize))
                as *mut channel_hook_entry;
            continue;
        }

        IChannelHook_ClientFillBuffer(
            (*entry).hook,
            core::ptr::addr_of_mut!((*entry).id),
            core::ptr::addr_of_mut!((*info).iid),
            core::ptr::addr_of_mut!(extension_size),
            (buffer.offset(
                (FIELD_OFFSET!(WIRE_ORPC_EXTENT, data[0]) as usize) as isize,
            )).cast(),
        );

        (*wire_orpc_extent).conformance =
            (extension_size + 7) & !7;
        (*wire_orpc_extent).size = extension_size;
        (*wire_orpc_extent).id = (*entry).id;
        buffer = buffer.offset((FIELD_OFFSET!(WIRE_ORPC_EXTENT, data[(*wire_orpc_extent).conformance as usize]) as usize) as isize);

        entry = ((*entry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(channel_hook_entry, entry) as isize))
            as *mut channel_hook_entry;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    buffer
}

unsafe extern "C" fn ChannelHooks_ServerNotify(info: *mut SChannelHookCallInfo, lDataRep: DWORD, first_wire_orpc_extent: *mut WIRE_ORPC_EXTENT, extension_count: ULONG) {
    let mut entry: *mut channel_hook_entry = core::ptr::null_mut();
    let mut i: ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    entry = ((*core::ptr::addr_of_mut!(channel_hooks)).next as *mut u8).offset(
        -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
    ) as *mut channel_hook_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(channel_hooks) {
        let mut wire_orpc_extent: *mut WIRE_ORPC_EXTENT = core::ptr::null_mut();
        i = 0;
        wire_orpc_extent = first_wire_orpc_extent;
        while i < extension_count {
            if IsEqualGUID!(core::ptr::addr_of_mut!((*entry).id), core::ptr::addr_of_mut!((*wire_orpc_extent).id)) != false {
                break;
            }
            i = i.wrapping_add(1);
            wire_orpc_extent = (core::ptr::addr_of_mut!((*wire_orpc_extent).data) as *mut u8)
                .offset((*wire_orpc_extent).conformance as isize) as *mut WIRE_ORPC_EXTENT;
        }
        if i == extension_count {
            wire_orpc_extent = core::ptr::null_mut();
        }

        IChannelHook_ServerNotify(
            (*entry).hook,
            core::ptr::addr_of_mut!((*entry).id),
            core::ptr::addr_of_mut!((*info).iid),
            if !wire_orpc_extent.is_null() { (*wire_orpc_extent).size } else { 0 },
            if !wire_orpc_extent.is_null() { core::ptr::addr_of_mut!((*wire_orpc_extent).data) as *mut _ } else { core::ptr::null_mut() },
            lDataRep,
        );

        entry = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
        ) as *mut channel_hook_entry;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(csChannelHook));
}

unsafe extern "C" fn ChannelHooks_ServerGetSize(
    info: *mut SChannelHookCallInfo,
    data: *mut *mut channel_hook_buffer_data,
    hook_count: *mut ::core::ffi::c_uint,
    extension_count: *mut ULONG,
) -> ULONG {
    let mut entry: *mut channel_hook_entry = core::ptr::null_mut::<channel_hook_entry>();
    let mut total_size: ULONG = 0;
    let mut hook_index: ::core::ffi::c_uint = 0;

    *hook_count = 0;
    *extension_count = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    entry = (channel_hooks.next as *mut u8).offset(
        -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
    ) as *mut channel_hook_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(channel_hooks) {
        *hook_count = (*hook_count).wrapping_add(1);
        entry = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
        ) as *mut channel_hook_entry;
    }

    if *hook_count != 0 {
        *data = malloc(
            (*hook_count as usize)
                .wrapping_mul(core::mem::size_of::<channel_hook_buffer_data>()),
        ) as *mut channel_hook_buffer_data;
    } else {
        *data = core::ptr::null_mut::<channel_hook_buffer_data>();
    }

    entry = (channel_hooks.next as *mut u8).offset(
        -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
    ) as *mut channel_hook_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(channel_hooks) {
        let mut extension_size: ULONG = 0;

        IChannelHook_ServerGetSize(
            (*entry).hook,
            core::ptr::addr_of_mut!((*entry).id),
            core::ptr::addr_of_mut!((*info).iid),
            S_OK,
            core::ptr::addr_of_mut!(extension_size),
        );

        extension_size = (extension_size + 7) & !7;
        (*(*data).offset(hook_index as isize)).id = (*entry).id;
        (*(*data).offset(hook_index as isize)).extension_size = extension_size;

        /* an extension is only put onto the wire if it has data to write */
        if extension_size != 0 {
            total_size = total_size.wrapping_add(
                core::mem::offset_of!(WIRE_ORPC_EXTENT, data) as ULONG
                    + extension_size,
            );
            *extension_count = (*extension_count).wrapping_add(1);
        }

        hook_index = hook_index.wrapping_add(1);
        entry = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
        ) as *mut channel_hook_entry;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    total_size
}

unsafe extern "C" fn ChannelHooks_ServerFillBuffer(
    info: *mut SChannelHookCallInfo,
    mut buffer: *mut u8,
    data: *mut channel_hook_buffer_data,
    hook_count: u32,
) -> *mut u8 {
    let mut entry: *mut channel_hook_entry = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    entry = ((*core::ptr::addr_of_mut!(channel_hooks)).next as *mut u8).offset(
        -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
    ) as *mut channel_hook_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(channel_hooks) {
        let mut i: u32;
        let mut extension_size: ULONG = 0;
        let mut wire_orpc_extent: *mut WIRE_ORPC_EXTENT = buffer as *mut WIRE_ORPC_EXTENT;

        i = 0;
        while i < hook_count {
            if IsEqualGUID!(
                core::ptr::addr_of_mut!((*entry).id),
                core::ptr::addr_of_mut!((*data.offset(i as isize)).id),
            ) != false
            {
                extension_size = (*data.offset(i as isize)).extension_size;
            }
            i += 1;
        }

        // an extension is only put onto the wire if it has data to write
        if extension_size == 0 {
            entry = ((*entry).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
            ) as *mut channel_hook_entry;
            continue;
        }

        IChannelHook_ServerFillBuffer(
            (*entry).hook,
            core::ptr::addr_of_mut!((*entry).id),
            core::ptr::addr_of_mut!((*info).iid),
            core::ptr::addr_of_mut!(extension_size),
            buffer.offset(
                (FIELD_OFFSET!(WIRE_ORPC_EXTENT, data[0]) as usize) as isize,
            ) as *mut core::ffi::c_void,
            S_OK,
        );

        // FIXME: set unused portion of wire_orpc_extent->data to 0?

        (*wire_orpc_extent).conformance =
            (extension_size + 7) & !7;
        (*wire_orpc_extent).size = extension_size;
        (*wire_orpc_extent).id = (*entry).id;
        buffer = buffer.offset((FIELD_OFFSET!(WIRE_ORPC_EXTENT, data[(*wire_orpc_extent).conformance as usize]) as usize) as isize);

        entry = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(channel_hook_entry, entry) as isize),
        ) as *mut channel_hook_entry;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    buffer
}

unsafe extern "C" fn ChannelHooks_ClientNotify(
    info: *mut SChannelHookCallInfo,
    lDataRep: DWORD,
    first_wire_orpc_extent: *mut WIRE_ORPC_EXTENT,
    extension_count: ULONG,
    hrFault: HRESULT,
) {
    let mut entry: *mut channel_hook_entry = core::ptr::null_mut();
    let mut i: ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    entry = ((*core::ptr::addr_of_mut!(channel_hooks)).next as *mut u8)
        .offset(-(core::mem::offset_of!(channel_hook_entry, entry) as isize))
        as *mut channel_hook_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(channel_hooks) {
        let mut wire_orpc_extent: *mut WIRE_ORPC_EXTENT = core::ptr::null_mut();
        i = 0;
        wire_orpc_extent = first_wire_orpc_extent;
        while i < extension_count {
            if IsEqualGUID!(
                core::ptr::addr_of_mut!((*entry).id),
                core::ptr::addr_of_mut!((*wire_orpc_extent).id),
            ) != false
            {
                break;
            }
            i = i.wrapping_add(1);
            wire_orpc_extent = (core::ptr::addr_of_mut!((*wire_orpc_extent).data) as *mut u8)
                .offset((*wire_orpc_extent).conformance as isize)
                as *mut WIRE_ORPC_EXTENT;
        }
        if i == extension_count {
            wire_orpc_extent = core::ptr::null_mut();
        }

        IChannelHook_ClientNotify(
            (*entry).hook,
            core::ptr::addr_of_mut!((*entry).id),
            core::ptr::addr_of_mut!((*info).iid),
            if !wire_orpc_extent.is_null() {
                (*wire_orpc_extent).size
            } else {
                0
            },
            if !wire_orpc_extent.is_null() {
                core::ptr::addr_of_mut!((*wire_orpc_extent).data) as *mut u8 as *mut core::ffi::c_void
            } else {
                core::ptr::null_mut()
            },
            lDataRep,
            hrFault,
        );

        entry = ((*entry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(channel_hook_entry, entry) as isize))
            as *mut channel_hook_entry;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(csChannelHook));
}
#[no_mangle]
pub unsafe extern "C" fn rpc_register_channel_hook(rguid: REFGUID, hook: *mut IChannelHook) -> HRESULT {
    let mut entry: *mut channel_hook_entry = core::ptr::null_mut::<channel_hook_entry>();

    entry = malloc(core::mem::size_of::<channel_hook_entry>()) as *mut channel_hook_entry;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }

    (*entry).id = *rguid;
    (*entry).hook = hook;
    IChannelHook_AddRef(hook);

    EnterCriticalSection(core::ptr::addr_of_mut!(csChannelHook));
    list_add_tail(core::ptr::addr_of_mut!(channel_hooks), core::ptr::addr_of_mut!((*entry).entry));
    LeaveCriticalSection(core::ptr::addr_of_mut!(csChannelHook));

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn rpc_unregister_channel_hooks() {
    let mut cursor: *mut channel_hook_entry = ::core::ptr::null_mut::<channel_hook_entry>();
    let mut cursor2: *mut channel_hook_entry = ::core::ptr::null_mut::<channel_hook_entry>();
    EnterCriticalSection(&raw mut csChannelHook);
    cursor = (channel_hooks.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(channel_hook_entry, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut channel_hook_entry;
    cursor2 = ((*cursor).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(channel_hook_entry, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut channel_hook_entry;
    while &raw mut (*cursor).entry != &raw mut channel_hooks {
        free(cursor as *mut ::core::ffi::c_void);
        cursor = cursor2;
        cursor2 = ((*cursor).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(channel_hook_entry, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut channel_hook_entry;
    }
    LeaveCriticalSection(&raw mut csChannelHook);
    DeleteCriticalSection(&raw mut csChannelHook);
    DeleteCriticalSection(&raw mut csRegIf);
}

unsafe extern "system" fn RpcChannelBuffer_QueryInterface(iface: *mut IRpcChannelBuffer, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, &raw const IID_IRpcChannelBuffer) != 0 || IsEqualIID!(riid, &raw const IID_IUnknown) != 0 {
        *ppv = iface as LPVOID;
        IRpcChannelBuffer_AddRef(iface);
        return S_OK;
    }
    return E_NOINTERFACE;
}

unsafe extern "system" fn RpcChannelBuffer_AddRef(iface: LPRPCCHANNELBUFFER) -> ULONG {
    let This: *mut RpcChannelBuffer = iface as *mut RpcChannelBuffer;
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refs) as *mut i32) as ULONG;
}

unsafe extern "system" fn ServerRpcChannelBuffer_Release(iface: LPRPCCHANNELBUFFER) -> ULONG {
    let This: *mut RpcChannelBuffer = iface as *mut RpcChannelBuffer;
    let mut ref_: ULONG;

    ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refs) as *mut core::ffi::c_long) as ULONG;
    if ref_ != 0 {
        return ref_;
    }

    free(This as *mut core::ffi::c_void);
    return 0;
}

unsafe extern "system" fn ClientRpcChannelBuffer_Release(iface: LPRPCCHANNELBUFFER) -> ULONG {
    let This: *mut ClientRpcChannelBuffer = iface as *mut ClientRpcChannelBuffer;
    let mut ref_: ULONG;

    ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*This).super_.refs) as *mut LONG) as ULONG;
    if ref_ != 0 {
        return ref_;
    }

    if !(*This).event.is_null() {
        CloseHandle((*This).event);
    }
    RpcBindingFree(core::ptr::addr_of_mut!((*This).bind));
    free(This as *mut core::ffi::c_void);
    0
}
unsafe extern "system" fn ServerRpcChannelBuffer_GetBuffer(iface: LPRPCCHANNELBUFFER, olemsg: *mut RPCOLEMESSAGE, riid: REFIID) -> HRESULT {
    let This: *mut RpcChannelBuffer = iface as *mut RpcChannelBuffer;
    let msg: *mut RPC_MESSAGE = olemsg as *mut RPC_MESSAGE;
    let mut status: RPC_STATUS;
    let mut orpcthat: *mut ORPCTHAT;
    let mut message_state: *mut message_state;
    let mut extensions_size: ULONG;
    let mut channel_hook_data: *mut channel_hook_buffer_data = core::mem::zeroed();
    let mut channel_hook_count: ::core::ffi::c_uint = core::mem::zeroed();
    let mut extension_count: ULONG = core::mem::zeroed();

    message_state = (*msg).Handle as *mut message_state;
    /* restore the binding handle and the real start of data */
    (*msg).Handle = (*message_state).binding_handle;
    (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).offset(-((*message_state).prefix_data_len as isize)) as *mut ::core::ffi::c_void;

    extensions_size = ChannelHooks_ServerGetSize(
        &raw mut (*message_state).channel_hook_info,
        &raw mut channel_hook_data,
        &raw mut channel_hook_count,
        &raw mut extension_count,
    );

    (*msg).BufferLength += (FIELD_OFFSET!(WIRE_ORPCTHAT, extensions) + (::core::mem::size_of::<DWORD>()) as i32) as ULONG;
    if extensions_size != 0 {
        (*msg).BufferLength += FIELD_OFFSET!(WIRE_ORPC_EXTENT_ARRAY, extent[2 * ::core::mem::size_of::<DWORD>() + extensions_size as usize]) as ULONG;
        if extension_count & 1 != 0 {
            (*msg).BufferLength += FIELD_OFFSET!(WIRE_ORPC_EXTENT, data[0]) as ULONG;
        }
    }

    if (*message_state).bypass_rpcrt != 0 {
        (*msg).Buffer = malloc((*msg).BufferLength as usize);
        if !(*msg).Buffer.is_null() {
            status = RPC_S_OK;
        } else {
            free(channel_hook_data as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
    } else {
        status = I_RpcGetBuffer(msg);
    }

    orpcthat = (*msg).Buffer as *mut ORPCTHAT;
    (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).add((FIELD_OFFSET!(WIRE_ORPCTHAT, extensions)) as usize) as *mut ::core::ffi::c_void;

    (*orpcthat).flags = ORPCF_NULL; /* FIXME? */

    /* NDR representation of orpcthat->extensions */
    *((*msg).Buffer as *mut DWORD) = if extensions_size != 0 { 1 } else { 0 };
    (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).add(::core::mem::size_of::<DWORD>()) as *mut ::core::ffi::c_void;

    if extensions_size != 0 {
        let orpc_extent_array: *mut WIRE_ORPC_EXTENT_ARRAY = (*msg).Buffer as *mut WIRE_ORPC_EXTENT_ARRAY;
        (*orpc_extent_array).size = extension_count;
        (*orpc_extent_array).reserved = 0;
        (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).add((FIELD_OFFSET!(WIRE_ORPC_EXTENT_ARRAY, extent)) as usize) as *mut ::core::ffi::c_void;
        /* NDR representation of orpc_extent_array->extent */
        *((*msg).Buffer as *mut DWORD) = 1;
        (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).add(::core::mem::size_of::<DWORD>()) as *mut ::core::ffi::c_void;
        /* NDR representation of [size_is] attribute of orpc_extent_array->extent */
        *((*msg).Buffer as *mut DWORD) = ((extension_count + 1) & !1) as DWORD;
        (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).add(::core::mem::size_of::<DWORD>()) as *mut ::core::ffi::c_void;

        (*msg).Buffer = ChannelHooks_ServerFillBuffer(
            &raw mut (*message_state).channel_hook_info,
            (*msg).Buffer as *mut u8,
            channel_hook_data,
            channel_hook_count,
        ) as *mut ::core::ffi::c_void;

        /* we must add a dummy extension if there is an odd extension
         * count to meet the contract specified by the size_is attribute */
        if extension_count & 1 != 0 {
            let wire_orpc_extent: *mut WIRE_ORPC_EXTENT = (*msg).Buffer as *mut WIRE_ORPC_EXTENT;
            (*wire_orpc_extent).conformance = 0;
            (*wire_orpc_extent).id = GUID_NULL;
            (*wire_orpc_extent).size = 0;
            (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).add((FIELD_OFFSET!(WIRE_ORPC_EXTENT, data[0])) as usize) as *mut ::core::ffi::c_void;
        }
    }

    free(channel_hook_data as *mut ::core::ffi::c_void);

    /* store the prefixed data length so that we can restore the real buffer
     * later */
    (*message_state).prefix_data_len = ((*msg).Buffer as *mut ::core::ffi::c_char).offset_from(orpcthat as *mut ::core::ffi::c_char) as ULONG;
    (*msg).BufferLength -= (*message_state).prefix_data_len;
    /* save away the message state again */
    (*msg).Handle = message_state as RPC_BINDING_HANDLE;

    return HRESULT_FROM_WIN32!(status);
}

unsafe extern "C" fn ClientRpcChannelBuffer_GetEventHandle(This: *mut ClientRpcChannelBuffer) -> HANDLE {
    let mut event: HANDLE = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*This).event) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
    ) as HANDLE;

    /* Note: must be auto-reset event so we can reuse it without a call
    * to ResetEvent */
    if event.is_null() {
        event = CreateEventW(
            core::ptr::null_mut(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null(),
        );
    }

    return event;
}

unsafe extern "C" fn ClientRpcChannelBuffer_ReleaseEventHandle(
    This: *mut ClientRpcChannelBuffer,
    event: HANDLE,
) {
    if !InterlockedCompareExchangePointer(
        core::ptr::addr_of_mut!((*This).event) as *mut *mut core::ffi::c_void,
        event as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        CloseHandle(event);
    }
}

unsafe extern "system" fn ClientRpcChannelBuffer_GetBuffer(
    iface: LPRPCCHANNELBUFFER,
    olemsg: *mut RPCOLEMESSAGE,
    riid: *const IID,
) -> HRESULT {
    let This: *mut ClientRpcChannelBuffer = iface as *mut ClientRpcChannelBuffer;
    let msg: *mut RPC_MESSAGE = olemsg as *mut RPC_MESSAGE;
    let mut cif: *mut RPC_CLIENT_INTERFACE;
    let mut status: RPC_STATUS = 0;
    let mut orpcthis: *mut ORPCTHIS = core::ptr::null_mut();
    let mut message_state: *mut message_state = core::ptr::null_mut();
    let mut extensions_size: ULONG = 0;
    let mut channel_hook_data: *mut channel_hook_buffer_data = core::ptr::null_mut();
    let mut channel_hook_count: ::core::ffi::c_uint = 0;
    let mut extension_count: ULONG = 0;
    let mut ipid: IPID = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut apt: *mut apartment = core::ptr::null_mut();

    TRACE!(
        "(%p)->(%p,%s)\n",
        This,
        olemsg,
        debugstr_guid(riid)
    );

    cif = calloc(
        1 as usize,
        core::mem::size_of::<RPC_CLIENT_INTERFACE>() as usize,
    ) as *mut RPC_CLIENT_INTERFACE;
    if cif.is_null() {
        return E_OUTOFMEMORY;
    }

    message_state = malloc(core::mem::size_of::<message_state>() as usize)
        as *mut message_state;
    if message_state.is_null() {
        free(cif as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*cif).Length = core::mem::size_of::<RPC_CLIENT_INTERFACE>() as ULONG;
    /* RPC interface ID = COM interface ID */
    (*cif).InterfaceId.SyntaxGUID = (*This).iid;
    /* COM objects always have a version of 0.0 */
    (*cif).InterfaceId.SyntaxVersion.MajorVersion = 0;
    (*cif).InterfaceId.SyntaxVersion.MinorVersion = 0;
    (*msg).Handle = (*This).bind;
    (*msg).RpcInterfaceInformation = cif as *mut ::core::ffi::c_void;

    (*message_state).prefix_data_len = 0;
    (*message_state).binding_handle = (*This).bind;

    (*message_state).channel_hook_info.iid = *riid;
    (*message_state).channel_hook_info.cbSize =
        core::mem::size_of::<SChannelHookCallInfo>() as DWORD;
    CoGetCurrentLogicalThreadId(core::ptr::addr_of_mut!(
        (*message_state).channel_hook_info.uCausality
    ));
    (*message_state).channel_hook_info.dwServerPid = (*This).server_pid;
    (*message_state).channel_hook_info.iMethod =
        ((*msg).ProcNum & !(RPC_FLAGS_VALID_BIT) as ULONG) as DWORD;
    (*message_state).channel_hook_info.pObject = core::ptr::null_mut();
    (*message_state).target_hwnd = core::ptr::null_mut();
    (*message_state).target_tid = 0;
    memset(
        core::ptr::addr_of_mut!((*message_state).params) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<dispatch_params>() as usize,
    );

    extensions_size = ChannelHooks_ClientGetSize(
        core::ptr::addr_of_mut!((*message_state).channel_hook_info),
        core::ptr::addr_of_mut!(channel_hook_data),
        core::ptr::addr_of_mut!(channel_hook_count),
        core::ptr::addr_of_mut!(extension_count),
    );

    (*msg).BufferLength = (*msg).BufferLength.wrapping_add(
        (core::mem::offset_of!(WIRE_ORPCTHIS, extensions)
            + core::mem::size_of::<DWORD>()) as ULONG,
    );
    if extensions_size != 0 {
        (*msg).BufferLength = (*msg).BufferLength.wrapping_add(
            (core::mem::offset_of!(WIRE_ORPC_EXTENT_ARRAY, extent)
                + 2 * core::mem::size_of::<DWORD>()
                + extensions_size as usize) as ULONG,
        );
        if extension_count & 1 as ULONG != 0 {
            (*msg).BufferLength = (*msg).BufferLength.wrapping_add(
                (core::mem::offset_of!(WIRE_ORPC_EXTENT, data)
                    + 0 as usize) as ULONG,
            );
        }
    }

    RpcBindingInqObject((*message_state).binding_handle, core::ptr::addr_of_mut!(ipid));
    hr = ipid_get_dispatch_params(
        core::ptr::addr_of_mut!(ipid),
        core::ptr::addr_of_mut!(apt),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*message_state).params.stub),
        core::ptr::addr_of_mut!((*message_state).params.chan),
        core::ptr::addr_of_mut!((*message_state).params.iid),
        core::ptr::addr_of_mut!((*message_state).params.iface),
    );
    if hr == S_OK {
        /* stub, chan, iface and iid are unneeded in multi-threaded case as we go
         * via the RPC runtime */
        if (*apt).multi_threaded != 0 {
            IRpcStubBuffer_Release((*message_state).params.stub);
            (*message_state).params.stub = core::ptr::null_mut();
            IRpcChannelBuffer_Release((*message_state).params.chan);
            (*message_state).params.chan = core::ptr::null_mut();
            (*message_state).params.iface = core::ptr::null_mut();
        } else {
            (*message_state).params.bypass_rpcrt = TRUE as BOOL;
            (*message_state).target_hwnd = apartment_getwindow(apt);
            (*message_state).target_tid = (*apt).tid;
            /* we assume later on that this being non-NULL is the indicator that
             * means call directly instead of going through RPC runtime */
            if (*message_state).target_hwnd.is_null() {
                ERR!(
                    "window for apartment %s is NULL\n",
                    wine_dbgstr_longlong((*apt).oxid)
                );
            }
        }
    }
    if !apt.is_null() {
        apartment_release(apt);
    }
    (*message_state).params.handle = ClientRpcChannelBuffer_GetEventHandle(This);
    /* Note: message_state->params.msg is initialised in
     * ClientRpcChannelBuffer_SendReceive */

    /* shortcut the RPC runtime */
    if !(*message_state).target_hwnd.is_null() {
        (*msg).Buffer = malloc((*msg).BufferLength as usize);
        if !(*msg).Buffer.is_null() {
            status = RPC_S_OK;
        } else {
            status = (ERROR_OUTOFMEMORY) as RPC_STATUS;
        }
    } else {
        status = I_RpcGetBuffer(msg);
    }

    (*msg).Handle = message_state as RPC_BINDING_HANDLE;

    if status == RPC_S_OK {
        orpcthis = (*msg).Buffer as *mut ORPCTHIS;
        (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).offset(
            core::mem::offset_of!(WIRE_ORPCTHIS, extensions) as isize,
        ) as *mut ::core::ffi::c_void;

        (*orpcthis).version.MajorVersion = (COM_MAJOR_VERSION as u16);
        (*orpcthis).version.MinorVersion = (COM_MINOR_VERSION as u16);
        (*orpcthis).flags = (if (*message_state).channel_hook_info.dwServerPid != 0 {
            ORPCF_LOCAL
        } else {
            ORPCF_NULL
        }) as ULONG;
        (*orpcthis).reserved1 = 0;
        (*orpcthis).cid = (*message_state).channel_hook_info.uCausality;

        /* NDR representation of orpcthis->extensions */
        *((*msg).Buffer as *mut DWORD) = (if extensions_size != 0 {
            1
        } else {
            0
        }) as DWORD;
        (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char)
            .offset(core::mem::size_of::<DWORD>() as isize) as *mut ::core::ffi::c_void;

        if extensions_size != 0 {
            let orpc_extent_array: *mut ORPC_EXTENT_ARRAY = (*msg).Buffer as *mut ORPC_EXTENT_ARRAY;
            (*orpc_extent_array).size = extension_count;
            (*orpc_extent_array).reserved = 0;
            (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).offset(
                core::mem::offset_of!(WIRE_ORPC_EXTENT_ARRAY, extent) as isize,
            ) as *mut ::core::ffi::c_void;
            /* NDR representation of orpc_extent_array->extent */
            *((*msg).Buffer as *mut DWORD) = 1;
            (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char)
                .offset(core::mem::size_of::<DWORD>() as isize) as *mut ::core::ffi::c_void;
            /* NDR representation of [size_is] attribute of orpc_extent_array->extent */
            *((*msg).Buffer as *mut DWORD) = (extension_count.wrapping_add(1 as ULONG)
                & !(1 as ULONG)) as DWORD;
            (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char)
                .offset(core::mem::size_of::<DWORD>() as isize) as *mut ::core::ffi::c_void;

            (*msg).Buffer = ChannelHooks_ClientFillBuffer(
                core::ptr::addr_of_mut!((*message_state).channel_hook_info),
                (*msg).Buffer as *mut ::core::ffi::c_uchar,
                channel_hook_data,
                channel_hook_count,
            ) as *mut ::core::ffi::c_void;

            /* we must add a dummy extension if there is an odd extension
             * count to meet the contract specified by the size_is attribute */
            if extension_count & 1 as ULONG != 0 {
                let wire_orpc_extent: *mut WIRE_ORPC_EXTENT = (*msg).Buffer as *mut WIRE_ORPC_EXTENT;
                (*wire_orpc_extent).conformance = 0;
                (*wire_orpc_extent).id = GUID_NULL;
                (*wire_orpc_extent).size = 0;
                (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char).offset(
                    (core::mem::offset_of!(WIRE_ORPC_EXTENT, data)
                        + 0 as usize) as isize,
                ) as *mut ::core::ffi::c_void;
            }
        }

        /* store the prefixed data length so that we can restore the real buffer
         * pointer in ClientRpcChannelBuffer_SendReceive. */
        (*message_state).prefix_data_len = ((*msg).Buffer as *mut ::core::ffi::c_char)
            .offset_from(orpcthis as *mut ::core::ffi::c_char)
            as ULONG;
        (*msg).BufferLength = ((*msg).BufferLength as ULONG)
            .wrapping_sub((*message_state).prefix_data_len);
    }

    free(channel_hook_data as *mut ::core::ffi::c_void);

    TRACE!("-- %ld\n", status);

    return HRESULT_FROM_WIN32!(status);
}
unsafe extern "system" fn ServerRpcChannelBuffer_SendReceive(
    iface: LPRPCCHANNELBUFFER,
    olemsg: *mut RPCOLEMESSAGE,
    pstatus: *mut ULONG,
) -> HRESULT {
    // FIXME("stub\n");
    E_NOTIMPL
}

unsafe extern "system" fn rpc_sendreceive_thread(param: LPVOID) -> DWORD {
    let data: *mut dispatch_params = param as *mut dispatch_params;

    // Note: I_RpcSendReceive doesn't raise exceptions like the higher-level
    // RPC functions do
    (*data).status = I_RpcSendReceive((*data).msg as *mut RPC_MESSAGE);

    SetEvent((*data).handle);

    0
}
unsafe extern "C" fn ClientRpcChannelBuffer_IsCorrectApartment(
    This: *mut ClientRpcChannelBuffer,
    apt: *const apartment,
) -> HRESULT {
    if apt.is_null() {
        return S_FALSE;
    }
    if (*This).oxid != apartment_getoxid(apt) {
        return S_FALSE;
    }
    return S_OK;
}

unsafe extern "system" fn ClientRpcChannelBuffer_SendReceive(iface: LPRPCCHANNELBUFFER, olemsg: *mut RPCOLEMESSAGE, pstatus: *mut ULONG) -> HRESULT {
    let This: *mut ClientRpcChannelBuffer = iface as *mut ClientRpcChannelBuffer;
    let mut hr: HRESULT;
    let msg: *mut RPC_MESSAGE = olemsg as *mut RPC_MESSAGE;
    let mut status: RPC_STATUS;
    let mut index: DWORD = 0;
    let mut message_state: *mut message_state = core::ptr::null_mut();
    let mut orpcthat: ORPCTHAT = ORPCTHAT { flags: 0, extensions: core::ptr::null_mut() };
    let mut orpc_ext_array: ORPC_EXTENT_ARRAY = core::mem::zeroed();
    let mut first_wire_orpc_extent: *mut WIRE_ORPC_EXTENT = core::ptr::null_mut();
    let mut hrFault: HRESULT = S_OK;
    let apt: *mut apartment = apartment_get_current_or_mta();
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();

    hr = ClientRpcChannelBuffer_IsCorrectApartment(This, apt);
    if hr != S_OK {
        ERR!("called from wrong apartment, should have been 0x%s\n",
            wine_dbgstr_longlong((*This).oxid as u64));
        if !apt.is_null() { apartment_release(apt); }
        return RPC_E_WRONG_THREAD;
    }

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    if (*apt).multi_threaded == 0
        && (*tlsdata).pending_call_count_client != 0
        && InSendMessage() != 0
    {
        ERR!("can't make an outgoing COM call in response to a sent message\n");
        apartment_release(apt);
        return RPC_E_CANTCALLOUT_ININPUTSYNCCALL;
    }

    message_state = (*msg).Handle as *mut message_state;
    (*msg).Handle = (*message_state).binding_handle;
    (*msg).Buffer = ((*msg).Buffer as *mut i8).offset(-((*message_state).prefix_data_len as isize)) as *mut core::ffi::c_void;
    (*msg).BufferLength += (*message_state).prefix_data_len;

    (*message_state).params.msg = olemsg;
    if (*message_state).params.bypass_rpcrt != 0 {
        (*msg).ProcNum &= !RPC_FLAGS_VALID_BIT;

        if PostMessageW((*message_state).target_hwnd, DM_EXECUTERPC, 0,
                        &mut (*message_state).params as *mut _ as LPARAM) == 0
        {
            ERR!("PostMessage failed with error %lu\n", GetLastError());
            hr = HRESULT_FROM_WIN32!(GetLastError());
        }
    } else {
        if QueueUserWorkItem(Some(rpc_sendreceive_thread), &mut (*message_state).params as *mut _ as *mut core::ffi::c_void, WT_EXECUTEDEFAULT) == 0
        {
            ERR!("QueueUserWorkItem failed with error %lu\n", GetLastError());
            hr = E_UNEXPECTED;
        } else {
            hr = S_OK;
        }
    }

    if hr == S_OK {
        if WaitForSingleObject((*message_state).params.handle, 0) != 0 {
            (*tlsdata).pending_call_count_client += 1;
            hr = CoWaitForMultipleHandles(0, INFINITE, 1,
                &mut (*message_state).params.handle, &mut index);
            (*tlsdata).pending_call_count_client -= 1;
        }
    }
    ClientRpcChannelBuffer_ReleaseEventHandle(This, (*message_state).params.handle);

    if hr == S_OK {
        hrFault = (*message_state).params.hr;
    }

    status = (*message_state).params.status;

    orpcthat.flags = ORPCF_NULL;
    orpcthat.extensions = core::ptr::null_mut();

    if status != RPC_S_OK {
        hr = HRESULT_FROM_WIN32!(status);
    }

    if hr == S_OK && hrFault == S_OK {
        let mut hr2: HRESULT;
        let original_buffer: *mut i8 = (*msg).Buffer as *mut i8;

        hr2 = unmarshal_ORPCTHAT(msg, &mut orpcthat, &mut orpc_ext_array, &mut first_wire_orpc_extent);
        if hr2 < 0 {
            hr = hr2;
        }

        (*message_state).prefix_data_len = ((*msg).Buffer as *mut i8).offset_from(original_buffer) as u32;
        (*msg).BufferLength -= (*message_state).prefix_data_len;
    } else {
        (*message_state).prefix_data_len = 0;
    }

    if hr == S_OK {
        ChannelHooks_ClientNotify(
            &mut (*message_state).channel_hook_info,
            (*msg).DataRepresentation,
            first_wire_orpc_extent,
            if !orpcthat.extensions.is_null() && !first_wire_orpc_extent.is_null() {
                (*orpcthat.extensions).size
            } else {
                0
            },
            hrFault,
        );
    }

    (*msg).Handle = message_state as *mut core::ffi::c_void;

    if !pstatus.is_null() {
        *pstatus = (status) as u32;
    }

    if hr == S_OK {
        hr = hrFault;
    }

    apartment_release(apt);
    hr
}

unsafe extern "system" fn ServerRpcChannelBuffer_FreeBuffer(iface: LPRPCCHANNELBUFFER, olemsg: *mut RPCOLEMESSAGE) -> HRESULT {
    let msg: *mut RPC_MESSAGE = olemsg as *mut RPC_MESSAGE;
    let mut status: RPC_STATUS;
    let message_state: *mut message_state;

    message_state = (*msg).Handle as *mut message_state;
    // restore the binding handle and the real start of data
    (*msg).Handle = (*message_state).binding_handle;
    (*msg).Buffer = ((*msg).Buffer as *mut i8).offset(-((*message_state).prefix_data_len as isize)) as *mut core::ffi::c_void;
    (*msg).BufferLength += (*message_state).prefix_data_len;
    (*message_state).prefix_data_len = 0;

    if (*message_state).bypass_rpcrt != 0 {
        free((*msg).Buffer);
        status = RPC_S_OK;
    } else {
        status = I_RpcFreeBuffer(msg);
    }

    (*msg).Handle = message_state as RPC_BINDING_HANDLE;

    HRESULT_FROM_WIN32!(status)
}

unsafe extern "system" fn ClientRpcChannelBuffer_FreeBuffer(iface: LPRPCCHANNELBUFFER, olemsg: *mut RPCOLEMESSAGE) -> HRESULT {
    let msg: *mut RPC_MESSAGE = olemsg as *mut RPC_MESSAGE;
    let mut status: RPC_STATUS;
    let message_state: *mut message_state;

    message_state = (*msg).Handle as *mut message_state;
    /* restore the binding handle and the real start of data */
    (*msg).Handle = (*message_state).binding_handle;
    (*msg).Buffer = ((*msg).Buffer as *mut u8).offset(-((*message_state).prefix_data_len as isize)) as *mut core::ffi::c_void;
    (*msg).BufferLength += (*message_state).prefix_data_len;

    if (*message_state).params.bypass_rpcrt != 0 {
        free((*msg).Buffer);
        status = RPC_S_OK;
    } else {
        status = I_RpcFreeBuffer(msg);
    }

    free((*msg).RpcInterfaceInformation);
    (*msg).RpcInterfaceInformation = core::ptr::null_mut();

    if !(*message_state).params.stub.is_null() {
        IRpcStubBuffer_Release((*message_state).params.stub);
    }
    if !(*message_state).params.chan.is_null() {
        IRpcChannelBuffer_Release((*message_state).params.chan);
    }
    free(message_state as *mut core::ffi::c_void);

    HRESULT_FROM_WIN32!(status)
}

unsafe extern "system" fn ClientRpcChannelBuffer_GetDestCtx(iface: LPRPCCHANNELBUFFER, pdwDestContext: *mut DWORD, ppvDestContext: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut ClientRpcChannelBuffer = iface as *mut ClientRpcChannelBuffer;

    *pdwDestContext = (*This).super_.dest_context;
    *ppvDestContext = (*This).super_.dest_context_data;

    return S_OK;
}
unsafe extern "system" fn ServerRpcChannelBuffer_GetDestCtx(
    iface: LPRPCCHANNELBUFFER,
    dest_context: *mut DWORD,
    dest_context_data: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut RpcChannelBuffer = iface as *mut RpcChannelBuffer;

    *dest_context = (*This).dest_context;
    *dest_context_data = (*This).dest_context_data;
    return S_OK;
}
unsafe extern "system" fn RpcChannelBuffer_IsConnected(iface: LPRPCCHANNELBUFFER) -> HRESULT {
    // TRACE("()\n");
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn rpc_create_clientchannel(
    oxid: *const OXID,
    ipid: *const IPID,
    oxid_info: *const OXID_INFO,
    iid: *const IID,
    dest_context: DWORD,
    dest_context_data: *mut core::ffi::c_void,
    chan: *mut *mut IRpcChannelBuffer,
    apt: *mut apartment,
) -> HRESULT {
    let mut This: *mut ClientRpcChannelBuffer = core::ptr::null_mut::<ClientRpcChannelBuffer>();
    let mut endpoint: [WCHAR; 200] = [0; 200];
    let mut bind: RPC_BINDING_HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut status: RPC_STATUS = 0;
    let mut string_binding: LPWSTR = core::ptr::null_mut::<WCHAR>();

    get_rpc_endpoint(core::ptr::addr_of_mut!(endpoint) as LPWSTR, oxid);

    status = RpcStringBindingComposeW(
        core::ptr::null_mut::<core::ffi::c_ushort>(),
        core::ptr::addr_of_mut!(rpctransportW) as RPC_WSTR,
        core::ptr::null_mut::<core::ffi::c_ushort>(),
        core::ptr::addr_of_mut!(endpoint) as RPC_WSTR,
        core::ptr::null_mut::<core::ffi::c_ushort>(),
        core::ptr::addr_of_mut!(string_binding),
    );

    if status == RPC_S_OK {
        status = RpcBindingFromStringBindingW(string_binding as RPC_WSTR, core::ptr::addr_of_mut!(bind));

        if status == RPC_S_OK {
            let mut ipid2: IPID = *ipid;
            status = RpcBindingSetObject(bind, core::ptr::addr_of_mut!(ipid2));
            if status != RPC_S_OK {
                RpcBindingFree(core::ptr::addr_of_mut!(bind));
            }
        }

        RpcStringFreeW(core::ptr::addr_of_mut!(string_binding));
    }

    if status != RPC_S_OK {
        ERR!(
            "Couldn't get binding for endpoint %s, status = %ld\n",
            debugstr_w(core::ptr::addr_of_mut!(endpoint) as *mut WCHAR),
            status
        );
        return HRESULT_FROM_WIN32!(status);
    }

    This = malloc(core::mem::size_of::<ClientRpcChannelBuffer>() as size_t)
        as *mut ClientRpcChannelBuffer;
    if This.is_null() {
        RpcBindingFree(core::ptr::addr_of_mut!(bind));
        return E_OUTOFMEMORY;
    }

    (*This).super_.IRpcChannelBuffer_iface.lpVtbl = core::ptr::addr_of!(ClientRpcChannelBufferVtbl);
    (*This).super_.refs = 1;
    (*This).super_.dest_context = dest_context;
    (*This).super_.dest_context_data = dest_context_data;
    (*This).bind = bind;
    (*This).oxid = apartment_getoxid(apt);
    (*This).server_pid = (*oxid_info).dwPid;
    (*This).event = core::ptr::null_mut() as HANDLE;
    (*This).iid = *iid;

    *chan = core::ptr::addr_of_mut!((*This).super_.IRpcChannelBuffer_iface);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn rpc_create_serverchannel(
    mut dest_context: DWORD,
    mut dest_context_data: *mut ::core::ffi::c_void,
    mut chan: *mut *mut IRpcChannelBuffer,
) -> HRESULT {
    let mut This: *mut RpcChannelBuffer =
        malloc(core::mem::size_of::<RpcChannelBuffer>() as size_t) as *mut RpcChannelBuffer;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IRpcChannelBuffer_iface.lpVtbl = &raw const ServerRpcChannelBufferVtbl;
    (*This).refs = 1;
    (*This).dest_context = dest_context;
    (*This).dest_context_data = dest_context_data;
    *chan = &raw mut (*This).IRpcChannelBuffer_iface;
    return S_OK;
}

unsafe extern "C" fn unmarshal_ORPC_EXTENT_ARRAY(
    msg: *mut RPC_MESSAGE,
    end: *const ::core::ffi::c_char,
    extensions: *mut ORPC_EXTENT_ARRAY,
    first_wire_orpc_extent: *mut *mut WIRE_ORPC_EXTENT,
) -> HRESULT {
    let mut pointer_id: DWORD = 0;
    let mut i: DWORD = 0;

    memcpy(
        extensions as *mut ::core::ffi::c_void,
        (*msg).Buffer,
        FIELD_OFFSET!(WIRE_ORPC_EXTENT_ARRAY, extent) as size_t,
    );
    (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char)
        .offset(FIELD_OFFSET!(WIRE_ORPC_EXTENT_ARRAY, extent) as isize)
        as *mut ::core::ffi::c_void;

    if ((*msg).Buffer as *const ::core::ffi::c_char)
        .offset((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()) as isize)
        > end
    {
        return RPC_E_INVALID_HEADER;
    }

    pointer_id = *((*msg).Buffer as *mut DWORD);
    (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<DWORD>() as isize)
        as *mut ::core::ffi::c_void;
    (*extensions).extent = ::core::ptr::null_mut();

    if pointer_id != 0 {
        let mut wire_orpc_extent: *mut WIRE_ORPC_EXTENT = ::core::ptr::null_mut();

        if *((*msg).Buffer as *mut DWORD)
            != ((*extensions).size.wrapping_add(1) & !(1) as ULONG)
        {
            return (RPC_S_INVALID_BOUND) as HRESULT;
        }

        (*msg).Buffer = ((*msg).Buffer as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<DWORD>() as isize)
            as *mut ::core::ffi::c_void;

        if (*extensions).size > 256 {
            ERR!("too many extensions: %ld\n", (*extensions).size);
            return (RPC_S_INVALID_BOUND) as HRESULT;
        }

        wire_orpc_extent = (*msg).Buffer as *mut WIRE_ORPC_EXTENT;
        *first_wire_orpc_extent = wire_orpc_extent;
        i = 0;
        while i < ((*extensions).size.wrapping_add(1) & !(1) as ULONG) {
            if (&raw mut (*wire_orpc_extent).data as *mut ::core::ffi::c_uchar)
                .offset(0 as isize)
                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_char
                > end
            {
                return (RPC_S_INVALID_BOUND) as HRESULT;
            }
            if (*wire_orpc_extent).conformance
                != (*wire_orpc_extent).size.wrapping_add(7)
                    & !(7) as ULONG
            {
                return (RPC_S_INVALID_BOUND) as HRESULT;
            }
            if (&raw mut (*wire_orpc_extent).data as *mut ::core::ffi::c_uchar)
                .offset((*wire_orpc_extent).conformance as isize)
                as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_char
                > end
            {
                return (RPC_S_INVALID_BOUND) as HRESULT;
            }

            wire_orpc_extent = (&raw mut (*wire_orpc_extent).data as *mut ::core::ffi::c_uchar)
                .offset((*wire_orpc_extent).conformance as isize)
                as *mut ::core::ffi::c_uchar
                as *mut WIRE_ORPC_EXTENT;
            i = i.wrapping_add(1);
        }
        (*msg).Buffer = wire_orpc_extent as *mut ::core::ffi::c_void;
    }

    S_OK
}

unsafe extern "C" fn unmarshal_ORPCTHIS(
    msg: *mut RPC_MESSAGE,
    orpcthis: *mut ORPCTHIS,
    orpc_ext_array: *mut ORPC_EXTENT_ARRAY,
    first_wire_orpc_extent: *mut *mut WIRE_ORPC_EXTENT,
) -> HRESULT {
    let end: *const i8 = ((*msg).Buffer as *mut i8).offset((*msg).BufferLength as isize);

    *first_wire_orpc_extent = core::ptr::null_mut();

    if ((*msg).BufferLength as usize)
        < (core::mem::offset_of!(WIRE_ORPCTHIS, extensions) as usize)
            .wrapping_add(core::mem::size_of::<DWORD>())
    {
        ERR!("invalid buffer length\n");
        return RPC_E_INVALID_HEADER;
    }

    memcpy(
        orpcthis as *mut core::ffi::c_void,
        (*msg).Buffer,
        core::mem::offset_of!(WIRE_ORPCTHIS, extensions) as usize,
    );
    (*msg).Buffer = ((*msg).Buffer as *mut i8)
        .offset(core::mem::offset_of!(WIRE_ORPCTHIS, extensions) as isize)
        as *mut core::ffi::c_void;

    if ((*msg).Buffer as *const i8).offset(core::mem::size_of::<DWORD>() as isize) > end {
        return RPC_E_INVALID_HEADER;
    }

    if *((*msg).Buffer as *mut DWORD) != 0 {
        (*orpcthis).extensions = orpc_ext_array;
    } else {
        (*orpcthis).extensions = core::ptr::null_mut();
    }

    (*msg).Buffer = ((*msg).Buffer as *mut i8).offset(core::mem::size_of::<DWORD>() as isize)
        as *mut core::ffi::c_void;

    if !(*orpcthis).extensions.is_null() {
        let hr: HRESULT =
            unmarshal_ORPC_EXTENT_ARRAY(msg, end, orpc_ext_array, first_wire_orpc_extent);
        if hr < 0 {
            return hr;
        }
    }

    if ((*orpcthis).version.MajorVersion != (COM_MAJOR_VERSION as u16))
        || ((*orpcthis).version.MinorVersion > (COM_MINOR_VERSION as u16))
    {
        ERR!(
            "COM version {%d, %d} not supported\n",
            (*orpcthis).version.MajorVersion as i32,
            (*orpcthis).version.MinorVersion as i32
        );
        return RPC_E_VERSION_MISMATCH;
    }

    if (*orpcthis).flags
        & !(ORPCF_LOCAL
            | ORPCF_RESERVED1
            | ORPCF_RESERVED2
            | ORPCF_RESERVED3
            | ORPCF_RESERVED4)
        != 0
    {
        ERR!(
            "invalid flags %#lx\n",
            (*orpcthis).flags
                & !(ORPCF_LOCAL
                    | ORPCF_RESERVED1
                    | ORPCF_RESERVED2
                    | ORPCF_RESERVED3
                    | ORPCF_RESERVED4)
        );
        return RPC_E_INVALID_HEADER;
    }

    S_OK
}

unsafe extern "C" fn unmarshal_ORPCTHAT(
    msg: *mut RPC_MESSAGE,
    orpcthat: *mut ORPCTHAT,
    orpc_ext_array: *mut ORPC_EXTENT_ARRAY,
    first_wire_orpc_extent: *mut *mut WIRE_ORPC_EXTENT,
) -> HRESULT {
    let end: *const i8 = ((*msg).Buffer as *const i8).offset((*msg).BufferLength as isize);

    *first_wire_orpc_extent = core::ptr::null_mut();

    if ((*msg).BufferLength as usize)
        < (core::mem::size_of::<WIRE_ORPCTHAT>() as usize)
            .wrapping_add(core::mem::size_of::<DWORD>() as usize)
    {
        ERR!("invalid buffer length\n");
        return RPC_E_INVALID_HEADER;
    }

    memcpy(
        orpcthat as *mut core::ffi::c_void,
        (*msg).Buffer,
        core::mem::size_of::<WIRE_ORPCTHAT>() as usize,
    );
    (*msg).Buffer = ((*msg).Buffer as *mut i8).offset(core::mem::size_of::<WIRE_ORPCTHAT>() as isize) as *mut core::ffi::c_void;

    if ((*msg).Buffer as *const i8).offset(core::mem::size_of::<DWORD>() as isize) > end {
        return RPC_E_INVALID_HEADER;
    }

    if *((*msg).Buffer as *mut DWORD) != 0 {
        (*orpcthat).extensions = orpc_ext_array;
    } else {
        (*orpcthat).extensions = core::ptr::null_mut();
    }

    (*msg).Buffer = ((*msg).Buffer as *mut i8).offset(core::mem::size_of::<DWORD>() as isize) as *mut core::ffi::c_void;

    if !(*orpcthat).extensions.is_null() {
        let hr: HRESULT = unmarshal_ORPC_EXTENT_ARRAY(msg, end, orpc_ext_array, first_wire_orpc_extent);
        if hr < 0 {
            return hr;
        }
    }

    if (*orpcthat).flags
        & !(ORPCF_LOCAL | ORPCF_RESERVED1 | ORPCF_RESERVED2 | ORPCF_RESERVED3 | ORPCF_RESERVED4)
            as ULONG
        != 0
    {
        ERR!(
            "invalid flags %#lx\n",
            (*orpcthat).flags
                & !(ORPCF_LOCAL | ORPCF_RESERVED1 | ORPCF_RESERVED2 | ORPCF_RESERVED3 | ORPCF_RESERVED4) as ULONG,
        );
        return RPC_E_INVALID_HEADER;
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn rpc_execute_call(params: *mut dispatch_params) {
    let mut message_state: *mut message_state = core::ptr::null_mut::<message_state>();
    let msg: *mut RPC_MESSAGE = (*params).msg as *mut RPC_MESSAGE;
    let original_buffer: *mut core::ffi::c_char = (*msg).Buffer as *mut core::ffi::c_char;
    let mut orpcthis: ORPCTHIS = core::mem::zeroed();
    let mut orpc_ext_array: ORPC_EXTENT_ARRAY = core::mem::zeroed();
    let mut first_wire_orpc_extent: *mut WIRE_ORPC_EXTENT = core::ptr::null_mut::<WIRE_ORPC_EXTENT>();
    let mut old_causality_id: GUID = core::mem::zeroed();
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut::<tlsdata>();
    let mut apt: *mut apartment = core::ptr::null_mut::<apartment>();

    if com_get_tlsdata(&raw mut tlsdata) < 0 {
        return;
    }

    apt = com_get_current_apt();

    /* handle ORPCTHIS and server extensions */

    (*params).hr = unmarshal_ORPCTHIS(msg, &raw mut orpcthis, &raw mut orpc_ext_array, &raw mut first_wire_orpc_extent);
    if (*params).hr != S_OK {
        (*msg).Buffer = original_buffer as *mut core::ffi::c_void;
    } else {
        message_state = malloc(core::mem::size_of::<message_state>() as size_t) as *mut message_state;
        if message_state.is_null() {
            (*params).hr = E_OUTOFMEMORY;
            (*msg).Buffer = original_buffer as *mut core::ffi::c_void;
        } else {
            (*message_state).prefix_data_len = ((*msg).Buffer as *mut core::ffi::c_char).offset_from(original_buffer) as core::ffi::c_longlong as ULONG;
            (*message_state).binding_handle = (*msg).Handle;
            (*message_state).bypass_rpcrt = (*params).bypass_rpcrt;

            (*message_state).channel_hook_info.iid = (*params).iid;
            (*message_state).channel_hook_info.cbSize = core::mem::size_of::<SChannelHookCallInfo>() as DWORD;
            (*message_state).channel_hook_info.uCausality = orpcthis.cid;
            (*message_state).channel_hook_info.dwServerPid = GetCurrentProcessId();
            (*message_state).channel_hook_info.iMethod = (*msg).ProcNum as DWORD;
            (*message_state).channel_hook_info.pObject = (*params).iface as *mut core::ffi::c_void;

            if !orpcthis.extensions.is_null() && !first_wire_orpc_extent.is_null() && (*orpcthis.extensions).size != 0 {
                ChannelHooks_ServerNotify(&raw mut (*message_state).channel_hook_info, (*msg).DataRepresentation as DWORD, first_wire_orpc_extent, (*orpcthis.extensions).size);
            }

            (*msg).Handle = message_state as RPC_BINDING_HANDLE;
            (*msg).BufferLength = ((*msg).BufferLength as ULONG).wrapping_sub((*message_state).prefix_data_len) as core::ffi::c_uint;

            /* call message filter */

            if !(*apt).filter.is_null() {
                let mut handlecall: DWORD = 0;
                let mut interface_info: INTERFACEINFO = core::mem::zeroed();
                let mut calltype: CALLTYPE = 0 as CALLTYPE;

                interface_info.pUnk = (*params).iface;
                interface_info.iid = (*params).iid;
                interface_info.wMethod = (*msg).ProcNum as WORD;

                if IsEqualGUID!(&raw const orpcthis.cid, &raw const (*tlsdata).causality_id) {
                    calltype = CALLTYPE_NESTED;
                } else if (*tlsdata).pending_call_count_server == 0 {
                    calltype = CALLTYPE_TOPLEVEL;
                } else {
                    calltype = CALLTYPE_TOPLEVEL_CALLPENDING;
                }

                handlecall = IMessageFilter_HandleInComingCall(
                    (*apt).filter,
                    calltype as DWORD,
                    UlongToHandle!(GetCurrentProcessId()) as HTASK,
                    0 /* FIXME */,
                    &raw mut interface_info,
                );

                match ((handlecall) as i32) as u32 {
                    __c if __c == SERVERCALL_REJECTED as u32 => {
                        (*params).hr = RPC_E_CALL_REJECTED;
                        // goto exit_reset_state
                        message_state = (*msg).Handle as *mut message_state;
                        (*msg).Handle = (*message_state).binding_handle;
                        (*msg).Buffer = ((*msg).Buffer as *mut core::ffi::c_char).offset(-((*message_state).prefix_data_len as isize)) as *mut core::ffi::c_void;
                        (*msg).BufferLength = ((*msg).BufferLength as ULONG).wrapping_add((*message_state).prefix_data_len) as core::ffi::c_uint;
                        free(message_state as *mut core::ffi::c_void);
                        if !(*params).handle.is_null() { SetEvent((*params).handle); }
                        return;
                    }
                    __c if __c == SERVERCALL_RETRYLATER as u32 => {
                        ERR!("retry call later not implemented\n");
                    }
                    SERVERCALL_ISHANDLED | _ => {}
                }
            }

            /* invoke the method */

            /* save the old causality ID - note: any calls executed while processing
             * messages received during the SendReceive will appear to originate from
             * this call - this should be checked with what Windows does */
            old_causality_id = (*tlsdata).causality_id;
            (*tlsdata).causality_id = orpcthis.cid;
            (*tlsdata).pending_call_count_server += 1;
            (*params).hr = IRpcStubBuffer_Invoke((*params).stub, (*params).msg, (*params).chan);
            (*tlsdata).pending_call_count_server -= 1;
            (*tlsdata).causality_id = old_causality_id;

            /* the invoke allocated a new buffer, so free the old one */
            if (*message_state).bypass_rpcrt != 0 && original_buffer != (*msg).Buffer as *mut core::ffi::c_char {
                free(original_buffer as *mut core::ffi::c_void);
            }

            /* exit_reset_state */
            message_state = (*msg).Handle as *mut message_state;
            (*msg).Handle = (*message_state).binding_handle;
            (*msg).Buffer = ((*msg).Buffer as *mut core::ffi::c_char).offset(-((*message_state).prefix_data_len as isize)) as *mut core::ffi::c_void;
            (*msg).BufferLength = ((*msg).BufferLength as ULONG).wrapping_add((*message_state).prefix_data_len) as core::ffi::c_uint;
        }
    }

    /* exit */
    free(message_state as *mut core::ffi::c_void);
    if !(*params).handle.is_null() {
        SetEvent((*params).handle);
    }
}
unsafe extern "system" fn dispatch_rpc(msg: *mut RPC_MESSAGE) {
    let mut params: *mut dispatch_params;
    let mut stub_manager: *mut stub_manager = core::mem::zeroed();
    let mut apt: *mut apartment = core::mem::zeroed();
    let mut ipid: IPID = core::mem::zeroed();
    let mut hr: HRESULT;

    RpcBindingInqObject((*msg).Handle, &mut ipid);

    params = malloc(core::mem::size_of::<dispatch_params>()) as *mut dispatch_params;
    if params.is_null() {
        RpcRaiseException(E_OUTOFMEMORY);
        return;
    }

    hr = ipid_get_dispatch_params(
        &mut ipid,
        &mut apt,
        &mut stub_manager,
        &mut (*params).stub,
        &mut (*params).chan,
        &mut (*params).iid,
        &mut (*params).iface,
    );
    if hr != S_OK {
        ERR!("no apartment found for ipid %s\n", debugstr_guid(&mut ipid));
        free(params as *mut core::ffi::c_void);
        RpcRaiseException(hr);
        return;
    }

    (*params).msg = msg as *mut RPCOLEMESSAGE;
    (*params).status = RPC_S_OK;
    (*params).hr = S_OK;
    (*params).handle = core::ptr::null_mut();
    (*params).bypass_rpcrt = (FALSE as i32);

    /* Note: this is the important difference between STAs and MTAs - we
     * always execute RPCs to STAs in the thread that originally created the
     * apartment (i.e. the one that pumps messages to the window) */
    if (*apt).multi_threaded == 0 {
        (*params).handle = CreateEventW(
            core::ptr::null_mut(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null(),
        );

        if PostMessageW(
            apartment_getwindow(apt),
            DM_EXECUTERPC,
            0,
            params as LPARAM,
        ) != 0
        {
            WaitForSingleObject((*params).handle, INFINITE);
        } else {
            ERR!("PostMessage failed with error %lu\n", GetLastError());
            IRpcChannelBuffer_Release((*params).chan);
            IRpcStubBuffer_Release((*params).stub);
        }
        CloseHandle((*params).handle);
    } else {
        let mut joined: BOOL = (FALSE) as BOOL;
        let mut tlsdata: *mut tlsdata = core::mem::zeroed();

        com_get_tlsdata(&mut tlsdata);

        if (*tlsdata).apt.is_null() {
            enter_apartment(tlsdata, COINIT_MULTITHREADED);
            joined = (TRUE) as BOOL;
        }
        rpc_execute_call(params);
        if joined != 0 {
            leave_apartment(tlsdata);
        }
    }

    hr = (*params).hr;
    if !(*params).chan.is_null() {
        IRpcChannelBuffer_Release((*params).chan);
    }
    if !(*params).stub.is_null() {
        IRpcStubBuffer_Release((*params).stub);
    }
    free(params as *mut core::ffi::c_void);

    stub_manager_int_release(stub_manager);
    apartment_release(apt);

    /* if IRpcStubBuffer_Invoke fails, we should raise an exception to tell
     * the RPC runtime that the call failed */
    if hr != S_OK {
        RpcRaiseException(hr);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rpc_register_interface(riid: *const IID) -> HRESULT {
    let mut rif: *mut registered_if = ::core::ptr::null_mut::<registered_if>();
    let mut found: BOOL = (FALSE) as BOOL;
    let mut hr: HRESULT = S_OK;
    WINE_TRACE!("(%s)\n", debugstr_guid(riid as *const _GUID));
    EnterCriticalSection(&raw mut csRegIf);
    rif = (registered_interfaces.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(registered_if, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut registered_if;
    while &raw mut (*rif).entry != &raw mut registered_interfaces {
        if memcmp(
            &raw mut (*rif).If.InterfaceId.SyntaxGUID as *const ::core::ffi::c_void,
            riid as *const ::core::ffi::c_void,
            ::core::mem::size_of::<GUID>() as size_t,
        ) == 0
        {
            (*rif).refs = (*rif).refs.wrapping_add(1);
            found = (TRUE) as BOOL;
            break;
        } else {
            rif = ((*rif).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(registered_if, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut registered_if;
        }
    }
    if found == 0 {
        WINE_TRACE!("Creating new interface\n");
        rif = calloc(
            1 as size_t,
            ::core::mem::size_of::<registered_if>() as size_t,
        ) as *mut registered_if;
        if !rif.is_null() {
            let mut status: RPC_STATUS = 0;
            (*rif).refs = 1;
            (*rif).If.Length =
                ::core::mem::size_of::<RPC_SERVER_INTERFACE>() as ::core::ffi::c_uint;
            (*rif).If.InterfaceId.SyntaxGUID = *riid as GUID;
            (*rif).If.DispatchTable = &raw mut rpc_dispatch as PRPC_DISPATCH_TABLE;
            status = RpcServerRegisterIfEx(
                &raw mut (*rif).If as RPC_IF_HANDLE,
                ::core::ptr::null_mut::<UUID>(),
                NULL,
                (RPC_IF_OLE | RPC_IF_AUTOLISTEN) as ::core::ffi::c_uint,
                RPC_C_LISTEN_MAX_CALLS_DEFAULT as ::core::ffi::c_uint,
                None,
            );
            if status == RPC_S_OK as RPC_STATUS {
                list_add_tail(&raw mut registered_interfaces, &raw mut (*rif).entry);
            } else {
                WINE_ERR!("RpcServerRegisterIfEx failed with error %ld\n", status);
                free(rif as *mut ::core::ffi::c_void);
                hr = __ros_HRESULT_FROM_WIN32(status as ::core::ffi::c_ulong);
            }
        } else {
            hr = E_OUTOFMEMORY;
        }
    }
    LeaveCriticalSection(&raw mut csRegIf);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn rpc_unregister_interface(riid: REFIID, wait: BOOL) {
    let mut rif: *mut registered_if;
    EnterCriticalSection(&raw mut csRegIf);
    rif = (registered_interfaces.next as *mut u8).offset(
        -(core::mem::offset_of!(registered_if, entry) as isize),
    ) as *mut registered_if;
    while &raw mut (*rif).entry != &raw mut registered_interfaces {
        if IsEqualGUID!(&raw const (*rif).If.InterfaceId.SyntaxGUID, riid) != false {
            (*rif).refs = (*rif).refs.wrapping_sub(1);
            if (*rif).refs == 0 {
                RpcServerUnregisterIf(
                    &raw mut (*rif).If as RPC_IF_HANDLE,
                    core::ptr::null_mut(),
                    (wait) as u32,
                );
                list_remove(&raw mut (*rif).entry);
                free(rif as *mut core::ffi::c_void);
            }
            break;
        } else {
            rif = ((*rif).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(registered_if, entry) as isize),
            ) as *mut registered_if;
        }
    }
    LeaveCriticalSection(&raw mut csRegIf);
}
#[no_mangle]
pub unsafe extern "C" fn rpc_resolve_oxid(mut oxid: OXID, oxid_info: *mut OXID_INFO) -> HRESULT {
    WINE_TRACE!("%s\n", wine_dbgstr_longlong(oxid as ULONGLONG));
    (*oxid_info).dwTid = 0;
    (*oxid_info).dwPid = 0;
    (*oxid_info).dwAuthnHint = RPC_C_AUTHN_LEVEL_NONE;
    (*oxid_info).ipidRemUnknown.Data1 = 0xffffffff;
    (*oxid_info).ipidRemUnknown.Data2 = 0xffff;
    (*oxid_info).ipidRemUnknown.Data3 = 0xffff;
    memcpy(
        &raw mut (*oxid_info).ipidRemUnknown.Data4 as *mut ::core::ffi::c_uchar
            as *mut ::core::ffi::c_void,
        &raw mut oxid as *const ::core::ffi::c_void,
        ::core::mem::size_of::<OXID>() as size_t,
    );
    (*oxid_info).psa = ::core::ptr::null_mut::<DUALSTRINGARRAY>();
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn rpc_start_remoting(apt: *mut apartment) {
    if InterlockedExchange(
        core::ptr::addr_of_mut!((*apt).remoting_started) as *mut core::ffi::c_long,
        TRUE as core::ffi::c_long,
    ) == 0
    {
        let mut endpoint: [WCHAR; 200] = [0; 200];
        let mut status: RPC_STATUS = 0;

        get_rpc_endpoint(endpoint.as_mut_ptr() as LPWSTR, core::ptr::addr_of_mut!((*apt).oxid));

        status = RpcServerUseProtseqEpW(
            core::ptr::addr_of_mut!(rpctransportW) as RPC_WSTR,
            RPC_C_PROTSEQ_MAX_REQS_DEFAULT as core::ffi::c_uint,
            endpoint.as_mut_ptr() as RPC_WSTR,
            core::ptr::null_mut(),
        );
        if status != RPC_S_OK as RPC_STATUS {
            ERR!(
                "Couldn't register endpoint %s\n",
                debugstr_w(endpoint.as_mut_ptr())
            );
        }
    }
    start_apartment_remote_unknown(apt);
}

#[no_mangle]
pub unsafe extern "system" fn DllDebugObjectRPCHook(
    trace: BOOL,
    args: *mut core::ffi::c_void,
) -> BOOL {
    // FIXME("%d, %p: stub\n", trace, args);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CoDecodeProxy(
    client_pid: DWORD,
    proxy_addr: UINT64,
    server_info: *mut ServerInformation,
) -> HRESULT {
    // FIXME("%lx, %s, %p.\n", client_pid, wine_dbgstr_longlong(proxy_addr), server_info);
    E_NOTIMPL
}

// COM vtable tables — generated from rpc.c by vtbl_gen.py
/// rpc.c:1617 `static const IRpcChannelBufferVtbl ClientRpcChannelBufferVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ClientRpcChannelBufferVtbl: IRpcChannelBufferVtbl = IRpcChannelBufferVtbl {
    QueryInterface: Some(RpcChannelBuffer_QueryInterface),
    AddRef: Some(RpcChannelBuffer_AddRef),
    Release: Some(ClientRpcChannelBuffer_Release),
    GetBuffer: Some(ClientRpcChannelBuffer_GetBuffer),
    SendReceive: Some(ClientRpcChannelBuffer_SendReceive),
    FreeBuffer: Some(ClientRpcChannelBuffer_FreeBuffer),
    GetDestCtx: Some(ClientRpcChannelBuffer_GetDestCtx),
    IsConnected: Some(RpcChannelBuffer_IsConnected),
};

/// rpc.c:1629 `static const IRpcChannelBufferVtbl ServerRpcChannelBufferVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServerRpcChannelBufferVtbl: IRpcChannelBufferVtbl = IRpcChannelBufferVtbl {
    QueryInterface: Some(RpcChannelBuffer_QueryInterface),
    AddRef: Some(RpcChannelBuffer_AddRef),
    Release: Some(ServerRpcChannelBuffer_Release),
    GetBuffer: Some(ServerRpcChannelBuffer_GetBuffer),
    SendReceive: Some(ServerRpcChannelBuffer_SendReceive),
    FreeBuffer: Some(ServerRpcChannelBuffer_FreeBuffer),
    GetDestCtx: Some(ServerRpcChannelBuffer_GetDestCtx),
    IsConnected: Some(RpcChannelBuffer_IsConnected),
};
