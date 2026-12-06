use crate::rpcrt4::rpc_binding::RPCRT4_strdupAtoW;
use crate::prelude::*;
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

static mut uuid_nil: UUID = _GUID {
    Data1: 0,
    Data2: 0,
    Data3: 0,
    Data4: [0; 8],
};

static mut critsect_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut uuid_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut critsect_debug.ProcessLocksList,
            Blink: &raw mut critsect_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut uuid_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const critsect_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut threaddata_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut threaddata_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut threaddata_cs_debug.ProcessLocksList,
            Blink: &raw mut threaddata_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut threaddata_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const threaddata_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut threaddata_list: list = unsafe {
    list {
        next: &raw const threaddata_list as *mut list,
        prev: &raw const threaddata_list as *mut list,
    }
};

static mut hex2bin: [BYTE; 103] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    1 as ::core::ffi::c_int as BYTE,
    2 as ::core::ffi::c_int as BYTE,
    3 as ::core::ffi::c_int as BYTE,
    4 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    6 as ::core::ffi::c_int as BYTE,
    7 as ::core::ffi::c_int as BYTE,
    8 as ::core::ffi::c_int as BYTE,
    9 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    11 as ::core::ffi::c_int as BYTE,
    12 as ::core::ffi::c_int as BYTE,
    13 as ::core::ffi::c_int as BYTE,
    14 as ::core::ffi::c_int as BYTE,
    15 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    11 as ::core::ffi::c_int as BYTE,
    12 as ::core::ffi::c_int as BYTE,
    13 as ::core::ffi::c_int as BYTE,
    14 as ::core::ffi::c_int as BYTE,
    15 as ::core::ffi::c_int as BYTE,
];

// #define WIN32_NO_STATUS -- no Rust equivalent, omitted
// WINE_DEFAULT_DEBUG_CHANNEL(rpc) -- debug channel handled by the crate's DPRINT*/ERR!/WARN! macros

// critsect_debug, uuid_cs, threaddata_cs_debug, threaddata_cs, threaddata_list,
// hex2bin: defined by c2rust's file-scope data -- not emitted here

#[repr(C)]
pub struct context_handle_list {
    pub next: *mut context_handle_list,
    pub context_handle: NDR_SCONTEXT,
}

#[repr(C)]
pub struct threaddata {
    pub entry: list,
    pub cs: CRITICAL_SECTION,
    pub thread_id: DWORD,
    pub connection: *mut RpcConnection,
    pub server_binding: *mut RpcBinding,
    pub context_handle_list: *mut context_handle_list,
}

#[repr(C)]
pub struct interface_header {
    pub length: u32,
    pub id: RPC_SYNTAX_IDENTIFIER,
}

pub const TICKS_PER_CLOCK_TICK: u32 = 1000;

pub const SECSPERDAY: u32 = 86400;

pub const TICKSPERSEC: u32 = 10000000;

pub const SECS_15_OCT_1582_TO_1601: u32 = (17 + 30 + 31 + 365 * 18 + 5) * SECSPERDAY;

pub const TICKS_15_OCT_1582_TO_1601: u64 =
    (SECS_15_OCT_1582_TO_1601 as u64) * (TICKSPERSEC as u64);

pub const ADDRESS_BYTES_NEEDED: usize = 6;

pub const MAX_RPC_ERROR_TEXT: usize = 256;

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    let mut tdata: *mut threaddata = core::ptr::null_mut();

    match fdwReason {
        DLL_PROCESS_ATTACH => {}

        DLL_THREAD_DETACH => {
            tdata = (*NtCurrentTeb()).ReservedForNtRpc as *mut threaddata;
            if !tdata.is_null() {
                EnterCriticalSection(core::ptr::addr_of_mut!(threaddata_cs));
                list_remove(core::ptr::addr_of_mut!((*tdata).entry));
                LeaveCriticalSection(core::ptr::addr_of_mut!(threaddata_cs));

                (*(*tdata).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0;
                DeleteCriticalSection(core::ptr::addr_of_mut!((*tdata).cs));
                if !(*tdata).connection.is_null() {
                    ERR!("tdata->connection should be NULL but is still set to %p\n", (*tdata).connection);
                }
                if !(*tdata).server_binding.is_null() {
                    ERR!("tdata->server_binding should be NULL but is still set to %p\n", (*tdata).server_binding);
                }
                free(tdata as *mut core::ffi::c_void);
            }
        }

        DLL_PROCESS_DETACH => {
            if !lpvReserved.is_null() {
                /* do nothing if process is shutting down */
            } else {
                RPCRT4_destroy_all_protseqs();
                RPCRT4_ServerFreeAllRegisteredAuthInfo();
                DeleteCriticalSection(core::ptr::addr_of_mut!(uuid_cs));
                DeleteCriticalSection(core::ptr::addr_of_mut!(threaddata_cs));
            }
        }

        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RpcStringFreeA(String: *mut RPC_CSTR) -> RPC_STATUS {
    free(*String as *mut core::ffi::c_void);
    if !String.is_null() {
        *String = core::ptr::null_mut();
    }

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcStringFreeW(mut String: *mut RPC_WSTR) -> RPC_STATUS {
    free(*String as *mut core::ffi::c_void);
    if !String.is_null() {
        *String = core::ptr::null_mut();
    }

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcIfInqId(if_handle: RPC_IF_HANDLE, if_id: *mut RPC_IF_ID) -> RPC_STATUS {
    let header: *mut interface_header = if_handle as *mut interface_header;

    (*if_id).Uuid = (*header).id.SyntaxGUID;
    (*if_id).VersMajor = (*header).id.SyntaxVersion.MajorVersion;
    (*if_id).VersMinor = (*header).id.SyntaxVersion.MinorVersion;

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcRaiseException(exception: RPC_STATUS) -> ! {
    RaiseException(
        exception as DWORD,
        0,
        0,
        core::ptr::null_mut(),
    );
    ERR!(
        "handler continued execution (exception %lu = 0x%lx)\n",
        exception as ULONG,
        exception as ULONG
    );
    ExitProcess(1);
}

#[no_mangle]
pub unsafe extern "system" fn UuidCompare(
    mut Uuid1: *mut UUID,
    mut Uuid2: *mut UUID,
    mut Status: *mut RPC_STATUS,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int;

    *Status = RPC_S_OK;

    if Uuid1.is_null() {
        Uuid1 = &raw mut uuid_nil;
    }
    if Uuid2.is_null() {
        Uuid2 = &raw mut uuid_nil;
    }

    if Uuid1 == Uuid2 {
        return 0;
    }

    if (*Uuid1).Data1 != (*Uuid2).Data1 {
        return if (*Uuid1).Data1 < (*Uuid2).Data1 {
            -1
        } else {
            1
        };
    }

    if (*Uuid1).Data2 != (*Uuid2).Data2 {
        return if (*Uuid1).Data2 < (*Uuid2).Data2 {
            -1
        } else {
            1
        };
    }

    if (*Uuid1).Data3 != (*Uuid2).Data3 {
        return if (*Uuid1).Data3 < (*Uuid2).Data3 {
            -1
        } else {
            1
        };
    }

    i = 0;
    while i < 8 {
        if ((*Uuid1).Data4[i as usize] as ::core::ffi::c_int)
            < (*Uuid2).Data4[i as usize] as ::core::ffi::c_int
        {
            return -1;
        }
        if (*Uuid1).Data4[i as usize] as ::core::ffi::c_int
            > (*Uuid2).Data4[i as usize] as ::core::ffi::c_int
        {
            return 1;
        }
        i += 1;
    }

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn UuidEqual(
    Uuid1: *mut UUID,
    Uuid2: *mut UUID,
    Status: *mut RPC_STATUS,
) -> i32 {
    return (UuidCompare(Uuid1, Uuid2, Status) == 0) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn UuidIsNil(Uuid: *mut UUID, Status: *mut RPC_STATUS) -> i32 {
    if Uuid.is_null() {
        return (TRUE as i32);
    }
    return (UuidCompare(Uuid, core::ptr::addr_of_mut!(uuid_nil), Status) == 0) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn UuidCreateNil(Uuid: *mut UUID) -> RPC_STATUS {
    *Uuid = uuid_nil;
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn UuidCreate(Uuid: *mut UUID) -> RPC_STATUS {
    RtlGenRandom(Uuid as PVOID, ::core::mem::size_of::<UUID>() as ULONG);
    /* Clear the version bits and set the version (4) */
    (*Uuid).Data3 &= 0x0fff;
    (*Uuid).Data3 |= (4 << 12);
    /* Set the topmost bits of Data4 (clock_seq_hi_and_reserved) as
     * specified in RFC 4122, section 4.4.
     */
    (*Uuid).Data4[0 as usize] &= 0x3f;
    (*Uuid).Data4[0 as usize] |= 0x80;

    WINE_TRACE!("%s\n", debugstr_guid(Uuid));

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn RPC_UuidGetSystemTime(time: *mut ULONGLONG) {
    let mut ft: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    GetSystemTimeAsFileTime(core::ptr::addr_of_mut!(ft));

    *time = ((ft.dwHighDateTime as ULONGLONG) << 32) | ft.dwLowDateTime as ULONGLONG;
    *time = (*time).wrapping_add(TICKS_15_OCT_1582_TO_1601);
}

unsafe extern "C" fn RPC_UuidGetNodeAddress(address: *mut BYTE) -> RPC_STATUS {
    let mut i: ::core::ffi::c_int;
    let mut status: DWORD = RPC_S_OK as DWORD;

    let mut buflen: ULONG = core::mem::size_of::<IP_ADAPTER_INFO>() as ULONG;
    let mut adapter: PIP_ADAPTER_INFO = malloc(buflen as usize) as PIP_ADAPTER_INFO;

    if GetAdaptersInfo(adapter, core::ptr::addr_of_mut!(buflen)) == ERROR_BUFFER_OVERFLOW as DWORD {
        free(adapter as *mut ::core::ffi::c_void);
        adapter = malloc(buflen as usize) as PIP_ADAPTER_INFO;
    }

    if GetAdaptersInfo(adapter, core::ptr::addr_of_mut!(buflen)) == NO_ERROR as DWORD {
        i = 0 as ::core::ffi::c_int;
        while i < ADDRESS_BYTES_NEEDED as ::core::ffi::c_int {
            *address.offset(i as isize) = (*adapter).Address[i as usize];
            i += 1;
        }
    }
    /* We can't get a hardware address, just use random numbers.
       Set the multicast bit to prevent conflicts with real cards. */
    else {
        RtlGenRandom(address as PVOID, ADDRESS_BYTES_NEEDED as ULONG);
        *address.offset(0 as isize) |= 0x01 as BYTE;
        status = RPC_S_UUID_LOCAL_ONLY as DWORD;
    }

    free(adapter as *mut ::core::ffi::c_void);
    return status as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn UuidCreateSequential(Uuid: *mut UUID) -> RPC_STATUS {
    static mut initialised: BOOL = 0;
    static mut count: i32 = 0;

    let mut time: ULONGLONG = 0;
    static mut timelast: ULONGLONG = 0;
    static mut sequence: WORD = 0;

    static mut status: DWORD = 0;
    static mut address: [BYTE; (MAX_ADAPTER_ADDRESS_LENGTH as _)] = [0; (MAX_ADAPTER_ADDRESS_LENGTH as _)];

    EnterCriticalSection(core::ptr::addr_of_mut!(uuid_cs));

    if initialised == 0 {
        RPC_UuidGetSystemTime(core::ptr::addr_of_mut!(timelast));
        count = (TICKS_PER_CLOCK_TICK as i32);

        sequence = (((rand() & 0xff) << 8)
            + (rand() & 0xff)) as WORD;
        sequence &= 0x1fff as WORD;

        status = RPC_UuidGetNodeAddress(core::ptr::addr_of_mut!(address) as *mut BYTE) as DWORD;
        initialised = TRUE as BOOL;
    }

    /* Generate time element of the UUID. Account for going faster
       than our clock as well as the clock going backwards. */
    while 1 != 0 {
        RPC_UuidGetSystemTime(core::ptr::addr_of_mut!(time));
        if time > timelast {
            count = 0;
            break;
        }
        if time < timelast {
            sequence = ((sequence as i32 + 1) & 0x1fff) as WORD;
            count = 0;
            break;
        }
        if count < (TICKS_PER_CLOCK_TICK as i32) {
            count += 1;
            break;
        }
    }

    timelast = time;
    time = time.wrapping_add(count as ULONGLONG);

    /* Pack the information into the UUID structure. */

    (*Uuid).Data1 = (time & 0xffffffff) as u32;
    (*Uuid).Data2 = ((time >> 32) & 0xffff) as u16;
    (*Uuid).Data3 = ((time >> 48) & 0x0fff) as u16;

    /* This is a version 1 UUID */
    (*Uuid).Data3 |= (1 << 12) as u16;

    (*Uuid).Data4[0 as usize] = (sequence & 0xff) as u8;
    (*Uuid).Data4[1 as usize] =
        ((sequence & 0x3f00) >> 8) as u8;
    (*Uuid).Data4[1 as usize] |= 0x80 as u8;
    memcpy(
        core::ptr::addr_of_mut!((*Uuid).Data4[2 as usize])
            as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(address) as *const core::ffi::c_void,
        ADDRESS_BYTES_NEEDED as usize,
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!(uuid_cs));

    WINE_TRACE!("%s\n", debugstr_guid(Uuid));

    return status as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn I_UuidCreate(Uuid: *mut UUID) -> RPC_STATUS {
    UuidCreateSequential(Uuid)
}

#[no_mangle]
pub unsafe extern "system" fn UuidHash(
    mut uuid: *mut UUID,
    mut Status: *mut RPC_STATUS,
) -> u16 {
    let mut data: *mut BYTE = uuid as *mut BYTE;
    let mut c0: i16 = 0;
    let mut c1: i16 = 0;
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut i: u32 = 0;

    if uuid.is_null() {
        uuid = core::ptr::addr_of_mut!(uuid_nil);
        data = uuid as *mut BYTE;
    }

    WINE_TRACE!("(%s)\n", debugstr_guid(uuid));

    i = 0;
    while (i as usize) < core::mem::size_of::<UUID>() {
        c0 = (c0 as i32 + *data.add(i as usize) as i32) as i16;
        c1 = (c1 as i32 + c0 as i32) as i16;
        i = i.wrapping_add(1);
    }

    x = ((-(c1 as i32)) % 255 as i32) as i16;
    if (x as i32) < (0 as i32) {
        x = (x as i32 + 255 as i32) as i16;
    }

    y = ((c1 as i32 - c0 as i32) % 255 as i32) as i16;
    if (y as i32) < (0 as i32) {
        y = (y as i32 + 255 as i32) as i16;
    }

    *Status = RPC_S_OK as RPC_STATUS;
    return ((y as i32) * (256 as i32) + x as i32) as u16;
}

#[no_mangle]
pub unsafe extern "system" fn UuidToStringA(mut Uuid: *mut UUID, StringUuid: *mut RPC_CSTR) -> RPC_STATUS {
    const REACTOS: bool = true;
    *StringUuid = malloc(37) as RPC_CSTR;

    if (*StringUuid).is_null() {
        return RPC_S_OUT_OF_MEMORY as RPC_STATUS;
    }

    if Uuid.is_null() {
        Uuid = core::ptr::addr_of_mut!(uuid_nil);
    }

    {
        sprintf(
            *StringUuid as *mut i8,
            b"%08x-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x\0".as_ptr() as *const i8,
            (*Uuid).Data1,
            (*Uuid).Data2 as i32,
            (*Uuid).Data3 as i32,
            (*Uuid).Data4[0 as usize] as i32,
            (*Uuid).Data4[1 as usize] as i32,
            (*Uuid).Data4[2 as usize] as i32,
            (*Uuid).Data4[3 as usize] as i32,
            (*Uuid).Data4[4 as usize] as i32,
            (*Uuid).Data4[5 as usize] as i32,
            (*Uuid).Data4[6 as usize] as i32,
            (*Uuid).Data4[7 as usize] as i32,
        );
    }

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn UuidToStringW(mut Uuid: *mut UUID, mut StringUuid: *mut RPC_WSTR) -> RPC_STATUS {
    let mut buf: [::core::ffi::c_char; 37 as usize] = [0; 37 as usize];
    if Uuid.is_null() {
        Uuid = core::ptr::addr_of_mut!(uuid_nil);
    }
    {
        sprintf(
            core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char,
            b"%08x-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x\0".as_ptr() as *const ::core::ffi::c_char,
            (*Uuid).Data1,
            (*Uuid).Data2 as ::core::ffi::c_int,
            (*Uuid).Data3 as ::core::ffi::c_int,
            (*Uuid).Data4[0 as usize] as ::core::ffi::c_int,
            (*Uuid).Data4[1 as usize] as ::core::ffi::c_int,
            (*Uuid).Data4[2 as usize] as ::core::ffi::c_int,
            (*Uuid).Data4[3 as usize] as ::core::ffi::c_int,
            (*Uuid).Data4[4 as usize] as ::core::ffi::c_int,
            (*Uuid).Data4[5 as usize] as ::core::ffi::c_int,
            (*Uuid).Data4[6 as usize] as ::core::ffi::c_int,
            (*Uuid).Data4[7 as usize] as ::core::ffi::c_int,
        );
    }
    *StringUuid = RPCRT4_strdupAtoW(
        core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char as LPCSTR,
    ) as RPC_WSTR;
    if (*StringUuid).is_null() {
        return RPC_S_OUT_OF_MEMORY as RPC_STATUS;
    }
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn UuidFromStringA(s: RPC_CSTR, uuid: *mut UUID) -> RPC_STATUS {
    let mut i: ::core::ffi::c_int = 0;

    if s.is_null() {
        return UuidCreateNil(uuid);
    }

    if strlen(s as *mut ::core::ffi::c_char) != 36 as usize {
        return RPC_S_INVALID_STRING_UUID as RPC_STATUS;
    }

    if (*s.offset(8 as isize) as ::core::ffi::c_int != '-' as i32)
        || (*s.offset(13 as isize) as ::core::ffi::c_int != '-' as i32)
        || (*s.offset(18 as isize) as ::core::ffi::c_int != '-' as i32)
        || (*s.offset(23 as isize) as ::core::ffi::c_int != '-' as i32)
    {
        return RPC_S_INVALID_STRING_UUID as RPC_STATUS;
    }

    i = 0 as ::core::ffi::c_int;
    while i < 36 as ::core::ffi::c_int {
        if (i == 8 as ::core::ffi::c_int)
            || (i == 13 as ::core::ffi::c_int)
            || (i == 18 as ::core::ffi::c_int)
            || (i == 23 as ::core::ffi::c_int)
        {
            i += 1;
            continue;
        }
        if (*s.offset(i as isize) as ::core::ffi::c_int > 'f' as i32)
            || (hex2bin[*s.offset(i as isize) as usize] == 0
                && *s.offset(i as isize) as ::core::ffi::c_int != '0' as i32)
        {
            return RPC_S_INVALID_STRING_UUID as RPC_STATUS;
        }
        i += 1;
    }

    /* in form XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX */

    (*uuid).Data1 = ((hex2bin[*s.offset(0 as isize) as usize] as ::core::ffi::c_int)
        << 28
        | (hex2bin[*s.offset(1 as isize) as usize] as ::core::ffi::c_int)
            << 24
        | (hex2bin[*s.offset(2 as isize) as usize] as ::core::ffi::c_int)
            << 20
        | (hex2bin[*s.offset(3 as isize) as usize] as ::core::ffi::c_int)
            << 16
        | (hex2bin[*s.offset(4 as isize) as usize] as ::core::ffi::c_int)
            << 12
        | (hex2bin[*s.offset(5 as isize) as usize] as ::core::ffi::c_int)
            << 8
        | (hex2bin[*s.offset(6 as isize) as usize] as ::core::ffi::c_int)
            << 4
        | hex2bin[*s.offset(7 as isize) as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;

    (*uuid).Data2 = ((hex2bin[*s.offset(9 as isize) as usize] as ::core::ffi::c_int)
        << 12
        | (hex2bin[*s.offset(10 as isize) as usize] as ::core::ffi::c_int)
            << 8
        | (hex2bin[*s.offset(11 as isize) as usize] as ::core::ffi::c_int)
            << 4
        | hex2bin[*s.offset(12 as isize) as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_ushort;

    (*uuid).Data3 = ((hex2bin[*s.offset(14 as isize) as usize] as ::core::ffi::c_int)
        << 12
        | (hex2bin[*s.offset(15 as isize) as usize] as ::core::ffi::c_int)
            << 8
        | (hex2bin[*s.offset(16 as isize) as usize] as ::core::ffi::c_int)
            << 4
        | hex2bin[*s.offset(17 as isize) as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_ushort;

    /* these are just sequential bytes */
    (*uuid).Data4[0 as usize] =
        ((hex2bin[*s.offset(19 as isize) as usize] as ::core::ffi::c_int)
            << 4
            | hex2bin[*s.offset(20 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[1 as usize] =
        ((hex2bin[*s.offset(21 as isize) as usize] as ::core::ffi::c_int)
            << 4
            | hex2bin[*s.offset(22 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[2 as usize] =
        ((hex2bin[*s.offset(24 as isize) as usize] as ::core::ffi::c_int)
            << 4
            | hex2bin[*s.offset(25 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[3 as usize] =
        ((hex2bin[*s.offset(26 as isize) as usize] as ::core::ffi::c_int)
            << 4
            | hex2bin[*s.offset(27 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[4 as usize] =
        ((hex2bin[*s.offset(28 as isize) as usize] as ::core::ffi::c_int)
            << 4
            | hex2bin[*s.offset(29 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[5 as usize] =
        ((hex2bin[*s.offset(30 as isize) as usize] as ::core::ffi::c_int)
            << 4
            | hex2bin[*s.offset(31 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[6 as usize] =
        ((hex2bin[*s.offset(32 as isize) as usize] as ::core::ffi::c_int)
            << 4
            | hex2bin[*s.offset(33 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[7 as usize] =
        ((hex2bin[*s.offset(34 as isize) as usize] as ::core::ffi::c_int)
            << 4
            | hex2bin[*s.offset(35 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn UuidFromStringW(mut s: RPC_WSTR, mut uuid: *mut UUID) -> RPC_STATUS {
    let mut i: ::core::ffi::c_int = 0;
    if s.is_null() {
        return UuidCreateNil(uuid);
    }
    if lstrlenW(s as LPCWSTR) != 36 as ::core::ffi::c_int {
        return RPC_S_INVALID_STRING_UUID as RPC_STATUS;
    }
    if *s.offset(8 as isize) as ::core::ffi::c_int != '-' as i32
        || *s.offset(13 as isize) as ::core::ffi::c_int != '-' as i32
        || *s.offset(18 as isize) as ::core::ffi::c_int != '-' as i32
        || *s.offset(23 as isize) as ::core::ffi::c_int != '-' as i32
    {
        return RPC_S_INVALID_STRING_UUID as RPC_STATUS;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 36 as ::core::ffi::c_int {
        if !(i == 8 as ::core::ffi::c_int
            || i == 13 as ::core::ffi::c_int
            || i == 18 as ::core::ffi::c_int
            || i == 23 as ::core::ffi::c_int)
        {
            if *s.offset(i as isize) as ::core::ffi::c_int > 'f' as i32
                || hex2bin[*s.offset(i as isize) as usize] == 0
                    && *s.offset(i as isize) as ::core::ffi::c_int != '0' as i32
            {
                return RPC_S_INVALID_STRING_UUID as RPC_STATUS;
            }
        }
        i += 1;
    }

    /* in form XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX */

    (*uuid).Data1 = ((hex2bin[*s.offset(0 as isize) as usize] as ::core::ffi::c_int)
        << 28 as ::core::ffi::c_int
        | (hex2bin[*s.offset(1 as isize) as usize] as ::core::ffi::c_int)
            << 24 as ::core::ffi::c_int
        | (hex2bin[*s.offset(2 as isize) as usize] as ::core::ffi::c_int)
            << 20 as ::core::ffi::c_int
        | (hex2bin[*s.offset(3 as isize) as usize] as ::core::ffi::c_int)
            << 16 as ::core::ffi::c_int
        | (hex2bin[*s.offset(4 as isize) as usize] as ::core::ffi::c_int)
            << 12 as ::core::ffi::c_int
        | (hex2bin[*s.offset(5 as isize) as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | (hex2bin[*s.offset(6 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
        | hex2bin[*s.offset(7 as isize) as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    (*uuid).Data2 = ((hex2bin[*s.offset(9 as isize) as usize] as ::core::ffi::c_int)
        << 12 as ::core::ffi::c_int
        | (hex2bin[*s.offset(10 as isize) as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | (hex2bin[*s.offset(11 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
        | hex2bin[*s.offset(12 as isize) as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_ushort;
    (*uuid).Data3 = ((hex2bin[*s.offset(14 as isize) as usize] as ::core::ffi::c_int)
        << 12 as ::core::ffi::c_int
        | (hex2bin[*s.offset(15 as isize) as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int
        | (hex2bin[*s.offset(16 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
        | hex2bin[*s.offset(17 as isize) as usize] as ::core::ffi::c_int)
        as ::core::ffi::c_ushort;

    /* these are just sequential bytes */
    (*uuid).Data4[0 as usize] =
        ((hex2bin[*s.offset(19 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
            | hex2bin[*s.offset(20 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[1 as usize] =
        ((hex2bin[*s.offset(21 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
            | hex2bin[*s.offset(22 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[2 as usize] =
        ((hex2bin[*s.offset(24 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
            | hex2bin[*s.offset(25 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[3 as usize] =
        ((hex2bin[*s.offset(26 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
            | hex2bin[*s.offset(27 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[4 as usize] =
        ((hex2bin[*s.offset(28 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
            | hex2bin[*s.offset(29 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[5 as usize] =
        ((hex2bin[*s.offset(30 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
            | hex2bin[*s.offset(31 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[6 as usize] =
        ((hex2bin[*s.offset(32 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
            | hex2bin[*s.offset(33 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    (*uuid).Data4[7 as usize] =
        ((hex2bin[*s.offset(34 as isize) as usize] as ::core::ffi::c_int)
            << 4 as ::core::ffi::c_int
            | hex2bin[*s.offset(35 as isize) as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn DceErrorInqTextW(e: RPC_STATUS, buffer: RPC_WSTR) -> RPC_STATUS {
    let mut count: DWORD;
    count = FormatMessageW(
        (FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS) as DWORD,
        core::ptr::null(),
        e as DWORD,
        0 as DWORD,
        buffer as LPWSTR,
        MAX_RPC_ERROR_TEXT as DWORD,
        core::ptr::null_mut(),
    );
    if count == 0 {
        count = FormatMessageW(
            (FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS) as DWORD,
            core::ptr::null(),
            RPC_S_NOT_RPC_ERROR as DWORD,
            0 as DWORD,
            buffer as LPWSTR,
            MAX_RPC_ERROR_TEXT as DWORD,
            core::ptr::null_mut(),
        );
        if count == 0 {
            ERR!("Failed to translate error\n");
            return RPC_S_INVALID_ARG as RPC_STATUS;
        }
    }
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn DceErrorInqTextA(e: RPC_STATUS, buffer: RPC_CSTR) -> RPC_STATUS {
    let mut status: RPC_STATUS;
    let mut bufferW: [WCHAR; MAX_RPC_ERROR_TEXT] = [0; MAX_RPC_ERROR_TEXT];
    status = DceErrorInqTextW(e, core::ptr::addr_of_mut!(bufferW) as RPC_WSTR);
    if status == RPC_S_OK {
        if WideCharToMultiByte(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!(bufferW) as *mut WCHAR as LPCWSTR,
            -1,
            buffer as LPSTR,
            (MAX_RPC_ERROR_TEXT as i32),
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) == 0
        {
            ERR!("Failed to translate error\n");
            status = (RPC_S_INVALID_ARG) as RPC_STATUS;
        }
    }
    return status;
}
#[no_mangle]
pub unsafe extern "system" fn I_RpcAllocate(Size: u32) -> *mut core::ffi::c_void {
    malloc((Size) as _)
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcFree(Object: *mut core::ffi::c_void) {
    free(Object);
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcMapWin32Status(status: RPC_STATUS) -> LONG {
    WINE_TRACE!("(%ld)\n", status);
    match (status) as u32 {
        ERROR_ACCESS_DENIED => return STATUS_ACCESS_DENIED,
        ERROR_INVALID_HANDLE => return RPC_NT_SS_CONTEXT_MISMATCH,
        ERROR_OUTOFMEMORY => return STATUS_NO_MEMORY,
        ERROR_INVALID_PARAMETER => return STATUS_INVALID_PARAMETER,
        ERROR_INSUFFICIENT_BUFFER => return STATUS_BUFFER_TOO_SMALL,
        ERROR_MAX_THRDS_REACHED => return STATUS_NO_MEMORY,
        ERROR_NOACCESS => return STATUS_ACCESS_VIOLATION,
        ERROR_NOT_ENOUGH_SERVER_MEMORY => return STATUS_INSUFF_SERVER_RESOURCES,
        ERROR_WRONG_PASSWORD => return STATUS_WRONG_PASSWORD,
        ERROR_INVALID_LOGON_HOURS => return STATUS_INVALID_LOGON_HOURS,
        ERROR_PASSWORD_EXPIRED => return STATUS_PASSWORD_EXPIRED,
        ERROR_ACCOUNT_DISABLED => return STATUS_ACCOUNT_DISABLED,
        ERROR_INVALID_SECURITY_DESCR => return STATUS_INVALID_SECURITY_DESCR,
        RPC_S_INVALID_STRING_BINDING => return RPC_NT_INVALID_STRING_BINDING,
        RPC_S_WRONG_KIND_OF_BINDING => return RPC_NT_WRONG_KIND_OF_BINDING,
        RPC_S_INVALID_BINDING => return RPC_NT_INVALID_BINDING,
        RPC_S_PROTSEQ_NOT_SUPPORTED => return RPC_NT_PROTSEQ_NOT_SUPPORTED,
        RPC_S_INVALID_RPC_PROTSEQ => return RPC_NT_INVALID_RPC_PROTSEQ,
        RPC_S_INVALID_STRING_UUID => return RPC_NT_INVALID_STRING_UUID,
        RPC_S_INVALID_ENDPOINT_FORMAT => return RPC_NT_INVALID_ENDPOINT_FORMAT,
        RPC_S_INVALID_NET_ADDR => return RPC_NT_INVALID_NET_ADDR,
        RPC_S_NO_ENDPOINT_FOUND => return RPC_NT_NO_ENDPOINT_FOUND,
        RPC_S_INVALID_TIMEOUT => return RPC_NT_INVALID_TIMEOUT,
        RPC_S_OBJECT_NOT_FOUND => return RPC_NT_OBJECT_NOT_FOUND,
        RPC_S_ALREADY_REGISTERED => return RPC_NT_ALREADY_REGISTERED,
        RPC_S_TYPE_ALREADY_REGISTERED => return RPC_NT_TYPE_ALREADY_REGISTERED,
        RPC_S_ALREADY_LISTENING => return RPC_NT_ALREADY_LISTENING,
        RPC_S_NO_PROTSEQS_REGISTERED => return RPC_NT_NO_PROTSEQS_REGISTERED,
        RPC_S_NOT_LISTENING => return RPC_NT_NOT_LISTENING,
        RPC_S_UNKNOWN_MGR_TYPE => return RPC_NT_UNKNOWN_MGR_TYPE,
        RPC_S_UNKNOWN_IF => return RPC_NT_UNKNOWN_IF,
        RPC_S_NO_BINDINGS => return RPC_NT_NO_BINDINGS,
        RPC_S_NO_PROTSEQS => return RPC_NT_NO_PROTSEQS,
        RPC_S_CANT_CREATE_ENDPOINT => return RPC_NT_CANT_CREATE_ENDPOINT,
        RPC_S_OUT_OF_RESOURCES => return RPC_NT_OUT_OF_RESOURCES,
        RPC_S_SERVER_UNAVAILABLE => return RPC_NT_SERVER_UNAVAILABLE,
        RPC_S_SERVER_TOO_BUSY => return RPC_NT_SERVER_TOO_BUSY,
        RPC_S_INVALID_NETWORK_OPTIONS => return RPC_NT_INVALID_NETWORK_OPTIONS,
        RPC_S_NO_CALL_ACTIVE => return RPC_NT_NO_CALL_ACTIVE,
        RPC_S_CALL_FAILED => return RPC_NT_CALL_FAILED,
        RPC_S_CALL_FAILED_DNE => return RPC_NT_CALL_FAILED_DNE,
        RPC_S_PROTOCOL_ERROR => return RPC_NT_PROTOCOL_ERROR,
        RPC_S_UNSUPPORTED_TRANS_SYN => return RPC_NT_UNSUPPORTED_TRANS_SYN,
        RPC_S_UNSUPPORTED_TYPE => return RPC_NT_UNSUPPORTED_TYPE,
        RPC_S_INVALID_TAG => return RPC_NT_INVALID_TAG,
        RPC_S_INVALID_BOUND => return RPC_NT_INVALID_BOUND,
        RPC_S_NO_ENTRY_NAME => return RPC_NT_NO_ENTRY_NAME,
        RPC_S_INVALID_NAME_SYNTAX => return RPC_NT_INVALID_NAME_SYNTAX,
        RPC_S_UNSUPPORTED_NAME_SYNTAX => return RPC_NT_UNSUPPORTED_NAME_SYNTAX,
        RPC_S_UUID_NO_ADDRESS => return RPC_NT_UUID_NO_ADDRESS,
        RPC_S_DUPLICATE_ENDPOINT => return RPC_NT_DUPLICATE_ENDPOINT,
        RPC_S_UNKNOWN_AUTHN_TYPE => return RPC_NT_UNKNOWN_AUTHN_TYPE,
        RPC_S_MAX_CALLS_TOO_SMALL => return RPC_NT_MAX_CALLS_TOO_SMALL,
        RPC_S_STRING_TOO_LONG => return RPC_NT_STRING_TOO_LONG,
        RPC_S_PROTSEQ_NOT_FOUND => return RPC_NT_PROTSEQ_NOT_FOUND,
        RPC_S_PROCNUM_OUT_OF_RANGE => return RPC_NT_PROCNUM_OUT_OF_RANGE,
        RPC_S_BINDING_HAS_NO_AUTH => return RPC_NT_BINDING_HAS_NO_AUTH,
        RPC_S_UNKNOWN_AUTHN_SERVICE => return RPC_NT_UNKNOWN_AUTHN_SERVICE,
        RPC_S_UNKNOWN_AUTHN_LEVEL => return RPC_NT_UNKNOWN_AUTHN_LEVEL,
        RPC_S_INVALID_AUTH_IDENTITY => return RPC_NT_INVALID_AUTH_IDENTITY,
        RPC_S_UNKNOWN_AUTHZ_SERVICE => return RPC_NT_UNKNOWN_AUTHZ_SERVICE,
        EPT_S_INVALID_ENTRY => return EPT_NT_INVALID_ENTRY,
        EPT_S_CANT_PERFORM_OP => return EPT_NT_CANT_PERFORM_OP,
        EPT_S_NOT_REGISTERED => return EPT_NT_NOT_REGISTERED,
        EPT_S_CANT_CREATE => return EPT_NT_CANT_CREATE,
        RPC_S_NOTHING_TO_EXPORT => return RPC_NT_NOTHING_TO_EXPORT,
        RPC_S_INCOMPLETE_NAME => return RPC_NT_INCOMPLETE_NAME,
        RPC_S_INVALID_VERS_OPTION => return RPC_NT_INVALID_VERS_OPTION,
        RPC_S_NO_MORE_MEMBERS => return RPC_NT_NO_MORE_MEMBERS,
        RPC_S_NOT_ALL_OBJS_UNEXPORTED => return RPC_NT_NOT_ALL_OBJS_UNEXPORTED,
        RPC_S_INTERFACE_NOT_FOUND => return RPC_NT_INTERFACE_NOT_FOUND,
        RPC_S_ENTRY_ALREADY_EXISTS => return RPC_NT_ENTRY_ALREADY_EXISTS,
        RPC_S_ENTRY_NOT_FOUND => return RPC_NT_ENTRY_NOT_FOUND,
        RPC_S_NAME_SERVICE_UNAVAILABLE => return RPC_NT_NAME_SERVICE_UNAVAILABLE,
        RPC_S_INVALID_NAF_ID => return RPC_NT_INVALID_NAF_ID,
        RPC_S_CANNOT_SUPPORT => return RPC_NT_CANNOT_SUPPORT,
        RPC_S_NO_CONTEXT_AVAILABLE => return RPC_NT_NO_CONTEXT_AVAILABLE,
        RPC_S_INTERNAL_ERROR => return RPC_NT_INTERNAL_ERROR,
        RPC_S_ZERO_DIVIDE => return RPC_NT_ZERO_DIVIDE,
        RPC_S_ADDRESS_ERROR => return RPC_NT_ADDRESS_ERROR,
        RPC_S_FP_DIV_ZERO => return RPC_NT_FP_DIV_ZERO,
        RPC_S_FP_UNDERFLOW => return RPC_NT_FP_UNDERFLOW,
        RPC_S_FP_OVERFLOW => return RPC_NT_FP_OVERFLOW,
        RPC_S_CALL_IN_PROGRESS => return RPC_NT_CALL_IN_PROGRESS,
        RPC_S_NO_MORE_BINDINGS => return RPC_NT_NO_MORE_BINDINGS,
        RPC_S_CALL_CANCELLED => return RPC_NT_CALL_CANCELLED,
        RPC_S_INVALID_OBJECT => return RPC_NT_INVALID_OBJECT,
        RPC_S_INVALID_ASYNC_HANDLE => return RPC_NT_INVALID_ASYNC_HANDLE,
        RPC_S_INVALID_ASYNC_CALL => return RPC_NT_INVALID_ASYNC_CALL,
        RPC_S_GROUP_MEMBER_NOT_FOUND => return RPC_NT_GROUP_MEMBER_NOT_FOUND,
        RPC_X_NO_MORE_ENTRIES => return RPC_NT_NO_MORE_ENTRIES,
        RPC_X_SS_CHAR_TRANS_OPEN_FAIL => return RPC_NT_SS_CHAR_TRANS_OPEN_FAIL,
        RPC_X_SS_CHAR_TRANS_SHORT_FILE => return RPC_NT_SS_CHAR_TRANS_SHORT_FILE,
        RPC_X_SS_IN_NULL_CONTEXT => return RPC_NT_SS_IN_NULL_CONTEXT,
        RPC_X_SS_CONTEXT_DAMAGED => return RPC_NT_SS_CONTEXT_DAMAGED,
        RPC_X_SS_HANDLES_MISMATCH => return RPC_NT_SS_HANDLES_MISMATCH,
        RPC_X_SS_CANNOT_GET_CALL_HANDLE => return RPC_NT_SS_CANNOT_GET_CALL_HANDLE,
        RPC_X_NULL_REF_POINTER => return RPC_NT_NULL_REF_POINTER,
        RPC_X_ENUM_VALUE_OUT_OF_RANGE => return RPC_NT_ENUM_VALUE_OUT_OF_RANGE,
        RPC_X_BYTE_COUNT_TOO_SMALL => return RPC_NT_BYTE_COUNT_TOO_SMALL,
        RPC_X_BAD_STUB_DATA => return RPC_NT_BAD_STUB_DATA,
        RPC_X_PIPE_CLOSED => return RPC_NT_PIPE_CLOSED,
        RPC_X_PIPE_DISCIPLINE_ERROR => return RPC_NT_PIPE_DISCIPLINE_ERROR,
        RPC_X_PIPE_EMPTY => return RPC_NT_PIPE_EMPTY,
        ERROR_PASSWORD_MUST_CHANGE => return STATUS_PASSWORD_MUST_CHANGE,
        ERROR_ACCOUNT_LOCKED_OUT => return STATUS_ACCOUNT_LOCKED_OUT,
        _ => return status as LONG,
    }
}

#[no_mangle]
pub unsafe extern "system" fn RpcExceptionFilter(ExceptionCode: ULONG) -> i32 {
    match (ExceptionCode) as i32 {
        STATUS_DATATYPE_MISALIGNMENT
        | STATUS_BREAKPOINT
        | STATUS_ACCESS_VIOLATION
        | STATUS_ILLEGAL_INSTRUCTION
        | STATUS_PRIVILEGED_INSTRUCTION
        | STATUS_INSTRUCTION_MISALIGNMENT
        | STATUS_STACK_OVERFLOW
        | STATUS_POSSIBLE_DEADLOCK => return (EXCEPTION_CONTINUE_SEARCH as i32),
        _ => return (EXCEPTION_EXECUTE_HANDLER as i32),
    }
}

#[no_mangle]
pub unsafe extern "system" fn RpcErrorStartEnumeration(
    EnumHandle: *mut RPC_ERROR_ENUM_HANDLE,
) -> RPC_STATUS {
    // FIXME("(%p): stub\n", EnumHandle);
    (RPC_S_ENTRY_NOT_FOUND as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RpcErrorEndEnumeration(
    EnumHandle: *mut RPC_ERROR_ENUM_HANDLE,
) -> RPC_STATUS {
    // FIXME("(%p): stub\n", EnumHandle);
    RPC_S_OK
}

#[no_mangle]
pub unsafe extern "system" fn RpcErrorSaveErrorInfo(
    EnumHandle: *mut RPC_ERROR_ENUM_HANDLE,
    ErrorBlob: *mut *mut core::ffi::c_void,
    BlobSize: *mut SIZE_T,
) -> RPC_STATUS {
    // FIXME("(%p %p %p): stub\n", EnumHandle, ErrorBlob, BlobSize);
    (ERROR_CALL_NOT_IMPLEMENTED as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RpcErrorLoadErrorInfo(
    ErrorBlob: *mut core::ffi::c_void,
    BlobSize: SIZE_T,
    EnumHandle: *mut RPC_ERROR_ENUM_HANDLE,
) -> RPC_STATUS {
    // FIXME("(%p %Iu %p): stub\n", ErrorBlob, BlobSize, EnumHandle);
    (ERROR_CALL_NOT_IMPLEMENTED as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RpcErrorGetNextRecord(
    EnumHandle: *mut RPC_ERROR_ENUM_HANDLE,
    CopyStrings: BOOL,
    ErrorInfo: *mut RPC_EXTENDED_ERROR_INFO,
) -> RPC_STATUS {
    // FIXME("(%p %x %p): stub\n", EnumHandle, CopyStrings, ErrorInfo);
    (RPC_S_ENTRY_NOT_FOUND as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtSetCancelTimeout(Timeout: LONG) -> RPC_STATUS {
    // FIXME("(%ld): stub\n", Timeout);
    RPC_S_OK
}

unsafe extern "C" fn get_or_create_threaddata() -> *mut threaddata {
    let mut tdata: *mut threaddata = (*NtCurrentTeb()).ReservedForNtRpc as *mut threaddata;
    if tdata.is_null() {
        tdata = calloc((1 as size_t) as _, (core::mem::size_of::<threaddata>() as size_t) as _) as *mut threaddata;
        if tdata.is_null() {
            return core::ptr::null_mut();
        }

        InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*tdata).cs), 0 as DWORD, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD);
        (*(*tdata).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = (concat!(file!(), "\0").as_ptr() as *const u8 as DWORD_PTR);
        (*tdata).thread_id = GetCurrentThreadId();

        EnterCriticalSection(core::ptr::addr_of_mut!(threaddata_cs));
        list_add_tail(core::ptr::addr_of_mut!(threaddata_list), core::ptr::addr_of_mut!((*tdata).entry));
        LeaveCriticalSection(core::ptr::addr_of_mut!(threaddata_cs));

        (*NtCurrentTeb()).ReservedForNtRpc = tdata as PVOID;
        return tdata;
    }
    return tdata;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_SetThreadCurrentConnection(Connection: *mut RpcConnection) {
    let tdata: *mut threaddata = get_or_create_threaddata();
    if tdata.is_null() {
        return;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*tdata).cs));
    (*tdata).connection = Connection;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*tdata).cs));
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_SetThreadCurrentCallHandle(Binding: *mut RpcBinding) {
    let tdata: *mut threaddata = get_or_create_threaddata();
    if tdata.is_null() {
        return;
    }

    (*tdata).server_binding = Binding;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_GetThreadCurrentCallHandle() -> *mut RpcBinding {
    let tdata: *mut threaddata = get_or_create_threaddata();
    if tdata.is_null() {
        return core::ptr::null_mut();
    }

    return (*tdata).server_binding;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_PushThreadContextHandle(SContext: NDR_SCONTEXT) {
    let tdata: *mut threaddata = get_or_create_threaddata();
    let mut context_handle_list: *mut context_handle_list;

    if tdata.is_null() {
        return;
    }

    context_handle_list = malloc(core::mem::size_of::<context_handle_list>()) as *mut context_handle_list;
    if context_handle_list.is_null() {
        return;
    }

    (*context_handle_list).context_handle = SContext;
    (*context_handle_list).next = (*tdata).context_handle_list;
    (*tdata).context_handle_list = context_handle_list;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_RemoveThreadContextHandle(SContext: NDR_SCONTEXT) {
    let tdata: *mut threaddata = get_or_create_threaddata();
    let mut current: *mut context_handle_list;
    let mut prev: *mut context_handle_list;

    if tdata.is_null() {
        return;
    }

    current = (*tdata).context_handle_list;
    prev = core::ptr::null_mut();
    while !current.is_null() {
        if (*current).context_handle == SContext {
            if !prev.is_null() {
                (*prev).next = (*current).next;
            } else {
                (*tdata).context_handle_list = (*current).next;
            }
            free(current as *mut core::ffi::c_void);
            return;
        }
        prev = current;
        current = (*current).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_PopThreadContextHandle() -> NDR_SCONTEXT {
    let mut tdata: *mut threaddata = get_or_create_threaddata();
    let mut context_handle_list: *mut context_handle_list = core::ptr::null_mut();
    let mut context_handle: NDR_SCONTEXT = core::ptr::null_mut();

    if tdata.is_null() {
        return core::ptr::null_mut();
    }

    context_handle_list = (*tdata).context_handle_list;
    if context_handle_list.is_null() {
        return core::ptr::null_mut();
    }
    (*tdata).context_handle_list = (*context_handle_list).next;

    context_handle = (*context_handle_list).context_handle;
    free(context_handle_list as *mut core::ffi::c_void);
    return context_handle;
}

unsafe extern "C" fn rpc_cancel_thread(target_tid: DWORD) -> RPC_STATUS {
    let mut tdata: *mut threaddata = core::ptr::null_mut::<threaddata>();

    EnterCriticalSection(core::ptr::addr_of_mut!(threaddata_cs));
    tdata = ((threaddata_list.next as *mut u8)
        .offset(-(core::mem::offset_of!(threaddata, entry) as isize))) as *mut threaddata;
    while core::ptr::addr_of_mut!((*tdata).entry) != core::ptr::addr_of_mut!(threaddata_list) {
        if (*tdata).thread_id == target_tid {
            EnterCriticalSection(core::ptr::addr_of_mut!((*tdata).cs));
            if !(*tdata).connection.is_null() {
                rpcrt4_conn_cancel_call((*tdata).connection);
            }
            LeaveCriticalSection(core::ptr::addr_of_mut!((*tdata).cs));
            break;
        } else {
            tdata = (((*tdata).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(threaddata, entry) as isize)))
                as *mut threaddata;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(threaddata_cs));

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcCancelThread(ThreadHandle: *mut core::ffi::c_void) -> RPC_STATUS {
    return RpcCancelThreadEx(ThreadHandle, 0);
}

#[no_mangle]
pub unsafe extern "system" fn RpcCancelThreadEx(ThreadHandle: *mut c_void, Timeout: LONG) -> RPC_STATUS {
    let mut target_tid: DWORD;

    target_tid = GetThreadId(ThreadHandle);
    if target_tid == 0 {
        return (RPC_S_INVALID_ARG) as RPC_STATUS;
    }

    if Timeout != 0 {
        return RPC_S_OK;
    } else {
        return rpc_cancel_thread(target_tid);
    }
}
