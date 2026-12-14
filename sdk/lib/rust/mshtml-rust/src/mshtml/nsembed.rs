use crate::mshtml::mutation::init_mutation;
use crate::mshtml::htmlnode::init_node_cc;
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

pub static GECKO_VERSION: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"2.40\0") };

pub const NS_WEBBROWSER_CONTRACTID: [::core::ffi::c_char; 46] = unsafe {
    ::core::mem::transmute::<[u8; 46], [::core::ffi::c_char; 46]>(
        *b"@mozilla.org/embedding/browser/nsWebBrowser;1\0",
    )
};

pub const NS_COMMANDPARAMS_CONTRACTID: [::core::ffi::c_char; 40] = unsafe {
    ::core::mem::transmute::<[u8; 40], [::core::ffi::c_char; 40]>(
        *b"@mozilla.org/embedcomp/command-params;1\0",
    )
};

pub const NS_HTMLSERIALIZER_CONTRACTID: [::core::ffi::c_char; 59] = unsafe {
    ::core::mem::transmute::<[u8; 59], [::core::ffi::c_char; 59]>(
        *b"@mozilla.org/layout/contentserializer;1?mimetype=text/html\0",
    )
};

pub const NS_EDITORCONTROLLER_CONTRACTID: [::core::ffi::c_char; 39] = unsafe {
    ::core::mem::transmute::<[u8; 39], [::core::ffi::c_char; 39]>(
        *b"@mozilla.org/editor/editorcontroller;1\0",
    )
};

pub const NS_PREFERENCES_CONTRACTID: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"@mozilla.org/preferences;1\0")
};

pub const NS_VARIANT_CONTRACTID: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"@mozilla.org/variant;1\0")
};

pub const NS_CATEGORYMANAGER_CONTRACTID: [::core::ffi::c_char; 31] = unsafe {
    ::core::mem::transmute::<[u8; 31], [::core::ffi::c_char; 31]>(
        *b"@mozilla.org/categorymanager;1\0",
    )
};

pub const NS_XMLHTTPREQUEST_CONTRACTID: [::core::ffi::c_char; 40] = unsafe {
    ::core::mem::transmute::<[u8; 40], [::core::ffi::c_char; 40]>(
        *b"@mozilla.org/xmlextras/xmlhttprequest;1\0",
    )
};

pub const NS_SCRIPTSECURITYMANAGER_CONTRACTID: [::core::ffi::c_char; 37] = unsafe {
    ::core::mem::transmute::<[u8; 37], [::core::ffi::c_char; 37]>(
        *b"@mozilla.org/scriptsecuritymanager;1\0",
    )
};

static mut NS_InitXPCOM2: Option<
    unsafe extern "C" fn(
        *mut *mut nsIServiceManager,
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
    ) -> nsresult,
> = None;

static mut NS_ShutdownXPCOM: Option<unsafe extern "C" fn(*mut nsIServiceManager) -> nsresult> =
    None;

static mut NS_GetComponentRegistrar: Option<
    unsafe extern "C" fn(*mut *mut nsIComponentRegistrar) -> nsresult,
> = None;

static mut NS_StringContainerInit2: Option<
    unsafe extern "C" fn(*mut nsStringContainer, *const PRUnichar, PRUint32, PRUint32) -> nsresult,
> = None;

static mut NS_CStringContainerInit2: Option<
    unsafe extern "C" fn(
        *mut nsCStringContainer,
        *const ::core::ffi::c_char,
        PRUint32,
        PRUint32,
    ) -> nsresult,
> = None;

static mut NS_StringContainerFinish: Option<
    unsafe extern "C" fn(*mut nsStringContainer) -> nsresult,
> = None;

static mut NS_CStringContainerFinish: Option<
    unsafe extern "C" fn(*mut nsCStringContainer) -> nsresult,
> = None;

static mut NS_StringSetData: Option<
    unsafe extern "C" fn(*mut nsAString, *const PRUnichar, PRUint32) -> nsresult,
> = None;

static mut NS_CStringSetData: Option<
    unsafe extern "C" fn(*mut nsACString, *const ::core::ffi::c_char, PRUint32) -> nsresult,
> = None;

static mut NS_NewLocalFile: Option<
    unsafe extern "C" fn(*const nsAString, cpp_bool, *mut *mut nsIFile) -> nsresult,
> = None;

static mut NS_StringGetData: Option<
    unsafe extern "C" fn(*const nsAString, *mut *const PRUnichar, *mut cpp_bool) -> PRUint32,
> = None;

static mut NS_CStringGetData: Option<
    unsafe extern "C" fn(
        *const nsACString,
        *mut *const ::core::ffi::c_char,
        *mut cpp_bool,
    ) -> PRUint32,
> = None;

static mut NS_Alloc: Option<unsafe extern "C" fn(SIZE_T) -> *mut ::core::ffi::c_void> = None;

static mut NS_Free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()> = None;

static mut xul_handle: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut pServMgr: *mut nsIServiceManager =
    ::core::ptr::null::<nsIServiceManager>() as *mut nsIServiceManager;

static mut pCompMgr: *mut nsIComponentManager =
    ::core::ptr::null::<nsIComponentManager>() as *mut nsIComponentManager;

static mut cat_mgr: *mut nsICategoryManager =
    ::core::ptr::null::<nsICategoryManager>() as *mut nsICategoryManager;

static mut plugin_directory: *mut nsIFile = ::core::ptr::null::<nsIFile>() as *mut nsIFile;

static mut profile_directory: *mut nsIFile = ::core::ptr::null::<nsIFile>() as *mut nsIFile;

static mut wszNsContainer: [WCHAR; 12] = [
    'N' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut nscontainer_class: ATOM = 0;

static mut gecko_path: [WCHAR; 260] = [0; 260];

static mut gecko_path_len: ::core::ffi::c_uint = 0;

static mut nsDirectoryServiceProvider2: nsIDirectoryServiceProvider2 = unsafe {
    nsIDirectoryServiceProvider2 {
        lpVtbl: &raw const nsDirectoryServiceProvider2Vtbl,
    }
};

static mut cs_load_gecko_dbg: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cs_load_gecko,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut cs_load_gecko_dbg.ProcessLocksList,
            Blink: &raw mut cs_load_gecko_dbg.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut cs_load_gecko: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const cs_load_gecko_dbg as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as LONG),
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

// WINE_DECLARE_DEBUG_CHANNEL(gecko);
// (debug channel declaration macro: no Rust declaration emitted)

pub const NS_APPSTARTUPNOTIFIER_CONTRACTID: &[u8] = b"@mozilla.org/embedcomp/appstartup-notifier;1\0";

pub const PR_UINT32_MAX: u32 = 0xffffffff;

pub const NS_STRING_CONTAINER_INIT_DEPEND: u32 = 0x0002;

pub const NS_CSTRING_CONTAINER_INIT_DEPEND: u32 = 0x0002;

pub type PRUint32 = UINT32;

// xul_handle: defined exactly by c2rust's file-scope data -- do not emit it
// pServMgr: defined exactly by c2rust's file-scope data -- do not emit it
// pCompMgr: defined exactly by c2rust's file-scope data -- do not emit it

// wszNsContainer: defined exactly by c2rust's file-scope data -- do not emit it

#[repr(C)]
#[derive(Copy, Clone)]
pub struct nsSingletonEnumerator {
    pub nsISimpleEnumerator_iface: nsISimpleEnumerator,
    pub ref_: LONG,
    pub value: *mut nsISupports,
}

pub type PnsSingletonEnumerator = *mut nsSingletonEnumerator;

// nsSingletonEnumeratorVtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsDirectoryServiceProvider2Vtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsDirectoryServiceProvider2: defined exactly by c2rust's file-scope data -- do not emit it

// install_wine_gecko: function definition, emitted separately

// cs_load_gecko_dbg: defined exactly by c2rust's file-scope data -- do not emit it
// cs_load_gecko: defined exactly by c2rust's file-scope data -- do not emit it

#[repr(C)]
#[derive(Copy, Clone)]
pub struct nsWeakReference {
    pub nsIWeakReference_iface: nsIWeakReference,

    pub ref_: LONG,

    pub nscontainer: *mut NSContainer,
}

pub type PnsWeakReference = *mut nsWeakReference;

// nsWeakReferenceVtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsWebBrowserChromeVtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsContextMenuListenerVtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsURIContentListenerVtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsEmbeddingSiteWindowVtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsTooltipListenerVtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsInterfaceRequestorVtbl: static const vtable, generated by vtbl_gen.py -- skipped
// nsSupportsWeakReferenceVtbl: static const vtable, generated by vtbl_gen.py -- skipped
#[no_mangle]
pub unsafe extern "C" fn create_nsfile(path: *const PRUnichar, ret: *mut *mut nsIFile) -> nsresult {
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), path);
    nsres = (NS_NewLocalFile.unwrap_unchecked())(core::ptr::addr_of_mut!(str), (FALSE as u8), ret);
    nsAString_Finish(core::ptr::addr_of_mut!(str));

    if NS_FAILED!(nsres) {
        WARN!("NS_NewLocalFile failed: %08x\n", nsres);
    }
    return nsres;
}

unsafe extern "system" fn nsSingletonEnumerator_QueryInterface(iface: *mut nsISimpleEnumerator, riid: nsIIDRef, ppv: *mut *mut core::ffi::c_void) -> nsresult {
    let This: *mut nsSingletonEnumerator = impl_from_nsISimpleEnumerator(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).nsISimpleEnumerator_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsISimpleEnumerator), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).nsISimpleEnumerator_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return NS_NOINTERFACE;
    }

    nsISupports_AddRef(*ppv as *mut nsISupports);
    return NS_OK;
}

unsafe extern "system" fn nsSingletonEnumerator_AddRef(iface: *mut nsISimpleEnumerator) -> nsrefcnt {
    let This: *mut nsSingletonEnumerator = impl_from_nsISimpleEnumerator(iface);
    let mut ref_0: nsrefcnt = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as nsrefcnt;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn nsSingletonEnumerator_Release(iface: *mut nsISimpleEnumerator) -> nsrefcnt {
    let mut This: *mut nsSingletonEnumerator = impl_from_nsISimpleEnumerator(iface);
    let mut ref_0: nsrefcnt = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as nsrefcnt;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        TRACE!("(%p) ref=%d\n", This, ref_0);
    }
    if ref_0 == 0 {
        if !(*This).value.is_null() {
            nsISupports_Release((*This).value);
        }
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}
unsafe extern "system" fn nsSingletonEnumerator_HasMoreElements(
    mut iface: *mut nsISimpleEnumerator,
    mut _retval: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsSingletonEnumerator = impl_from_nsISimpleEnumerator(iface);

    *_retval = (((*This).value) != core::ptr::null_mut::<nsISupports>()) as i32 as cpp_bool;
    return NS_OK;
}

unsafe extern "system" fn nsSingletonEnumerator_GetNext(iface: *mut nsISimpleEnumerator, _retval: *mut *mut nsISupports) -> nsresult {
    let mut This: *mut nsSingletonEnumerator = impl_from_nsISimpleEnumerator(iface);

    if (*This).value.is_null() {
        return NS_ERROR_UNEXPECTED;
    }

    *_retval = (*This).value;
    (*This).value = core::ptr::null_mut();
    return NS_OK;
}

unsafe extern "C" fn create_singleton_enumerator(value: *mut nsISupports) -> *mut nsISimpleEnumerator {
    let mut ret: *mut nsSingletonEnumerator;

    ret = heap_alloc(core::mem::size_of::<nsSingletonEnumerator>()) as *mut nsSingletonEnumerator;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).nsISimpleEnumerator_iface.lpVtbl = core::ptr::addr_of!(nsSingletonEnumeratorVtbl);
    (*ret).ref_ = 1;

    if !value.is_null() {
        nsISupports_AddRef(value);
    }
    (*ret).value = value;
    core::ptr::addr_of_mut!((*ret).nsISimpleEnumerator_iface)
}

unsafe extern "system" fn nsDirectoryServiceProvider2_QueryInterface(iface: *mut nsIDirectoryServiceProvider2, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *result = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIDirectoryServiceProvider), riid) != false {
        *result = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIDirectoryServiceProvider2), riid) != false {
        *result = iface as *mut core::ffi::c_void;
    } else {
        WARN!("(%s %p)\n", debugstr_guid(riid), result);
        *result = core::ptr::null_mut();
        return NS_NOINTERFACE;
    }

    nsISupports_AddRef(*result as *mut nsISupports);
    return NS_OK;
}

unsafe extern "system" fn nsDirectoryServiceProvider2_AddRef(
    iface: *mut nsIDirectoryServiceProvider2,
) -> nsrefcnt {
    2
}

unsafe extern "system" fn nsDirectoryServiceProvider2_Release(
    iface: *mut nsIDirectoryServiceProvider2,
) -> nsrefcnt {
    1
}

unsafe extern "C" fn create_profile_directory() -> nsresult {
    static mut wine_geckoW: [WCHAR; 12] = [
    0x005Cu16, 0x0077, 0x0069, 0x006E, 0x0065, 0x005F, 0x0067, 0x0065, 0x0063, 0x006B,
    0x006F, 0x0000,
];

    let mut path: [WCHAR; (MAX_PATH + (core::mem::size_of::<[u16; 12]>() / core::mem::size_of::<WCHAR>()) as u32) as _] = [0; (MAX_PATH + (core::mem::size_of::<[u16; 12]>() / core::mem::size_of::<WCHAR>()) as u32) as _];
    let mut exists: cpp_bool = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    hres = SHGetFolderPathW(
        core::ptr::null_mut(),
        (CSIDL_APPDATA as i32),
        core::ptr::null_mut(),
        SHGFP_TYPE_CURRENT,
        path.as_mut_ptr(),
    );
    if hres < 0 {
        ERR!("SHGetFolderPath failed: %08x\n", hres);
        return NS_ERROR_FAILURE;
    }

    strcatW!(path.as_mut_ptr(), core::ptr::addr_of!(wine_geckoW) as *const WCHAR);
    nsres = create_nsfile(path.as_mut_ptr(), core::ptr::addr_of_mut!(profile_directory));
    if NS_FAILED!(nsres) {
        return nsres;
    }

    nsres = nsIFile_Exists(profile_directory, core::ptr::addr_of_mut!(exists));
    if NS_FAILED!(nsres) {
        ERR!("Exists failed: %08x\n", nsres);
        return nsres;
    }

    if exists == 0 {
        nsres = nsIFile_Create(profile_directory, 1, 0o700);
        if NS_FAILED!(nsres) {
            ERR!("Create failed: %08x\n", nsres);
        }
    }

    return nsres;
}

unsafe extern "system" fn nsDirectoryServiceProvider2_GetFile(
    iface: *mut nsIDirectoryServiceProvider2,
    prop: *const i8,
    persistent: *mut cpp_bool,
    _retval: *mut *mut nsIFile,
) -> nsresult {
    if strcmp(prop, b"ProfD\0".as_ptr() as *const i8) == 0 {
        if profile_directory.is_null() {
            let mut nsres: nsresult = 0;

            nsres = create_profile_directory();
            if NS_FAILED!(nsres) {
                return nsres;
            }
        }

        assert!(!profile_directory.is_null());
        return nsIFile_Clone(profile_directory, _retval);
    }

    *_retval = core::ptr::null_mut();
    return NS_ERROR_FAILURE;
}

unsafe extern "system" fn nsDirectoryServiceProvider2_GetFiles(iface: *mut nsIDirectoryServiceProvider2, prop: *const i8, _retval: *mut *mut nsISimpleEnumerator) -> nsresult {
    if strcmp(prop, b"APluginsDL\0".as_ptr() as *const i8) == 0 {
        let mut plugin_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut file: *mut nsIFile = core::ptr::null_mut::<nsIFile>();
        let mut len: i32 = 0;
        let mut nsres: nsresult;
        if plugin_directory.is_null() {
            static gecko_pluginW: [u16; 14] = [
    0x005Cu16, 0x0067, 0x0065, 0x0063, 0x006B, 0x006F, 0x005C, 0x0070, 0x006C, 0x0075,
    0x0067, 0x0069, 0x006E, 0x0000,
];

            len = GetSystemDirectoryW(plugin_path.as_mut_ptr() as LPWSTR, ((core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as usize).wrapping_sub(core::mem::size_of::<[WCHAR; 14]>() as usize)).wrapping_div(core::mem::size_of::<WCHAR>() as usize).wrapping_add(1 as usize) as UINT) as i32;
            if len == 0 {
                return NS_ERROR_UNEXPECTED;
            }

            strcpyW!((plugin_path.as_mut_ptr()).offset(len as isize), gecko_pluginW.as_ptr());
            nsres = create_nsfile(plugin_path.as_mut_ptr(), core::ptr::addr_of_mut!(plugin_directory));
            if NS_FAILED!(nsres) {
                *_retval = core::ptr::null_mut::<nsISimpleEnumerator>();
                return nsres;
            }
        }

        nsres = nsIFile_Clone(plugin_directory, core::ptr::addr_of_mut!(file));
        if NS_FAILED!(nsres) {
            return nsres;
        }

        *_retval = create_singleton_enumerator(file as *mut nsISupports);
        nsIFile_Release(file);
        if (*_retval).is_null() {
            return NS_ERROR_OUT_OF_MEMORY;
        }

        return NS_OK;
    }

    *_retval = core::ptr::null_mut::<nsISimpleEnumerator>();
    return NS_ERROR_FAILURE;
}

unsafe extern "system" fn nsembed_proc(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut This: *mut NSContainer;
    let mut nsres: nsresult;

    static wszTHIS: [u16; 5] = [0x0054u16, 0x0048, 0x0049, 0x0053, 0x0000];

    if msg == WM_CREATE {
        This = *(lParam as *mut *mut NSContainer);
        SetPropW(hwnd, core::ptr::addr_of!(wszTHIS) as LPCWSTR, This as HANDLE);
    } else {
        This = GetPropW(hwnd, core::ptr::addr_of!(wszTHIS) as LPCWSTR) as *mut NSContainer;
    }

    match msg {
        m if m == WM_SIZE => {
            TRACE!("(%p)->(WM_SIZE)\n", This);

            nsres = nsIBaseWindow_SetSize(
                (*This).window,
                LOWORD!(lParam) as LONG,
                HIWORD!(lParam) as LONG,
                (TRUE) as cpp_bool,
            );
            if NS_FAILED!(nsres) {
                WARN!("SetSize failed: %08x\n", nsres);
            }
        }
        m if m == WM_PARENTNOTIFY => {
            TRACE!("WM_PARENTNOTIFY %x\n", wParam as u32);

            match wParam {
                w if w == WM_LBUTTONDOWN as WPARAM || w == WM_RBUTTONDOWN as WPARAM => {
                    nsIWebBrowserFocus_Activate((*This).focus);
                }
                _ => {}
            }
        }
        _ => {}
    }

    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

unsafe extern "C" fn register_nscontainer_class() {
    static mut wndclass: WNDCLASSEXW = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as UINT,
        style: CS_DBLCLKS as UINT,
        lpfnWndProc: Some(nsembed_proc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT),
        cbClsExtra: 0 as ::core::ffi::c_int,
        cbWndExtra: 0 as ::core::ffi::c_int,
        hInstance: core::ptr::null_mut(),
        hIcon: core::ptr::null_mut(),
        hCursor: core::ptr::null_mut(),
        hbrBackground: core::ptr::null_mut(),
        lpszMenuName: core::ptr::null(),
        lpszClassName: core::ptr::addr_of!(wszNsContainer) as LPCWSTR,
        hIconSm: core::ptr::null_mut(),
    };
    wndclass.hInstance = hInst;
    nscontainer_class = RegisterClassExW(core::ptr::addr_of_mut!(wndclass));
}

unsafe extern "C" fn set_environment(gre_path: LPCWSTR) {
    let mut len: usize;
    let mut gre_path_len: usize;
    let mut debug_level: c_int = 0;
    let mut path: *mut WCHAR;
    let mut buf: [WCHAR; 20] = [0; 20];
    let mut ptr: *const WCHAR;

    #[allow(non_upper_case_globals)]
    static pathW: [WCHAR; 5] = [0x0050u16, 0x0041, 0x0054, 0x0048, 0x0000];
    #[allow(non_upper_case_globals)]
    static warnW: [WCHAR; 5] = [0x0077u16, 0x0061, 0x0072, 0x006E, 0x0000];
    #[allow(non_upper_case_globals)]
    static xpcom_debug_breakW: [WCHAR; 18] = [
    0x0058u16, 0x0050, 0x0043, 0x004F, 0x004D, 0x005F, 0x0044, 0x0045, 0x0042, 0x0055,
    0x0047, 0x005F, 0x0042, 0x0052, 0x0045, 0x0041, 0x004B, 0x0000,
];
    #[allow(non_upper_case_globals)]
    static nspr_log_modulesW: [WCHAR; 17] = [
    0x004Eu16, 0x0053, 0x0050, 0x0052, 0x005F, 0x004C, 0x004F, 0x0047, 0x005F, 0x004D,
    0x004F, 0x0044, 0x0055, 0x004C, 0x0045, 0x0053, 0x0000,
];
    #[allow(non_upper_case_globals)]
    static debug_formatW: [WCHAR; 7] = [0x0061u16, 0x006C, 0x006C, 0x003A, 0x0025, 0x0064, 0x0000];

    SetEnvironmentVariableW(
        core::ptr::addr_of!(xpcom_debug_breakW) as LPCWSTR,
        core::ptr::addr_of!(warnW) as LPCWSTR,
    );

    if TRACE_ON!(__wine_dbch_gecko) != 0 {
        debug_level = 5;
    } else if WARN_ON!(__wine_dbch_gecko) != 0 {
        debug_level = 3;
    } else if ERR_ON!(__wine_dbch_gecko) != 0 {
        debug_level = 2;
    }

    sprintfW(
        core::ptr::addr_of_mut!(buf) as *mut WCHAR,
        core::ptr::addr_of!(debug_formatW) as LPCWSTR,
        debug_level,
    );
    SetEnvironmentVariableW(
        core::ptr::addr_of!(nspr_log_modulesW) as LPCWSTR,
        core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
    );

    len = GetEnvironmentVariableW(
        core::ptr::addr_of!(pathW) as LPCWSTR,
        core::ptr::null_mut::<WCHAR>(),
        0 as DWORD,
    ) as usize;
    gre_path_len = strlenW(gre_path) as usize;
    path = heap_alloc(
        ((len + gre_path_len + 1) * core::mem::size_of::<WCHAR>()) as usize,
    ) as *mut WCHAR;
    if path.is_null() {
        return;
    }
    GetEnvironmentVariableW(
        core::ptr::addr_of!(pathW) as LPCWSTR,
        path as LPWSTR,
        len as DWORD,
    );

    /* We have to modify PATH as xul.dll loads other DLLs from this directory. */
    ptr = strstrW!(path, gre_path) as *const WCHAR;
    if ptr.is_null()
        || (ptr > path as *const WCHAR
            && *ptr.offset(-(1 as isize)) != ';' as WCHAR)
        || (*ptr.add(gre_path_len) != 0 && *ptr.add(gre_path_len) != ';' as WCHAR)
    {
        if len != 0 {
            *path.add(len - 1) = ';' as WCHAR;
        }
        strcpyW!(path.add(len), gre_path);
        SetEnvironmentVariableW(
            core::ptr::addr_of!(pathW) as LPCWSTR,
            path as LPCWSTR,
        );
    }
    heap_free(path as *mut core::ffi::c_void);
}

unsafe extern "C" fn load_xul(gre_path: *const PRUnichar) -> BOOL {
    static xul_dllW: [WCHAR; 9] = [0x005Cu16, 0x0078, 0x0075, 0x006C, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
    let mut file_name: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    strcpyW!(file_name.as_mut_ptr(), gre_path);
    strcatW!(file_name.as_mut_ptr(), xul_dllW.as_ptr());

    set_environment(gre_path);

    xul_handle = LoadLibraryExW(file_name.as_ptr(), core::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH);
    if xul_handle.is_null() {
        WARN!("Could not load XUL: %d\n", GetLastError());
        return (FALSE) as BOOL;
    }

    NS_InitXPCOM2 = core::mem::transmute(GetProcAddress(xul_handle, b"NS_InitXPCOM2\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_InitXPCOM2.is_none() {
        ERR!("Could not GetProcAddress(NS_InitXPCOM2) failed\n");
    }

    NS_ShutdownXPCOM = core::mem::transmute(GetProcAddress(xul_handle, b"NS_ShutdownXPCOM\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_ShutdownXPCOM.is_none() {
        ERR!("Could not GetProcAddress(NS_ShutdownXPCOM) failed\n");
    }

    NS_GetComponentRegistrar = core::mem::transmute(GetProcAddress(xul_handle, b"NS_GetComponentRegistrar\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_GetComponentRegistrar.is_none() {
        ERR!("Could not GetProcAddress(NS_GetComponentRegistrar) failed\n");
    }

    NS_StringContainerInit2 = core::mem::transmute(GetProcAddress(xul_handle, b"NS_StringContainerInit2\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_StringContainerInit2.is_none() {
        ERR!("Could not GetProcAddress(NS_StringContainerInit2) failed\n");
    }

    NS_CStringContainerInit2 = core::mem::transmute(GetProcAddress(xul_handle, b"NS_CStringContainerInit2\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_CStringContainerInit2.is_none() {
        ERR!("Could not GetProcAddress(NS_CStringContainerInit2) failed\n");
    }

    NS_StringContainerFinish = core::mem::transmute(GetProcAddress(xul_handle, b"NS_StringContainerFinish\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_StringContainerFinish.is_none() {
        ERR!("Could not GetProcAddress(NS_StringContainerFinish) failed\n");
    }

    NS_CStringContainerFinish = core::mem::transmute(GetProcAddress(xul_handle, b"NS_CStringContainerFinish\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_CStringContainerFinish.is_none() {
        ERR!("Could not GetProcAddress(NS_CStringContainerFinish) failed\n");
    }

    NS_StringSetData = core::mem::transmute(GetProcAddress(xul_handle, b"NS_StringSetData\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_StringSetData.is_none() {
        ERR!("Could not GetProcAddress(NS_StringSetData) failed\n");
    }

    NS_CStringSetData = core::mem::transmute(GetProcAddress(xul_handle, b"NS_CStringSetData\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_CStringSetData.is_none() {
        ERR!("Could not GetProcAddress(NS_CStringSetData) failed\n");
    }

    NS_NewLocalFile = core::mem::transmute(GetProcAddress(xul_handle, b"NS_NewLocalFile\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_NewLocalFile.is_none() {
        ERR!("Could not GetProcAddress(NS_NewLocalFile) failed\n");
    }

    NS_StringGetData = core::mem::transmute(GetProcAddress(xul_handle, b"NS_StringGetData\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_StringGetData.is_none() {
        ERR!("Could not GetProcAddress(NS_StringGetData) failed\n");
    }

    NS_CStringGetData = core::mem::transmute(GetProcAddress(xul_handle, b"NS_CStringGetData\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_CStringGetData.is_none() {
        ERR!("Could not GetProcAddress(NS_CStringGetData) failed\n");
    }

    NS_Alloc = core::mem::transmute(GetProcAddress(xul_handle, b"NS_Alloc\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_Alloc.is_none() {
        ERR!("Could not GetProcAddress(NS_Alloc) failed\n");
    }

    NS_Free = core::mem::transmute(GetProcAddress(xul_handle, b"NS_Free\0".as_ptr() as LPCSTR)); // nolint: procaddr-cdecl (XPCOM's NS_* exports are CDECL: nsembed.c)
    if NS_Free.is_none() {
        ERR!("Could not GetProcAddress(NS_Free) failed\n");
    }

    ccref_incr = core::mem::transmute(GetProcAddress(xul_handle, b"ccref_incr\0".as_ptr() as LPCSTR));
    if ccref_incr.is_none() {
        ERR!("Could not GetProcAddress(ccref_incr) failed\n");
    }

    ccref_decr = core::mem::transmute(GetProcAddress(xul_handle, b"ccref_decr\0".as_ptr() as LPCSTR));
    if ccref_decr.is_none() {
        ERR!("Could not GetProcAddress(ccref_decr) failed\n");
    }

    ccref_init = core::mem::transmute(GetProcAddress(xul_handle, b"ccref_init\0".as_ptr() as LPCSTR));
    if ccref_init.is_none() {
        ERR!("Could not GetProcAddress(ccref_init) failed\n");
    }

    ccp_init = core::mem::transmute(GetProcAddress(xul_handle, b"ccp_init\0".as_ptr() as LPCSTR));
    if ccp_init.is_none() {
        ERR!("Could not GetProcAddress(ccp_init) failed\n");
    }

    describe_cc_node = core::mem::transmute(GetProcAddress(xul_handle, b"describe_cc_node\0".as_ptr() as LPCSTR));
    if describe_cc_node.is_none() {
        ERR!("Could not GetProcAddress(describe_cc_node) failed\n");
    }

    note_cc_edge = core::mem::transmute(GetProcAddress(xul_handle, b"note_cc_edge\0".as_ptr() as LPCSTR));
    if note_cc_edge.is_none() {
        ERR!("Could not GetProcAddress(note_cc_edge) failed\n");
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn check_version(gre_path: LPCWSTR, version_string: *const ::core::ffi::c_char) -> BOOL {
    let mut file_name: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut version: [::core::ffi::c_char; 128] = [0; 128];
    let mut read: DWORD = 0;
    let mut hfile: HANDLE = core::ptr::null_mut();

    static wszVersion: [u16; 9] = [0x005Cu16, 0x0056, 0x0045, 0x0052, 0x0053, 0x0049, 0x004F, 0x004E, 0x0000];

    strcpyW!(file_name.as_mut_ptr(), gre_path);
    strcatW!(file_name.as_mut_ptr(), wszVersion.as_ptr());

    hfile = CreateFileW(
        file_name.as_mut_ptr() as LPCWSTR,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        core::ptr::null_mut(),
    );
    if hfile == INVALID_HANDLE_VALUE {
        ERR!("Could not open VERSION file\n");
        return (FALSE) as BOOL;
    }

    ReadFile(
        hfile,
        version.as_mut_ptr() as PVOID,
        (core::mem::size_of::<[::core::ffi::c_char; 128]>() as DWORD),
        core::ptr::addr_of_mut!(read),
        core::ptr::null_mut(),
    );
    version[read as usize] = 0 as ::core::ffi::c_char;
    CloseHandle(hfile);

    if strcmp(version.as_mut_ptr(), version_string) != 0 {
        ERR!(
            "Unexpected version %s, expected %s\n",
            debugstr_a(version.as_mut_ptr()),
            debugstr_a(version_string)
        );
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn load_wine_gecko_v(
    mut gre_path: *mut PRUnichar,
    mut mshtml_key: HKEY,
    mut version: *const ::core::ffi::c_char,
    mut version_string: *const ::core::ffi::c_char,
) -> BOOL {
    let mut res: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut size: DWORD = MAX_PATH;
    let mut hkey: HKEY = mshtml_key;
    static wszGeckoPath: [u16; 10] = [0x0047u16, 0x0065, 0x0063, 0x006B, 0x006F, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
    if !version.is_null() {
        res = RegOpenKeyA(mshtml_key, version as LPCSTR, &raw mut hkey) as DWORD;
        if res != ERROR_SUCCESS as DWORD {
            return (FALSE) as BOOL;
        }
    }
    res = RegQueryValueExW(
        hkey,
        &raw const wszGeckoPath as LPCWSTR,
        ::core::ptr::null_mut::<DWORD>(),
        &raw mut type_0,
        gre_path as LPBYTE,
        &raw mut size,
    ) as DWORD;
    if hkey != mshtml_key {
        RegCloseKey(hkey);
    }
    if res != ERROR_SUCCESS as DWORD || type_0 != REG_SZ as DWORD {
        return (FALSE) as BOOL;
    }
    if check_version(gre_path as LPCWSTR, version_string) == (FALSE as i32) {
        return (FALSE) as BOOL;
    }
    return load_xul(gre_path);
}

unsafe extern "C" fn load_wine_gecko(mut gre_path: *mut PRUnichar) -> BOOL {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: DWORD = 0;
    let mut ret: BOOL = 0;

    static wszMshtmlKey: [u16; 21] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0065, 0x005C, 0x004D, 0x0053, 0x0048, 0x0054, 0x004D, 0x004C,
    0x0000,
];

    /* @@ Wine registry key: HKLM\Software\Wine\MSHTML */
    res = RegOpenKeyW(
        HKEY_LOCAL_MACHINE,
        wszMshtmlKey.as_ptr() as LPCWSTR,
        core::ptr::addr_of_mut!(hkey),
    ) as DWORD;
    if res != ERROR_SUCCESS {
        return (FALSE) as BOOL;
    }

    ret = load_wine_gecko_v(
        gre_path,
        hkey,
        GECKO_VERSION.as_ptr(),
        GECKO_VERSION_STRING.as_ptr() as *const ::core::ffi::c_char,
    );

    RegCloseKey(hkey);
    return ret;
}

unsafe extern "C" fn set_bool_pref(pref: *mut nsIPrefBranch, pref_name: *const i8, val: BOOL) {
    let mut nsres: nsresult;
    nsres = nsIPrefBranch_SetBoolPref(pref, pref_name, val as cpp_bool);
    if NS_FAILED!(nsres) {
        ERR!("Could not set pref %s\n", debugstr_a(pref_name));
    }
}

unsafe extern "C" fn set_int_pref(
    pref: *mut nsIPrefBranch,
    pref_name: *const core::ffi::c_char,
    val: core::ffi::c_int,
) {
    let mut nsres: nsresult;
    nsres = nsIPrefBranch_SetIntPref(pref, pref_name, val as LONG);
    if NS_FAILED!(nsres) {
        ERR!("Could not set pref %s\n", debugstr_a(pref_name));
    }
}

unsafe extern "C" fn set_string_pref(pref: *mut nsIPrefBranch, pref_name: *const core::ffi::c_char, val: *const core::ffi::c_char) {
    let mut nsres: nsresult;
    nsres = nsIPrefBranch_SetCharPref(pref, pref_name, val);
    if NS_FAILED!(nsres) {
        ERR!("Could not set pref %s\n", debugstr_a(pref_name));
    }
}

unsafe extern "C" fn set_lang(pref: *mut nsIPrefBranch) {
    let mut langs: [::core::ffi::c_char; 100] = [0; 100];
    let mut res: DWORD = 0;
    let mut size: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut hkey: HKEY = ::core::ptr::null_mut::<HKEY__>();
    static international_keyW: [WCHAR; 51] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078,
    0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0049, 0x006E, 0x0074,
    0x0065, 0x0072, 0x006E, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0061, 0x006C,
    0x0000,
];

    res = RegOpenKeyW(
        HKEY_CURRENT_USER,
        international_keyW.as_ptr() as LPCWSTR,
        core::ptr::addr_of_mut!(hkey),
    ) as DWORD;
    if res != ERROR_SUCCESS as DWORD {
        return;
    }

    size = core::mem::size_of_val(&langs) as DWORD;
    res = RegQueryValueExA(
        hkey,
        b"AcceptLanguage\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_0),
        langs.as_mut_ptr() as LPBYTE,
        core::ptr::addr_of_mut!(size),
    ) as DWORD;
    RegCloseKey(hkey);
    if res != ERROR_SUCCESS as DWORD || type_0 != REG_SZ as DWORD {
        return;
    }

    TRACE!(
        "Setting lang %s\n",
        debugstr_a(langs.as_mut_ptr() as *mut ::core::ffi::c_char)
    );

    set_string_pref(
        pref,
        b"intl.accept_languages\0".as_ptr() as *const ::core::ffi::c_char,
        langs.as_mut_ptr() as *mut ::core::ffi::c_char,
    );
}

unsafe extern "C" fn set_preferences() {
    let mut pref: *mut nsIPrefBranch = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIServiceManager_GetServiceByContractID(
        pServMgr,
        (NS_PREFERENCES_CONTRACTID).as_ptr(),
        core::ptr::addr_of!(IID_nsIPrefBranch),
        core::ptr::addr_of_mut!(pref) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get preference service: %08x\n", nsres);
        return;
    }

    set_lang(pref);
    set_bool_pref(pref, b"security.warn_entering_secure\0".as_ptr() as *const core::ffi::c_char, (FALSE) as BOOL);
    set_bool_pref(pref, b"security.warn_submit_insecure\0".as_ptr() as *const core::ffi::c_char, (FALSE) as BOOL);
    set_int_pref(pref, b"layout.spellcheckDefault\0".as_ptr() as *const core::ffi::c_char, 0);

    nsIPrefBranch_Release(pref);
}

unsafe extern "C" fn init_xpcom(gre_path: *const PRUnichar) -> BOOL {
    let mut registrar: *mut nsIComponentRegistrar = core::ptr::null_mut();
    let mut gre_dir: *mut nsIFile = core::ptr::null_mut();
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = create_nsfile(gre_path, core::ptr::addr_of_mut!(gre_dir));
    if NS_FAILED!(nsres) {
        FreeLibrary(xul_handle);
        return (FALSE) as BOOL;
    }

    nsres = (NS_InitXPCOM2.unwrap_unchecked())(
        core::ptr::addr_of_mut!(pServMgr),
        gre_dir as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(nsDirectoryServiceProvider2) as *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("NS_InitXPCOM2 failed: %08x\n", nsres);
        FreeLibrary(xul_handle);
        return (FALSE) as BOOL;
    }

    strcpyW!(core::ptr::addr_of_mut!(gecko_path) as *mut WCHAR, gre_path);
    ptr = core::ptr::addr_of_mut!(gecko_path) as *mut WCHAR;
    while *ptr != 0 {
        if *ptr == '\\' as WCHAR {
            *ptr = '/' as WCHAR;
        }
        ptr = ptr.add(1);
    }
    gecko_path_len = ptr.offset_from(core::ptr::addr_of_mut!(gecko_path) as *mut WCHAR) as u32;

    nsres = nsIServiceManager_QueryInterface(
        pServMgr,
        core::ptr::addr_of!(IID_nsIComponentManager),
        core::ptr::addr_of_mut!(pCompMgr) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIComponentManager: %08x\n", nsres);
    }

    nsres = (NS_GetComponentRegistrar.unwrap_unchecked())(core::ptr::addr_of_mut!(registrar));
    if NS_SUCCEEDED!(nsres) {
        init_nsio(pCompMgr, registrar);
    } else {
        ERR!("NS_GetComponentRegistrar failed: %08x\n", nsres);
    }

    init_mutation(pCompMgr);
    set_preferences();

    nsres = nsIServiceManager_GetServiceByContractID(
        pServMgr,
        (NS_CATEGORYMANAGER_CONTRACTID).as_ptr(),
        core::ptr::addr_of!(IID_nsICategoryManager),
        core::ptr::addr_of_mut!(cat_mgr) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get category manager service: %08x\n", nsres);
    }

    if !registrar.is_null() {
        register_nsservice(registrar, pServMgr);
        nsIComponentRegistrar_Release(registrar);
    }

    init_node_cc();

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn load_gecko() -> BOOL {
    let mut gre_path: [PRUnichar; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut ret: BOOL = (FALSE) as BOOL;
    static mut loading_thread: DWORD = 0;

    /* load_gecko may be called recursively */
    if loading_thread == GetCurrentThreadId() {
        return (!pCompMgr.is_null()) as BOOL;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(cs_load_gecko));

    if loading_thread == 0 {
        loading_thread = GetCurrentThreadId();

        // nsembed.c builds with __REACTOS__ defined: the `install_wine_gecko()` fallback (and
        // the function itself, nsembed.c:386) sit under `#ifndef __REACTOS__` and are
        // compiled out, so only the ReactOS arm exists here.
        let gre_ok: bool =
            load_wine_gecko(core::ptr::addr_of_mut!(gre_path) as *mut PRUnichar) != 0;

        if gre_ok {
            ret = init_xpcom(core::ptr::addr_of_mut!(gre_path) as *mut PRUnichar);
        } else {
            MESSAGE!("Could not load wine-gecko. HTML rendering will be disabled.\n");
        }
    } else {
        ret = (!pCompMgr.is_null()) as BOOL;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(cs_load_gecko));

    return ret;
}

#[no_mangle]
pub unsafe extern "C" fn nsalloc(size: size_t) -> *mut ::core::ffi::c_void {
    (NS_Alloc.unwrap_unchecked())((size) as _)
}

#[no_mangle]
pub unsafe extern "C" fn nsfree(mem: *mut core::ffi::c_void) {
    (NS_Free.unwrap_unchecked())(mem);
}
#[no_mangle]
pub unsafe extern "C" fn nsACString_Init(str: *mut nsACString, data: *const ::core::ffi::c_char) -> BOOL {
    return NS_SUCCEEDED!((NS_CStringContainerInit2.unwrap_unchecked())(str as *mut nsCStringContainer, data, PR_UINT32_MAX, 0)) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn nsACString_InitDepend(str: *mut nsACString, data: *const ::core::ffi::c_char) {
    (NS_CStringContainerInit2.unwrap_unchecked())(str as *mut nsCStringContainer, data, PR_UINT32_MAX, NS_CSTRING_CONTAINER_INIT_DEPEND);
}
#[no_mangle]
pub unsafe extern "C" fn nsACString_SetData(str: *mut nsACString, data: *const ::core::ffi::c_char) {
    (NS_CStringSetData.unwrap_unchecked())(str, data, PR_UINT32_MAX);
}
#[no_mangle]
pub unsafe extern "C" fn nsACString_GetData(str: *const nsACString, data: *mut *const ::core::ffi::c_char) -> UINT32 {
    return (NS_CStringGetData.unwrap_unchecked())(str, data, core::ptr::null_mut::<cpp_bool>());
}

#[no_mangle]
pub unsafe extern "C" fn nsACString_Finish(str: *mut nsACString) {
    (NS_CStringContainerFinish.unwrap_unchecked())(str);
}
#[no_mangle]
pub unsafe extern "C" fn nsAString_Init(str: *mut nsAString, data: *const PRUnichar) -> BOOL {
    return NS_SUCCEEDED!((NS_StringContainerInit2.unwrap_unchecked())(
        str as *mut nsStringContainer,
        data,
        PR_UINT32_MAX,
        0,
    )) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn nsAString_InitDepend(str: *mut nsAString, data: *const PRUnichar) {
    (NS_StringContainerInit2.unwrap_unchecked())(str as *mut nsStringContainer, data, PR_UINT32_MAX, NS_STRING_CONTAINER_INIT_DEPEND as PRUint32);
}
#[no_mangle]
pub unsafe extern "C" fn nsAString_GetData(str: *const nsAString, data: *mut *const PRUnichar) -> UINT32 {
    return (NS_StringGetData.unwrap_unchecked())(str, data, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "C" fn nsAString_Finish(str: *mut nsAString) {
    (NS_StringContainerFinish.unwrap_unchecked())(str);
}
#[no_mangle]
pub unsafe extern "C" fn map_nsresult(mut nsres: nsresult) -> HRESULT {
    match nsres {
        NS_OK => return S_OK,
        NS_ERROR_OUT_OF_MEMORY => return E_OUTOFMEMORY,
        NS_ERROR_NOT_IMPLEMENTED => return E_NOTIMPL,
        NS_NOINTERFACE => return E_NOINTERFACE,
        NS_ERROR_INVALID_POINTER => return E_POINTER,
        NS_ERROR_INVALID_ARG => return E_INVALIDARG,
        NS_ERROR_UNEXPECTED => return E_UNEXPECTED,
        #[cfg(any())]
        NS_ERROR_DOM_NO_MODIFICATION_ALLOWED_ERR => return 0x80700007, /* according to tests */
        #[cfg(any())]
        NS_ERROR_DOM_SYNTAX_ERR => return E_INVALIDARG, /* FIXME: Throw SyntaxError for IE9+ modes */
        NS_BINDING_ABORTED => return E_ABORT,
        _ => {}
    }
    return E_FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn return_nsstr(nsres: nsresult, nsstr: *mut nsAString, p: *mut BSTR) -> HRESULT {
    let mut str: *const PRUnichar = core::ptr::null();

    if NS_FAILED!(nsres) {
        ERR!("failed: %08x\n", nsres);
        nsAString_Finish(nsstr);
        return E_FAIL;
    }

    nsAString_GetData(nsstr, &raw mut str);

    if *str != 0 {
        *p = SysAllocString(str);
        if (*p).is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        *p = core::ptr::null_mut();
    }

    nsAString_Finish(nsstr);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_nscommand_params() -> *mut nsICommandParams {
    let mut ret: *mut nsICommandParams = core::ptr::null_mut();
    let mut nsres: nsresult;

    if pCompMgr.is_null() {
        return core::ptr::null_mut();
    }

    nsres = nsIComponentManager_CreateInstanceByContractID(
        pCompMgr,
        (NS_COMMANDPARAMS_CONTRACTID).as_ptr(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_nsICommandParams),
        core::ptr::addr_of_mut!(ret) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsICommandParams\n");
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn create_nsvariant() -> *mut nsIWritableVariant {
    let mut ret: *mut nsIWritableVariant = core::ptr::null_mut();
    let mut nsres: nsresult;

    if pCompMgr.is_null() {
        return core::ptr::null_mut();
    }

    nsres = nsIComponentManager_CreateInstanceByContractID(
        pCompMgr,
        (NS_VARIANT_CONTRACTID).as_ptr(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_nsIWritableVariant),
        core::ptr::addr_of_mut!(ret) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIVariant\n");
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn get_nscategory_entry(category: *const ::core::ffi::c_char, entry: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut ret: *mut i8 = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    nsres = nsICategoryManager_GetCategoryEntry(cat_mgr, category, entry, core::ptr::addr_of_mut!(ret));
    return if NS_SUCCEEDED!(nsres) { ret } else { core::ptr::null_mut() };
}
#[no_mangle]
pub unsafe extern "C" fn get_nsinterface(iface: *mut nsISupports, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> nsresult {
    let mut iface_req: *mut nsIInterfaceRequestor = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsISupports_QueryInterface(iface, core::ptr::addr_of!(IID_nsIInterfaceRequestor), &mut iface_req as *mut *mut nsIInterfaceRequestor as *mut *mut core::ffi::c_void);
    if NS_FAILED!(nsres) {
        return nsres;
    }

    nsres = nsIInterfaceRequestor_GetInterface(iface_req, riid, ppv);
    nsIInterfaceRequestor_Release(iface_req);

    return nsres;
}

unsafe extern "C" fn nsnode_to_nsstring_rec(serializer: *mut nsIContentSerializer, nsnode: *mut nsIDOMNode, str: *mut nsAString) -> HRESULT {
    let mut node_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut has_children: cpp_bool = (FALSE) as cpp_bool;
    let mut nscontent: *mut nsIContent = core::ptr::null_mut();
    let mut type_: UINT16 = 0;
    let mut nsres: nsresult;

    nsIDOMNode_HasChildNodes(nsnode, core::ptr::addr_of_mut!(has_children));

    nsres = nsIDOMNode_GetNodeType(nsnode, core::ptr::addr_of_mut!(type_));
    if NS_FAILED!(nsres) {
        ERR!("GetType failed: %08x\n", nsres);
        return E_FAIL;
    }

    if (type_) as u32 != DOCUMENT_NODE {
        nsres = nsIDOMNode_QueryInterface(
            nsnode,
            core::ptr::addr_of!(IID_nsIContent),
            core::ptr::addr_of_mut!(nscontent) as *mut *mut core::ffi::c_void,
        );
        if NS_FAILED!(nsres) {
            ERR!("Could not get nsIContent interface: %08x\n", nsres);
            return E_FAIL;
        }
    }

    match (type_) as u32 {
        ELEMENT_NODE => {
            nsIContentSerializer_AppendElementStart(serializer, nscontent, nscontent, str);
        }
        TEXT_NODE => {
            nsIContentSerializer_AppendText(serializer, nscontent, 0, -1, str);
        }
        COMMENT_NODE => {
            nsres = nsIContentSerializer_AppendComment(serializer, nscontent, 0, -1, str);
        }
        DOCUMENT_NODE => {
            let mut nsdoc: *mut nsIDocument = core::ptr::null_mut();
            nsIDOMNode_QueryInterface(
                nsnode,
                core::ptr::addr_of!(IID_nsIDocument),
                core::ptr::addr_of_mut!(nsdoc) as *mut *mut core::ffi::c_void,
            );
            nsIContentSerializer_AppendDocumentStart(serializer, nsdoc, str);
            nsIDocument_Release(nsdoc);
        }
        DOCUMENT_TYPE_NODE => {
            nsIContentSerializer_AppendDoctype(serializer, nscontent, str);
        }
        DOCUMENT_FRAGMENT_NODE => {}
        _ => {
            FIXME!("Unhandled type %u\n", type_ as core::ffi::c_uint);
        }
    }

    if has_children != 0 {
        let mut child_cnt: UINT32 = 0;
        let mut i: UINT32;
        let mut child_node: *mut nsIDOMNode = core::ptr::null_mut();

        nsIDOMNode_GetChildNodes(nsnode, core::ptr::addr_of_mut!(node_list));
        nsIDOMNodeList_GetLength(node_list, core::ptr::addr_of_mut!(child_cnt));

        i = 0;
        while i < child_cnt {
            nsres = nsIDOMNodeList_Item(node_list, i, core::ptr::addr_of_mut!(child_node));
            if NS_SUCCEEDED!(nsres) {
                nsnode_to_nsstring_rec(serializer, child_node, str);
                nsIDOMNode_Release(child_node);
            } else {
                ERR!("Item failed: %08x\n", nsres);
            }
            i = i.wrapping_add(1);
        }

        nsIDOMNodeList_Release(node_list);
    }

    if (type_) as u32 == ELEMENT_NODE {
        nsIContentSerializer_AppendElementEnd(serializer, nscontent, str);
    }

    if (type_) as u32 != DOCUMENT_NODE {
        nsIContent_Release(nscontent);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn nsnode_to_nsstring(nsnode: *mut nsIDOMNode, str: *mut nsAString) -> HRESULT {
    let mut serializer: *mut nsIContentSerializer = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIComponentManager_CreateInstanceByContractID(
        pCompMgr,
        (NS_HTMLSERIALIZER_CONTRACTID).as_ptr(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_nsIContentSerializer),
        core::ptr::addr_of_mut!(serializer) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIContentSerializer: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIContentSerializer_Init(
        serializer,
        0,
        100,
        core::ptr::null(),
        (FALSE) as cpp_bool,
        (FALSE) as cpp_bool, /* FIXME */
    );
    if NS_FAILED!(nsres) {
        ERR!("Init failed: %08x\n", nsres);
    }

    hres = nsnode_to_nsstring_rec(serializer, nsnode, str);
    if hres >= 0 {
        nsres = nsIContentSerializer_Flush(serializer, str);
        if NS_FAILED!(nsres) {
            ERR!("Flush failed: %08x\n", nsres);
        }
    }

    nsIContentSerializer_Release(serializer);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn get_editor_controller(This: *mut NSContainer) {
    let mut editing_session: *mut nsIEditingSession = core::ptr::null_mut();
    let mut ctrlctx: *mut nsIControllerContext = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if !(*This).editor.is_null() {
        nsIEditor_Release((*This).editor);
        (*This).editor = core::ptr::null_mut();
    }

    if !(*This).editor_controller.is_null() {
        nsIController_Release((*This).editor_controller);
        (*This).editor_controller = core::ptr::null_mut();
    }

    nsres = get_nsinterface(
        (*This).webbrowser as *mut nsISupports,
        core::ptr::addr_of!(IID_nsIEditingSession),
        core::ptr::addr_of_mut!(editing_session) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIEditingSession: %08x\n", nsres);
        return;
    }

    nsres = nsIEditingSession_GetEditorForWindow(
        editing_session,
        (*(*(*This).doc).basedoc.window).nswindow,
        core::ptr::addr_of_mut!((*This).editor),
    );
    nsIEditingSession_Release(editing_session);
    if NS_FAILED!(nsres) {
        ERR!("Could not get editor: %08x\n", nsres);
        return;
    }

    nsres = nsIComponentManager_CreateInstanceByContractID(
        pCompMgr,
        (NS_EDITORCONTROLLER_CONTRACTID).as_ptr(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_nsIControllerContext),
        core::ptr::addr_of_mut!(ctrlctx) as *mut *mut core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        nsres = nsIControllerContext_SetCommandContext(ctrlctx, (*This).editor as *mut nsISupports);
        if NS_FAILED!(nsres) {
            ERR!("SetCommandContext failed: %08x\n", nsres);
        }
        nsres = nsIControllerContext_QueryInterface(
            ctrlctx,
            core::ptr::addr_of!(IID_nsIController),
            core::ptr::addr_of_mut!((*This).editor_controller) as *mut *mut core::ffi::c_void,
        );
        nsIControllerContext_Release(ctrlctx);
        if NS_FAILED!(nsres) {
            ERR!("Could not get nsIController interface: %08x\n", nsres);
        }
    } else {
        ERR!("Could not create edit controller: %08x\n", nsres);
    }
}
#[no_mangle]
pub unsafe extern "C" fn close_gecko() {
    release_nsio();
    init_mutation(core::ptr::null_mut());

    if !profile_directory.is_null() {
        nsIFile_Release(profile_directory);
        profile_directory = core::ptr::null_mut();
    }

    if !plugin_directory.is_null() {
        nsIFile_Release(plugin_directory);
        plugin_directory = core::ptr::null_mut();
    }

    if !pCompMgr.is_null() {
        nsIComponentManager_Release(pCompMgr);
    }

    if !pServMgr.is_null() {
        nsIServiceManager_Release(pServMgr);
    }

    if !cat_mgr.is_null() {
        nsICategoryManager_Release(cat_mgr);
    }

    /* Gecko doesn't really support being unloaded */
    /* if (hXPCOM) FreeLibrary(hXPCOM); */

    DeleteCriticalSection(core::ptr::addr_of_mut!(cs_load_gecko));
}
#[no_mangle]
pub unsafe extern "C" fn is_gecko_path(path: *const ::core::ffi::c_char) -> BOOL {
    let mut buf: *mut WCHAR;
    let mut ptr: *mut WCHAR;
    let mut ret: BOOL;

    buf = heap_strdupUtoW(path);
    if buf.is_null() || strlenW(buf) < gecko_path_len as usize {
        return (FALSE) as BOOL;
    }

    ptr = buf;
    while *ptr != 0 {
        if *ptr == '\\' as WCHAR {
            *ptr = '/' as WCHAR;
        }
        ptr = ptr.offset(1);
    }

    UrlUnescapeW(
        buf,
        ::core::ptr::null_mut::<WCHAR>(),
        ::core::ptr::null_mut::<DWORD>(),
        URL_UNESCAPE_INPLACE,
    );
    *buf.offset(gecko_path_len as isize) = 0;

    ret = (strcmpiW!(buf, core::ptr::addr_of_mut!(gecko_path) as *mut WCHAR) == 0) as BOOL;
    heap_free(buf as *mut ::core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn set_viewer_zoom(nscontainer: *mut NSContainer, factor: ::core::ffi::c_float) {
    let mut content_viewer: *mut nsIContentViewer = core::ptr::null_mut();
    let mut doc_shell: *mut nsIDocShell = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = get_nsinterface(
        (*nscontainer).navigation as *mut nsISupports,
        core::ptr::addr_of!(IID_nsIDocShell),
        core::ptr::addr_of_mut!(doc_shell) as *mut *mut core::ffi::c_void,
    );
    assert!(nsres == NS_OK);

    nsres = nsIDocShell_GetContentViewer(doc_shell, core::ptr::addr_of_mut!(content_viewer));
    assert!(nsres == NS_OK && !content_viewer.is_null());
    nsIDocShell_Release(doc_shell);

    nsres = nsIContentViewer_SetFullZoom(content_viewer, factor);
    if NS_FAILED!(nsres) {
        ERR!("SetFullZoom failed: %08x\n", nsres);
    }

    nsIContentViewer_Release(content_viewer);
}

unsafe extern "C" fn impl_from_nsIWeakReference(
    iface: *mut nsIWeakReference,
) -> *mut nsWeakReference {
    (iface as *mut u8).sub(core::mem::offset_of!(nsWeakReference, nsIWeakReference_iface)) as *mut nsWeakReference
}

unsafe extern "system" fn nsWeakReference_QueryInterface(
    iface: *mut nsIWeakReference,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let mut This: *mut nsWeakReference = impl_from_nsIWeakReference(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIWeakReference_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIWeakReference), riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIWeakReference_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), result);
        *result = core::ptr::null_mut();
        return NS_NOINTERFACE;
    }

    nsISupports_AddRef(*result as *mut nsISupports);
    return NS_OK;
}

unsafe extern "system" fn nsWeakReference_AddRef(iface: *mut nsIWeakReference) -> nsrefcnt {
    let This: *mut nsWeakReference = impl_from_nsIWeakReference(iface);
    let ref_0: LONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsWeakReference_Release(iface: *mut nsIWeakReference) -> nsrefcnt {
    let This: *mut nsWeakReference = impl_from_nsIWeakReference(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if ref_0 == 0 {
        assert!((*This).nscontainer.is_null() as ::core::ffi::c_int);
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsWeakReference_QueryReferent(
    iface: *mut nsIWeakReference,
    riid: *const nsIID,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut nsWeakReference = impl_from_nsIWeakReference(iface);

    if (*This).nscontainer.is_null() {
        return NS_ERROR_NULL_POINTER;
    }

    return nsIWebBrowserChrome_QueryInterface(
        core::ptr::addr_of_mut!((*(*This).nscontainer).nsIWebBrowserChrome_iface),
        riid as nsIIDRef,
        result,
    );
}

unsafe extern "C" fn impl_from_nsIWebBrowserChrome(
    iface: *mut nsIWebBrowserChrome,
) -> *mut NSContainer {
    (iface as *mut u8).sub(core::mem::offset_of!(NSContainer, nsIWebBrowserChrome_iface)) as *mut NSContainer
}

unsafe extern "system" fn nsWebBrowserChrome_QueryInterface(
    iface: *mut nsIWebBrowserChrome,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);

    *result = core::ptr::null_mut();
    if IsEqualGUID!(&raw const IID_nsISupports, riid) {
        TRACE!("(%p)->(IID_nsISupports, %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIWebBrowserChrome, riid) {
        TRACE!("(%p)->(IID_nsIWebBrowserChrome, %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIContextMenuListener, riid) {
        TRACE!("(%p)->(IID_nsIContextMenuListener, %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsIContextMenuListener_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIURIContentListener, riid) {
        TRACE!("(%p)->(IID_nsIURIContentListener %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsIURIContentListener_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIEmbeddingSiteWindow, riid) {
        TRACE!("(%p)->(IID_nsIEmbeddingSiteWindow %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsIEmbeddingSiteWindow_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsITooltipListener, riid) {
        TRACE!("(%p)->(IID_nsITooltipListener %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsITooltipListener_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIInterfaceRequestor, riid) {
        TRACE!("(%p)->(IID_nsIInterfaceRequestor %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsIInterfaceRequestor_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsISupportsWeakReference, riid) {
        TRACE!("(%p)->(IID_nsISupportsWeakReference %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsISupportsWeakReference_iface) as *mut core::ffi::c_void;
    }

    if !(*result).is_null() {
        nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
        return NS_OK;
    }

    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), result);
    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsWebBrowserChrome_AddRef(iface: *mut nsIWebBrowserChrome) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsWebBrowserChrome_Release(iface: *mut nsIWebBrowserChrome) -> nsrefcnt {
    let This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    if ref_0 == 0 {
        if !(*This).parent.is_null() {
            nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*(*This).parent).nsIWebBrowserChrome_iface));
        }
        if !(*This).weak_reference.is_null() {
            (*(*This).weak_reference).nscontainer = core::ptr::null_mut();
            nsIWeakReference_Release(core::ptr::addr_of_mut!((*(*This).weak_reference).nsIWeakReference_iface));
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsWebBrowserChrome_SetStatus(
    mut iface: *mut nsIWebBrowserChrome,
    mut statusType: UINT32,
    mut status: *const PRUnichar,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    WINE_TRACE!("(%p)->(%d %s)\n", This, statusType, debugstr_w(status as *const WCHAR));
    return NS_OK;
}

unsafe extern "system" fn nsWebBrowserChrome_GetWebBrowser(
    iface: *mut nsIWebBrowserChrome,
    aWebBrowser: *mut *mut nsIWebBrowser,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);

    if aWebBrowser.is_null() {
        return NS_ERROR_INVALID_ARG;
    }

    if !(*This).webbrowser.is_null() {
        nsIWebBrowser_AddRef((*This).webbrowser);
    }
    *aWebBrowser = (*This).webbrowser;
    return S_OK;
}

unsafe extern "system" fn nsWebBrowserChrome_SetWebBrowser(
    iface: *mut nsIWebBrowserChrome,
    aWebBrowser: *mut nsIWebBrowser,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);

    if aWebBrowser != (*This).webbrowser {
        ERR!("Wrong nsWebBrowser!\n");
    }

    return NS_OK;
}

unsafe extern "system" fn nsWebBrowserChrome_GetChromeFlags(
    mut iface: *mut nsIWebBrowserChrome,
    mut aChromeFlags: *mut UINT32,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    WARN!("(%p)->(%p)\n", This, aChromeFlags);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsWebBrowserChrome_SetChromeFlags(
    iface: *mut nsIWebBrowserChrome,
    aChromeFlags: UINT32,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    WARN!("(%p)->(%08x)\n", This, aChromeFlags);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsWebBrowserChrome_DestroyBrowserWindow(
    mut iface: *mut nsIWebBrowserChrome,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    WINE_TRACE!("(%p)\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsWebBrowserChrome_SizeBrowserTo(
    iface: *mut nsIWebBrowserChrome,
    aCX: LONG,
    aCY: LONG,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    WARN!("(%p)->(%d %d)\n", This, aCX, aCY);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsWebBrowserChrome_ShowAsModal(iface: *mut nsIWebBrowserChrome) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    WARN!("(%p)\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsWebBrowserChrome_IsWindowModal(iface: *mut nsIWebBrowserChrome, _retval: *mut cpp_bool) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    WARN!("(%p)->(%p)\n", This, _retval);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsWebBrowserChrome_ExitModalEventLoop(
    iface: *mut nsIWebBrowserChrome,
    aStatus: nsresult,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIWebBrowserChrome(iface);
    WARN!("(%p)->(%08x)\n", This, aStatus);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn impl_from_nsIContextMenuListener(
    iface: *mut nsIContextMenuListener,
) -> *mut NSContainer {
    (iface as *mut u8).sub(core::mem::offset_of!(NSContainer, nsIContextMenuListener_iface)) as *mut NSContainer
}

unsafe extern "system" fn nsContextMenuListener_QueryInterface(
    iface: *mut nsIContextMenuListener,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIContextMenuListener(iface);
    return nsIWebBrowserChrome_QueryInterface(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface), riid, result);
}

unsafe extern "system" fn nsContextMenuListener_AddRef(
    iface: *mut nsIContextMenuListener,
) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsIContextMenuListener(iface);
    return nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsContextMenuListener_Release(iface: *mut nsIContextMenuListener) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsIContextMenuListener(iface);
    return nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsContextMenuListener_OnShowContextMenu(
    mut iface: *mut nsIContextMenuListener,
    mut aContextFlags: UINT32,
    mut aEvent: *mut nsIDOMEvent,
    mut aNode: *mut nsIDOMNode,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIContextMenuListener(iface);
    let mut event: *mut nsIDOMMouseEvent = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut pt: POINT = POINT { x: 0, y: 0 };
    let mut dwID: DWORD = CONTEXT_MENU_DEFAULT as DWORD;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    fire_event(
        (*(*This).doc).basedoc.doc_node,
        EVENTID_CONTEXTMENU,
        (TRUE) as BOOL,
        aNode,
        aEvent,
        core::ptr::null_mut(),
    );

    nsres = nsIDOMEvent_QueryInterface(
        aEvent,
        &raw const IID_nsIDOMMouseEvent,
        &raw mut event as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIDOMMouseEvent interface: %08x\n", nsres);
        return nsres;
    }

    nsIDOMMouseEvent_GetScreenX(event, &raw mut pt.x);
    nsIDOMMouseEvent_GetScreenY(event, &raw mut pt.y);
    nsIDOMMouseEvent_Release(event);

    if aContextFlags == CONTEXT_NONE
        || aContextFlags == CONTEXT_DOCUMENT
        || aContextFlags == CONTEXT_TEXT
    {
        let mut selection: *mut nsISelection = core::ptr::null_mut();

        nsres = nsIDOMHTMLDocument_GetSelection(
            (*(*(*This).doc).basedoc.doc_node).nsdoc,
            &raw mut selection,
        );
        if NS_SUCCEEDED!(nsres) && !selection.is_null() {
            let mut is_collapsed: cpp_bool = 0;

            nsres = nsISelection_GetIsCollapsed(selection, &raw mut is_collapsed);
            nsISelection_Release(selection);
            if NS_SUCCEEDED!(nsres) && is_collapsed == 0 {
                dwID = CONTEXT_MENU_TEXTSELECT as DWORD;
            }
        }
    } else if aContextFlags == CONTEXT_IMAGE
        || aContextFlags == (CONTEXT_IMAGE | CONTEXT_LINK)
    {
        dwID = CONTEXT_MENU_IMAGE as DWORD;
    } else if aContextFlags == CONTEXT_LINK {
        dwID = CONTEXT_MENU_ANCHOR as DWORD;
    } else if aContextFlags == CONTEXT_INPUT {
        dwID = CONTEXT_MENU_CONTROL as DWORD;
    } else {
        FIXME!("aContextFlags=%08x\n", aContextFlags);
    }

    hres = get_node(
        (*(*This).doc).basedoc.doc_node,
        aNode,
        (TRUE) as BOOL,
        &raw mut node,
    );
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }

    show_context_menu(
        (*This).doc,
        dwID,
        &raw mut pt,
        &raw mut (*node).IHTMLDOMNode_iface as *mut IDispatch,
    );
    node_release(node);
    return NS_OK;
}

unsafe extern "C" fn impl_from_nsIURIContentListener(
    iface: *mut nsIURIContentListener,
) -> *mut NSContainer {
    (iface as *mut u8).sub(core::mem::offset_of!(NSContainer, nsIURIContentListener_iface)) as *mut NSContainer
}

unsafe extern "system" fn nsURIContentListener_QueryInterface(
    iface: *mut nsIURIContentListener,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);
    return nsIWebBrowserChrome_QueryInterface(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface), riid, result);
}

unsafe extern "system" fn nsURIContentListener_AddRef(
    iface: *mut nsIURIContentListener,
) -> nsrefcnt {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);
    return nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsURIContentListener_Release(iface: *mut nsIURIContentListener) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsIURIContentListener(iface);
    return nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsURIContentListener_OnStartURIOpen(
    iface: *mut nsIURIContentListener,
    aURI: *mut nsIURI,
    _retval: *mut cpp_bool,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);
    let mut spec_str: nsACString = core::mem::zeroed();
    let mut spec: *const i8 = core::ptr::null();
    let mut nsres: nsresult;

    nsACString_Init(core::ptr::addr_of_mut!(spec_str), core::ptr::null());
    nsIURI_GetSpec(aURI, core::ptr::addr_of_mut!(spec_str));
    nsACString_GetData(core::ptr::addr_of_mut!(spec_str), core::ptr::addr_of_mut!(spec));

    WINE_TRACE!("(%p)->(%p(%s) %p)\n", This, aURI, debugstr_a(spec), _retval);

    nsACString_Finish(core::ptr::addr_of_mut!(spec_str));

    nsres = on_start_uri_open(This, aURI, _retval);
    if NS_FAILED!(nsres) {
        return nsres;
    }

    return if *_retval == 0 && !(*This).content_listener.is_null() {
        nsIURIContentListener_OnStartURIOpen((*This).content_listener, aURI, _retval)
    } else {
        NS_OK
    };
}

unsafe extern "system" fn nsURIContentListener_DoContent(
    mut iface: *mut nsIURIContentListener,
    mut aContentType: *const nsACString,
    mut aIsContentPreferred: cpp_bool,
    mut aRequest: *mut nsIRequest,
    mut aContentHandler: *mut *mut nsIStreamListener,
    mut _retval: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIURIContentListener(iface);
    WINE_TRACE!("(%p)->(%p %x %p %p %p)\n", This, aContentType, aIsContentPreferred as ::core::ffi::c_int, aRequest, aContentHandler, _retval);
    return if !(*This).content_listener.is_null() {
        nsIURIContentListener_DoContent(
            (*This).content_listener,
            aContentType,
            aIsContentPreferred,
            aRequest,
            aContentHandler,
            _retval,
        )
    } else {
        NS_ERROR_NOT_IMPLEMENTED
    };
}

unsafe extern "system" fn nsURIContentListener_IsPreferred(
    iface: *mut nsIURIContentListener,
    aContentType: *const core::ffi::c_char,
    aDesiredContentType: *mut *mut core::ffi::c_char,
    _retval: *mut cpp_bool,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);

    *_retval = (TRUE as u8);

    return if !(*This).content_listener.is_null() {
        nsIURIContentListener_IsPreferred(
            (*This).content_listener,
            aContentType,
            aDesiredContentType,
            _retval,
        )
    } else {
        NS_OK
    };
}

unsafe extern "system" fn nsURIContentListener_CanHandleContent(
    iface: *mut nsIURIContentListener,
    aContentType: *const core::ffi::c_char,
    aIsContentPreferred: cpp_bool,
    aDesiredContentType: *mut *mut core::ffi::c_char,
    _retval: *mut cpp_bool,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);
    return if !(*This).content_listener.is_null() {
        nsIURIContentListener_CanHandleContent(
            (*This).content_listener,
            aContentType,
            aIsContentPreferred,
            aDesiredContentType,
            _retval,
        )
    } else {
        NS_ERROR_NOT_IMPLEMENTED
    };
}

unsafe extern "system" fn nsURIContentListener_GetLoadCookie(
    iface: *mut nsIURIContentListener,
    aLoadCookie: *mut *mut nsISupports,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);

    WARN!("(%p)->(%p)\n", This, aLoadCookie);

    return if !(*This).content_listener.is_null() {
        nsIURIContentListener_GetLoadCookie((*This).content_listener, aLoadCookie)
    } else {
        NS_ERROR_NOT_IMPLEMENTED
    };
}

unsafe extern "system" fn nsURIContentListener_SetLoadCookie(
    iface: *mut nsIURIContentListener,
    aLoadCookie: *mut nsISupports,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);

    WARN!("(%p)->(%p)\n", This, aLoadCookie);

    return if !(*This).content_listener.is_null() {
        nsIURIContentListener_SetLoadCookie((*This).content_listener, aLoadCookie)
    } else {
        NS_ERROR_NOT_IMPLEMENTED
    };
}

unsafe extern "system" fn nsURIContentListener_GetParentContentListener(
    iface: *mut nsIURIContentListener,
    aParentContentListener: *mut *mut nsIURIContentListener,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);

    if !(*This).content_listener.is_null() {
        nsIURIContentListener_AddRef((*This).content_listener);
    }

    *aParentContentListener = (*This).content_listener;
    return NS_OK;
}

unsafe extern "system" fn nsURIContentListener_SetParentContentListener(
    iface: *mut nsIURIContentListener,
    aParentContentListener: *mut nsIURIContentListener,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIURIContentListener(iface);

    if aParentContentListener == core::ptr::addr_of_mut!((*This).nsIURIContentListener_iface) {
        return NS_OK;
    }

    if !(*This).content_listener.is_null() {
        nsIURIContentListener_Release((*This).content_listener);
    }

    (*This).content_listener = aParentContentListener;
    if !(*This).content_listener.is_null() {
        nsIURIContentListener_AddRef((*This).content_listener);
    }

    return NS_OK;
}

unsafe extern "C" fn impl_from_nsIEmbeddingSiteWindow(
    iface: *mut nsIEmbeddingSiteWindow,
) -> *mut NSContainer {
    (iface as *mut u8).sub(core::mem::offset_of!(NSContainer, nsIEmbeddingSiteWindow_iface)) as *mut NSContainer
}

unsafe extern "system" fn nsEmbeddingSiteWindow_QueryInterface(
    iface: *mut nsIEmbeddingSiteWindow,
    riid: nsIIDRef,
    result: *mut *mut ::core::ffi::c_void,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    return nsIWebBrowserChrome_QueryInterface(
        core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface),
        riid,
        result,
    );
}

unsafe extern "system" fn nsEmbeddingSiteWindow_AddRef(
    iface: *mut nsIEmbeddingSiteWindow,
) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    return nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsEmbeddingSiteWindow_Release(iface: *mut nsIEmbeddingSiteWindow) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    return nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsEmbeddingSiteWindow_SetDimensions(
    iface: *mut nsIEmbeddingSiteWindow,
    flags: UINT32,
    x: LONG,
    y: LONG,
    cx: LONG,
    cy: LONG,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    WARN!("(%p)->(%08x %d %d %d %d)\n", This, flags, x, y, cx, cy);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsEmbeddingSiteWindow_GetDimensions(
    iface: *mut nsIEmbeddingSiteWindow,
    flags: UINT32,
    x: *mut LONG,
    y: *mut LONG,
    cx: *mut LONG,
    cy: *mut LONG,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    let mut r: RECT = core::mem::zeroed();

    if GetWindowRect((*This).hwnd, core::ptr::addr_of_mut!(r)) == 0 {
        ERR!("GetWindowRect failed\n");
        return NS_ERROR_FAILURE;
    }

    if !x.is_null() {
        *x = r.left;
    }
    if !y.is_null() {
        *y = r.top;
    }
    if !cx.is_null() {
        *cx = r.right - r.left;
    }
    if !cy.is_null() {
        *cy = r.bottom - r.top;
    }
    return NS_OK;
}

unsafe extern "system" fn nsEmbeddingSiteWindow_SetFocus(iface: *mut nsIEmbeddingSiteWindow) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);

    return nsIBaseWindow_SetFocus((*This).window);
}

unsafe extern "system" fn nsEmbeddingSiteWindow_GetVisibility(
    iface: *mut nsIEmbeddingSiteWindow,
    aVisibility: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    *aVisibility = (!(*This).doc.is_null()
        && !(*(*This).doc).hwnd.is_null()
        && IsWindowVisible((*(*This).doc).hwnd) != 0) as cpp_bool;
    return NS_OK;
}

unsafe extern "system" fn nsEmbeddingSiteWindow_SetVisibility(
    mut iface: *mut nsIEmbeddingSiteWindow,
    mut aVisibility: cpp_bool,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    WINE_TRACE!("(%p)->(%x)\n", This, aVisibility as ::core::ffi::c_int);
    return NS_OK;
}

unsafe extern "system" fn nsEmbeddingSiteWindow_GetTitle(
    iface: *mut nsIEmbeddingSiteWindow,
    aTitle: *mut *mut PRUnichar,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    WARN!("(%p)->(%p)\n", This, aTitle);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsEmbeddingSiteWindow_SetTitle(
    iface: *mut nsIEmbeddingSiteWindow,
    aTitle: *const PRUnichar,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);
    WARN!("(%p)->(%s)\n", This, debugstr_w(aTitle));
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsEmbeddingSiteWindow_GetSiteWindow(
    iface: *mut nsIEmbeddingSiteWindow,
    aSiteWindow: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIEmbeddingSiteWindow(iface);

    *aSiteWindow = (*This).hwnd as *mut core::ffi::c_void;
    return NS_OK;
}

unsafe extern "C" fn impl_from_nsITooltipListener(
    iface: *mut nsITooltipListener,
) -> *mut NSContainer {
    (iface as *mut u8).sub(core::mem::offset_of!(NSContainer, nsITooltipListener_iface)) as *mut NSContainer
}

unsafe extern "system" fn nsTooltipListener_QueryInterface(
    mut iface: *mut nsITooltipListener,
    riid: nsIIDRef,
    mut result: *mut *mut ::core::ffi::c_void,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsITooltipListener(iface);
    return nsIWebBrowserChrome_QueryInterface(
        &raw mut (*This).nsIWebBrowserChrome_iface,
        riid,
        result,
    );
}

unsafe extern "system" fn nsTooltipListener_AddRef(iface: *mut nsITooltipListener) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsITooltipListener(iface);
    return nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsTooltipListener_Release(iface: *mut nsITooltipListener) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsITooltipListener(iface);
    return nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsTooltipListener_OnShowTooltip(
    mut iface: *mut nsITooltipListener,
    mut aXCoord: LONG,
    mut aYCoord: LONG,
    mut aTipText: *const PRUnichar,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsITooltipListener(iface);

    if !(*This).doc.is_null() {
        show_tooltip(
            (*This).doc,
            aXCoord as DWORD,
            aYCoord as DWORD,
            aTipText as LPCWSTR,
        );
    }

    return NS_OK;
}

unsafe extern "system" fn nsTooltipListener_OnHideTooltip(iface: *mut nsITooltipListener) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsITooltipListener(iface);

    if !(*This).doc.is_null() {
        hide_tooltip((*This).doc);
    }

    return NS_OK;
}

unsafe extern "C" fn impl_from_nsIInterfaceRequestor(
    iface: *mut nsIInterfaceRequestor,
) -> *mut NSContainer {
    (iface as *mut u8).sub(core::mem::offset_of!(NSContainer, nsIInterfaceRequestor_iface)) as *mut NSContainer
}

unsafe extern "system" fn nsInterfaceRequestor_QueryInterface(
    iface: *mut nsIInterfaceRequestor,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIInterfaceRequestor(iface);
    return nsIWebBrowserChrome_QueryInterface(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface), riid, result);
}

unsafe extern "system" fn nsInterfaceRequestor_AddRef(iface: *mut nsIInterfaceRequestor) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsIInterfaceRequestor(iface);
    return nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsInterfaceRequestor_Release(
    iface: *mut nsIInterfaceRequestor,
) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsIInterfaceRequestor(iface);
    return nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsInterfaceRequestor_GetInterface(
    iface: *mut nsIInterfaceRequestor,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsIInterfaceRequestor(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsIDOMWindow), riid) != false {
        return nsIWebBrowser_GetContentDOMWindow((*This).webbrowser, result as *mut *mut nsIDOMWindow);
    }

    return nsIWebBrowserChrome_QueryInterface(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface), riid, result);
}

unsafe extern "C" fn impl_from_nsISupportsWeakReference(
    iface: *mut nsISupportsWeakReference,
) -> *mut NSContainer {
    (iface as *mut u8).sub(core::mem::offset_of!(NSContainer, nsISupportsWeakReference_iface)) as *mut NSContainer
}

unsafe extern "system" fn nsSupportsWeakReference_QueryInterface(
    iface: *mut nsISupportsWeakReference,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut NSContainer = impl_from_nsISupportsWeakReference(iface);
    return nsIWebBrowserChrome_QueryInterface(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface), riid, result);
}

unsafe extern "system" fn nsSupportsWeakReference_AddRef(iface: *mut nsISupportsWeakReference) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsISupportsWeakReference(iface);
    return nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}

unsafe extern "system" fn nsSupportsWeakReference_Release(
    mut iface: *mut nsISupportsWeakReference,
) -> nsrefcnt {
    let mut This: *mut NSContainer = impl_from_nsISupportsWeakReference(iface);
    return nsIWebBrowserChrome_Release(&raw mut (*This).nsIWebBrowserChrome_iface);
}

unsafe extern "system" fn nsSupportsWeakReference_GetWeakReference(
    mut iface: *mut nsISupportsWeakReference,
    mut _retval: *mut *mut nsIWeakReference,
) -> nsresult {
    let mut This: *mut NSContainer = impl_from_nsISupportsWeakReference(iface);
    if (*This).weak_reference.is_null() {
        (*This).weak_reference =
            (heap_alloc(::core::mem::size_of::<nsWeakReference>() as size_t) as *mut nsWeakReference).cast();
        if (*This).weak_reference.is_null() {
            return NS_ERROR_OUT_OF_MEMORY;
        }
        (*(*This).weak_reference).nsIWeakReference_iface.lpVtbl = &raw const nsWeakReferenceVtbl;
        (*(*This).weak_reference).ref_ = 1 as LONG;
        (*(*This).weak_reference).nscontainer = This;
    }
    *_retval = &raw mut (*(*This).weak_reference).nsIWeakReference_iface;
    nsIWeakReference_AddRef(*_retval);
    return NS_OK;
}

unsafe extern "C" fn init_nscontainer(nscontainer: *mut NSContainer) -> HRESULT {
    let mut wbsetup: *mut nsIWebBrowserSetup = core::ptr::null_mut();
    let mut scrollable: *mut nsIScrollable = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsIComponentManager_CreateInstanceByContractID(pCompMgr, (NS_WEBBROWSER_CONTRACTID).as_ptr(),
            core::ptr::null_mut(), &raw const IID_nsIWebBrowser, &raw mut (*nscontainer).webbrowser as *mut *mut core::ffi::c_void);
    if NS_FAILED!(nsres) {
        ERR!("Creating WebBrowser failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIWebBrowser_SetContainerWindow((*nscontainer).webbrowser, &raw mut (*nscontainer).nsIWebBrowserChrome_iface);
    if NS_FAILED!(nsres) {
        ERR!("SetContainerWindow failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIWebBrowser_QueryInterface((*nscontainer).webbrowser, &raw const IID_nsIBaseWindow,
            &raw mut (*nscontainer).window as *mut *mut core::ffi::c_void);
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIBaseWindow interface: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIWebBrowser_QueryInterface((*nscontainer).webbrowser, &raw const IID_nsIWebBrowserSetup,
                                         &raw mut wbsetup as *mut *mut core::ffi::c_void);
    if NS_SUCCEEDED!(nsres) {
        nsres = nsIWebBrowserSetup_SetProperty(wbsetup, SETUP_IS_CHROME_WRAPPER, FALSE);
        nsIWebBrowserSetup_Release(wbsetup);
        if NS_FAILED!(nsres) {
            ERR!("SetProperty(SETUP_IS_CHROME_WRAPPER) failed: %08x\n", nsres);
            return E_FAIL;
        }
    } else {
        ERR!("Could not get nsIWebBrowserSetup interface\n");
        return E_FAIL;
    }

    nsres = nsIWebBrowser_QueryInterface((*nscontainer).webbrowser, &raw const IID_nsIWebNavigation,
            &raw mut (*nscontainer).navigation as *mut *mut core::ffi::c_void);
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIWebNavigation interface: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIWebBrowser_QueryInterface((*nscontainer).webbrowser, &raw const IID_nsIWebBrowserFocus,
            &raw mut (*nscontainer).focus as *mut *mut core::ffi::c_void);
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIWebBrowserFocus interface: %08x\n", nsres);
        return E_FAIL;
    }

    if nscontainer_class == 0 {
        register_nscontainer_class();
        if nscontainer_class == 0 {
            return E_FAIL;
        }
    }

    (*nscontainer).hwnd = CreateWindowExW(0, &raw const wszNsContainer as LPCWSTR, core::ptr::null::<WCHAR>(),
            (WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN) as DWORD, 0, 0, 100, 100,
            GetDesktopWindow(), core::ptr::null_mut::<HMENU__>(), hInst, nscontainer as LPVOID);
    if (*nscontainer).hwnd.is_null() {
        WARN!("Could not create window\n");
        return E_FAIL;
    }

    nsres = nsIBaseWindow_InitWindow((*nscontainer).window, (*nscontainer).hwnd as nativeWindow, core::ptr::null_mut::<nsIWidget>(), 0 as LONG, 0 as LONG, 100 as LONG, 100 as LONG);
    if NS_SUCCEEDED!(nsres) {
        nsres = nsIBaseWindow_Create((*nscontainer).window);
        if NS_FAILED!(nsres) {
            WARN!("Creating window failed: %08x\n", nsres);
            return E_FAIL;
        }

        nsIBaseWindow_SetVisibility((*nscontainer).window, FALSE as cpp_bool);
        nsIBaseWindow_SetEnabled((*nscontainer).window, FALSE as cpp_bool);
    } else {
        ERR!("InitWindow failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIWebBrowser_SetParentURIContentListener((*nscontainer).webbrowser,
            &raw mut (*nscontainer).nsIURIContentListener_iface);
    if NS_FAILED!(nsres) {
        ERR!("SetParentURIContentListener failed: %08x\n", nsres);
    }

    nsres = nsIWebBrowser_QueryInterface((*nscontainer).webbrowser, &raw const IID_nsIScrollable, &raw mut scrollable as *mut *mut core::ffi::c_void);
    if NS_SUCCEEDED!(nsres) {
        nsres = nsIScrollable_SetDefaultScrollbarPreferences(scrollable,
                ScrollOrientation_Y as core::ffi::c_int as LONG,
                Scrollbar_Always as core::ffi::c_int as LONG);
        if NS_FAILED!(nsres) {
            ERR!("Could not set default Y scrollbar prefs: %08x\n", nsres);
        }

        nsres = nsIScrollable_SetDefaultScrollbarPreferences(scrollable,
                ScrollOrientation_X as core::ffi::c_int as LONG,
                Scrollbar_Auto as core::ffi::c_int as LONG);
        if NS_FAILED!(nsres) {
            ERR!("Could not set default X scrollbar prefs: %08x\n", nsres);
        }

        nsIScrollable_Release(scrollable);
    } else {
        ERR!("Could not get nsIScrollable: %08x\n", nsres);
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_nscontainer(doc: *mut HTMLDocumentObj, _ret: *mut *mut NSContainer) -> HRESULT {
    let mut ret: *mut NSContainer;
    let mut hres: HRESULT;

    if load_gecko() == 0 {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    ret = heap_alloc_zero(core::mem::size_of::<NSContainer>() as size_t) as *mut NSContainer;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).nsIWebBrowserChrome_iface.lpVtbl = core::ptr::addr_of!(nsWebBrowserChromeVtbl);
    (*ret).nsIContextMenuListener_iface.lpVtbl = core::ptr::addr_of!(nsContextMenuListenerVtbl);
    (*ret).nsIURIContentListener_iface.lpVtbl = core::ptr::addr_of!(nsURIContentListenerVtbl);
    (*ret).nsIEmbeddingSiteWindow_iface.lpVtbl = core::ptr::addr_of!(nsEmbeddingSiteWindowVtbl);
    (*ret).nsITooltipListener_iface.lpVtbl = core::ptr::addr_of!(nsTooltipListenerVtbl);
    (*ret).nsIInterfaceRequestor_iface.lpVtbl = core::ptr::addr_of!(nsInterfaceRequestorVtbl);
    (*ret).nsISupportsWeakReference_iface.lpVtbl = core::ptr::addr_of!(nsSupportsWeakReferenceVtbl);

    (*ret).doc = doc;
    (*ret).ref_ = 1 as LONG;

    hres = init_nscontainer(ret);
    if hres >= 0 {
        *_ret = ret;
    } else {
        nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*ret).nsIWebBrowserChrome_iface));
    }
    return hres;
}

#[no_mangle]
pub unsafe extern "C" fn NSContainer_Release(This: *mut NSContainer) {
    (*This).doc = core::ptr::null_mut();

    ShowWindow((*This).hwnd, (SW_HIDE as i32));
    SetParent((*This).hwnd, core::ptr::null_mut());

    nsIBaseWindow_SetVisibility((*This).window, (FALSE) as cpp_bool);
    nsIBaseWindow_Destroy((*This).window);

    nsIWebBrowser_SetContainerWindow((*This).webbrowser, core::ptr::null_mut());

    nsIWebBrowser_Release((*This).webbrowser);
    (*This).webbrowser = core::ptr::null_mut();

    nsIWebNavigation_Release((*This).navigation);
    (*This).navigation = core::ptr::null_mut();

    nsIBaseWindow_Release((*This).window);
    (*This).window = core::ptr::null_mut();

    nsIWebBrowserFocus_Release((*This).focus);
    (*This).focus = core::ptr::null_mut();

    if !(*This).editor_controller.is_null() {
        nsIController_Release((*This).editor_controller);
        (*This).editor_controller = core::ptr::null_mut();
    }

    if !(*This).editor.is_null() {
        nsIEditor_Release((*This).editor);
        (*This).editor = core::ptr::null_mut();
    }

    if !(*This).content_listener.is_null() {
        nsIURIContentListener_Release((*This).content_listener);
        (*This).content_listener = core::ptr::null_mut();
    }

    if !(*This).hwnd.is_null() {
        DestroyWindow((*This).hwnd);
        (*This).hwnd = core::ptr::null_mut();
    }

    nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*This).nsIWebBrowserChrome_iface));
}
#[no_mangle]
pub unsafe extern "C" fn create_nsxhr(nswindow: *mut nsIDOMWindow) -> *mut nsIXMLHttpRequest {
    let mut secman: *mut nsIScriptSecurityManager = core::ptr::null_mut();
    let mut nspri: *mut nsIPrincipal = core::ptr::null_mut();
    let mut nsglo: *mut nsIGlobalObject = core::ptr::null_mut();
    let mut nsxhr: *mut nsIXMLHttpRequest = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIServiceManager_GetServiceByContractID(
        pServMgr,
        (NS_SCRIPTSECURITYMANAGER_CONTRACTID).as_ptr(),
        core::ptr::addr_of!(IID_nsIScriptSecurityManager),
        core::ptr::addr_of_mut!(secman) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get sec manager service: %08x\n", nsres);
        return core::ptr::null_mut();
    }

    nsres = nsIScriptSecurityManager_GetSystemPrincipal(secman, core::ptr::addr_of_mut!(nspri));
    nsIScriptSecurityManager_Release(secman);
    if NS_FAILED!(nsres) {
        ERR!("GetSystemPrincipal failed: %08x\n", nsres);
        return core::ptr::null_mut();
    }

    nsres = nsIDOMWindow_QueryInterface(
        nswindow,
        core::ptr::addr_of!(IID_nsIGlobalObject),
        core::ptr::addr_of_mut!(nsglo) as *mut *mut core::ffi::c_void,
    );
    assert!(nsres == NS_OK);

    nsres = nsIComponentManager_CreateInstanceByContractID(
        pCompMgr,
        (NS_XMLHTTPREQUEST_CONTRACTID).as_ptr(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_nsIXMLHttpRequest),
        core::ptr::addr_of_mut!(nsxhr) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIXMLHttpRequest: %08x\n", nsres);
        nsISupports_Release(nspri as *mut nsISupports);
        nsIGlobalObject_Release(nsglo);
        return core::ptr::null_mut();
    }

    nsres = nsIXMLHttpRequest_Init(
        nsxhr,
        nspri,
        core::ptr::null_mut(),
        nsglo,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    nsISupports_Release(nspri as *mut nsISupports);
    nsIGlobalObject_Release(nsglo);
    if NS_FAILED!(nsres) {
        ERR!("nsIXMLHttpRequest_Init failed: %08x\n", nsres);
        nsIXMLHttpRequest_Release(nsxhr);
        return core::ptr::null_mut();
    }
    return nsxhr;
}

// COM vtable tables — generated from nsembed.c by vtbl_gen.py
/// nsembed.c:167 `static const nsISimpleEnumeratorVtbl nsSingletonEnumeratorVtbl`  (slot order: rust:types_amd64.rs)
pub static nsSingletonEnumeratorVtbl: nsISimpleEnumeratorVtbl = nsISimpleEnumeratorVtbl {
    QueryInterface: Some(nsSingletonEnumerator_QueryInterface),
    AddRef: Some(nsSingletonEnumerator_AddRef),
    Release: Some(nsSingletonEnumerator_Release),
    HasMoreElements: Some(nsSingletonEnumerator_HasMoreElements),
    GetNext: Some(nsSingletonEnumerator_GetNext),
};

/// nsembed.c:323 `static const nsIDirectoryServiceProvider2Vtbl nsDirectoryServiceProvider2Vtbl`  (slot order: rust:types_amd64.rs)
pub static nsDirectoryServiceProvider2Vtbl: nsIDirectoryServiceProvider2Vtbl = nsIDirectoryServiceProvider2Vtbl {
    QueryInterface: Some(nsDirectoryServiceProvider2_QueryInterface),
    AddRef: Some(nsDirectoryServiceProvider2_AddRef),
    Release: Some(nsDirectoryServiceProvider2_Release),
    GetFile: Some(nsDirectoryServiceProvider2_GetFile),
    GetFiles: Some(nsDirectoryServiceProvider2_GetFiles),
};

/// nsembed.c:1252 `static const nsIWeakReferenceVtbl nsWeakReferenceVtbl`  (slot order: rust:types_amd64.rs)
pub static nsWeakReferenceVtbl: nsIWeakReferenceVtbl = nsIWeakReferenceVtbl {
    QueryInterface: Some(nsWeakReference_QueryInterface),
    AddRef: Some(nsWeakReference_AddRef),
    Release: Some(nsWeakReference_Release),
    QueryReferent: Some(nsWeakReference_QueryReferent),
};

/// nsembed.c:1429 `static const nsIWebBrowserChromeVtbl nsWebBrowserChromeVtbl`  (slot order: rust:types_amd64.rs)
pub static nsWebBrowserChromeVtbl: nsIWebBrowserChromeVtbl = nsIWebBrowserChromeVtbl {
    QueryInterface: Some(nsWebBrowserChrome_QueryInterface),
    AddRef: Some(nsWebBrowserChrome_AddRef),
    Release: Some(nsWebBrowserChrome_Release),
    SetStatus: Some(nsWebBrowserChrome_SetStatus),
    GetWebBrowser: Some(nsWebBrowserChrome_GetWebBrowser),
    SetWebBrowser: Some(nsWebBrowserChrome_SetWebBrowser),
    GetChromeFlags: Some(nsWebBrowserChrome_GetChromeFlags),
    SetChromeFlags: Some(nsWebBrowserChrome_SetChromeFlags),
    DestroyBrowserWindow: Some(nsWebBrowserChrome_DestroyBrowserWindow),
    SizeBrowserTo: Some(nsWebBrowserChrome_SizeBrowserTo),
    ShowAsModal: Some(nsWebBrowserChrome_ShowAsModal),
    IsWindowModal: Some(nsWebBrowserChrome_IsWindowModal),
    ExitModalEventLoop: Some(nsWebBrowserChrome_ExitModalEventLoop),
};

/// nsembed.c:1539 `static const nsIContextMenuListenerVtbl nsContextMenuListenerVtbl`  (slot order: rust:types_amd64.rs)
pub static nsContextMenuListenerVtbl: nsIContextMenuListenerVtbl = nsIContextMenuListenerVtbl {
    QueryInterface: Some(nsContextMenuListener_QueryInterface),
    AddRef: Some(nsContextMenuListener_AddRef),
    Release: Some(nsContextMenuListener_Release),
    OnShowContextMenu: Some(nsContextMenuListener_OnShowContextMenu),
};

/// nsembed.c:1703 `static const nsIURIContentListenerVtbl nsURIContentListenerVtbl`  (slot order: rust:types_amd64.rs)
pub static nsURIContentListenerVtbl: nsIURIContentListenerVtbl = nsIURIContentListenerVtbl {
    QueryInterface: Some(nsURIContentListener_QueryInterface),
    AddRef: Some(nsURIContentListener_AddRef),
    Release: Some(nsURIContentListener_Release),
    OnStartURIOpen: Some(nsURIContentListener_OnStartURIOpen),
    DoContent: Some(nsURIContentListener_DoContent),
    IsPreferred: Some(nsURIContentListener_IsPreferred),
    CanHandleContent: Some(nsURIContentListener_CanHandleContent),
    GetLoadCookie: Some(nsURIContentListener_GetLoadCookie),
    SetLoadCookie: Some(nsURIContentListener_SetLoadCookie),
    GetParentContentListener: Some(nsURIContentListener_GetParentContentListener),
    SetParentContentListener: Some(nsURIContentListener_SetParentContentListener),
};

/// nsembed.c:1834 `static const nsIEmbeddingSiteWindowVtbl nsEmbeddingSiteWindowVtbl`  (slot order: rust:types_amd64.rs)
pub static nsEmbeddingSiteWindowVtbl: nsIEmbeddingSiteWindowVtbl = nsIEmbeddingSiteWindowVtbl {
    QueryInterface: Some(nsEmbeddingSiteWindow_QueryInterface),
    AddRef: Some(nsEmbeddingSiteWindow_AddRef),
    Release: Some(nsEmbeddingSiteWindow_Release),
    SetDimensions: Some(nsEmbeddingSiteWindow_SetDimensions),
    GetDimensions: Some(nsEmbeddingSiteWindow_GetDimensions),
    SetFocus: Some(nsEmbeddingSiteWindow_SetFocus),
    GetVisibility: Some(nsEmbeddingSiteWindow_GetVisibility),
    SetVisibility: Some(nsEmbeddingSiteWindow_SetVisibility),
    GetTitle: Some(nsEmbeddingSiteWindow_GetTitle),
    SetTitle: Some(nsEmbeddingSiteWindow_SetTitle),
    GetSiteWindow: Some(nsEmbeddingSiteWindow_GetSiteWindow),
    Blur: None,
};

/// nsembed.c:1893 `static const nsITooltipListenerVtbl nsTooltipListenerVtbl`  (slot order: rust:types_amd64.rs)
pub static nsTooltipListenerVtbl: nsITooltipListenerVtbl = nsITooltipListenerVtbl {
    QueryInterface: Some(nsTooltipListener_QueryInterface),
    AddRef: Some(nsTooltipListener_AddRef),
    Release: Some(nsTooltipListener_Release),
    OnShowTooltip: Some(nsTooltipListener_OnShowTooltip),
    OnHideTooltip: Some(nsTooltipListener_OnHideTooltip),
};

/// nsembed.c:1938 `static const nsIInterfaceRequestorVtbl nsInterfaceRequestorVtbl`  (slot order: rust:types_amd64.rs)
pub static nsInterfaceRequestorVtbl: nsIInterfaceRequestorVtbl = nsIInterfaceRequestorVtbl {
    QueryInterface: Some(nsInterfaceRequestor_QueryInterface),
    AddRef: Some(nsInterfaceRequestor_AddRef),
    Release: Some(nsInterfaceRequestor_Release),
    GetInterface: Some(nsInterfaceRequestor_GetInterface),
};

/// nsembed.c:1991 `static const nsISupportsWeakReferenceVtbl nsSupportsWeakReferenceVtbl`  (slot order: rust:types_amd64.rs)
pub static nsSupportsWeakReferenceVtbl: nsISupportsWeakReferenceVtbl = nsISupportsWeakReferenceVtbl {
    QueryInterface: Some(nsSupportsWeakReference_QueryInterface),
    AddRef: Some(nsSupportsWeakReference_AddRef),
    Release: Some(nsSupportsWeakReference_Release),
    GetWeakReference: Some(nsSupportsWeakReference_GetWeakReference),
};

unsafe fn impl_from_nsISimpleEnumerator(iface: *mut nsISimpleEnumerator) -> *mut nsSingletonEnumerator {
    (iface as *mut u8).sub(core::mem::offset_of!(nsSingletonEnumerator, nsISimpleEnumerator_iface)) as *mut nsSingletonEnumerator
}
