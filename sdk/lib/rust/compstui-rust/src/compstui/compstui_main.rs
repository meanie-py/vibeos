use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_0,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub data: *mut ::core::ffi::c_void,
    pub next_free: *mut cps_data,
    pub ps: *mut propsheet,
    pub psp: *mut propsheetpage,
    pub psf: *mut propsheetfunc,
}

static mut compstui_hmod: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut handles: [cps_data; 4096] = [cps_data {
    type_: HANDLE_FREE,
    u: cps_data_u {
        data: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    },
}; 4096];

static mut first_free_handle: *mut cps_data = unsafe { &raw const handles as *mut cps_data };

static mut handles_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut handles_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut handles_cs_debug.ProcessLocksList,
            Blink: &raw mut handles_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut handles_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const handles_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

pub const HANDLE_FIRST: u32 = 0x43440001;

pub const HANDLE_FREE: i32 = 0;
pub const HANDLE_PROPSHEET: i32 = 1;
pub const HANDLE_PROPSHEETPAGE: i32 = 2;
pub const HANDLE_PROPSHEETFUNC: i32 = 3;

#[repr(C)]
#[derive(Copy, Clone)]
pub union PROPSHEETUI_INFO_HEADERAW_u1 {
    pub titleW: *mut WCHAR,
    pub titleA: *mut i8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union PROPSHEETUI_INFO_HEADERAW_u2 {
    pub hicon: HICON,
    pub icon_id: ULONG_PTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PROPSHEETUI_INFO_HEADERAW {
    pub size: WORD,
    pub flags: WORD,
    pub u1: PROPSHEETUI_INFO_HEADERAW_u1,
    pub parent: HWND,
    pub hinst: HINSTANCE,
    pub u2: PROPSHEETUI_INFO_HEADERAW_u2,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct propsheet {
    pub pages_cnt: i32,
    pub pages: [HANDLE; 100],
    pub funcs: list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct propsheetpage {
    pub hpsp: HPROPSHEETPAGE,
    pub dlg_proc: DLGPROC,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct propsheetfunc {
    pub entry: list,
    pub handle: HANDLE,
    pub func: PFNPROPSHEETUI,
    pub lparam: LPARAM,
    pub unicode: BOOL,
    pub user_data: ULONG_PTR,
    pub result: ULONG_PTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union cps_data_u {
    pub data: *mut core::ffi::c_void,
    pub next_free: *mut cps_data,
    pub ps: *mut propsheet,
    pub psp: *mut propsheetpage,
    pub psf: *mut propsheetfunc,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cps_data {
    pub type_: i32,
    pub u: cps_data_u,
}

unsafe extern "C" fn get_handle_data(handle: HANDLE) -> *mut cps_data {
    let mut ret: *mut cps_data;

    if (handle as ULONG_PTR) < (HANDLE_FIRST as _) || (handle as ULONG_PTR) >= (HANDLE_FIRST as ULONG_PTR + ARRAY_SIZE!(handles) as ULONG_PTR) {
        return core::ptr::null_mut();
    }

    ret = (core::ptr::addr_of_mut!(handles) as *mut cps_data).add(((handle as ULONG_PTR) - (HANDLE_FIRST as ULONG_PTR)) as usize);
    return if (*ret).type_ == HANDLE_FREE { core::ptr::null_mut() } else { ret };
}

unsafe extern "C" fn alloc_handle(cps_data: *mut *mut cps_data, type_: i32) -> HANDLE {
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    if type_ == HANDLE_PROPSHEET {
        data = calloc(
            (1 as usize) as _,
            (core::mem::size_of::<propsheet>()) as _,
        );
    } else if type_ == HANDLE_PROPSHEETPAGE {
        data = calloc(
            (1 as usize) as _,
            (core::mem::size_of::<propsheetpage>()) as _,
        );
    } else if type_ == HANDLE_PROPSHEETFUNC {
        data = calloc(
            (1 as usize) as _,
            (core::mem::size_of::<propsheetfunc>()) as _,
        );
    }

    if data.is_null() {
        return core::ptr::null_mut();
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(handles_cs));

    let handles_base: *mut cps_data = core::ptr::addr_of_mut!(handles) as *mut cps_data;
    if first_free_handle >= handles_base.add((ARRAY_SIZE!(handles)) as _) {
        LeaveCriticalSection(core::ptr::addr_of_mut!(handles_cs));
        FIXME!("out of handles\n");
        free(data);
        return core::ptr::null_mut();
    }

    *cps_data = first_free_handle;
    if !(**cps_data).u.next_free.is_null() {
        first_free_handle = (**cps_data).u.next_free;
    } else {
        first_free_handle = (*cps_data).offset(1 as isize);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(handles_cs));

    (**cps_data).type_ = type_;
    (**cps_data).u.data = data;
    return (HANDLE_FIRST as isize
        + (*cps_data).offset_from(handles_base) as isize) as HANDLE;
}

unsafe extern "C" fn free_handle(handle: HANDLE) {
    let data: *mut cps_data = get_handle_data(handle);

    if data.is_null() {
        return;
    }

    (*data).type_ = HANDLE_FREE;
    free((*data).u.data);

    EnterCriticalSection(core::ptr::addr_of_mut!(handles_cs));
    (*data).u.next_free = first_free_handle;
    first_free_handle = data;
    LeaveCriticalSection(core::ptr::addr_of_mut!(handles_cs));
}

unsafe extern "C" fn add_hpropsheetpage(mut hcps: HANDLE, mut hpsp: HPROPSHEETPAGE) -> HANDLE {
    let mut cps_data: *mut cps_data = get_handle_data(hcps);
    let mut cpsp_data: *mut cps_data = core::ptr::null_mut::<cps_data>();
    let mut ret: HANDLE = core::ptr::null_mut::<::core::ffi::c_void>();
    if cps_data.is_null() || hpsp.is_null() {
        return core::ptr::null_mut();
    }
    if (*cps_data).type_ as ::core::ffi::c_uint
        != HANDLE_PROPSHEET as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_FIXME!("unsupported handle type %d\n", (*cps_data).type_ as ::core::ffi::c_uint);
        return core::ptr::null_mut();
    }
    if (*(*cps_data).u.ps).pages_cnt as usize
        == ARRAY_SIZE!((*(*cps_data).u.ps).pages) as usize
    {
        return core::ptr::null_mut();
    }
    ret = alloc_handle(
        core::ptr::addr_of_mut!(cpsp_data),
        HANDLE_PROPSHEETPAGE as ::core::ffi::c_int,
    );
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    (*(*cpsp_data).u.psp).hpsp = hpsp;
    let fresh18 = (*(*cps_data).u.ps).pages_cnt;
    (*(*cps_data).u.ps).pages_cnt = (*(*cps_data).u.ps).pages_cnt + 1;
    (*(*cps_data).u.ps).pages[fresh18 as usize] = ret;
    return ret;
}

unsafe extern "C" fn add_propsheetfunc(
    mut hcps: HANDLE,
    mut func: PFNPROPSHEETUI,
    mut lparam: LPARAM,
    mut unicode: BOOL,
) -> HANDLE {
    let mut cps_data: *mut cps_data = get_handle_data(hcps);
    let mut cpsf_data: *mut cps_data = ::core::ptr::null_mut::<cps_data>();
    let mut info: PROPSHEETUI_INFO = ::core::mem::zeroed::<PROPSHEETUI_INFO>();
    let mut callback_info: PROPSHEETUI_INFO = ::core::mem::zeroed::<PROPSHEETUI_INFO>();
    let mut ret: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut lret: LONG = 0;

    if cps_data.is_null() || func.is_none() {
        return core::ptr::null_mut();
    }

    if (*cps_data).type_ as ::core::ffi::c_uint != (HANDLE_PROPSHEET as u32) {
        FIXME!("unsupported handle type %d\n", (*cps_data).type_ as ::core::ffi::c_uint);
        return core::ptr::null_mut();
    }

    ret = alloc_handle(&raw mut cpsf_data, HANDLE_PROPSHEETFUNC);
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    (*(*cpsf_data).u.psf).handle = ret;
    (*(*cpsf_data).u.psf).func = func;
    (*(*cpsf_data).u.psf).unicode = unicode;
    (*(*cpsf_data).u.psf).lparam = lparam;

    memset(
        &raw mut info as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<PROPSHEETUI_INFO>() as size_t,
    );
    info.cbSize = ::core::mem::size_of::<PROPSHEETUI_INFO>() as WORD;
    info.Version = PROPSHEETUI_INFO_VERSION as WORD;
    info.Flags = (if unicode != 0 {
        PSUIINFO_UNICODE
    } else {
        0
    }) as WORD;
    info.Reason = PROPSHEETUI_REASON_INIT as WORD;
    info.hComPropSheet = hcps;
    info.pfnComPropSheet =
        Some(cps_callback);
    info.lParamInit = lparam;

    callback_info = info;
    lret = (func.unwrap_unchecked())(&raw mut callback_info, lparam);
    (*(*cpsf_data).u.psf).user_data = callback_info.UserData;
    (*(*cpsf_data).u.psf).result = callback_info.Result;
    if lret <= 0 {
        callback_info = info;
        callback_info.Reason = PROPSHEETUI_REASON_DESTROY as WORD;
        callback_info.UserData = (*(*cpsf_data).u.psf).user_data;
        callback_info.Result = (*(*cpsf_data).u.psf).result;
        free_handle(ret);
        (func.unwrap_unchecked())(&raw mut callback_info, 0);
        return core::ptr::null_mut();
    }

    list_add_tail(
        &raw mut (*(*cps_data).u.ps).funcs,
        &raw mut (*(*cpsf_data).u.psf).entry,
    );
    return ret;
}

unsafe extern "C" fn add_propsheetpage(
    mut hcps: HANDLE,
    mut psp: *mut ::core::ffi::c_void,
    mut info: *mut PSPINFO,
    mut dlg_proc: DLGPROC,
    mut unicode: BOOL,
) -> HANDLE {
    let mut cps_data: *mut cps_data = get_handle_data(hcps);
    let mut cpsp_data: *mut cps_data = ::core::ptr::null_mut::<cps_data>();
    let mut hpsp: HPROPSHEETPAGE = ::core::ptr::null_mut::<HPROPSHEETPAGE__>();
    let mut ret: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();

    if cps_data.is_null() {
        return core::ptr::null_mut();
    }

    if (*cps_data).type_ != HANDLE_PROPSHEET {
        FIXME!(
            "unsupported handle type %d\n",
            (*cps_data).type_ as ::core::ffi::c_uint
        );
        return core::ptr::null_mut();
    }

    if (*(*cps_data).u.ps).pages_cnt
        == (ARRAY_SIZE!((*(*cps_data).u.ps).pages) as i32)
    {
        return core::ptr::null_mut();
    }

    ret = alloc_handle(core::ptr::addr_of_mut!(cpsp_data), HANDLE_PROPSHEETPAGE);
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*info).cbSize = core::mem::size_of::<PSPINFO>() as WORD;
    (*info).wReserved = 0;
    (*info).hComPropSheet = hcps;
    (*info).hCPSUIPage = ret;
    (*info).pfnComPropSheet =
        Some(cps_callback);

    if unicode != 0 {
        hpsp = CreatePropertySheetPageW(psp as *mut PROPSHEETPAGEW as LPCPROPSHEETPAGEW);
    } else {
        hpsp = CreatePropertySheetPageA(psp as *mut PROPSHEETPAGEA as LPCPROPSHEETPAGEA);
    }
    if hpsp.is_null() {
        free_handle(ret);
        return core::ptr::null_mut();
    }

    (*(*cpsp_data).u.psp).hpsp = hpsp;
    (*(*cpsp_data).u.psp).dlg_proc = dlg_proc;
    let fresh = (*(*cps_data).u.ps).pages_cnt;
    (*(*cps_data).u.ps).pages_cnt = fresh + 1;
    (*(*cps_data).u.ps).pages[fresh as usize] = ret;
    return ret;
}

unsafe extern "system" fn propsheetpage_dlg_procW(
    mut hwnd: HWND,
    mut msg: UINT,
    mut wparam: WPARAM,
    mut lparam: LPARAM,
) -> INT_PTR {
    if msg == WM_INITDIALOG as UINT {
        let mut psp: *mut PROPSHEETPAGEW = lparam as *mut PROPSHEETPAGEW;
        let mut info: *mut PSPINFO = (lparam as *mut BYTE)
            .offset((*psp).dwSize as isize)
            .offset(-(::core::mem::size_of::<PSPINFO>() as usize as isize))
            as *mut PSPINFO;
        let mut cpsp_data: *mut cps_data = get_handle_data((*info).hCPSUIPage);
        (*psp).dwSize -= ::core::mem::size_of::<PSPINFO>() as DWORD;
        (*psp).pfnDlgProc = (*(*cpsp_data).u.psp).dlg_proc;
        SetWindowLongPtrW(
            hwnd,
            DWLP_DLGPROC as ::core::ffi::c_int,
            ::core::mem::transmute::<DLGPROC, LONG_PTR>((*psp).pfnDlgProc),
        );
        return (*psp).pfnDlgProc.unwrap_unchecked()(hwnd, msg, wparam, lparam);
    }

    return FALSE as INT_PTR;
}

unsafe extern "C" fn add_propsheetpageW(mut hcps: HANDLE, mut psp: *mut PROPSHEETPAGEW) -> HANDLE {
    let mut psp_copy: *mut PROPSHEETPAGEW = core::ptr::null_mut::<PROPSHEETPAGEW>();
    let mut info: *mut PSPINFO = core::ptr::null_mut::<PSPINFO>();
    let mut ret: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    if psp.is_null() || ((*psp).dwSize as usize) < PROPSHEETPAGEW_V1_SIZE {
        return core::ptr::null_mut();
    }
    psp_copy = malloc(
        ((*psp).dwSize as usize).wrapping_add(core::mem::size_of::<PSPINFO>()),
    ) as *mut PROPSHEETPAGEW;
    if psp_copy.is_null() {
        return core::ptr::null_mut();
    }
    memcpy(
        psp_copy as *mut core::ffi::c_void,
        psp as *const core::ffi::c_void,
        (*psp).dwSize as usize,
    );
    (*psp_copy).dwSize = (*psp_copy)
        .dwSize
        .wrapping_add(core::mem::size_of::<PSPINFO>() as DWORD);
    (*psp_copy).pfnDlgProc = Some(propsheetpage_dlg_procW);
    info = (psp_copy as *mut BYTE).offset((*psp).dwSize as isize) as *mut PSPINFO;
    ret = add_propsheetpage(
        hcps,
        psp_copy as *mut core::ffi::c_void,
        info,
        (*psp).pfnDlgProc,
        (TRUE) as BOOL,
    );
    free(psp_copy as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "system" fn propsheetpage_dlg_procA(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> INT_PTR {
    if msg == WM_INITDIALOG {
        let psp: *mut PROPSHEETPAGEA = lparam as *mut PROPSHEETPAGEA;
        let info: *mut PSPINFO = (lparam as *mut BYTE)
            .offset((*psp).dwSize as isize)
            .offset(-(core::mem::size_of::<PSPINFO>() as isize))
            as *mut PSPINFO;
        let cpsp_data: *mut cps_data = get_handle_data((*info).hCPSUIPage);

        (*psp).dwSize -= core::mem::size_of::<PSPINFO>() as DWORD;
        (*psp).pfnDlgProc = (*(*cpsp_data).u.psp).dlg_proc;
        SetWindowLongPtrA(
            hwnd,
            DWLP_DLGPROC,
            (::core::mem::transmute::<DLGPROC, LONG_PTR>((*psp).pfnDlgProc)) as _,
        );
        return (*psp).pfnDlgProc.unwrap_unchecked()(hwnd, msg, wparam, lparam);
    }

    return FALSE as INT_PTR;
}

unsafe extern "C" fn add_propsheetpageA(hcps: HANDLE, psp: *mut PROPSHEETPAGEA) -> HANDLE {
    let mut psp_copy: *mut PROPSHEETPAGEA;
    let mut info: *mut PSPINFO;
    let mut ret: HANDLE;

    if psp.is_null() || ((*psp).dwSize as usize) < PROPSHEETPAGEW_V1_SIZE {
        return core::ptr::null_mut();
    }

    psp_copy = malloc(
        ((*psp).dwSize as usize).wrapping_add(core::mem::size_of::<PSPINFO>()),
    ) as *mut PROPSHEETPAGEA;
    if psp_copy.is_null() {
        return core::ptr::null_mut();
    }
    memcpy(
        psp_copy as *mut core::ffi::c_void,
        psp as *const core::ffi::c_void,
        (*psp).dwSize as usize,
    );
    (*psp_copy).dwSize = (*psp_copy)
        .dwSize
        .wrapping_add(core::mem::size_of::<PSPINFO>() as DWORD);
    (*psp_copy).pfnDlgProc = Some(propsheetpage_dlg_procA);

    info = (psp_copy as *mut BYTE).offset((*psp).dwSize as isize) as *mut PSPINFO;
    ret = add_propsheetpage(
        hcps,
        psp_copy as *mut core::ffi::c_void,
        info,
        (*psp).pfnDlgProc,
        (FALSE) as BOOL,
    );
    free(psp_copy as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "system" fn cps_callback(hcps: HANDLE, func: UINT, lparam1: LPARAM, lparam2: LPARAM) -> LONG_PTR {
    TRACE!("(%p, %u, %Ix, %Ix\n", hcps, func, lparam1, lparam2);

    match func {
        CPSFUNC_ADD_HPROPSHEETPAGE => {
            return add_hpropsheetpage(hcps, lparam1 as HPROPSHEETPAGE) as LONG_PTR;
        }
        CPSFUNC_ADD_PFNPROPSHEETUIA | CPSFUNC_ADD_PFNPROPSHEETUIW => {
            return add_propsheetfunc(
                hcps,
                core::mem::transmute::<LPARAM, PFNPROPSHEETUI>(lparam1),
                lparam2,
                (func == CPSFUNC_ADD_PFNPROPSHEETUIW) as BOOL,
            ) as LONG_PTR;
        }
        CPSFUNC_ADD_PROPSHEETPAGEA => {
            return add_propsheetpageA(hcps, lparam1 as *mut PROPSHEETPAGEA) as LONG_PTR;
        }
        CPSFUNC_ADD_PROPSHEETPAGEW => {
            return add_propsheetpageW(hcps, lparam1 as *mut PROPSHEETPAGEW) as LONG_PTR;
        }
        CPSFUNC_ADD_PCOMPROPSHEETUIA
        | CPSFUNC_ADD_PCOMPROPSHEETUIW
        | CPSFUNC_DELETE_HCOMPROPSHEET
        | CPSFUNC_SET_HSTARTPAGE
        | CPSFUNC_GET_PAGECOUNT
        | CPSFUNC_SET_RESULT
        | CPSFUNC_GET_HPSUIPAGES
        | CPSFUNC_LOAD_CPSUI_STRINGA
        | CPSFUNC_LOAD_CPSUI_STRINGW
        | CPSFUNC_LOAD_CPSUI_ICON
        | CPSFUNC_GET_PFNPROPSHEETUI_ICON
        | CPSFUNC_INSERT_PSUIPAGEA
        | CPSFUNC_INSERT_PSUIPAGEW
        | CPSFUNC_SET_PSUIPAGE_TITLEA
        | CPSFUNC_SET_PSUIPAGE_TITLEW
        | CPSFUNC_SET_PSUIPAGE_ICON
        | CPSFUNC_SET_DATABLOCK
        | CPSFUNC_QUERY_DATABLOCK
        | CPSFUNC_SET_DMPUB_HIDEBITS
        | CPSFUNC_IGNORE_CPSUI_PSN_APPLY
        | CPSFUNC_DO_APPLY_CPSUI
        | CPSFUNC_SET_FUSION_CONTEXT => {
            FIXME!("func not supported %d\n", func);
            return 0;
        }
        _ => {
            ERR!("unknown func: %d\n", func);
            return 0;
        }
    }
}

unsafe extern "C" fn create_property_sheetW(
    ps: *mut propsheet,
    header: *mut PROPSHEETUI_INFO_HEADERAW,
) -> LONG {
    let mut hpsp: [HPROPSHEETPAGE; 100] =
        [core::ptr::null_mut(); 100];
    let mut psh: PROPSHEETHEADERW = core::mem::zeroed();
    let mut title: [WCHAR; 256] = [0; 256];
    let mut ret: LONG_PTR;
    let mut i: core::ffi::c_int;
    let mut len: core::ffi::c_int;

    if (*ps).pages_cnt == 0 {
        return ERR_CPSUI_NO_PROPSHEETPAGE as LONG;
    }

    memset(
        core::ptr::addr_of_mut!(psh) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<PROPSHEETHEADERW>() as size_t,
    );
    psh.dwSize = core::mem::size_of::<PROPSHEETHEADERW>() as DWORD;
    if (*header).flags as core::ffi::c_int & (PSUIHDRF_NOAPPLYNOW as i32) != 0 {
        psh.dwFlags |= PSH_NOAPPLYNOW as DWORD;
    }
    psh.hwndParent = (*header).parent;
    psh.hInstance = (*header).hinst;
    psh.pszCaption = core::ptr::addr_of_mut!(title) as *mut WCHAR as LPCWSTR;

    if (*header).flags as core::ffi::c_int & (PSUIHDRF_USEHICON as i32) == 0
        && (*header).u2.icon_id == 0
    {
        (*header).u2.icon_id = IDI_CPSUI_OPTION as ULONG_PTR;
    }

    if (*header).flags as core::ffi::c_int & (PSUIHDRF_USEHICON as i32) != 0 {
        psh.dwFlags |= PSH_USEHICON as DWORD;
        psh.__bindgen_anon_1.hIcon = (*header).u2.hicon;
    } else if (*header).u2.icon_id >= IDI_CPSUI_ICONID_FIRST as ULONG_PTR
        && (*header).u2.icon_id <= IDI_CPSUI_ICONID_LAST as ULONG_PTR
    {
        FIXME!(
            "icon not implemented: %Id\n",
            (*header).u2.icon_id
        );
    } else {
        psh.dwFlags |= PSH_USEICONID as DWORD;
        psh.__bindgen_anon_1.pszIcon =
            (*header).u2.icon_id as *mut WCHAR as LPCWSTR;
    }

    if !(*header).u1.titleW.is_null() {
        wcscpy_s(
            core::ptr::addr_of_mut!(title) as *mut WCHAR,
            ARRAY_SIZE!(title) as size_t,
            (*header).u1.titleW,
        );
    } else {
        LoadStringW(
            compstui_hmod as HINSTANCE,
            IDS_CPSUI_OPTIONS as UINT,
            core::ptr::addr_of_mut!(title) as *mut WCHAR,
            ARRAY_SIZE!(title) as core::ffi::c_int,
        );
    }

    if (*header).flags as core::ffi::c_int & (PSUIHDRF_DEFTITLE as i32) != 0
        && ((*header).u1.titleW.is_null()
            || (*header).flags as core::ffi::c_int & (PSUIHDRF_EXACT_PTITLE as i32) == 0)
    {
        len = wcslen(core::ptr::addr_of_mut!(title) as *mut WCHAR)
            as core::ffi::c_int;
        if (len as usize) < (ARRAY_SIZE!(title) as usize).wrapping_sub(1 as usize)
        {
            let fresh15 = len;
            len = len + 1;
            title[fresh15 as usize] = ' ' as WCHAR;
            LoadStringW(
                compstui_hmod as HINSTANCE,
                IDS_CPSUI_DEFAULT as UINT,
                (core::ptr::addr_of_mut!(title) as *mut WCHAR).offset(len as isize),
                (ARRAY_SIZE!(title) as core::ffi::c_int) - len,
            );
        }
    }

    if (*header).flags as core::ffi::c_int & (PSUIHDRF_PROPTITLE as i32) != 0
        && ((*header).u1.titleW.is_null()
            || (*header).flags as core::ffi::c_int & (PSUIHDRF_EXACT_PTITLE as i32) == 0)
    {
        len = wcslen(core::ptr::addr_of_mut!(title) as *mut WCHAR)
            as core::ffi::c_int;
        if (len as usize) < (ARRAY_SIZE!(title) as usize).wrapping_sub(1 as usize)
        {
            let fresh16 = len;
            len = len + 1;
            title[fresh16 as usize] = ' ' as WCHAR;
            LoadStringW(
                compstui_hmod as HINSTANCE,
                IDS_CPSUI_PROPERTIES as UINT,
                (core::ptr::addr_of_mut!(title) as *mut WCHAR).offset(len as isize),
                (ARRAY_SIZE!(title) as core::ffi::c_int) - len,
            );
        }
    }

    psh.nPages = (*ps).pages_cnt as UINT;
    psh.__bindgen_anon_3.phpage = core::ptr::addr_of_mut!(hpsp) as *mut HPROPSHEETPAGE;
    i = 0 as core::ffi::c_int;
    while i < (*ps).pages_cnt {
        hpsp[i as usize] = (*(*get_handle_data((*ps).pages[i as usize])).u.psp)
            .hpsp;
        i += 1;
    }

    ret = PropertySheetW(core::ptr::addr_of_mut!(psh) as LPCPROPSHEETHEADERW) as LONG_PTR;

    match ret {
        v if v == -1 => return ERR_CPSUI_GETLASTERROR as LONG,
        v if v == ID_PSREBOOTSYSTEM as LONG_PTR => return CPSUI_REBOOTSYSTEM as LONG,
        v if v == ID_PSRESTARTWINDOWS as LONG_PTR => return CPSUI_RESTARTWINDOWS as LONG,
        _ => return CPSUI_OK as LONG,
    };
}
unsafe extern "C" fn create_prop_dlg(
    hwnd: HWND,
    callback: PFNPROPSHEETUI,
    lparam: LPARAM,
    res: *mut DWORD,
    unicode: BOOL,
) -> LONG {
    let mut info: PROPSHEETUI_INFO = core::mem::zeroed();
    let mut callback_info: PROPSHEETUI_INFO = core::mem::zeroed();
    let mut header: PROPSHEETUI_INFO_HEADERAW = core::mem::zeroed();
    let mut cps_data: *mut cps_data = core::ptr::null_mut();
    let mut cps_handle: HANDLE = core::ptr::null_mut();
    let mut ret: LONG = 0;
    let mut i: i32 = 0;

    if callback.is_none() || {
        cps_handle = alloc_handle(&raw mut cps_data, HANDLE_PROPSHEET);
        cps_handle.is_null()
    } {
        SetLastError(0);
        return ERR_CPSUI_GETLASTERROR;
    }
    list_init(&raw mut (*(*cps_data).u.ps).funcs);

    memset(
        &raw mut info as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<PROPSHEETUI_INFO>() as size_t,
    );
    info.cbSize = core::mem::size_of::<PROPSHEETUI_INFO>() as WORD;
    info.lParamInit = lparam;
    callback_info = info;
    callback_info.Reason = PROPSHEETUI_REASON_BEFORE_INIT as WORD;
    callback.unwrap_unchecked()(&raw mut callback_info, lparam);

    info.Version = PROPSHEETUI_INFO_VERSION as WORD;
    info.Flags = (if unicode != 0 {
        PSUIINFO_UNICODE
    } else {
        0
    }) as WORD;
    info.hComPropSheet = cps_handle;
    info.pfnComPropSheet =
        Some(cps_callback);
    callback_info = info;
    callback_info.Reason = PROPSHEETUI_REASON_INIT as WORD;
    ret = callback.unwrap_unchecked()(&raw mut callback_info, lparam);
    info.UserData = callback_info.UserData;
    info.Result = callback_info.Result;

    'quit: {
        if ret <= 0 {
            ret = ERR_CPSUI_GETLASTERROR;
            break 'quit;
        }

        memset(
            &raw mut header as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<PROPSHEETUI_INFO_HEADERAW>() as size_t,
        );
        header.size = core::mem::size_of::<PROPSHEETUI_INFO_HEADERAW>() as WORD;
        header.parent = hwnd;
        callback_info = info;
        callback_info.Reason = PROPSHEETUI_REASON_GET_INFO_HEADER as WORD;
        ret = callback.unwrap_unchecked()(
            &raw mut callback_info,
            &raw mut header as LPARAM,
        );
        info.UserData = callback_info.UserData;
        info.Result = callback_info.Result;
        if ret <= 0 {
            ret = ERR_CPSUI_GETLASTERROR;
            break 'quit;
        }

        ret = create_property_sheetW((*cps_data).u.ps, &raw mut header);
    }

    // destroy:
    info.Reason = PROPSHEETUI_REASON_DESTROY as WORD;
    while list_empty(&raw mut (*(*cps_data).u.ps).funcs) == 0 {
        let mut func: *mut propsheetfunc = (list_head(
            &raw mut (*(*cps_data).u.ps).funcs,
        ) as *mut u8)
            .sub(core::mem::offset_of!(propsheetfunc, entry))
            as *mut propsheetfunc;

        list_remove(&raw mut (*func).entry);

        callback_info = info;
        callback_info.Flags = (if (*func).unicode != 0 {
            PSUIINFO_UNICODE
        } else {
            0
        }) as WORD;
        callback_info.lParamInit = (*func).lparam;
        callback_info.UserData = (*func).user_data;
        callback_info.Result = (*func).result;
        (*func).func.unwrap_unchecked()(
            &raw mut callback_info,
            (if ret <= 0 {
                0
            } else {
                0x100
            }) as LPARAM,
        );
        free_handle((*func).handle);
    }

    callback_info = info;
    callback.unwrap_unchecked()(
        &raw mut callback_info,
        (if ret <= 0 {
            0
        } else {
            0x100
        }) as LPARAM,
    );

    i = 0;
    while i < (*(*cps_data).u.ps).pages_cnt {
        free_handle((*(*cps_data).u.ps).pages[i as usize]);
        i += 1;
    }
    free_handle(cps_handle);

    if !res.is_null() {
        *res = callback_info.Result as DWORD;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CommonPropertySheetUIA(
    hWnd: HWND,
    pfnPropSheetUI: PFNPROPSHEETUI,
    lparam: LPARAM,
    pResult: LPDWORD,
) -> LONG {
    FIXME!("(%p, %p, 0x%Ix, %p)\n", hWnd, pfnPropSheetUI, lparam, pResult);
    (CPSUI_CANCEL as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CommonPropertySheetUIW(hwnd: HWND, callback: PFNPROPSHEETUI, lparam: LPARAM, res: LPDWORD) -> LONG {
    TRACE!("(%p, %p, 0x%Ix, %p)\n", hwnd, callback, lparam, res);
    return create_prop_dlg(hwnd, callback, lparam, res as *mut DWORD, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn GetCPSUIUserData(hDlg: HWND) -> ULONG_PTR {
    FIXME!("(%p): stub\n", hDlg);
    0
}

#[no_mangle]
pub unsafe extern "system" fn SetCPSUIUserData(hDlg: HWND, UserData: ULONG_PTR) -> BOOL {
    FIXME!("(%p, %08Ix): stub\n", hDlg, UserData);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, reserved: *mut core::ffi::c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH as DWORD {
        compstui_hmod = hinst as HMODULE;
    }
    return (TRUE) as BOOL;
}
