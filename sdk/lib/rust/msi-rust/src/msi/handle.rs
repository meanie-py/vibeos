use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

static mut handle_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut handle_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut handle_cs_debug.ProcessLocksList,
            Blink: &raw mut handle_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut handle_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const handle_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut object_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut object_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut object_cs_debug.ProcessLocksList,
            Blink: &raw mut object_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut object_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const object_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut handle_table: *mut handle_info = ::core::ptr::null::<handle_info>() as *mut handle_info;

static mut handle_table_size: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;

#[repr(C)]
pub union handle_info_u {
    pub obj: *mut MSIOBJECTHDR,
    pub rem: MSIHANDLE,
}

#[repr(C)]
pub struct handle_info {
    pub remote: BOOL,
    pub u: handle_info_u,
    pub dwThreadId: DWORD,
}
#[no_mangle]
pub unsafe extern "C" fn msi_free_handle_table() {
    free(handle_table as *mut core::ffi::c_void);
    handle_table = core::ptr::null_mut();
    handle_table_size = 0;
    DeleteCriticalSection(core::ptr::addr_of_mut!(handle_cs));
    DeleteCriticalSection(core::ptr::addr_of_mut!(object_cs));
}

unsafe extern "C" fn alloc_handle_table_entry() -> MSIHANDLE {
    let mut i: UINT = 0 as UINT;

    /* find a slot */
    while i < handle_table_size {
        if (*handle_table.add(i as usize)).u.obj.is_null()
            && (*handle_table.add(i as usize)).u.rem == 0
        {
            break;
        }
        i = i.wrapping_add(1);
    }
    if i == handle_table_size {
        let mut p: *mut handle_info = core::ptr::null_mut::<handle_info>();
        let mut newsize: ::core::ffi::c_int = 0;
        if handle_table_size == 0 {
            newsize = 256 as ::core::ffi::c_int;
            p = calloc((newsize as usize) as _, (core::mem::size_of::<handle_info>()) as _) as *mut handle_info;
        } else {
            newsize = handle_table_size.wrapping_mul(2 as UINT) as ::core::ffi::c_int;
            p = realloc(
                handle_table as *mut ::core::ffi::c_void,
                (newsize as usize).wrapping_mul(core::mem::size_of::<handle_info>()),
            ) as *mut handle_info;
            if !p.is_null() {
                memset(
                    p.add(handle_table_size as usize) as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ((newsize as UINT).wrapping_sub(handle_table_size) as usize)
                        .wrapping_mul(core::mem::size_of::<handle_info>()),
                );
            }
        }
        if p.is_null() {
            return 0 as MSIHANDLE;
        }
        handle_table = p;
        handle_table_size = newsize as UINT;
    }
    return i.wrapping_add(1 as UINT) as MSIHANDLE;
}
#[no_mangle]
pub unsafe extern "C" fn alloc_msihandle(obj: *mut MSIOBJECTHDR) -> MSIHANDLE {
    let mut entry: *mut handle_info = core::ptr::null_mut();
    let mut ret: MSIHANDLE;

    EnterCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    ret = alloc_handle_table_entry();
    if ret != 0 {
        entry = handle_table.offset((ret - 1) as isize) as *mut handle_info;
        msiobj_addref(obj);
        (*entry).u.obj = obj;
        (*entry).dwThreadId = GetCurrentThreadId();
        (*entry).remote = (FALSE as i32);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    WINE_TRACE!("%p -> %lu\n", obj, ret);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn alloc_msi_remote_handle(mut remote: MSIHANDLE) -> MSIHANDLE {
    let mut entry: *mut handle_info = core::ptr::null_mut::<handle_info>();
    let mut ret: MSIHANDLE = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    ret = alloc_handle_table_entry();
    if ret != 0 {
        entry = handle_table.offset(ret.wrapping_sub(1) as isize) as *mut handle_info;
        (*entry).u.rem = remote;
        (*entry).dwThreadId = GetCurrentThreadId();
        (*entry).remote = (TRUE as i32);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    TRACE!("%lu -> %lu\n", remote, ret);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msihandle2msiinfo(mut handle: MSIHANDLE, mut type_0: UINT) -> *mut ::core::ffi::c_void {
    let mut ret: *mut MSIOBJECTHDR = core::ptr::null_mut();
    EnterCriticalSection(core::ptr::addr_of_mut!(handle_cs));
    handle = handle.wrapping_sub(1);
    'out: {
        if handle >= handle_table_size as MSIHANDLE {
            break 'out;
        }
        if (*handle_table.offset(handle as isize)).remote != 0 {
            break 'out;
        }
        if (*handle_table.offset(handle as isize)).u.obj.is_null() {
            break 'out;
        }
        if (*(*handle_table.offset(handle as isize)).u.obj).magic != MSIHANDLE_MAGIC as UINT {
            break 'out;
        }
        if type_0 != 0 && (*(*handle_table.offset(handle as isize)).u.obj).type_ != type_0 {
            break 'out;
        }
        ret = (*handle_table.offset(handle as isize)).u.obj;
        msiobj_addref(ret);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    return ret as *mut core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_remote(mut handle: MSIHANDLE) -> MSIHANDLE {
    let mut ret: MSIHANDLE = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(handle_cs));
    handle = handle.wrapping_sub(1);
    'out: {
        if handle >= handle_table_size as MSIHANDLE {
            break 'out;
        }
        if (*handle_table.add(handle as usize)).remote == 0 {
            break 'out;
        }
        ret = (*handle_table.add(handle as usize)).u.rem;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn alloc_msiobject(mut type_0: UINT, mut size: UINT, mut destroy: msihandledestructor) -> *mut ::core::ffi::c_void {
    let mut info: *mut MSIOBJECTHDR = ::core::ptr::null_mut::<MSIOBJECTHDR>();
    info = calloc((1 as size_t) as _, (size as size_t) as _) as *mut MSIOBJECTHDR;
    if !info.is_null() {
        (*info).magic = MSIHANDLE_MAGIC as UINT;
        (*info).type_ = type_0;
        (*info).refcount = 1 as LONG;
        (*info).destructor = destroy;
    }
    return info as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn msiobj_addref(info: *mut MSIOBJECTHDR) {
    if info.is_null() {
        return;
    }

    if (*info).magic != MSIHANDLE_MAGIC {
        ERR!("Invalid handle!\n");
        return;
    }

    InterlockedIncrement(core::ptr::addr_of_mut!((*info).refcount) as *mut ::core::ffi::c_long);
}
#[no_mangle]
pub unsafe extern "C" fn msiobj_lock(info: *mut MSIOBJECTHDR) {
    let _ = info;
    EnterCriticalSection(core::ptr::addr_of_mut!(object_cs));
}
#[no_mangle]
pub unsafe extern "C" fn msiobj_unlock(info: *mut MSIOBJECTHDR) {
    LeaveCriticalSection(core::ptr::addr_of_mut!(object_cs));
}
#[no_mangle]
pub unsafe extern "C" fn msiobj_release(info: *mut MSIOBJECTHDR) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int;

    if info.is_null() {
        return -1;
    }

    if (*info).magic != MSIHANDLE_MAGIC as UINT {
        ERR!("Invalid handle!\n");
        return -1;
    }

    ret = InterlockedDecrement(
        core::ptr::addr_of_mut!((*info).refcount) as *mut ::core::ffi::c_long,
    ) as ::core::ffi::c_int;
    if ret == 0 {
        if let Some(destructor) = (*info).destructor {
            destructor(info);
        }

        free(info as *mut ::core::ffi::c_void);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiCloseHandle(mut handle: MSIHANDLE) -> UINT {
    let mut info: *mut MSIOBJECTHDR = core::ptr::null_mut();
    let mut ret: UINT = ERROR_INVALID_HANDLE;

    if handle == 0 {
        return ERROR_SUCCESS;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    handle = handle.wrapping_sub(1);
    'out: {
        if handle >= handle_table_size {
            break 'out;
        }

        if (*handle_table.offset(handle as isize)).remote != 0 {
            remote_CloseHandle((*handle_table.offset(handle as isize)).u.rem);
        } else {
            info = (*handle_table.offset(handle as isize)).u.obj;
            if info.is_null() {
                break 'out;
            }

            if (*info).magic != MSIHANDLE_MAGIC {
                ERR!("Invalid handle!\n");
                break 'out;
            }
        }

        (*handle_table.offset(handle as isize)).u.obj = core::ptr::null_mut();
        (*handle_table.offset(handle as isize)).remote = 0;
        (*handle_table.offset(handle as isize)).dwThreadId = 0;

        ret = ERROR_SUCCESS;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(handle_cs));
    if !info.is_null() {
        msiobj_release(info);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiCloseAllHandles() -> UINT {
    let mut i: UINT = 0;
    let mut n: UINT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(handle_cs));
    while i < handle_table_size {
        if (*handle_table.offset(i as isize)).dwThreadId == GetCurrentThreadId() {
            LeaveCriticalSection(core::ptr::addr_of_mut!(handle_cs));
            MsiCloseHandle(i.wrapping_add(1) as MSIHANDLE);
            EnterCriticalSection(core::ptr::addr_of_mut!(handle_cs));
            n = n.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    return n;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_CloseHandle(handle: MSIHANDLE) -> UINT {
    MsiCloseHandle(handle)
}
