use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const WM_PROCESSTASK: u32 = 0x8008;

pub const TIMER_ID: u32 = 0x3000;

#[repr(C)]
pub struct task_timer_t {
    pub window: *mut HTMLInnerWindow,
    pub id: u32,
    pub time: u32,
    pub interval: u32,
    pub disp: *mut IDispatch,
    pub entry: _LIST_ENTRY,
}

pub type Ptask_timer_t = *mut task_timer_t;

unsafe extern "C" fn default_task_destr(task: *mut task_t) {
    heap_free(task);
}
#[no_mangle]
pub unsafe extern "C" fn push_task(task: *mut task_t, proc_: task_proc_t, destr: task_proc_t, magic: LONG) -> HRESULT {
    let mut thread_data: *mut thread_data_t;

    thread_data = get_thread_data(TRUE);
    if thread_data.is_null() {
        if destr.is_some() {
            destr(task);
        } else {
            heap_free(task as *mut core::ffi::c_void);
        }
        return E_OUTOFMEMORY;
    }

    (*task).target_magic = magic;
    (*task).proc_0 = proc_;
    (*task).destr = if destr.is_some() { destr } else { Some(default_task_destr) };

    list_add_tail(&raw mut (*thread_data).task_list, &raw mut (*task).entry);

    PostMessageW(
        (*thread_data).thread_hwnd,
        WM_PROCESSTASK as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );
    return S_OK;
}
unsafe extern "C" fn pop_task() -> *mut task_t {
    let mut thread_data: *mut thread_data_t;
    let mut task: *mut task_t;

    thread_data = get_thread_data(FALSE);
    if thread_data.is_null() {
        return core::ptr::null_mut();
    }

    if list_empty(core::ptr::addr_of_mut!((*thread_data).task_list)) != 0 {
        return core::ptr::null_mut();
    }

    task = LIST_ENTRY((*thread_data).task_list.next, task_t, entry);
    list_remove(core::ptr::addr_of_mut!((*task).entry));
    task
}
unsafe extern "C" fn release_task_timer(thread_hwnd: HWND, timer: *mut task_timer_t) {
    list_remove(core::ptr::addr_of_mut!((*timer).entry));

    IDispatch_Release((*timer).disp);

    heap_free(timer as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn flush_pending_tasks(target: LONG) {
    let thread_data: *mut thread_data_t = get_thread_data(FALSE);
    let mut liter: *mut list;
    let mut ltmp: *mut list;
    let mut task: *mut task_t;

    if thread_data.is_null() {
        return;
    }

    liter = (*thread_data).task_list.next;
    ltmp = (*liter).next;
    while liter != core::ptr::addr_of_mut!((*thread_data).task_list) {
        task = LIST_ENTRY(liter, task_t, entry);
        if (*task).target_magic == target {
            list_remove(core::ptr::addr_of_mut!((*task).entry));
            ((*task).proc_0.expect("non-null function pointer"))(task);
            ((*task).destr.expect("non-null function pointer"))(task);
        }
        liter = ltmp;
        ltmp = (*liter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn remove_target_tasks(target: LONG) {
    let thread_data: *mut thread_data_t = get_thread_data(FALSE);
    let mut liter: *mut list = core::ptr::null_mut();
    let mut ltmp: *mut list = core::ptr::null_mut();
    let mut timer: *mut task_timer_t = core::ptr::null_mut();
    let mut task: *mut task_t = core::ptr::null_mut();

    if thread_data.is_null() {
        return;
    }

    liter = (*thread_data).timer_list.next;
    ltmp = (*liter).next;
    while liter != core::ptr::addr_of_mut!((*thread_data).timer_list) {
        timer = (liter as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(task_timer_t, entry) as isize))
            as *mut task_timer_t;
        if (*(*timer).window).task_magic == target {
            release_task_timer((*thread_data).thread_hwnd, timer);
        }
        liter = ltmp;
        ltmp = (*liter).next;
    }

    if list_empty(core::ptr::addr_of_mut!((*thread_data).timer_list)) == 0 {
        let tc: DWORD = GetTickCount();

        timer = (list_head(core::ptr::addr_of_mut!((*thread_data).timer_list))
            as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(task_timer_t, entry) as isize))
            as *mut task_timer_t;
        SetTimer(
            (*thread_data).thread_hwnd,
            TIMER_ID as UINT_PTR,
            max(
                (*timer).time.wrapping_sub(tc) as core::ffi::c_int,
                0 as core::ffi::c_int,
            ) as UINT,
            None,
        );
    }

    liter = (*thread_data).task_list.next;
    ltmp = (*liter).next;
    while liter != core::ptr::addr_of_mut!((*thread_data).task_list) {
        task = (liter as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(task_t, entry) as isize))
            as *mut task_t;
        if (*task).target_magic == target {
            list_remove(core::ptr::addr_of_mut!((*task).entry));
            ((*task).destr)(task);
        }
        liter = ltmp;
        ltmp = (*liter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_task_target_magic() -> LONG {
    static mut magic: LONG = 0x10000000;
    InterlockedIncrement(&raw mut magic)
}
unsafe extern "C" fn queue_timer(thread_data: *mut thread_data_t, timer: *mut task_timer_t) -> BOOL {
    let mut iter: *mut task_timer_t;

    list_remove(&raw mut (*timer).entry);

    if list_empty(&raw mut (*thread_data).timer_list) != 0
        || (*((list_head(&raw mut (*thread_data).timer_list) as *mut u8)
            .sub(core::mem::offset_of!(task_timer_t, entry))
            as *mut task_timer_t))
            .time
            > (*timer).time
    {
        list_add_head(&raw mut (*thread_data).timer_list, &raw mut (*timer).entry);
        return TRUE;
    }

    iter = ((*thread_data).timer_list.next as *mut u8)
        .sub(core::mem::offset_of!(task_timer_t, entry)) as *mut task_timer_t;
    while &raw mut (*iter).entry != &raw mut (*thread_data).timer_list {
        if (*iter).time > (*timer).time {
            list_add_tail(&raw mut (*iter).entry, &raw mut (*timer).entry);
            return FALSE;
        }
        iter = ((*iter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(task_timer_t, entry)) as *mut task_timer_t;
    }

    list_add_tail(&raw mut (*thread_data).timer_list, &raw mut (*timer).entry);
    return FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn set_task_timer(window: *mut HTMLInnerWindow, msec: DWORD, interval: BOOL, disp: *mut IDispatch, id: *mut LONG) -> HRESULT {
    let mut thread_data: *mut thread_data_t = core::ptr::null_mut();
    let mut timer: *mut task_timer_t = core::ptr::null_mut();
    let tc: DWORD = GetTickCount();

    static mut id_cnt: DWORD = 0x20000000;

    thread_data = get_thread_data(TRUE);
    if thread_data.is_null() {
        return E_OUTOFMEMORY;
    }

    timer = heap_alloc(core::mem::size_of::<task_timer_t>() as size_t) as *mut task_timer_t;
    if timer.is_null() {
        return E_OUTOFMEMORY;
    }

    (*timer).id = id_cnt;
    id_cnt = id_cnt.wrapping_add(1);
    (*timer).window = window;
    (*timer).time = tc.wrapping_add(msec);
    (*timer).interval = if interval != 0 { msec } else { 0 };
    list_init(core::ptr::addr_of_mut!((*timer).entry));

    IDispatch_AddRef(disp);
    (*timer).disp = disp;

    if queue_timer(thread_data, timer) != 0 {
        SetTimer((*thread_data).thread_hwnd, TIMER_ID as UINT_PTR, msec as UINT, core::ptr::null_mut());
    }

    *id = (*timer).id as LONG;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn clear_task_timer(window: *mut HTMLInnerWindow, interval: BOOL, id: DWORD) -> HRESULT {
    let thread_data: *mut thread_data_t = get_thread_data(FALSE);
    if thread_data.is_null() {
        return S_OK;
    }
    let head: *mut list = core::ptr::addr_of_mut!((*thread_data).timer_list);
    let mut iter: *mut task_timer_t = ((*head).next as *mut u8)
        .sub(core::mem::offset_of!(task_timer_t, entry)) as *mut task_timer_t;
    while core::ptr::addr_of_mut!((*iter).entry) != head {
        if (*iter).id == id
            && (*iter).window == window
            && (((*iter).interval == 0) as i32) == ((interval == 0) as i32)
        {
            release_task_timer((*thread_data).thread_hwnd, iter);
            return S_OK;
        }
        iter = (((*iter).entry.next as *mut u8))
            .sub(core::mem::offset_of!(task_timer_t, entry)) as *mut task_timer_t;
    }
    WARN!(b"timet not found\n\0".as_ptr() as *const core::ffi::c_char);
    return S_OK;
}
unsafe extern "C" fn call_timer_disp(disp: *mut IDispatch) {
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0,
        cNamedArgs: 0,
    };
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut res: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    res.n1.n2.vt = VT_EMPTY as VARTYPE;
    memset(&raw mut ei as *mut core::ffi::c_void, 0, core::mem::size_of::<EXCEPINFO>());

    hres = IDispatch_Invoke(disp, DISPID_VALUE, &raw const IID_NULL, 0, DISPATCH_METHOD as WORD, &raw mut dp, &raw mut res, &raw mut ei, core::ptr::null_mut());
    if hres == S_OK {
        TRACE!("<<<\n");
    } else {
        WARN!("<<< %08x\n", hres);
    }

    VariantClear(&raw mut res);
}
unsafe extern "C" fn process_timer() -> LRESULT {
    let mut thread_data: *mut thread_data_t;
    let mut disp: *mut IDispatch;
    let mut tc: DWORD;
    let mut timer: *mut task_timer_t = core::ptr::null_mut();
    let mut last_timer: *mut task_timer_t;

    thread_data = get_thread_data(FALSE);
    assert(!thread_data.is_null());

    if list_empty(&raw mut (*thread_data).timer_list) != 0 {
        KillTimer((*thread_data).thread_hwnd, TIMER_ID);
        return 0;
    }

    last_timer = (list_tail(&raw mut (*thread_data).timer_list) as *mut u8)
        .sub(core::mem::offset_of!(task_timer_t, entry)) as *mut task_timer_t;
    loop {
        tc = GetTickCount();
        if timer == last_timer {
            timer = (list_head(&raw mut (*thread_data).timer_list) as *mut u8)
                .sub(core::mem::offset_of!(task_timer_t, entry)) as *mut task_timer_t;
            SetTimer(
                (*thread_data).thread_hwnd,
                TIMER_ID,
                if (*timer).time > tc {
                    (*timer).time.wrapping_sub(tc)
                } else {
                    0
                },
                core::ptr::null_mut(),
            );
            return 0;
        }

        timer = (list_head(&raw mut (*thread_data).timer_list) as *mut u8)
            .sub(core::mem::offset_of!(task_timer_t, entry)) as *mut task_timer_t;

        if (*timer).time > tc {
            SetTimer(
                (*thread_data).thread_hwnd,
                TIMER_ID,
                (*timer).time.wrapping_sub(tc),
                core::ptr::null_mut(),
            );
            return 0;
        }

        disp = (*timer).disp;
        IDispatch_AddRef(disp);

        if (*timer).interval != 0 {
            (*timer).time = (*timer).time.wrapping_add((*timer).interval);
            queue_timer(thread_data, timer);
        } else {
            release_task_timer((*thread_data).thread_hwnd, timer);
        }

        call_timer_disp(disp);

        IDispatch_Release(disp);

        if list_empty(&raw mut (*thread_data).timer_list) != 0 {
            break;
        }
    }

    KillTimer((*thread_data).thread_hwnd, TIMER_ID);
    return 0;
}

unsafe extern "system" fn hidden_proc(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match msg {
        WM_PROCESSTASK => {
            while 1 {
                let task: *mut task_t = pop_task();
                if task.is_null() {
                    break;
                }
                (*task).proc_0.expect("non-null function pointer")(task);
                (*task).destr.expect("non-null function pointer")(task);
            }
            return 0 as LRESULT;
        }
        WM_TIMER => {
            return process_timer();
        }
        _ => {}
    }
    if msg > (WM_USER) as UINT {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/task.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"hidden_proc\0" as *const u8 as *const ::core::ffi::c_char,
                311 as ::core::ffi::c_int,
                b"(%p %d %lx %lx)\n\0" as *const u8 as *const ::core::ffi::c_char,
                hwnd,
                msg,
                wParam,
                lParam,
            );
        }
    }
    return DefWindowProcW(hwnd, msg, wParam, lParam);
}
unsafe extern "C" fn create_thread_hwnd() -> HWND {
    static mut hidden_wnd_class: ATOM = 0;
    static mut wszInternetExplorer_Hidden: [WCHAR; 25] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045,
    0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005F, 0x0048, 0x0069,
    0x0064, 0x0064, 0x0065, 0x006E, 0x0000,
];

    if hidden_wnd_class == 0 {
        let mut wndclass: WNDCLASSEXW = WNDCLASSEXW {
            cbSize: core::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: 0 as UINT,
            lpfnWndProc: Some(hidden_proc),
            cbClsExtra: 0 as ::core::ffi::c_int,
            cbWndExtra: 0 as ::core::ffi::c_int,
            hInstance: hInst,
            hIcon: core::ptr::null_mut(),
            hCursor: core::ptr::null_mut(),
            hbrBackground: core::ptr::null_mut(),
            lpszMenuName: core::ptr::null(),
            lpszClassName: core::ptr::addr_of!(wszInternetExplorer_Hidden) as LPCWSTR,
            hIconSm: core::ptr::null_mut(),
        };
        hidden_wnd_class = RegisterClassExW(&mut wndclass);
    }

    return CreateWindowExW(
        0 as DWORD,
        core::ptr::addr_of!(wszInternetExplorer_Hidden) as LPCWSTR,
        core::ptr::null(),
        WS_POPUP as DWORD,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        hInst,
        core::ptr::null_mut(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn get_thread_hwnd() -> HWND {
    let thread_data: *mut thread_data_t = get_thread_data(TRUE);
    if thread_data.is_null() {
        return core::ptr::null_mut();
    }
    if (*thread_data).thread_hwnd.is_null() {
        (*thread_data).thread_hwnd = create_thread_hwnd();
    }
    (*thread_data).thread_hwnd
}
#[no_mangle]
pub unsafe extern "C" fn get_thread_data(create: BOOL) -> *mut thread_data_t {
    let mut thread_data: *mut thread_data_t = core::ptr::null_mut();

    if mshtml_tls == TLS_OUT_OF_INDEXES {
        let mut tls: DWORD;

        if create == 0 {
            return core::ptr::null_mut();
        }

        tls = TlsAlloc();
        if tls == TLS_OUT_OF_INDEXES {
            return core::ptr::null_mut();
        }

        tls = InterlockedCompareExchange(
            core::ptr::addr_of_mut!(mshtml_tls) as *mut LONG,
            tls as LONG,
            TLS_OUT_OF_INDEXES as LONG,
        ) as DWORD;
        if tls != mshtml_tls {
            TlsFree(tls);
        }
    }

    thread_data = TlsGetValue(mshtml_tls) as *mut thread_data_t;
    if thread_data.is_null() && create != 0 {
        thread_data = heap_alloc_zero(core::mem::size_of::<thread_data_t>() as size_t)
            as *mut thread_data_t;
        if thread_data.is_null() {
            return core::ptr::null_mut();
        }

        TlsSetValue(mshtml_tls, thread_data as PVOID);
        list_init(core::ptr::addr_of_mut!((*thread_data).task_list));
        list_init(core::ptr::addr_of_mut!((*thread_data).timer_list));
    }

    thread_data
}
