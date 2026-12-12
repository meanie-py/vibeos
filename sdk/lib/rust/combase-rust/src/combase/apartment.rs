use crate::combase::marshal::CoMarshalInterface;
use crate::combase::marshal::CoReleaseMarshalData;
use crate::combase::marshal::CoUnmarshalInterface;
use crate::combase::hglobalstream::CreateStreamOnHGlobal;
use crate::combase::marshal::apartment_disconnectproxies;
use crate::combase::stubmanager::stub_manager_int_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0DC1C5F33375: [u16; 15] = [
    0x0054u16, 0x0068, 0x0072, 0x0065, 0x0061, 0x0064, 0x0069, 0x006E, 0x0067, 0x004D,
    0x006F, 0x0064, 0x0065, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_2139C7D0E50B: [u16; 5] = [0x0042u16, 0x006F, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_37B9977BEC31: [u16; 10] = [0x0041u16, 0x0070, 0x0061, 0x0072, 0x0074, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_9C0CDFFB216F: [u16; 10] = [0x006Fu16, 0x006C, 0x0065, 0x0033, 0x0032, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_C02DD6A9FE77: [u16; 5] = [0x0046u16, 0x0072, 0x0065, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_D7A3DA74DB86: [u16; 5] = [0x002Eu16, 0x0064, 0x006C, 0x006C, 0x0000];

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

static mut mta: *mut apartment = ::core::ptr::null::<apartment>() as *mut apartment;

static mut main_sta: *mut apartment = ::core::ptr::null::<apartment>() as *mut apartment;

static mut apts: list = unsafe {
    list {
        next: &raw const apts as *mut list,
        prev: &raw const apts as *mut list,
    }
};

static mut apt_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut apt_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut apt_cs_debug.ProcessLocksList,
            Blink: &raw mut apt_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        // C: `{ (DWORD_PTR)(__FILE__ ": cs") }` (WineDebugString); a pointer-to-integer cast is not
        // const-evaluable in Rust, so the debug name is left zero. Only debug output reads it.
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut apt_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const apt_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut dlls: list = unsafe {
    list {
        next: &raw const dlls as *mut list,
        prev: &raw const dlls as *mut list,
    }
};

static mut dlls_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut dlls_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut dlls_cs_debug.ProcessLocksList,
            Blink: &raw mut dlls_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        // C: `{ (DWORD_PTR)(__FILE__ ": cs") }` (WineDebugString); a pointer-to-integer cast is not
        // const-evaluable in Rust, so the debug name is left zero. Only debug output reads it.
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut dlls_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const dlls_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut aptwinclassW: [WCHAR; 22] = unsafe {
    ::core::mem::transmute::<[u8; 44], [WCHAR; 22]>(
        *b"O\0l\0e\0M\0a\0i\0n\0T\0h\0r\0e\0a\0d\0W\0n\0d\0C\0l\0a\0s\0s\0\0\0",
    )
};

static mut apt_win_class: ATOM = 0;

pub const COBJMACROS: u32 = 1;

pub const ThreadingModel_Apartment: u32 = 1;
pub const ThreadingModel_Free: u32 = 2;
pub const ThreadingModel_No: u32 = 3;
pub const ThreadingModel_Both: u32 = 4;
pub const ThreadingModel_Neutral: u32 = 5;

pub type DllGetClassObjectFunc =
    Option<unsafe extern "system" fn(clsid: REFCLSID, iid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT>;
pub type DllCanUnloadNowFunc = Option<unsafe extern "system" fn() -> HRESULT>;

#[repr(C)]
pub struct opendll {
    pub refs: LONG,
    pub library_name: LPWSTR,
    pub library: HANDLE,
    pub DllGetClassObject: DllGetClassObjectFunc,
    pub DllCanUnloadNow: DllCanUnloadNowFunc,
    pub entry: list,
}
pub type POPENDLL = *mut opendll;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct apartment_loaded_dll {
    pub entry: list,
    pub dll: *mut opendll,
    pub unload_time: DWORD,
    pub multi_threaded: BOOL,
}
pub type PAPARTMENT_LOADED_DLL = *mut apartment_loaded_dll;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct local_server {
    pub IServiceProvider_iface: IServiceProvider,
    pub refcount: LONG,
    pub apt: *mut apartment,
    pub marshal_stream: *mut IStream,
}
pub type PLOCAL_SERVER = *mut local_server;

pub static local_server_vtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(local_server_QueryInterface),
    AddRef: Some(local_server_AddRef),
    Release: Some(local_server_Release),
    QueryService: Some(local_server_QueryService),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct host_object_params {
    pub regdata: class_reg_data,
    pub clsid: CLSID,
    pub iid: IID,
    pub event: HANDLE,
    pub hr: HRESULT,
    pub stream: *mut IStream,
    pub apartment_threaded: BOOL,
}
pub type PHOST_OBJECT_PARAMS = *mut host_object_params;

#[repr(C)]
pub struct host_thread_params {
    pub threading_model: COINIT,
    pub ready_event: HANDLE,
    pub apartment_hwnd: HWND,
}
pub type PHOST_THREAD_PARAMS = *mut host_thread_params;

#[repr(C)]
pub struct dispatch_params {
    _opaque: [u8; 0],
}
pub type PDISPATCH_PARAMS = *mut dispatch_params;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct mta_cookie {
    pub entry: list,
}
pub type PMTA_COOKIE = *mut mta_cookie;
unsafe extern "C" fn apartment_get_dll(library_name: *const WCHAR) -> *mut opendll {
    let mut ptr: *mut opendll = core::ptr::null_mut();
    let mut ret: *mut opendll = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(dlls_cs));
    ptr = (dlls.next as *mut u8).offset(
        -(core::mem::offset_of!(opendll, entry) as isize),
    ) as *mut opendll;
    while core::ptr::addr_of_mut!((*ptr).entry) != core::ptr::addr_of_mut!(dlls) {
        if wcsicmp(library_name, (*ptr).library_name) == 0
            && (InterlockedIncrement(core::ptr::addr_of_mut!((*ptr).refs)) != 1)
        {
            ret = ptr;
            break;
        } else {
            ptr = ((*ptr).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(opendll, entry) as isize),
            ) as *mut opendll;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(dlls_cs));

    ret
}

unsafe extern "C" fn apartment_add_dll(library_name: *const WCHAR, ret: *mut *mut opendll) -> HRESULT {
    let mut entry: *mut opendll;
    let mut len: i32;
    let mut hr: HRESULT = S_OK;
    let mut hLibrary: HANDLE;
    let mut DllCanUnloadNow: DllCanUnloadNowFunc;
    let mut DllGetClassObject: DllGetClassObjectFunc;

    *ret = apartment_get_dll(library_name);
    if !(*ret).is_null() {
        return S_OK;
    }

    /* Load outside of dlls lock to avoid dependency on the loader lock */
    hLibrary = (LoadLibraryExW(library_name, core::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH)).cast();
    if hLibrary.is_null() {
        ERR!("couldn't load in-process dll %s\n", debugstr_w(library_name));
        /* failure: DLL could not be loaded */
        return E_ACCESSDENIED; /* FIXME: or should this be CO_E_DLLNOTFOUND? */
    }

    /* DllCanUnloadNow is optional */
    DllCanUnloadNow = core::mem::transmute::<*mut core::ffi::c_void, DllCanUnloadNowFunc>(
        (GetProcAddress((hLibrary).cast(), b"DllCanUnloadNow\0".as_ptr() as *const i8)).map_or(core::ptr::null_mut(), |f| f as *mut core::ffi::c_void),
    );
    DllGetClassObject = core::mem::transmute::<*mut core::ffi::c_void, DllGetClassObjectFunc>(
        (GetProcAddress((hLibrary).cast(), b"DllGetClassObject\0".as_ptr() as *const i8)).map_or(core::ptr::null_mut(), |f| f as *mut core::ffi::c_void),
    );
    if DllGetClassObject.is_none() {
        /* failure: the dll did not export DllGetClassObject */
        ERR!("couldn't find function DllGetClassObject in %s\n", debugstr_w(library_name));
        FreeLibrary((hLibrary).cast());
        return CO_E_DLLNOTFOUND;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(dlls_cs));

    *ret = apartment_get_dll(library_name);
    if !(*ret).is_null() {
        /* another caller to this function already added the dll while we
         * weren't in the critical section */
        FreeLibrary((hLibrary).cast());
    } else {
        len = lstrlenW(library_name) as i32;
        entry = malloc(core::mem::size_of::<opendll>()) as *mut opendll;
        if !entry.is_null() {
            (*entry).library_name = malloc(
                ((len + 1) as usize) * core::mem::size_of::<WCHAR>(),
            ) as LPWSTR;
        }
        if !entry.is_null() && !(*entry).library_name.is_null() {
            memcpy(
                (*entry).library_name as *mut core::ffi::c_void,
                library_name as *const core::ffi::c_void,
                ((len + 1) as usize) * core::mem::size_of::<WCHAR>(),
            );
            (*entry).library = hLibrary;
            (*entry).refs = 1;
            (*entry).DllCanUnloadNow = DllCanUnloadNow;
            (*entry).DllGetClassObject = DllGetClassObject;
            list_add_tail(core::ptr::addr_of_mut!(dlls), core::ptr::addr_of_mut!((*entry).entry));
            *ret = entry;
        } else {
            free(entry as *mut core::ffi::c_void);
            hr = E_OUTOFMEMORY;
            FreeLibrary((hLibrary).cast());
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(dlls_cs));

    hr
}

unsafe extern "C" fn apartment_release_dll(entry: *mut opendll, free_entry: BOOL) {
    if InterlockedDecrement(core::ptr::addr_of_mut!((*entry).refs)) == 0 && free_entry != 0 {
        EnterCriticalSection(core::ptr::addr_of_mut!(dlls_cs));
        list_remove(core::ptr::addr_of_mut!((*entry).entry));
        LeaveCriticalSection(core::ptr::addr_of_mut!(dlls_cs));

        FreeLibrary((*entry).library as HMODULE);

        free((*entry).library_name as *mut ::core::ffi::c_void);
        free(entry as *mut ::core::ffi::c_void);
    }
}

unsafe extern "C" fn apartment_release_dlls() {
    let mut entry: *mut opendll = core::ptr::null_mut::<opendll>();
    let mut cursor2: *mut opendll = core::ptr::null_mut::<opendll>();
    EnterCriticalSection(core::ptr::addr_of_mut!(dlls_cs));
    entry = ((*core::ptr::addr_of_mut!(dlls)).next as *mut u8)
        .offset(-(core::mem::offset_of!(opendll, entry) as isize)) as *mut opendll;
    cursor2 = (((*entry).entry.next) as *mut u8)
        .offset(-(core::mem::offset_of!(opendll, entry) as isize)) as *mut opendll;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!(dlls) {
        list_remove(core::ptr::addr_of_mut!((*entry).entry));
        free((*entry).library_name as *mut core::ffi::c_void);
        free(entry as *mut core::ffi::c_void);
        entry = cursor2;
        cursor2 = (((*entry).entry.next) as *mut u8)
            .offset(-(core::mem::offset_of!(opendll, entry) as isize)) as *mut opendll;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(dlls_cs));
    DeleteCriticalSection(core::ptr::addr_of_mut!(dlls_cs));
}

unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut local_server {
    return CONTAINING_RECORD!(iface, local_server, IServiceProvider_iface);
}

unsafe extern "system" fn local_server_QueryInterface(iface: *mut IServiceProvider, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let local_server: *mut local_server = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown) ||
            IsEqualGUID!(riid, &raw const IID_IServiceProvider)
    {
        *obj = &raw mut (*local_server).IServiceProvider_iface as *mut core::ffi::c_void;
    }
    else
    {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn local_server_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let local_server: *mut local_server = impl_from_IServiceProvider(iface);
    let refcount: LONG = InterlockedIncrement(&raw mut (*local_server).refcount) as LONG;

    return refcount as ULONG;
}

unsafe extern "system" fn local_server_Release(iface: *mut IServiceProvider) -> ULONG {
    let local_server: *mut local_server = impl_from_IServiceProvider(iface);
    let refcount: LONG = InterlockedDecrement(&raw mut (*local_server).refcount);

    if refcount == 0 {
        assert!((*local_server).apt.is_null());
        free(local_server as *mut core::ffi::c_void);
    }

    refcount as ULONG
}
unsafe extern "system" fn local_server_QueryService(
    mut iface: *mut IServiceProvider,
    guid: *const GUID,
    riid: *const IID,
    mut obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut local_server: *mut local_server = impl_from_IServiceProvider(iface);
    let mut apt: *mut apartment = com_get_current_apt();
    let mut hr: HRESULT = E_FAIL;
    let mut unk: *mut IUnknown = ::core::ptr::null_mut::<IUnknown>();

    if (*local_server).apt.is_null() {
        return E_UNEXPECTED;
    }

    unk = com_get_registered_class_object(apt, guid as *const CLSID, CLSCTX_LOCAL_SERVER as DWORD);
    if !unk.is_null() {
        hr = IUnknown_QueryInterface(unk, riid, obj);
        IUnknown_Release(unk);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn apartment_get_local_server_stream(apt: *mut apartment, ret: *mut *mut IStream) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(&raw mut (*apt).cs);

    if (*apt).local_server.is_null() {
        let mut obj: *mut local_server = core::ptr::null_mut::<local_server>();

        obj = malloc(core::mem::size_of::<local_server>() as size_t) as *mut local_server;
        if !obj.is_null() {
            (*obj).IServiceProvider_iface.lpVtbl = &raw const local_server_vtbl;
            (*obj).refcount = 1;
            (*obj).apt = apt;

            hr = CreateStreamOnHGlobal(
                core::ptr::null_mut(),
                (TRUE) as BOOL,
                &raw mut (*obj).marshal_stream,
            );
            if hr >= 0 {
                hr = CoMarshalInterface(
                    (*obj).marshal_stream,
                    &raw const IID_IServiceProvider,
                    &raw mut (*obj).IServiceProvider_iface as *mut IUnknown,
                    (MSHCTX_LOCAL) as DWORD,
                    core::ptr::null_mut(),
                    MSHLFLAGS_TABLESTRONG,
                );
                if hr < 0 {
                    IStream_Release((*obj).marshal_stream);
                }
            }

            if hr >= 0 {
                (*apt).local_server = (obj).cast();
            } else {
                free(obj as *mut core::ffi::c_void);
            }
        } else {
            hr = E_OUTOFMEMORY;
        }
    }

    if hr >= 0 {
        hr = IStream_Clone((*(*apt).local_server).marshal_stream, ret);
    }

    LeaveCriticalSection(&raw mut (*apt).cs);

    if hr < 0 {
        ERR!("Failed: %#lx\n", hr);
    }

    hr
}

unsafe extern "C" fn apartment_construct(model: DWORD) -> *mut apartment {
    let mut apt: *mut apartment = core::ptr::null_mut();

    apt = calloc(1, core::mem::size_of::<apartment>()) as *mut apartment;
    (*apt).tid = GetCurrentThreadId();

    list_init(core::ptr::addr_of_mut!((*apt).proxies));
    list_init(core::ptr::addr_of_mut!((*apt).stubmgrs));
    list_init(core::ptr::addr_of_mut!((*apt).loaded_dlls));
    list_init(core::ptr::addr_of_mut!((*apt).usage_cookies));
    (*apt).ipidc = 0;
    (*apt).refs = 1;
    (*apt).remunk_exported = (FALSE as i32);
    (*apt).oidc = 1;
    InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*apt).cs), 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    (*(*apt).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = (concat!(file!(), "\0").as_ptr() as *const u8 as DWORD_PTR);

    (*apt).multi_threaded = ((model & COINIT_APARTMENTTHREADED) == 0) as BOOL;

    if (*apt).multi_threaded != 0 {
        (*apt).oxid = ((GetCurrentProcessId() as OXID) << 32) | 0xcafe;
    } else {
        (*apt).oxid = ((GetCurrentProcessId() as OXID) << 32) | (GetCurrentThreadId() as OXID);
    }

    list_add_head(core::ptr::addr_of_mut!(apts), core::ptr::addr_of_mut!((*apt).entry));

    apt
}
#[no_mangle]
pub unsafe extern "C" fn apartment_freeunusedlibraries(apt: *mut apartment, delay: DWORD) {
    let mut entry: *mut apartment_loaded_dll = core::ptr::null_mut();
    let mut next: *mut apartment_loaded_dll = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    entry = ((*apt).loaded_dlls.next as *mut u8).offset(
        -(core::mem::offset_of!(apartment_loaded_dll, entry) as isize),
    ) as *mut apartment_loaded_dll;
    next = ((*entry).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(apartment_loaded_dll, entry) as isize),
    ) as *mut apartment_loaded_dll;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*apt).loaded_dlls) {
        if (*(*entry).dll).DllCanUnloadNow.is_some()
            && (*(*entry).dll).DllCanUnloadNow.unwrap_unchecked()()
                == S_OK
        {
            let mut real_delay: DWORD = delay;

            if real_delay == INFINITE {
                /* DLLs that return multi-threaded objects aren't unloaded
                 * straight away to cope for programs that have races between
                 * last object destruction and threads in the DLLs that haven't
                 * finished, despite DllCanUnloadNow returning S_OK */
                if (*entry).multi_threaded != 0 {
                    real_delay = 10 * 60 * 1000; /* 10 minutes */
                } else {
                    real_delay = 0;
                }
            }

            if real_delay == 0
                || ((*entry).unload_time != 0
                    && (GetTickCount().wrapping_sub((*entry).unload_time) as i32)
                        > 0)
            {
                list_remove(core::ptr::addr_of_mut!((*entry).entry));
                apartment_release_dll((*entry).dll, (TRUE) as BOOL);
                free(entry as *mut core::ffi::c_void);
            } else {
                (*entry).unload_time = GetTickCount().wrapping_add(real_delay);
                if (*entry).unload_time == 0 {
                    (*entry).unload_time = 1;
                }
            }
        } else if (*entry).unload_time != 0 {
            (*entry).unload_time = 0;
        }
        entry = next;
        next = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(apartment_loaded_dll, entry) as isize),
        ) as *mut apartment_loaded_dll;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
}
#[no_mangle]
pub unsafe extern "C" fn apartment_release(apt: *mut apartment) {
    let mut refcount: DWORD;

    EnterCriticalSection(&raw mut apt_cs);

    refcount = InterlockedDecrement(&raw mut (*apt).refs as *mut LONG) as DWORD;

    if (*apt).being_destroyed != 0 {
        LeaveCriticalSection(&raw mut apt_cs);
        return;
    }

    /* destruction stuff that needs to happen under global */
    if refcount == 0 {
        (*apt).being_destroyed = (TRUE as i32);
        if apt == mta {
            mta = core::ptr::null_mut();
        } else if apt == main_sta {
            main_sta = core::ptr::null_mut();
        }
        list_remove(&raw mut (*apt).entry);
    }

    LeaveCriticalSection(&raw mut apt_cs);

    if refcount == 0 {
        let mut cursor: *mut list;
        let mut cursor2: *mut list;

        if !(*apt).local_server.is_null() {
            let local_server: *mut local_server = ((*apt).local_server).cast();
            let mut zero: LARGE_INTEGER = core::mem::zeroed();

            memset((&raw mut zero).cast(), 0, core::mem::size_of::<LARGE_INTEGER>());
            IStream_Seek((*local_server).marshal_stream, zero, STREAM_SEEK_SET, core::ptr::null_mut());
            CoReleaseMarshalData((*local_server).marshal_stream);
            IStream_Release((*local_server).marshal_stream);
            (*local_server).marshal_stream = core::ptr::null_mut();

            (*apt).local_server = core::ptr::null_mut();
            (*local_server).apt = core::ptr::null_mut();
            IServiceProvider_Release(&raw mut (*local_server).IServiceProvider_iface);
        }

        /* Release the references to the registered class objects */
        apartment_revoke_all_classes(apt);

        /* no locking is needed for this apartment, because no other thread
         * can access it at this point */

        apartment_disconnectproxies(apt);

        if !(*apt).win.is_null() {
            DestroyWindow((*apt).win);
        }
        if (*apt).host_apt_tid != 0 {
            PostThreadMessageW((*apt).host_apt_tid, WM_QUIT, 0, 0);
        }

        cursor = (*apt).stubmgrs.next;
        cursor2 = (*cursor).next;
        while cursor != &raw mut (*apt).stubmgrs {
            let stubmgr: *mut stub_manager = (cursor as *mut u8).sub(core::mem::offset_of!(stub_manager, entry)) as *mut stub_manager;
            /* release the implicit reference given by the fact that the
             * stub has external references (it must do since it is in the
             * stub manager list in the apartment and all non-apartment users
             * must have a ref on the apartment and so it cannot be destroyed).
             */
            stub_manager_int_release(stubmgr);
            cursor = cursor2;
            cursor2 = (*cursor).next;
        }

        /* if this assert fires, then another thread took a reference to a
         * stub manager without taking a reference to the containing
         * apartment, which it must do. */
        assert!(list_empty(&raw mut (*apt).stubmgrs) != 0);

        if !(*apt).filter.is_null() {
            IMessageFilter_Release((*apt).filter);
        }

        /* free as many unused libraries as possible... */
        apartment_freeunusedlibraries(apt, 0);

        /* ... and free the memory for the apartment loaded dll entry and
         * release the dll list reference without freeing the library for the
         * rest */
        loop {
            cursor = list_head(&raw mut (*apt).loaded_dlls);
            if cursor.is_null() {
                break;
            }
            let apartment_loaded_dll: *mut apartment_loaded_dll =
                (cursor as *mut u8).sub(core::mem::offset_of!(apartment_loaded_dll, entry)) as *mut apartment_loaded_dll;
            apartment_release_dll((*apartment_loaded_dll).dll, (FALSE) as BOOL);
            list_remove(cursor);
            free((apartment_loaded_dll).cast());
        }

        (*(*apt).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(&raw mut (*apt).cs);

        free((apt).cast());
    }
}

unsafe extern "C" fn apartment_addref(apt: *mut apartment) -> DWORD {
    let refs: DWORD = InterlockedIncrement(core::ptr::addr_of_mut!((*apt).refs) as *mut LONG) as DWORD;
    return refs;
}

unsafe extern "C" fn apartment_get_or_create(model: DWORD) -> *mut apartment {
    let mut apt: *mut apartment = com_get_current_apt();
    let mut data: *mut tlsdata = core::ptr::null_mut::<tlsdata>();

    if apt.is_null() {
        com_get_tlsdata(&raw mut data);

        if model & COINIT_APARTMENTTHREADED != 0 {
            EnterCriticalSection(&raw mut apt_cs);

            apt = apartment_construct(model);
            if main_sta.is_null() {
                main_sta = apt;
                (*apt).main = (TRUE as i32);
            }

            (*data).flags |= OLETLS_APARTMENTTHREADED;
            if model & COINIT_DISABLE_OLE1DDE != 0 {
                (*data).flags |= OLETLS_DISABLE_OLE1DDE;
            }

            LeaveCriticalSection(&raw mut apt_cs);

            if (*apt).main != 0 {
                apartment_createwindowifneeded(apt);
            }
        } else {
            EnterCriticalSection(&raw mut apt_cs);

            /* The multi-threaded apartment (MTA) contains zero or more threads interacting
             * with free threaded (ie thread safe) COM objects. There is only ever one MTA
             * in a process */
            if !mta.is_null() {
                apartment_addref(mta);
            } else {
                mta = apartment_construct(model);
            }

            (*data).flags |= OLETLS_MULTITHREADED | OLETLS_DISABLE_OLE1DDE;

            apt = mta;

            LeaveCriticalSection(&raw mut apt_cs);
        }
        (*data).apt = apt;
    }

    apt
}
#[no_mangle]
pub unsafe extern "C" fn apartment_get_mta() -> *mut apartment {
    let mut apt: *mut apartment = core::ptr::null_mut();
    EnterCriticalSection(core::ptr::addr_of_mut!(apt_cs));
    apt = mta;
    if !apt.is_null() {
        apartment_addref(apt);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(apt_cs));
    return apt;
}

#[no_mangle]
pub unsafe extern "C" fn apartment_get_current_or_mta() -> *mut apartment {
    let mut apt: *mut apartment = com_get_current_apt();
    if !apt.is_null() {
        apartment_addref(apt);
        return apt;
    }
    return apartment_get_mta();
}
#[no_mangle]
pub unsafe extern "C" fn apartment_findfromoxid(oxid: OXID) -> *mut apartment {
    let mut result: *mut apartment = core::ptr::null_mut();
    let mut apt: *mut apartment = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(apt_cs));
    apt = (apts.next as *mut u8).offset(-(core::mem::offset_of!(apartment, entry) as isize)) as *mut apartment;
    while core::ptr::addr_of_mut!((*apt).entry) != core::ptr::addr_of_mut!(apts) {
        if (*apt).oxid == oxid {
            result = apt;
            apartment_addref(result);
            break;
        } else {
            apt = ((*apt).entry.next as *mut u8).offset(-(core::mem::offset_of!(apartment, entry) as isize)) as *mut apartment;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(apt_cs));

    result
}

#[no_mangle]
pub unsafe extern "C" fn apartment_findfromtid(tid: DWORD) -> *mut apartment {
    let mut result: *mut apartment = core::ptr::null_mut();
    let mut apt: *mut apartment = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(apt_cs));
    apt = (apts.next as *mut u8).offset(-(core::mem::offset_of!(apartment, entry) as isize)) as *mut apartment;
    while core::ptr::addr_of_mut!((*apt).entry) != core::ptr::addr_of_mut!(apts) {
        if apt != mta && (*apt).tid == tid {
            result = apt;
            apartment_addref(result);
            break;
        } else {
            apt = ((*apt).entry.next as *mut u8).offset(-(core::mem::offset_of!(apartment, entry) as isize)) as *mut apartment;
        }
    }

    if result.is_null() && !mta.is_null() && (*mta).tid == tid {
        result = mta;
        apartment_addref(result);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(apt_cs));

    result
}

unsafe extern "C" fn apartment_findmain() -> *mut apartment {
    let mut result: *mut apartment = core::ptr::null_mut::<apartment>();

    EnterCriticalSection(core::ptr::addr_of_mut!(apt_cs));

    result = main_sta;
    if !result.is_null() {
        apartment_addref(result);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(apt_cs));

    result
}

unsafe extern "C" fn get_object_dll_path(
    regdata: *const class_reg_data,
    dst: *mut WCHAR,
    dstlen: DWORD,
) -> BOOL {
    let mut ret: DWORD = 0;
    if (*regdata).origin == (CLASS_REG_REGISTRY as u32) {
        let mut keytype: DWORD = 0;
        let mut src: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut dwLength: DWORD = dstlen.wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD);
        ret = RegQueryValueExW(
            (*regdata).u.hkey,
            core::ptr::null(),
            core::ptr::null_mut(),
            &raw mut keytype,
            &raw mut src as *mut WCHAR as LPBYTE,
            &raw mut dwLength,
        ) as DWORD;
        if ret == ERROR_SUCCESS as DWORD {
            if keytype == REG_EXPAND_SZ as DWORD {
                if dstlen
                    <= ExpandEnvironmentStringsW(
                        &raw mut src as *mut WCHAR as LPCWSTR,
                        dst as LPWSTR,
                        dstlen,
                    )
                {
                    ret = ERROR_MORE_DATA as DWORD;
                }
            } else {
                let mut quote_start: *const WCHAR = core::ptr::null();
                quote_start = wcschr(&raw mut src as *mut WCHAR, '"' as WCHAR);
                if !quote_start.is_null() {
                    let quote_end: *const WCHAR = wcschr(
                        quote_start.offset(1 as isize),
                        '"' as WCHAR,
                    );
                    if !quote_end.is_null() {
                        memmove(
                            &raw mut src as *mut WCHAR as *mut core::ffi::c_void,
                            quote_start.offset(1 as isize)
                                as *const core::ffi::c_void,
                            ((quote_end.offset_from(quote_start) as isize
                                - 1 as isize)
                                as usize)
                                .wrapping_mul(core::mem::size_of::<WCHAR>()),
                        );
                        src[(quote_end.offset_from(quote_start) as isize
                            - 1 as isize) as usize] = '\0' as WCHAR;
                    }
                }
                lstrcpynW(dst as LPWSTR, &raw mut src as *mut WCHAR as LPCWSTR, dstlen as i32);
            }
        }
        return (ret == 0) as BOOL;
    } else {
        let mut cookie: ULONG_PTR = 0;
        *dst = 0 as WCHAR;
        ActivateActCtx((*regdata).u.actctx.hactctx, &raw mut cookie);
        ret = SearchPathW(
            core::ptr::null(),
            (*regdata).u.actctx.module_name as LPCWSTR,
            RUSTCONV_WSTR_D7A3DA74DB86.as_ptr(),
            dstlen,
            dst as LPWSTR,
            core::ptr::null_mut(),
        );
        DeactivateActCtx(0 as DWORD, cookie);
        return (*dst != 0 as WCHAR) as BOOL;
    }
}

unsafe extern "C" fn apartment_getclassobject(apt: *mut apartment, dllpath: LPCWSTR, apartment_threaded: BOOL, rclsid: REFCLSID, riid: REFIID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut found: BOOL = (FALSE) as BOOL;
    let mut apartment_loaded_dll: *mut apartment_loaded_dll;

    if !(wcsicmp(dllpath, RUSTCONV_WSTR_9C0CDFFB216F.as_ptr()) != 0) {
        let mut p_ole32_DllGetClassObject: Option<unsafe extern "system" fn(REFCLSID, REFIID, *mut *mut ::core::ffi::c_void) -> HRESULT>;

        p_ole32_DllGetClassObject = core::mem::transmute(GetProcAddress(GetModuleHandleW(RUSTCONV_WSTR_9C0CDFFB216F.as_ptr()), b"DllGetClassObject\0".as_ptr() as *const i8));

        hr = (p_ole32_DllGetClassObject.unwrap_unchecked())(rclsid, riid, ppv);

        if hr != S_OK {
            ERR!("DllGetClassObject returned error %#lx for dll {}\n", hr, debugstr_w(dllpath));
        }

        return hr;
    }

    EnterCriticalSection(&mut (*apt).cs);

    apartment_loaded_dll = ((*apt).loaded_dlls.next as *mut u8).offset(-(core::mem::offset_of!(apartment_loaded_dll, entry) as isize)) as *mut apartment_loaded_dll;
    while &raw mut (*apartment_loaded_dll).entry != &raw mut (*apt).loaded_dlls {
        if wcsicmp(dllpath, (*(*apartment_loaded_dll).dll).library_name) == 0 {
            found = (TRUE) as BOOL;
            break;
        }
        apartment_loaded_dll = ((*apartment_loaded_dll).entry.next as *mut u8).offset(-(core::mem::offset_of!(apartment_loaded_dll, entry) as isize)) as *mut apartment_loaded_dll;
    }

    if found == 0 {
        apartment_loaded_dll = malloc(core::mem::size_of::<apartment_loaded_dll>()) as *mut apartment_loaded_dll;
        if apartment_loaded_dll.is_null() {
            hr = E_OUTOFMEMORY;
        }
        if hr >= 0 {
            (*apartment_loaded_dll).unload_time = 0;
            (*apartment_loaded_dll).multi_threaded = (FALSE as i32);
            hr = apartment_add_dll(dllpath, &mut (*apartment_loaded_dll).dll);
            if hr < 0 {
                free((apartment_loaded_dll).cast());
            }
        }
        if hr >= 0 {
            list_add_tail(&mut (*apt).loaded_dlls, &mut (*apartment_loaded_dll).entry);
        }
    }

    LeaveCriticalSection(&mut (*apt).cs);

    if hr >= 0 {
        if apartment_threaded == 0 {
            (*apartment_loaded_dll).multi_threaded = (TRUE as i32);
        }

        hr = (*(*apartment_loaded_dll).dll).DllGetClassObject.unwrap_unchecked()(rclsid, riid, ppv);

        if hr != S_OK {
            ERR!("DllGetClassObject returned error %#lx for dll {}\n", hr, debugstr_w(dllpath));
        }
    }

    return hr;
}

unsafe extern "system" fn apartment_hostobject_thread(p: *mut core::ffi::c_void) -> DWORD {
    let mut params: *mut host_thread_params = p as *mut host_thread_params;
    let mut msg: MSG = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut apt: *mut apartment;

    hr = CoInitializeEx(core::ptr::null_mut(), (*params).threading_model as DWORD);
    if 0 > hr {
        return hr as DWORD;
    }

    apt = com_get_current_apt();
    if (*params).threading_model as u32 == COINIT_APARTMENTTHREADED as u32 {
        apartment_createwindowifneeded(apt);
        (*params).apartment_hwnd = apartment_getwindow(apt);
    } else {
        (*params).apartment_hwnd = core::ptr::null_mut();
    }

    /* force the message queue to be created before signaling parent thread */
    PeekMessageW(
        &mut msg,
        core::ptr::null_mut(),
        WM_USER as u32,
        WM_USER as u32,
        PM_NOREMOVE as u32,
    );

    SetEvent((*params).ready_event);
    params = core::ptr::null_mut(); /* can't touch params after here as it may be invalid */

    while GetMessageW(
        &mut msg,
        core::ptr::null_mut(),
        0 as u32,
        0 as u32,
    ) != 0
    {
        if msg.hwnd.is_null() && (msg.message == DM_HOSTOBJECT as u32) {
            let obj_params: *mut host_object_params = msg.lParam as *mut host_object_params;
            (*obj_params).hr = apartment_hostobject(apt, obj_params);
            SetEvent((*obj_params).event);
        } else {
            TranslateMessage(&mut msg);
            DispatchMessageW(&mut msg);
        }
    }

    CoUninitialize();

    return S_OK as DWORD;
}

unsafe extern "C" fn apartment_hostobject_in_hostapt(apt: *mut apartment, multi_threaded: BOOL, main_apartment: BOOL, regdata: *const class_reg_data, rclsid: *const CLSID, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut params: host_object_params = core::mem::zeroed();
    let mut apartment_hwnd: HWND = core::ptr::null_mut();
    let mut apartment_tid: DWORD = 0;
    let mut hr: HRESULT;

    if multi_threaded == 0 && main_apartment != 0 {
        let host_apt: *mut apartment = apartment_findmain();
        if !host_apt.is_null() {
            apartment_hwnd = apartment_getwindow(host_apt);
            apartment_release(host_apt);
        }
    }

    if apartment_hwnd.is_null() {
        EnterCriticalSection(&raw mut (*apt).cs);

        if (*apt).host_apt_tid == 0 {
            let mut thread_params: host_thread_params = core::mem::zeroed();
            let mut handles: [HANDLE; 2] = [core::ptr::null_mut(); 2];
            let mut wait_value: DWORD;

            thread_params.threading_model = if multi_threaded != 0 { COINIT_MULTITHREADED } else { COINIT_APARTMENTTHREADED } as COINIT;
            thread_params.ready_event = CreateEventW(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null());
            handles[0] = thread_params.ready_event;
            thread_params.apartment_hwnd = core::ptr::null_mut();
            handles[1] = CreateThread(core::ptr::null_mut(), 0, Some(apartment_hostobject_thread), &raw mut thread_params as *mut _, 0, &raw mut (*apt).host_apt_tid);
            if handles[1].is_null() {
                CloseHandle(handles[0]);
                LeaveCriticalSection(&raw mut (*apt).cs);
                return E_OUTOFMEMORY;
            }
            wait_value = WaitForMultipleObjects(2, handles.as_mut_ptr(), (FALSE) as BOOL, INFINITE);
            CloseHandle(handles[0]);
            CloseHandle(handles[1]);
            if wait_value == WAIT_OBJECT_0 {
                (*apt).host_apt_hwnd = thread_params.apartment_hwnd;
            } else {
                LeaveCriticalSection(&raw mut (*apt).cs);
                return E_OUTOFMEMORY;
            }
        }

        if multi_threaded != 0 || main_apartment == 0 {
            apartment_hwnd = (*apt).host_apt_hwnd;
            apartment_tid = (*apt).host_apt_tid;
        }

        LeaveCriticalSection(&raw mut (*apt).cs);
    }

    /* another thread may have become the main apartment in the time it took
     * us to create the thread for the host apartment */
    if apartment_hwnd.is_null() && multi_threaded == 0 && main_apartment != 0 {
        let host_apt: *mut apartment = apartment_findmain();
        if !host_apt.is_null() {
            apartment_hwnd = apartment_getwindow(host_apt);
            apartment_release(host_apt);
        }
    }

    params.regdata = *regdata;
    params.clsid = *rclsid;
    params.iid = *riid;
    hr = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, &raw mut params.stream);
    if hr < 0 {
        return hr;
    }
    params.apartment_threaded = (multi_threaded == 0) as BOOL;
    if multi_threaded != 0 {
        params.hr = S_OK;
        params.event = CreateEventW(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null());
        if PostThreadMessageW(apartment_tid, DM_HOSTOBJECT, 0, &raw mut params as LPARAM) == 0 {
            hr = E_OUTOFMEMORY;
        } else {
            WaitForSingleObject(params.event, INFINITE);
            hr = params.hr;
        }
        CloseHandle(params.event);
    } else {
        if apartment_hwnd.is_null() {
            ERR!("host apartment didn't create window\n");
            hr = E_OUTOFMEMORY;
        } else {
            hr = (SendMessageW(apartment_hwnd, DM_HOSTOBJECT, 0, &raw mut params as LPARAM)) as HRESULT;
        }
    }
    if hr >= 0 {
        hr = CoUnmarshalInterface(params.stream, riid, ppv);
    }
    IStream_Release(params.stream);
    hr
}

unsafe extern "C" fn get_threading_model(data: *const class_reg_data) -> comclass_threadingmodel {
    if (*data).origin == (CLASS_REG_REGISTRY as u32) {
        let mut threading_model: [WCHAR; 10] = [0; 10];
        let mut dwLength: DWORD = core::mem::size_of::<[WCHAR; 10]>() as DWORD;
        let mut keytype: DWORD = 0;
        let mut ret: DWORD = 0;

        ret = RegQueryValueExW(
            (*data).u.hkey,
            RUSTCONV_WSTR_0DC1C5F33375.as_ptr() as LPCWSTR,
            core::ptr::null_mut(),
            &raw mut keytype,
            &raw mut threading_model as *mut WCHAR as *mut BYTE,
            &raw mut dwLength,
        ) as DWORD;
        if (ret != ERROR_SUCCESS as DWORD) || (keytype != REG_SZ as DWORD) {
            threading_model[0] = 0 as WCHAR;
        }

        if wcsicmp(&raw mut threading_model as *mut WCHAR, RUSTCONV_WSTR_37B9977BEC31.as_ptr() as *const WCHAR) == 0 {
            return ThreadingModel_Apartment;
        }
        if wcsicmp(&raw mut threading_model as *mut WCHAR, RUSTCONV_WSTR_C02DD6A9FE77.as_ptr() as *const WCHAR) == 0 {
            return ThreadingModel_Free;
        }
        if wcsicmp(&raw mut threading_model as *mut WCHAR, RUSTCONV_WSTR_2139C7D0E50B.as_ptr() as *const WCHAR) == 0 {
            return ThreadingModel_Both;
        }

        /* there's not specific handling for this case */
        if threading_model[0] != 0 {
            return ThreadingModel_Neutral;
        }
        return ThreadingModel_No;
    } else {
        return (*data).u.actctx.threading_model;
    }
}
#[no_mangle]
pub unsafe extern "C" fn apartment_get_inproc_class_object(apt: *mut apartment, regdata: *const class_reg_data, rclsid: *const CLSID, riid: *const IID, class_context: DWORD, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut dllpath: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut apartment_threaded: BOOL;

    if !(class_context & CLSCTX_PS_DLL != 0) {
        let model: comclass_threadingmodel = get_threading_model(regdata);

        if model == ThreadingModel_Apartment {
            apartment_threaded = (TRUE) as BOOL;
            if (*apt).multi_threaded != 0 {
                return apartment_hostobject_in_hostapt(apt, (FALSE) as BOOL, (FALSE) as BOOL, regdata, rclsid, riid, ppv);
            }
        } else if model == ThreadingModel_Free {
            apartment_threaded = (FALSE) as BOOL;
            if (*apt).multi_threaded == 0 {
                return apartment_hostobject_in_hostapt(apt, (TRUE) as BOOL, (FALSE) as BOOL, regdata, rclsid, riid, ppv);
            }
        }
        /* everything except "Apartment", "Free" and "Both" */
        else if model != ThreadingModel_Both {
            apartment_threaded = (TRUE) as BOOL;
            /* everything else is main-threaded */
            if model != ThreadingModel_No {
                FIXME!("unrecognised threading model %d for object %s, should be main-threaded?\n", model, debugstr_guid(rclsid));
            }

            if (*apt).multi_threaded != 0 || (*apt).main == 0 {
                return apartment_hostobject_in_hostapt(apt, (FALSE) as BOOL, (TRUE) as BOOL, regdata, rclsid, riid, ppv);
            }
        } else {
            apartment_threaded = (FALSE) as BOOL;
        }
    } else {
        apartment_threaded = ((*apt).multi_threaded == 0) as BOOL;
    }

    if ((get_object_dll_path(regdata, dllpath.as_mut_ptr(), ARRAY_SIZE!(dllpath))) == 0) {
        /* failure: CLSID is not found in registry */
        WARN!("class %s not registered inproc\n", debugstr_guid(rclsid));
        return REGDB_E_CLASSNOTREG;
    }

    apartment_getclassobject(apt, dllpath.as_ptr() as LPCWSTR, apartment_threaded, rclsid, riid, ppv)
}

unsafe extern "C" fn apartment_hostobject(
    apt: *mut apartment,
    params: *const host_object_params,
) -> HRESULT {
    static mut llZero: LARGE_INTEGER = unsafe { core::mem::zeroed() }; // C: `static const LARGE_INTEGER llZero;`
    let mut dllpath: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut object: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    if get_object_dll_path(&raw const (*params).regdata, dllpath.as_mut_ptr(), ARRAY_SIZE!(dllpath) as DWORD) == 0 {
        /* failure: CLSID is not found in registry */
        WARN!("class %s not registered inproc\n", debugstr_guid(&raw const (*params).clsid));
        return REGDB_E_CLASSNOTREG;
    }

    hr = apartment_getclassobject(apt, dllpath.as_ptr(), (*params).apartment_threaded, &raw const (*params).clsid, &raw const (*params).iid, &raw mut object as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    hr = CoMarshalInterface((*params).stream as LPSTREAM, &raw const (*params).iid, object as LPUNKNOWN, MSHCTX_INPROC as DWORD, core::ptr::null_mut(), MSHLFLAGS_NORMAL as DWORD);
    if hr < 0 {
        IUnknown_Release(object);
    }
    IStream_Seek((*params).stream, llZero, STREAM_SEEK_SET as DWORD, core::ptr::null_mut());

    return hr;
}

unsafe extern "system" fn apartment_wndproc(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match msg {
        DM_EXECUTERPC => {
            rpc_execute_call((lParam as *mut dispatch_params).cast());
            return 0 as LRESULT;
        }
        DM_HOSTOBJECT => {
            return apartment_hostobject(com_get_current_apt(), lParam as *const host_object_params) as LRESULT;
        }
        _ => return DefWindowProcW(hWnd, msg, wParam, lParam),
    }
}

unsafe extern "C" fn apartment_is_model(apt: *const apartment, model: DWORD) -> BOOL {
    return ((*apt).multi_threaded == ((model & COINIT_APARTMENTTHREADED == 0) as BOOL)) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn enter_apartment(data: *mut tlsdata, model: DWORD) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    if (*data).apt.is_null() {
        if apartment_get_or_create(model).is_null() {
            return E_OUTOFMEMORY;
        }
    } else if apartment_is_model((*data).apt, model) == 0 {
        WARN!(
            "Attempt to change threading model of this apartment from %s to %s\n",
            if (*(*data).apt).multi_threaded != 0 { "multi-threaded" } else { "apartment threaded" },
            if model & COINIT_APARTMENTTHREADED != 0 { "apartment threaded" } else { "multi-threaded" }
        );
        return RPC_E_CHANGED_MODE;
    } else {
        hr = S_FALSE;
    }

    (*data).inits = (*data).inits.wrapping_add(1);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn leave_apartment(data: *mut tlsdata) {
    (*data).inits = (*data).inits.wrapping_sub(1);
    if (*data).inits == 0 {
        if (*data).ole_inits != 0 {
            WARN!("Uninitializing apartment while Ole is still initialized\n");
        }
        apartment_release((*data).apt);
        if !(*data).implicit_mta_cookie.is_null() {
            apartment_decrement_mta_usage((*data).implicit_mta_cookie);
            (*data).implicit_mta_cookie = core::ptr::null_mut();
        }
        (*data).apt = core::ptr::null_mut();
        (*data).flags &= !(OLETLS_DISABLE_OLE1DDE | OLETLS_APARTMENTTHREADED | OLETLS_MULTITHREADED);
    }
}
#[no_mangle]
pub unsafe extern "C" fn apartment_increment_mta_usage(cookie: *mut CO_MTA_USAGE_COOKIE) -> HRESULT {
    let mut mta_cookie: *mut mta_cookie = core::ptr::null_mut::<mta_cookie>();

    *cookie = core::ptr::null_mut::<CO_MTA_USAGE_COOKIE__>();

    mta_cookie = malloc(core::mem::size_of::<mta_cookie>() as size_t) as *mut mta_cookie;
    if mta_cookie.is_null() {
        return E_OUTOFMEMORY;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(apt_cs));

    if !mta.is_null() {
        apartment_addref(mta);
    } else {
        mta = apartment_construct(COINIT_MULTITHREADED as DWORD);
    }
    list_add_head(core::ptr::addr_of_mut!((*mta).usage_cookies), core::ptr::addr_of_mut!((*mta_cookie).entry));

    LeaveCriticalSection(core::ptr::addr_of_mut!(apt_cs));

    *cookie = mta_cookie as CO_MTA_USAGE_COOKIE;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn apartment_decrement_mta_usage(cookie: CO_MTA_USAGE_COOKIE) {
    let mta_cookie: *mut mta_cookie = cookie as *mut mta_cookie;

    EnterCriticalSection(core::ptr::addr_of_mut!(apt_cs));

    if !mta.is_null() {
        let mut cur: *mut mta_cookie = core::ptr::null_mut();

        cur = ((*mta).usage_cookies.next as *mut u8).offset(
            -(core::mem::offset_of!(mta_cookie, entry) as isize),
        ) as *mut mta_cookie;
        while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*mta).usage_cookies) {
            if mta_cookie == cur {
                list_remove(core::ptr::addr_of_mut!((*cur).entry));
                free(cur as *mut core::ffi::c_void);
                apartment_release(mta);
                break;
            } else {
                cur = ((*cur).entry.next as *mut u8).offset(
                    -(core::mem::offset_of!(mta_cookie, entry) as isize),
                ) as *mut mta_cookie;
            }
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(apt_cs));
}
unsafe extern "system" fn register_class(
    once: *mut INIT_ONCE,
    param: *mut core::ffi::c_void,
    context: *mut *mut core::ffi::c_void,
) -> BOOL {
    let mut wclass: WNDCLASSW = core::mem::zeroed();
    memset(
        &raw mut wclass as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<WNDCLASSW>(),
    );
    wclass.lpfnWndProc = Some(apartment_wndproc);
    wclass.hInstance = hProxyDll;
    wclass.lpszClassName = aptwinclassW.as_ptr();
    apt_win_class = RegisterClassW(&raw mut wclass);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn apartment_createwindowifneeded(apt: *mut apartment) -> HRESULT {
    static mut class_init_once: INIT_ONCE = INIT_ONCE_STATIC_INIT;

    if (*apt).multi_threaded != 0 {
        return S_OK;
    }

    if (*apt).win.is_null() {
        let mut hwnd: HWND = core::ptr::null_mut();

        InitOnceExecuteOnce(&raw mut class_init_once, Some(register_class), NULL, core::ptr::null_mut());

        hwnd = CreateWindowW!(aptwinclassW.as_ptr(), core::ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, 0, hProxyDll, core::ptr::null_mut());
        if hwnd.is_null() {
            ERR!("CreateWindow failed with error %ld\n", GetLastError());
            return HRESULT_FROM_WIN32!(GetLastError());
        }
        if InterlockedCompareExchangePointer(&raw mut (*apt).win as *mut *mut core::ffi::c_void, (hwnd).cast(), NULL) != core::ptr::null_mut() {
            /* someone beat us to it */
            DestroyWindow(hwnd);
        }
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn apartment_getwindow(apt: *const apartment) -> HWND {
    ASSERT!((*apt).multi_threaded == 0);
    return (*apt).win;
}

#[no_mangle]
pub unsafe extern "C" fn apartment_getoxid(apt: *const apartment) -> OXID {
    (*apt).oxid
}
#[no_mangle]
pub unsafe extern "C" fn apartment_global_cleanup() {
    if apt_win_class != 0 {
        UnregisterClassW(MAKEINTATOM!(apt_win_class) as *const WCHAR, hProxyDll);
    }
    apartment_release_dlls();
    DeleteCriticalSection(core::ptr::addr_of_mut!(apt_cs));
}
#[no_mangle]
pub unsafe extern "C" fn ensure_mta() -> HRESULT {
    let mut apt: *mut apartment = core::ptr::null_mut::<apartment>();
    let mut data: *mut tlsdata = core::ptr::null_mut::<tlsdata>();
    let mut hr: HRESULT;
    hr = com_get_tlsdata(&mut data);
    if hr < 0 {
        return hr;
    }
    apt = (*data).apt;
    if !apt.is_null() && (!(*data).implicit_mta_cookie.is_null() || (*apt).multi_threaded != 0) {
        return S_OK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(apt_cs));
    if !apt.is_null() || !mta.is_null() {
        hr = apartment_increment_mta_usage(core::ptr::addr_of_mut!((*data).implicit_mta_cookie));
    } else {
        hr = CO_E_NOTINITIALIZED;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(apt_cs));

    if hr < 0 {
        ERR!("Failed, hr %#lx.\n", hr);
        return hr;
    }
    return S_OK;
}
