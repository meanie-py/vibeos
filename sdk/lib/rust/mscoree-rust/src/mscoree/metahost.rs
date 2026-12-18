use crate::mscoree::corruntimehost::RuntimeHost_Construct;
use crate::mscoree::corruntimehost::RuntimeHost_ExitProcess;
use crate::mscoree::corruntimehost::RuntimeHost_GetInterface;
use crate::mscoree::assembly::assembly_create;
use crate::mscoree::assembly::assembly_get_runtime_version;
use crate::mscoree::assembly::assembly_release;
use crate::mscoree::config::free_parsed_config_file;
use crate::mscoree::config::parse_config_file;
use crate::mscoree::config::parse_config_stream;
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

static mut runtimes: [CLRRuntimeInfo; 4] = unsafe {
    [
        CLRRuntimeInfo {
            ICLRRuntimeInfo_iface: ICLRRuntimeInfo {
                lpVtbl: &raw const CLRRuntimeInfoVtbl,
            },
            major: 1 as DWORD,
            minor: 0 as DWORD,
            build: 3705 as DWORD,
            loaded_runtime: ::core::ptr::null::<RuntimeHost>() as *mut RuntimeHost,
        },
        CLRRuntimeInfo {
            ICLRRuntimeInfo_iface: ICLRRuntimeInfo {
                lpVtbl: &raw const CLRRuntimeInfoVtbl,
            },
            major: 1 as DWORD,
            minor: 1 as DWORD,
            build: 4322 as DWORD,
            loaded_runtime: ::core::ptr::null::<RuntimeHost>() as *mut RuntimeHost,
        },
        CLRRuntimeInfo {
            ICLRRuntimeInfo_iface: ICLRRuntimeInfo {
                lpVtbl: &raw const CLRRuntimeInfoVtbl,
            },
            major: 2 as DWORD,
            minor: 0 as DWORD,
            build: 50727 as DWORD,
            loaded_runtime: ::core::ptr::null::<RuntimeHost>() as *mut RuntimeHost,
        },
        CLRRuntimeInfo {
            ICLRRuntimeInfo_iface: ICLRRuntimeInfo {
                lpVtbl: &raw const CLRRuntimeInfoVtbl,
            },
            major: 4 as DWORD,
            minor: 0 as DWORD,
            build: 30319 as DWORD,
            loaded_runtime: ::core::ptr::null::<RuntimeHost>() as *mut RuntimeHost,
        },
    ]
};

static mut runtime_list_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut runtime_list_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut runtime_list_cs_debug.ProcessLocksList,
            Blink: &raw mut runtime_list_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut runtime_list_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const runtime_list_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut mono_handle: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut is_mono_started: BOOL = 0;

static mut is_mono_shutdown: BOOL = 0;

#[no_mangle]
pub static mut mono_assembly_get_image: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoAssembly) -> *mut MonoImage,
> = None;

#[no_mangle]
pub static mut mono_assembly_load_from: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(
        *mut MonoImage,
        *const ::core::ffi::c_char,
        *mut MonoImageOpenStatus,
    ) -> *mut MonoAssembly,
> = None;

#[no_mangle]
pub static mut mono_assembly_name_get_name: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoAssemblyName) -> *const ::core::ffi::c_char,
> = None;

#[no_mangle]
pub static mut mono_assembly_name_get_culture: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoAssemblyName) -> *const ::core::ffi::c_char,
> = None;

#[no_mangle]
pub static mut mono_assembly_name_get_version: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoAssemblyName, *mut WORD, *mut WORD, *mut WORD) -> WORD,
> = None;

#[no_mangle]
pub static mut mono_assembly_open: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*const ::core::ffi::c_char, *mut MonoImageOpenStatus) -> *mut MonoAssembly,
> = None;

#[no_mangle]
pub static mut mono_callspec_set_assembly: Option<unsafe extern "C" fn(*mut MonoAssembly) -> ()> = // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    None;

#[no_mangle]
pub static mut mono_class_from_mono_type: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoType) -> *mut MonoClass,
> = None;

#[no_mangle]
pub static mut mono_class_from_name: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(
        *mut MonoImage,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> *mut MonoClass,
> = None;

#[no_mangle]
pub static mut mono_class_get_method_from_name: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(
        *mut MonoClass,
        *const ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> *mut MonoMethod,
> = None;

static mut mono_config_parse: Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ()> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

#[no_mangle]
pub static mut mono_domain_get: Option<unsafe extern "C" fn() -> *mut MonoDomain> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

#[no_mangle]
pub static mut mono_domain_get_by_id: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(::core::ffi::c_int) -> *mut MonoDomain,
> = None;

#[no_mangle]
pub static mut mono_domain_set: Option<unsafe extern "C" fn(*mut MonoDomain, BOOL) -> BOOL> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

#[no_mangle]
pub static mut mono_domain_set_config: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(
        *mut MonoDomain,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> (),
> = None;

static mut mono_free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

#[no_mangle]
pub static mut mono_get_corlib: Option<unsafe extern "C" fn() -> *mut MonoImage> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

static mut mono_image_open: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*const ::core::ffi::c_char, *mut MonoImageOpenStatus) -> *mut MonoImage,
> = None;

#[no_mangle]
pub static mut mono_image_open_from_module_handle: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(
        HMODULE,
        *mut ::core::ffi::c_char,
        UINT,
        *mut MonoImageOpenStatus,
    ) -> *mut MonoImage,
> = None;

static mut mono_install_assembly_preload_hook: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(MonoAssemblyPreLoadFunc, *mut ::core::ffi::c_void) -> (),
> = None;

#[no_mangle]
pub static mut mono_jit_exec: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(
        *mut MonoDomain,
        *mut MonoAssembly,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
> = None;

#[no_mangle]
pub static mut mono_jit_init_version: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*const ::core::ffi::c_char, *const ::core::ffi::c_char) -> *mut MonoDomain,
> = None;

static mut mono_jit_set_aot_mode: Option<unsafe extern "C" fn(MonoAotMode) -> ()> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

static mut mono_jit_set_trace_options: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
> = None;

#[no_mangle]
pub static mut mono_marshal_get_vtfixup_ftnptr: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoImage, DWORD, WORD) -> *mut ::core::ffi::c_void,
> = None;

#[no_mangle]
pub static mut mono_object_get_domain: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoObject) -> *mut MonoDomain,
> = None;

#[no_mangle]
pub static mut mono_object_get_virtual_method: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoObject, *mut MonoMethod) -> *mut MonoMethod,
> = None;

#[no_mangle]
pub static mut mono_object_new: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoDomain, *mut MonoClass) -> *mut MonoObject,
> = None;

#[no_mangle]
pub static mut mono_object_unbox: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoObject) -> *mut ::core::ffi::c_void,
> = None;

static mut mono_profiler_create: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoProfiler) -> MonoProfilerHandle,
> = None;

static mut mono_profiler_install: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoProfiler, MonoProfileFunc) -> (),
> = None;

static mut mono_profiler_set_runtime_shutdown_begin_callback: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(MonoProfilerHandle, MonoProfilerRuntimeShutdownBeginCallback) -> (),
> = None;

#[no_mangle]
pub static mut mono_reflection_type_from_name: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut MonoImage) -> *mut MonoType,
> = None;

#[no_mangle]
pub static mut mono_runtime_invoke: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(
        *mut MonoMethod,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
        *mut *mut MonoObject,
    ) -> *mut MonoObject,
> = None;

#[no_mangle]
pub static mut mono_runtime_object_init: Option<unsafe extern "C" fn(*mut MonoObject) -> ()> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

#[no_mangle]
pub static mut mono_runtime_quit: Option<unsafe extern "C" fn() -> ()> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

static mut mono_set_crash_chaining: Option<unsafe extern "C" fn(BOOL) -> ()> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

static mut mono_set_dirs: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*const ::core::ffi::c_char, *const ::core::ffi::c_char) -> (),
> = None;

static mut mono_set_verbose_level: Option<unsafe extern "C" fn(DWORD) -> ()> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

#[no_mangle]
pub static mut mono_string_new: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoDomain, *const ::core::ffi::c_char) -> *mut MonoString,
> = None;

static mut mono_stringify_assembly_name: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoAssemblyName) -> *mut ::core::ffi::c_char,
> = None;

#[no_mangle]
pub static mut mono_thread_attach: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(*mut MonoDomain) -> *mut MonoThread,
> = None;

#[no_mangle]
pub static mut mono_thread_manage: Option<unsafe extern "C" fn() -> ()> = None; // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)

#[no_mangle]
pub static mut mono_trace_set_print_handler: Option<unsafe extern "C" fn(MonoPrintCallback) -> ()> = // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    None;

#[no_mangle]
pub static mut mono_trace_set_printerr_handler: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(MonoPrintCallback) -> (),
> = None;

#[no_mangle]
pub static mut mono_trace_set_log_handler: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(MonoLogCallback, *mut ::core::ffi::c_void) -> (),
> = None;

static mut wine_mono_assembly_load_from_gac: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(
        *mut MonoAssemblyName,
        *mut MonoImageOpenStatus,
        ::core::ffi::c_int,
    ) -> *mut MonoAssembly,
> = None;

static mut wine_mono_install_assembly_preload_hook: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(WineMonoAssemblyPreLoadFunc, *mut ::core::ffi::c_void) -> (),
> = None;

static mut wine_mono_install_assembly_preload_hook_v2: Option< // nolint: procaddr-cdecl (Mono's embedding API is CDECL: metahost.c)
    unsafe extern "C" fn(WineMonoAssemblyPreLoadFunc, *mut ::core::ffi::c_void) -> (),
> = None;

// One name per arch (`#ifdef __i386__ / #elif __x86_64__ / #else`); the translation kept only
// the `#else` arm, so i386 and amd64 looked for a `libmono-2.0.dll` wine-mono does not ship.
#[cfg(target_arch = "x86")]
static mut libmono2_arch_dll: [WCHAR; 25] = [b'\\' as WCHAR, b'b' as WCHAR, b'i' as WCHAR, b'n' as WCHAR, b'\\' as WCHAR, b'l' as WCHAR, b'i' as WCHAR, b'b' as WCHAR, b'm' as WCHAR, b'o' as WCHAR, b'n' as WCHAR, b'o' as WCHAR, b'-' as WCHAR, b'2' as WCHAR, b'.' as WCHAR, b'0' as WCHAR, b'-' as WCHAR, b'x' as WCHAR, b'8' as WCHAR, b'6' as WCHAR, b'.' as WCHAR, b'd' as WCHAR, b'l' as WCHAR, b'l' as WCHAR, 0];
#[cfg(target_arch = "x86_64")]
static mut libmono2_arch_dll: [WCHAR; 28] = [b'\\' as WCHAR, b'b' as WCHAR, b'i' as WCHAR, b'n' as WCHAR, b'\\' as WCHAR, b'l' as WCHAR, b'i' as WCHAR, b'b' as WCHAR, b'm' as WCHAR, b'o' as WCHAR, b'n' as WCHAR, b'o' as WCHAR, b'-' as WCHAR, b'2' as WCHAR, b'.' as WCHAR, b'0' as WCHAR, b'-' as WCHAR, b'x' as WCHAR, b'8' as WCHAR, b'6' as WCHAR, b'_' as WCHAR, b'6' as WCHAR, b'4' as WCHAR, b'.' as WCHAR, b'd' as WCHAR, b'l' as WCHAR, b'l' as WCHAR, 0];
#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
static mut libmono2_arch_dll: [WCHAR; 21] = [b'\\' as WCHAR, b'b' as WCHAR, b'i' as WCHAR, b'n' as WCHAR, b'\\' as WCHAR, b'l' as WCHAR, b'i' as WCHAR, b'b' as WCHAR, b'm' as WCHAR, b'o' as WCHAR, b'n' as WCHAR, b'o' as WCHAR, b'-' as WCHAR, b'2' as WCHAR, b'.' as WCHAR, b'0' as WCHAR, b'.' as WCHAR, b'd' as WCHAR, b'l' as WCHAR, b'l' as WCHAR, 0];

static mut GlobalCLRMetaHost: CLRMetaHost = unsafe {
    CLRMetaHost {
        ICLRMetaHost_iface: ICLRMetaHost {
            lpVtbl: &raw const CLRMetaHost_vtbl,
        },
        callback: None,
    }
};

static mut GlobalCLRMetaHostPolicy: CLRMetaHostPolicy = unsafe {
    CLRMetaHostPolicy {
        ICLRMetaHostPolicy_iface: ICLRMetaHostPolicy {
            lpVtbl: &raw const CLRMetaHostPolicy_vtbl,
        },
    }
};

static mut env_overrides: list = unsafe {
    list {
        next: &raw const env_overrides as *mut list,
        prev: &raw const env_overrides as *mut list,
    }
};

pub const NUM_RUNTIMES: i32 = 4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CLRMetaHost {
    pub ICLRMetaHost_iface: ICLRMetaHost,
    pub callback: RuntimeLoadedCallbackFnPtr,
}

#[repr(C)]
pub struct _MonoProfilerDesc {
    _private: [u8; 0],
}
pub type MonoProfilerHandle = *mut _MonoProfilerDesc;
pub type MonoProfilerRuntimeShutdownBeginCallback = Option<unsafe extern "C" fn(prof: *mut MonoProfiler)>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct InstalledRuntimeEnum {
    pub IEnumUnknown_iface: IEnumUnknown,
    pub ref_: LONG,
    pub pos: ULONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CLRMetaHostPolicy {
    pub ICLRMetaHostPolicy_iface: ICLRMetaHostPolicy,
}

pub const ASSEMBLY_SEARCH_GAC: u32 = 1;
pub const ASSEMBLY_SEARCH_UNDEFINED: u32 = 2;
pub const ASSEMBLY_SEARCH_PRIVATEPATH: u32 = 4;
pub const ASSEMBLY_SEARCH_MONOGAC: u32 = 8;
pub const ASSEMBLY_SEARCH_DEFAULT: u32 = ASSEMBLY_SEARCH_GAC | ASSEMBLY_SEARCH_PRIVATEPATH | ASSEMBLY_SEARCH_MONOGAC;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct override_entry {
    pub name: *mut i8,
    pub flags: DWORD,
    pub entry: list,
}
unsafe extern "C" fn image_open_module_handle_dummy(
    module_handle: HMODULE,
    fname: *mut core::ffi::c_char,
    has_entry_point: UINT,
    status: *mut MonoImageOpenStatus,
) -> *mut MonoImage {
    return (mono_image_open.unwrap_unchecked())(fname, status);
}

unsafe extern "C" fn set_crash_chaining_dummy(crash_chaining: BOOL) {}

unsafe extern "C" fn set_print_handler_dummy(callback: MonoPrintCallback) {}

unsafe extern "C" fn set_log_handler_dummy(
    callback: MonoLogCallback,
    user_data: *mut core::ffi::c_void,
) {}

unsafe extern "C" fn load_mono(mono_path: LPCWSTR) -> HRESULT {
    static lib: [WCHAR; 5] = [0x005Cu16, 0x006C, 0x0069, 0x0062, 0x0000];
    static etc: [WCHAR; 5] = [0x005Cu16, 0x0065, 0x0074, 0x0063, 0x0000];
    let mut mono_dll_path: [WCHAR; (MAX_PATH + 16) as _] = [0; (MAX_PATH + 16) as _];
    let mut mono_lib_path: [WCHAR; (MAX_PATH + 4) as _] = [0; (MAX_PATH + 4) as _];
    let mut mono_etc_path: [WCHAR; (MAX_PATH + 4) as _] = [0; (MAX_PATH + 4) as _];
    let mut mono_lib_path_a: [::core::ffi::c_char; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut mono_etc_path_a: [::core::ffi::c_char; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut aot_size: ::core::ffi::c_int = 0;
    let mut aot_setting: [::core::ffi::c_char; 256] = [0; 256];
    let mut trace_size: ::core::ffi::c_int = 0;
    let mut trace_setting: [::core::ffi::c_char; 256] = [0; 256];
    let mut verbose_size: ::core::ffi::c_int = 0;
    let mut verbose_setting: [::core::ffi::c_char; 256] = [0; 256];

    if is_mono_shutdown != 0 {
        ERR!("Cannot load Mono after it has been shut down.\n");
        return E_FAIL;
    }

    if mono_handle.is_null() {
        'fail: {
            lstrcpyW(&raw mut mono_lib_path as LPWSTR, mono_path);
            lstrcatW(&raw mut mono_lib_path as LPWSTR, &raw const lib as LPCWSTR);
            WideCharToMultiByte(
                CP_UTF8,
                0,
                &raw mut mono_lib_path as *mut WCHAR as LPCWSTR,
                -(1),
                &raw mut mono_lib_path_a as LPSTR,
                (MAX_PATH as i32),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );

            lstrcpyW(&raw mut mono_etc_path as LPWSTR, mono_path);
            lstrcatW(&raw mut mono_etc_path as LPWSTR, &raw const etc as LPCWSTR);
            WideCharToMultiByte(
                CP_UTF8,
                0,
                &raw mut mono_etc_path as *mut WCHAR as LPCWSTR,
                -(1),
                &raw mut mono_etc_path_a as LPSTR,
                (MAX_PATH as i32),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );

            if find_mono_dll(mono_path, &raw mut mono_dll_path as LPWSTR) == 0 {
                break 'fail;
            }

            mono_handle = LoadLibraryW(&raw mut mono_dll_path as *mut WCHAR as LPCWSTR) as HMODULE;

            if mono_handle.is_null() {
                break 'fail;
            }

            mono_assembly_get_image = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_assembly_get_image\0" as *const u8 as LPCSTR));
            if mono_assembly_get_image.is_none() { break 'fail; }
            let _ = 0;
            mono_assembly_load_from = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_assembly_load_from\0" as *const u8 as LPCSTR));
            if mono_assembly_load_from.is_none() { break 'fail; }
            let _ = 0;
            mono_assembly_name_get_name = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_assembly_name_get_name\0" as *const u8 as LPCSTR));
            if mono_assembly_name_get_name.is_none() { break 'fail; }
            let _ = 0;
            mono_assembly_name_get_culture = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_assembly_name_get_culture\0" as *const u8 as LPCSTR));
            if mono_assembly_name_get_culture.is_none() { break 'fail; }
            let _ = 0;
            mono_assembly_name_get_version = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_assembly_name_get_version\0" as *const u8 as LPCSTR));
            if mono_assembly_name_get_version.is_none() { break 'fail; }
            let _ = 0;
            mono_assembly_open = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_assembly_open\0" as *const u8 as LPCSTR));
            if mono_assembly_open.is_none() { break 'fail; }
            let _ = 0;
            mono_config_parse = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_config_parse\0" as *const u8 as LPCSTR));
            if mono_config_parse.is_none() { break 'fail; }
            let _ = 0;
            mono_class_from_mono_type = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_class_from_mono_type\0" as *const u8 as LPCSTR));
            if mono_class_from_mono_type.is_none() { break 'fail; }
            let _ = 0;
            mono_class_from_name = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_class_from_name\0" as *const u8 as LPCSTR));
            if mono_class_from_name.is_none() { break 'fail; }
            let _ = 0;
            mono_class_get_method_from_name = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_class_get_method_from_name\0" as *const u8 as LPCSTR));
            if mono_class_get_method_from_name.is_none() { break 'fail; }
            let _ = 0;
            mono_domain_get = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_domain_get\0" as *const u8 as LPCSTR));
            if mono_domain_get.is_none() { break 'fail; }
            let _ = 0;
            mono_domain_get_by_id = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_domain_get_by_id\0" as *const u8 as LPCSTR));
            if mono_domain_get_by_id.is_none() { break 'fail; }
            let _ = 0;
            mono_domain_set = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_domain_set\0" as *const u8 as LPCSTR));
            if mono_domain_set.is_none() { break 'fail; }
            let _ = 0;
            mono_domain_set_config = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_domain_set_config\0" as *const u8 as LPCSTR));
            if mono_domain_set_config.is_none() { break 'fail; }
            let _ = 0;
            mono_free = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_free\0" as *const u8 as LPCSTR));
            if mono_free.is_none() { break 'fail; }
            let _ = 0;
            mono_get_corlib = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_get_corlib\0" as *const u8 as LPCSTR));
            if mono_get_corlib.is_none() { break 'fail; }
            let _ = 0;
            mono_image_open = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_image_open\0" as *const u8 as LPCSTR));
            if mono_image_open.is_none() { break 'fail; }
            let _ = 0;
            mono_install_assembly_preload_hook = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_install_assembly_preload_hook\0" as *const u8 as LPCSTR));
            if mono_install_assembly_preload_hook.is_none() { break 'fail; }
            let _ = 0;
            mono_jit_exec = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_jit_exec\0" as *const u8 as LPCSTR));
            if mono_jit_exec.is_none() { break 'fail; }
            let _ = 0;
            mono_jit_init_version = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_jit_init_version\0" as *const u8 as LPCSTR));
            if mono_jit_init_version.is_none() { break 'fail; }
            let _ = 0;
            mono_jit_set_trace_options = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_jit_set_trace_options\0" as *const u8 as LPCSTR));
            if mono_jit_set_trace_options.is_none() { break 'fail; }
            let _ = 0;
            mono_marshal_get_vtfixup_ftnptr = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_marshal_get_vtfixup_ftnptr\0" as *const u8 as LPCSTR));
            if mono_marshal_get_vtfixup_ftnptr.is_none() { break 'fail; }
            let _ = 0;
            mono_object_get_domain = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_object_get_domain\0" as *const u8 as LPCSTR));
            if mono_object_get_domain.is_none() { break 'fail; }
            let _ = 0;
            mono_object_get_virtual_method = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_object_get_virtual_method\0" as *const u8 as LPCSTR));
            if mono_object_get_virtual_method.is_none() { break 'fail; }
            let _ = 0;
            mono_object_new = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_object_new\0" as *const u8 as LPCSTR));
            if mono_object_new.is_none() { break 'fail; }
            let _ = 0;
            mono_object_unbox = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_object_unbox\0" as *const u8 as LPCSTR));
            if mono_object_unbox.is_none() { break 'fail; }
            let _ = 0;
            mono_reflection_type_from_name = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_reflection_type_from_name\0" as *const u8 as LPCSTR));
            if mono_reflection_type_from_name.is_none() { break 'fail; }
            let _ = 0;
            mono_runtime_invoke = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_runtime_invoke\0" as *const u8 as LPCSTR));
            if mono_runtime_invoke.is_none() { break 'fail; }
            let _ = 0;
            mono_runtime_object_init = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_runtime_object_init\0" as *const u8 as LPCSTR));
            if mono_runtime_object_init.is_none() { break 'fail; }
            let _ = 0;
            mono_runtime_quit = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_runtime_quit\0" as *const u8 as LPCSTR));
            if mono_runtime_quit.is_none() { break 'fail; }
            let _ = 0;
            mono_set_dirs = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_set_dirs\0" as *const u8 as LPCSTR));
            if mono_set_dirs.is_none() { break 'fail; }
            let _ = 0;
            mono_set_verbose_level = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_set_verbose_level\0" as *const u8 as LPCSTR));
            if mono_set_verbose_level.is_none() { break 'fail; }
            let _ = 0;
            mono_stringify_assembly_name = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_stringify_assembly_name\0" as *const u8 as LPCSTR));
            if mono_stringify_assembly_name.is_none() { break 'fail; }
            let _ = 0;
            mono_string_new = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_string_new\0" as *const u8 as LPCSTR));
            if mono_string_new.is_none() { break 'fail; }
            let _ = 0;
            mono_thread_attach = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_thread_attach\0" as *const u8 as LPCSTR));
            if mono_thread_attach.is_none() { break 'fail; }
            let _ = 0;
            mono_thread_manage = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_thread_manage\0" as *const u8 as LPCSTR));
            if mono_thread_manage.is_none() { break 'fail; }
            let _ = 0;

            mono_callspec_set_assembly = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_callspec_set_assembly\0" as *const u8 as LPCSTR));
            if mono_callspec_set_assembly.is_none() { mono_callspec_set_assembly = None; }
            mono_image_open_from_module_handle = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_image_open_from_module_handle\0" as *const u8 as LPCSTR));
            if mono_image_open_from_module_handle.is_none() { mono_image_open_from_module_handle = Some(image_open_module_handle_dummy); }
            mono_jit_set_aot_mode = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_jit_set_aot_mode\0" as *const u8 as LPCSTR));
            if mono_jit_set_aot_mode.is_none() { mono_jit_set_aot_mode = None; }
            mono_profiler_create = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_profiler_create\0" as *const u8 as LPCSTR));
            if mono_profiler_create.is_none() { mono_profiler_create = None; }
            mono_profiler_install = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_profiler_install\0" as *const u8 as LPCSTR));
            if mono_profiler_install.is_none() { mono_profiler_install = None; }
            mono_profiler_set_runtime_shutdown_begin_callback = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_profiler_set_runtime_shutdown_begin_callback\0" as *const u8 as LPCSTR));
            if mono_profiler_set_runtime_shutdown_begin_callback.is_none() { mono_profiler_set_runtime_shutdown_begin_callback = None; }
            mono_set_crash_chaining = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_set_crash_chaining\0" as *const u8 as LPCSTR));
            if mono_set_crash_chaining.is_none() { mono_set_crash_chaining = Some(set_crash_chaining_dummy); }
            mono_trace_set_print_handler = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_trace_set_print_handler\0" as *const u8 as LPCSTR));
            if mono_trace_set_print_handler.is_none() { mono_trace_set_print_handler = Some(set_print_handler_dummy); }
            mono_trace_set_printerr_handler = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_trace_set_printerr_handler\0" as *const u8 as LPCSTR));
            if mono_trace_set_printerr_handler.is_none() { mono_trace_set_printerr_handler = Some(set_print_handler_dummy); }
            mono_trace_set_log_handler = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_trace_set_log_handler\0" as *const u8 as LPCSTR));
            if mono_trace_set_log_handler.is_none() { mono_trace_set_log_handler = Some(set_log_handler_dummy); }
            wine_mono_assembly_load_from_gac = ::core::mem::transmute(GetProcAddress(mono_handle, b"wine_mono_assembly_load_from_gac\0" as *const u8 as LPCSTR));
            if wine_mono_assembly_load_from_gac.is_none() { wine_mono_assembly_load_from_gac = None; }
            wine_mono_install_assembly_preload_hook = ::core::mem::transmute(GetProcAddress(mono_handle, b"wine_mono_install_assembly_preload_hook\0" as *const u8 as LPCSTR));
            if wine_mono_install_assembly_preload_hook.is_none() { wine_mono_install_assembly_preload_hook = None; }
            wine_mono_install_assembly_preload_hook_v2 = ::core::mem::transmute(GetProcAddress(mono_handle, b"wine_mono_install_assembly_preload_hook_v2\0" as *const u8 as LPCSTR));
            if wine_mono_install_assembly_preload_hook_v2.is_none() { wine_mono_install_assembly_preload_hook_v2 = None; }

            if mono_callspec_set_assembly.is_none() {
                mono_callspec_set_assembly = ::core::mem::transmute(GetProcAddress(mono_handle, b"mono_trace_set_assembly\0" as *const u8 as LPCSTR));
                if mono_callspec_set_assembly.is_none() {
                    break 'fail;
                }
            }

            if mono_profiler_create.is_some() {
                /* Profiler API v2 */
                let handle: MonoProfilerHandle = (mono_profiler_create.unwrap_unchecked())(core::ptr::null_mut());
                (mono_profiler_set_runtime_shutdown_begin_callback.unwrap_unchecked())(handle, Some(mono_shutdown_callback_fn));
            } else if mono_profiler_install.is_some() {
                /* Profiler API v1 */
                (mono_profiler_install.unwrap_unchecked())(core::ptr::null_mut(), Some(mono_shutdown_callback_fn));
            }

            (mono_set_crash_chaining.unwrap_unchecked())((TRUE as i32));

            (mono_trace_set_print_handler.unwrap_unchecked())(Some(mono_print_handler_fn));
            (mono_trace_set_printerr_handler.unwrap_unchecked())(Some(mono_print_handler_fn));
            (mono_trace_set_log_handler.unwrap_unchecked())(Some(mono_log_handler_fn), core::ptr::null_mut());

            (mono_set_dirs.unwrap_unchecked())(&raw mut mono_lib_path_a as *mut ::core::ffi::c_char, &raw mut mono_etc_path_a as *mut ::core::ffi::c_char);

            (mono_config_parse.unwrap_unchecked())(core::ptr::null());

            if wine_mono_install_assembly_preload_hook_v2.is_some() {
                (wine_mono_install_assembly_preload_hook_v2.unwrap_unchecked())(Some(wine_mono_assembly_preload_hook_v2_fn), core::ptr::null_mut());
            } else if wine_mono_install_assembly_preload_hook.is_some() {
                (wine_mono_install_assembly_preload_hook.unwrap_unchecked())(Some(wine_mono_assembly_preload_hook_fn), core::ptr::null_mut());
            } else {
                (mono_install_assembly_preload_hook.unwrap_unchecked())(Some(mono_assembly_preload_hook_fn), core::ptr::null_mut());
            }

            aot_size = GetEnvironmentVariableA(b"WINE_MONO_AOT\0" as *const u8 as LPCSTR, &raw mut aot_setting as LPSTR, core::mem::size_of::<[::core::ffi::c_char; 256]>() as DWORD) as ::core::ffi::c_int;

            if aot_size != 0 {
                let mode: MonoAotMode;
                if strcmp(&raw mut aot_setting as *mut ::core::ffi::c_char, b"interp\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                    mode = MONO_AOT_MODE_INTERP_ONLY;
                } else if strcmp(&raw mut aot_setting as *mut ::core::ffi::c_char, b"none\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                    mode = MONO_AOT_MODE_NONE;
                } else {
                    ERR!("unknown WINE_MONO_AOT setting, valid settings are interp and none\n");
                    mode = MONO_AOT_MODE_NONE;
                }
                if mono_jit_set_aot_mode.is_some() {
                    (mono_jit_set_aot_mode.unwrap_unchecked())(mode);
                } else {
                    ERR!("mono_jit_set_aot_mode export not found\n");
                }
            }

            trace_size = GetEnvironmentVariableA(b"WINE_MONO_TRACE\0" as *const u8 as LPCSTR, &raw mut trace_setting as LPSTR, core::mem::size_of::<[::core::ffi::c_char; 256]>() as DWORD) as ::core::ffi::c_int;

            if trace_size != 0 {
                (mono_jit_set_trace_options.unwrap_unchecked())(&raw mut trace_setting as *mut ::core::ffi::c_char);
            }

            verbose_size = GetEnvironmentVariableA(b"WINE_MONO_VERBOSE\0" as *const u8 as LPCSTR, &raw mut verbose_setting as LPSTR, core::mem::size_of::<[::core::ffi::c_char; 256]>() as DWORD) as ::core::ffi::c_int;

            if verbose_size != 0 {
                (mono_set_verbose_level.unwrap_unchecked())(((verbose_setting[0 as usize] as ::core::ffi::c_int) - ('0' as ::core::ffi::c_int)) as DWORD);
            }
            return S_OK;
        }

        ERR!("Could not load Mono into this process\n");
        FreeLibrary(mono_handle);
        mono_handle = core::ptr::null_mut();
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn get_exe_basename_utf8() -> *mut ::core::ffi::c_char {
    let mut filenameW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut basenameW: *mut WCHAR;

    GetModuleFileNameW(::core::ptr::null_mut(), filenameW.as_mut_ptr(), MAX_PATH);

    basenameW = wcsrchr(filenameW.as_mut_ptr(), '\\' as u16) as *mut _;
    if !basenameW.is_null() {
        basenameW = basenameW.offset(1);
    } else {
        basenameW = filenameW.as_mut_ptr();
    }

    WtoA(basenameW)
}
#[no_mangle]
pub unsafe extern "C" fn get_root_domain() -> *mut MonoDomain {
    static mut root_domain: *mut MonoDomain = core::ptr::null_mut();

    if !root_domain.is_null() {
        return root_domain;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(runtime_list_cs));

    if root_domain.is_null() {
        let mut exe_basename: *mut core::ffi::c_char;

        exe_basename = get_exe_basename_utf8();

        root_domain = (mono_jit_init_version.unwrap_unchecked())(exe_basename, b"v4.0.30319\0".as_ptr() as *const core::ffi::c_char);

        free(exe_basename as *mut core::ffi::c_void);

        is_mono_started = (TRUE as i32);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(runtime_list_cs));

    return root_domain;
}

unsafe extern "C" fn mono_shutdown_callback_fn(prof: *mut MonoProfiler) {
    is_mono_shutdown = (TRUE as i32);
}
unsafe extern "system" fn thread_set_fn() -> HRESULT {
    WARN!("stub\n");
    S_OK
}
unsafe extern "system" fn thread_unset_fn() -> HRESULT {
    WARN!("stub\n");
    S_OK
}
unsafe extern "C" fn CLRRuntimeInfo_GetRuntimeHost(
    This: *mut CLRRuntimeInfo,
    result: *mut *mut RuntimeHost,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut mono_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if !(*This).loaded_runtime.is_null() {
        *result = (*This).loaded_runtime as *mut RuntimeHost;
        return hr;
    }

    if get_mono_path(mono_path.as_mut_ptr(), (FALSE) as BOOL) == 0 {
        ERR!("Wine Mono is not installed\n");
        return CLR_E_SHIM_RUNTIME;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(runtime_list_cs));

    if !(*This).loaded_runtime.is_null() {
        *result = (*This).loaded_runtime as *mut RuntimeHost;
        LeaveCriticalSection(core::ptr::addr_of_mut!(runtime_list_cs));
        return hr;
    }

    if GlobalCLRMetaHost.callback.is_some() {
        GlobalCLRMetaHost.callback.unwrap_unchecked()(
            core::ptr::addr_of_mut!((*This).ICLRRuntimeInfo_iface),
            Some(thread_set_fn),
            Some(thread_unset_fn),
        );
    }

    hr = load_mono(mono_path.as_ptr());

    if hr >= 0 {
        hr = RuntimeHost_Construct(This, core::ptr::addr_of_mut!((*This).loaded_runtime));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(runtime_list_cs));

    if hr >= 0 {
        *result = (*This).loaded_runtime as *mut RuntimeHost;
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn expect_no_runtimes() {
    if !mono_handle.is_null() && is_mono_started != 0 && is_mono_shutdown == 0 {
        ERR!("Process exited with a Mono runtime loaded.\n");
        return;
    }
}

unsafe extern "C" fn impl_from_ICLRRuntimeInfo(iface: *mut ICLRRuntimeInfo) -> *mut CLRRuntimeInfo {
    return CONTAINING_RECORD!(iface, CLRRuntimeInfo, ICLRRuntimeInfo_iface);
}

unsafe extern "system" fn CLRRuntimeInfo_QueryInterface(
    iface: *mut ICLRRuntimeInfo,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ICLRRuntimeInfo) != false || IsEqualGUID!(riid, &IID_IUnknown) != false {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    ICLRRuntimeInfo_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn CLRRuntimeInfo_AddRef(iface: *mut ICLRRuntimeInfo) -> ULONG {
    2
}
unsafe extern "system" fn CLRRuntimeInfo_Release(iface: *mut ICLRRuntimeInfo) -> ULONG {
    1
}

unsafe extern "system" fn CLRRuntimeInfo_GetVersionString(
    iface: *mut ICLRRuntimeInfo,
    pwzBuffer: LPWSTR,
    pcchBuffer: *mut DWORD,
) -> HRESULT {
    let This: *mut CLRRuntimeInfo = impl_from_ICLRRuntimeInfo(iface) as *mut CLRRuntimeInfo;
    let buffer_size: DWORD = *pcchBuffer;
    let mut hr: HRESULT = S_OK;
    let mut version: [::core::ffi::c_char; 11] = [0; 11];
    let mut size: DWORD;

    size = snprintf(
        version.as_mut_ptr(),
        ::core::mem::size_of::<[::core::ffi::c_char; 11]>(),
        b"v%lu.%lu.%lu\0".as_ptr() as *const ::core::ffi::c_char,
        (*This).major,
        (*This).minor,
        (*This).build,
    ) as DWORD;

    assert!(size as usize <= ::core::mem::size_of::<[::core::ffi::c_char; 11]>());

    *pcchBuffer = MultiByteToWideChar(
        CP_UTF8,
        0,
        version.as_ptr(),
        -1,
        core::ptr::null_mut(),
        0,
    ) as DWORD;

    if !pwzBuffer.is_null() {
        if buffer_size >= *pcchBuffer {
            MultiByteToWideChar(
                CP_UTF8,
                0,
                version.as_ptr(),
                -1,
                pwzBuffer,
                buffer_size as core::ffi::c_int,
            );
        } else {
            hr = E_NOT_SUFFICIENT_BUFFER;
        }
    }

    hr
}

unsafe extern "C" fn get_install_root(mut install_dir: LPWSTR) -> BOOL {
    static mut dotnet_key: [WCHAR; 34] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x002E,
    0x004E, 0x0045, 0x0054, 0x0046, 0x0072, 0x0061, 0x006D, 0x0065, 0x0077, 0x006F,
    0x0072, 0x006B, 0x005C, 0x0000,
];
    static mut install_root: [WCHAR; 12] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0052, 0x006F, 0x006F,
    0x0074, 0x0000,
];
    let mut len: DWORD = 0;
    let mut key: HKEY = ::core::ptr::null_mut::<HKEY__>();
    if RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        &raw const dotnet_key as LPCWSTR,
        0 as DWORD,
        KEY_READ as REGSAM,
        &raw mut key,
    ) != 0
    {
        return (FALSE) as BOOL;
    }
    len = (MAX_PATH as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
    if RegQueryValueExW(
        key,
        &raw const install_root as LPCWSTR,
        ::core::ptr::null_mut::<DWORD>(),
        ::core::ptr::null_mut::<DWORD>(),
        install_dir as LPBYTE,
        &raw mut len,
    ) != 0
    {
        RegCloseKey(key);
        return (FALSE) as BOOL;
    }
    RegCloseKey(key);
    return (TRUE) as BOOL;
}

unsafe extern "system" fn CLRRuntimeInfo_GetRuntimeDirectory(iface: *mut ICLRRuntimeInfo, pwzBuffer: LPWSTR, pcchBuffer: *mut DWORD) -> HRESULT {
    static mut slash: [WCHAR; 2] = [0x005Cu16, 0x0000];
    let buffer_size: DWORD = *pcchBuffer;
    let mut system_dir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut version: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut version_size: DWORD = 0;
    let mut size: DWORD;
    let mut hr: HRESULT = S_OK;

    if get_install_root(system_dir.as_mut_ptr()) == 0 {
        ERR!("error reading registry key for installroot\n");
        return E_FAIL;
    } else {
        version_size = MAX_PATH;
        ICLRRuntimeInfo_GetVersionString(iface, version.as_mut_ptr(), &mut version_size);
        lstrcatW(system_dir.as_mut_ptr(), version.as_ptr());
        lstrcatW(system_dir.as_mut_ptr(), slash.as_ptr());
        size = (lstrlenW(system_dir.as_ptr()) + 1) as DWORD;
    }

    *pcchBuffer = size;

    if !pwzBuffer.is_null() {
        if buffer_size >= size {
            lstrcpyW(pwzBuffer, system_dir.as_ptr());
        } else {
            hr = E_NOT_SUFFICIENT_BUFFER;
        }
    }

    return hr;
}
unsafe extern "system" fn CLRRuntimeInfo_IsLoaded(
    iface: *mut ICLRRuntimeInfo,
    hndProcess: HANDLE,
    pbLoaded: *mut BOOL,
) -> HRESULT {
    // FIXME("%p %p %p\n", iface, hndProcess, pbLoaded);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeInfo_LoadErrorString(
    iface: *mut ICLRRuntimeInfo,
    iResourceID: UINT,
    pwzBuffer: LPWSTR,
    pcchBuffer: *mut DWORD,
    iLocaleid: LONG,
) -> HRESULT {
    // FIXME("%p %u %p %p %lx\n", iface, iResourceID, pwzBuffer, pcchBuffer, iLocaleid);
    E_NOTIMPL
}

unsafe extern "system" fn CLRRuntimeInfo_LoadLibrary(iface: *mut ICLRRuntimeInfo, pwzDllName: LPCWSTR, phndModule: *mut HMODULE) -> HRESULT {
    let mut version: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hr: HRESULT;
    let mut cchBuffer: DWORD;

    cchBuffer = MAX_PATH;
    hr = ICLRRuntimeInfo_GetVersionString(iface, version.as_mut_ptr(), &mut cchBuffer);
    if hr < 0 {
        return hr;
    }

    return LoadLibraryShim(pwzDllName, version.as_ptr(), core::ptr::null_mut(), phndModule);
}
unsafe extern "system" fn CLRRuntimeInfo_GetProcAddress(
    iface: *mut ICLRRuntimeInfo,
    pszProcName: LPCSTR,
    ppProc: *mut LPVOID,
) -> HRESULT {
    // FIXME("%p %s %p\n", iface, debugstr_a(pszProcName), ppProc);
    E_NOTIMPL
}

unsafe extern "system" fn CLRRuntimeInfo_GetInterface(
    iface: *mut ICLRRuntimeInfo,
    rclsid: REFCLSID,
    riid: REFIID,
    ppUnk: *mut LPVOID,
) -> HRESULT {
    let This: *mut CLRRuntimeInfo = impl_from_ICLRRuntimeInfo(iface);
    let mut host: *mut RuntimeHost = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = CLRRuntimeInfo_GetRuntimeHost(This, &mut host);

    if hr >= 0 {
        hr = RuntimeHost_GetInterface(host, rclsid, riid, ppUnk);
    }

    return hr;
}
unsafe extern "system" fn CLRRuntimeInfo_IsLoadable(
    iface: *mut ICLRRuntimeInfo,
    pbLoadable: *mut BOOL,
) -> HRESULT {
    // FIXME("%p %p\n", iface, pbLoadable);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeInfo_SetDefaultStartupFlags(
    iface: *mut ICLRRuntimeInfo,
    dwStartupFlags: DWORD,
    pwzHostConfigFile: LPCWSTR,
) -> HRESULT {
    // FIXME("%p %lx %s\n", iface, dwStartupFlags, debugstr_w(pwzHostConfigFile));
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeInfo_GetDefaultStartupFlags(
    iface: *mut ICLRRuntimeInfo,
    pdwStartupFlags: *mut DWORD,
    pwzHostConfigFile: LPWSTR,
    pcchHostConfigFile: *mut DWORD,
) -> HRESULT {
    // FIXME("%p %p %p %p\n", iface, pdwStartupFlags, pwzHostConfigFile, pcchHostConfigFile);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeInfo_BindAsLegacyV2Runtime(
    iface: *mut ICLRRuntimeInfo,
) -> HRESULT {
    // FIXME("%p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeInfo_IsStarted(
    iface: *mut ICLRRuntimeInfo,
    pbStarted: *mut BOOL,
    pdwStartupFlags: *mut DWORD,
) -> HRESULT {
    // FIXME("%p %p %p\n", iface, pbStarted, pdwStartupFlags);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn ICLRRuntimeInfo_GetRuntimeHost(iface: *mut ICLRRuntimeInfo, result: *mut *mut RuntimeHost) -> HRESULT {
    let This: *mut CLRRuntimeInfo = impl_from_ICLRRuntimeInfo(iface);

    assert!((*This).ICLRRuntimeInfo_iface.lpVtbl == &raw const CLRRuntimeInfoVtbl);

    return CLRRuntimeInfo_GetRuntimeHost(This, result);
}

unsafe extern "C" fn find_mono_dll(path: LPCWSTR, dll_path: LPWSTR) -> BOOL {
    static mono2_dll: [u16; 18] = [
    0x005Cu16, 0x0062, 0x0069, 0x006E, 0x005C, 0x006D, 0x006F, 0x006E, 0x006F, 0x002D,
    0x0032, 0x002E, 0x0030, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000,
];
    static libmono2_dll: [u16; 21] = [
    0x005Cu16, 0x0062, 0x0069, 0x006E, 0x005C, 0x006C, 0x0069, 0x0062, 0x006D, 0x006F,
    0x006E, 0x006F, 0x002D, 0x0032, 0x002E, 0x0030, 0x002E, 0x0064, 0x006C, 0x006C,
    0x0000,
];
    let mut attributes: DWORD = INVALID_FILE_ATTRIBUTES;

    lstrcpyW(dll_path, path);
    lstrcatW(dll_path, libmono2_arch_dll.as_ptr());
    attributes = GetFileAttributesW(dll_path);

    if attributes == INVALID_FILE_ATTRIBUTES {
        lstrcpyW(dll_path, path);
        lstrcatW(dll_path, mono2_dll.as_ptr());
        attributes = GetFileAttributesW(dll_path);
    }

    if attributes == INVALID_FILE_ATTRIBUTES {
        lstrcpyW(dll_path, path);
        lstrcatW(dll_path, libmono2_dll.as_ptr());
        attributes = GetFileAttributesW(dll_path);
    }

    (attributes != INVALID_FILE_ATTRIBUTES) as BOOL
}

unsafe extern "C" fn get_mono_path_local(path: LPWSTR) -> BOOL {
    static subdir_mono: [u16; 15] = [
    0x005Cu16, 0x006D, 0x006F, 0x006E, 0x006F, 0x005C, 0x006D, 0x006F, 0x006E, 0x006F,
    0x002D, 0x0032, 0x002E, 0x0030, 0x0000,
];
    let mut base_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut mono_dll_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    /* c:\windows\mono\mono-2.0 */
    GetWindowsDirectoryW(base_path.as_mut_ptr(), MAX_PATH);
    lstrcatW(base_path.as_mut_ptr(), subdir_mono.as_ptr());

    if find_mono_dll(base_path.as_ptr(), mono_dll_path.as_mut_ptr()) != 0
    {
        lstrcpyW(path, base_path.as_ptr());
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn get_mono_path_registry(mut path: LPWSTR) -> BOOL {
    static mut keyname: [u16; 19] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0065, 0x005C, 0x004D, 0x006F, 0x006E, 0x006F, 0x0000,
];
    static mut valuename: [u16; 12] = [
    0x0052u16, 0x0075, 0x006E, 0x0074, 0x0069, 0x006D, 0x0065, 0x0050, 0x0061, 0x0074,
    0x0068, 0x0000,
];
    let mut base_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut mono_dll_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: DWORD;
    let mut valuesize: DWORD;
    let mut ret: BOOL = (FALSE) as BOOL;

    res = RegOpenKeyW(HKEY_CURRENT_USER, &raw const keyname as LPCWSTR, &raw mut hkey) as DWORD;
    if res != ERROR_SUCCESS as DWORD {
        return (FALSE) as BOOL;
    }

    valuesize = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
    res = RegGetValueW(
        hkey,
        core::ptr::null::<WCHAR>(),
        &raw const valuename as LPCWSTR,
        RRF_RT_REG_SZ as DWORD,
        core::ptr::null_mut::<DWORD>(),
        &raw mut base_path as *mut WCHAR as PVOID,
        &raw mut valuesize,
    ) as DWORD;
    if res == ERROR_SUCCESS as DWORD
        && find_mono_dll(&raw mut base_path as *mut WCHAR as LPCWSTR, &raw mut mono_dll_path as LPWSTR) != 0
    {
        lstrcpyW(path, &raw mut base_path as *mut WCHAR as LPCWSTR);
        ret = (TRUE) as BOOL;
    }

    RegCloseKey(hkey);

    return ret;
}

unsafe extern "C" fn get_mono_path_dos(dir: *const WCHAR, path: LPWSTR) -> BOOL {
    static unix_prefix: [WCHAR; 9] = [0x005Cu16, 0x005C, 0x003F, 0x005C, 0x0075, 0x006E, 0x0069, 0x0078, 0x005C];
    static basedir: [WCHAR; 17] = [
    0x005Cu16, 0x0077, 0x0069, 0x006E, 0x0065, 0x002D, 0x006D, 0x006F, 0x006E, 0x006F,
    0x002D, 0x0039, 0x002E, 0x0034, 0x002E, 0x0030, 0x0000,
];
    let mut dos_dir: LPWSTR;
    let mut mono_dll_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut len: DWORD;
    let mut ret: BOOL;

    if memcmp(dir as *const core::ffi::c_void, unix_prefix.as_ptr() as *const core::ffi::c_void, core::mem::size_of_val(&unix_prefix) as size_t) == 0 {
        return (FALSE) as BOOL;  /* No drive letter for this directory */
    }

    len = (lstrlenW( dir ) + lstrlenW( basedir.as_ptr() ) + 1) as DWORD;
    dos_dir = malloc( (len as size_t) * core::mem::size_of::<WCHAR>() ) as LPWSTR;
    if dos_dir.is_null() { return (FALSE) as BOOL; }
    lstrcpyW( dos_dir, dir );
    lstrcatW( dos_dir, basedir.as_ptr() );

    ret = find_mono_dll(dos_dir as *const WCHAR, mono_dll_path.as_mut_ptr());
    if ret != 0 {
        lstrcpyW(path, dos_dir as *const WCHAR);
    }

    free(dos_dir as *mut core::ffi::c_void);

    ret
}

unsafe extern "C" fn get_mono_path_datadir(mut path: LPWSTR) -> BOOL {
    static mut winedatadirW: [u16; 12] = [
    0x0057u16, 0x0049, 0x004E, 0x0045, 0x0044, 0x0041, 0x0054, 0x0041, 0x0044, 0x0049,
    0x0052, 0x0000,
];
    static mut winebuilddirW: [u16; 13] = [
    0x0057u16, 0x0049, 0x004E, 0x0045, 0x0042, 0x0055, 0x0049, 0x004C, 0x0044, 0x0044,
    0x0049, 0x0052, 0x0000,
];
    static mut unix_prefix: [u16; 9] = [0x005Cu16, 0x003F, 0x003F, 0x005C, 0x0075, 0x006E, 0x0069, 0x0078, 0x005C];
    static mut monoW: [u16; 6] = [0x005Cu16, 0x006D, 0x006F, 0x006E, 0x006F, 0x0000];
    static mut dotdotmonoW: [u16; 9] = [0x005Cu16, 0x002E, 0x002E, 0x005C, 0x006D, 0x006F, 0x006E, 0x006F, 0x0000];
    let mut data_dir: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut suffix: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut package_dir: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = 0;

    data_dir = _wgetenv(core::ptr::addr_of!(winedatadirW) as *const wchar_t) as *const WCHAR;
    if !data_dir.is_null() {
        suffix = core::ptr::addr_of!(monoW) as *const WCHAR;
    } else {
        data_dir = _wgetenv(core::ptr::addr_of!(winebuilddirW) as *const wchar_t) as *const WCHAR;
        if !data_dir.is_null() {
            suffix = core::ptr::addr_of!(dotdotmonoW) as *const WCHAR;
        } else {
            return (FALSE) as BOOL;
        }
    }

    if wcsncmp(
        data_dir as *const wchar_t,
        core::ptr::addr_of!(unix_prefix) as *const wchar_t,
        wcslen(core::ptr::addr_of!(unix_prefix) as *const wchar_t) as size_t,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    data_dir = data_dir.offset(4 as isize); /* skip \??\ prefix */
    package_dir = malloc(
        (wcslen(data_dir as *const wchar_t) as size_t)
            .wrapping_add(wcslen(suffix as *const wchar_t) as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    lstrcpyW(package_dir as LPWSTR, data_dir as LPCWSTR);
    lstrcatW(package_dir as LPWSTR, suffix as LPCWSTR);

    ret = get_mono_path_dos(package_dir, path);

    free(package_dir as *mut core::ffi::c_void);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn get_mono_path(path: LPWSTR, skip_local: BOOL) -> BOOL {
    return ((skip_local == 0 && get_mono_path_local(path) != 0)
        || get_mono_path_registry(path) != 0
        || get_mono_path_datadir(path) != 0) as BOOL;
}

unsafe extern "C" fn impl_from_IEnumUnknown(iface: *mut IEnumUnknown) -> *mut InstalledRuntimeEnum {
    CONTAINING_RECORD!(iface, InstalledRuntimeEnum, IEnumUnknown_iface)
}

unsafe extern "system" fn InstalledRuntimeEnum_QueryInterface(iface: *mut IEnumUnknown, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IEnumUnknown) || IsEqualGUID!(riid, &IID_IUnknown) {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IEnumUnknown_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn InstalledRuntimeEnum_AddRef(iface: *mut IEnumUnknown) -> ULONG {
    let This: *mut InstalledRuntimeEnum = impl_from_IEnumUnknown(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return ref_;
}
unsafe extern "system" fn InstalledRuntimeEnum_Release(iface: *mut IEnumUnknown) -> ULONG {
    let This: *mut InstalledRuntimeEnum = impl_from_IEnumUnknown(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn InstalledRuntimeEnum_Next(iface: *mut IEnumUnknown, celt: ULONG, rgelt: *mut *mut IUnknown, pceltFetched: *mut ULONG) -> HRESULT {
    let This: *mut InstalledRuntimeEnum = impl_from_IEnumUnknown(iface);
    let mut num_fetched: ULONG = 0;
    let mut hr: HRESULT = S_OK;
    let mut item: *mut IUnknown;

    while num_fetched < celt {
        if (*This).pos >= (NUM_RUNTIMES as ULONG) {
            hr = S_FALSE;
            break;
        }
        item = &raw mut (*(&raw mut runtimes as *mut CLRRuntimeInfo).offset((*This).pos as isize)).ICLRRuntimeInfo_iface as *mut IUnknown;
        IUnknown_AddRef(item);
        *rgelt.offset(num_fetched as isize) = item;
        num_fetched += 1;
        (*This).pos += 1;
    }

    if !pceltFetched.is_null() {
        *pceltFetched = num_fetched;
    }

    return hr;
}

unsafe extern "system" fn InstalledRuntimeEnum_Skip(iface: *mut IEnumUnknown, celt: ULONG) -> HRESULT {
    let This: *mut InstalledRuntimeEnum = impl_from_IEnumUnknown(iface);
    let mut num_fetched: ULONG = 0;
    let mut hr: HRESULT = S_OK;

    while num_fetched < celt {
        if (*This).pos >= (NUM_RUNTIMES as ULONG) {
            hr = S_FALSE;
            break;
        }
        num_fetched += 1;
        (*This).pos += 1;
    }

    return hr;
}

unsafe extern "system" fn InstalledRuntimeEnum_Reset(iface: *mut IEnumUnknown) -> HRESULT {
    let This: *mut InstalledRuntimeEnum = impl_from_IEnumUnknown(iface);

    (*This).pos = 0;

    return S_OK;
}

unsafe extern "system" fn InstalledRuntimeEnum_Clone(iface: *mut IEnumUnknown, ppenum: *mut *mut IEnumUnknown) -> HRESULT {
    let This: *mut InstalledRuntimeEnum = impl_from_IEnumUnknown(iface);
    let mut new_enum: *mut InstalledRuntimeEnum;

    new_enum = malloc(core::mem::size_of::<InstalledRuntimeEnum>()) as *mut InstalledRuntimeEnum;
    if new_enum.is_null() {
        return E_OUTOFMEMORY;
    }

    (*new_enum).IEnumUnknown_iface.lpVtbl = &InstalledRuntimeEnum_Vtbl;
    (*new_enum).ref_ = 1;
    (*new_enum).pos = (*This).pos;

    *ppenum = &mut (*new_enum).IEnumUnknown_iface;

    return S_OK;
}

unsafe extern "system" fn CLRMetaHost_QueryInterface(iface: *mut ICLRMetaHost, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ICLRMetaHost) != false || IsEqualGUID!(riid, &IID_IUnknown) != false {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    ICLRMetaHost_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn CLRMetaHost_AddRef(iface: *mut ICLRMetaHost) -> ULONG {
    2
}
unsafe extern "system" fn CLRMetaHost_Release(iface: *mut ICLRMetaHost) -> ULONG {
    1
}

unsafe extern "C" fn isDigit(c: WCHAR) -> BOOL {
    return (c >= '0' as WCHAR && c <= '9' as WCHAR) as BOOL;
}

unsafe extern "C" fn parse_runtime_version(
    mut version: LPCWSTR,
    major: *mut DWORD,
    minor: *mut DWORD,
    build: *mut DWORD,
) -> BOOL {
    *major = 0;
    *minor = 0;
    *build = 0;

    if *version.offset(0) as i32 == 'v' as i32
        || *version.offset(0) as i32 == 'V' as i32
    {
        version = version.offset(1);
        if isDigit(*version) == 0 {
            return (FALSE) as BOOL;
        }

        while isDigit(*version) != 0 {
            let fresh = version;
            version = version.offset(1);
            *major = (*major)
                .wrapping_mul(10)
                .wrapping_add((*fresh as i32 - '0' as i32) as DWORD);
        }

        if *version as i32 == 0 as i32 {
            return (TRUE) as BOOL;
        }

        let fresh = version;
        version = version.offset(1);
        if *fresh as i32 != '.' as i32 || isDigit(*version) == 0 {
            return (FALSE) as BOOL;
        }

        while isDigit(*version) != 0 {
            let fresh = version;
            version = version.offset(1);
            *minor = (*minor)
                .wrapping_mul(10)
                .wrapping_add((*fresh as i32 - '0' as i32) as DWORD);
        }

        if *version as i32 == 0 as i32 {
            return (TRUE) as BOOL;
        }

        let fresh = version;
        version = version.offset(1);
        if *fresh as i32 != '.' as i32 || isDigit(*version) == 0 {
            return (FALSE) as BOOL;
        }

        while isDigit(*version) != 0 {
            let fresh = version;
            version = version.offset(1);
            *build = (*build)
                .wrapping_mul(10)
                .wrapping_add((*fresh as i32 - '0' as i32) as DWORD);
        }

        (*version as i32 == 0 as i32) as BOOL
    } else {
        (FALSE as i32)
    }
}

unsafe extern "C" fn get_runtime(pwzVersion: LPCWSTR, allow_short: BOOL, iid: *const IID, ppRuntime: *mut LPVOID) -> HRESULT {
    let mut i: i32;
    let mut major: DWORD = 0;
    let mut minor: DWORD = 0;
    let mut build: DWORD = 0;

    if pwzVersion.is_null() {
        return E_POINTER;
    }

    if parse_runtime_version(pwzVersion, &mut major, &mut minor, &mut build) == 0 {
        ERR!("Cannot parse %s\n", debugstr_w(pwzVersion));
        return CLR_E_SHIM_RUNTIME;
    }

    i = 0;
    while i < NUM_RUNTIMES {
        if runtimes[i as usize].major == major && runtimes[i as usize].minor == minor &&
            (runtimes[i as usize].build == build || (allow_short != 0 && major >= 4 && build == 0)) {
            return ICLRRuntimeInfo_QueryInterface(&mut (*(&raw mut runtimes as *mut CLRRuntimeInfo).offset(i as isize)).ICLRRuntimeInfo_iface, iid, ppRuntime);
        }
        i += 1;
    }

    return CLR_E_SHIM_RUNTIME;
}
#[no_mangle]
pub unsafe extern "system" fn CLRMetaHost_GetRuntime(iface: *mut ICLRMetaHost, pwzVersion: LPCWSTR, iid: *const IID, ppRuntime: *mut LPVOID) -> HRESULT {
    get_runtime(pwzVersion, (FALSE) as BOOL, iid, ppRuntime)
}
#[no_mangle]
pub unsafe extern "system" fn CLRMetaHost_GetVersionFromFile(iface: *mut ICLRMetaHost, pwzFilePath: LPCWSTR, pwzBuffer: LPWSTR, pcchBuffer: *mut DWORD) -> HRESULT {
    let mut assembly: *mut ASSEMBLY = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut version: LPSTR = core::ptr::null_mut();
    let buffer_size: ULONG = *pcchBuffer;

    hr = assembly_create(&mut assembly, pwzFilePath);

    if hr >= 0 {
        hr = assembly_get_runtime_version(assembly, &mut version);

        if hr >= 0 {
            *pcchBuffer = MultiByteToWideChar(
                CP_UTF8,
                0,
                version as LPCSTR,
                -1,
                core::ptr::null_mut(),
                0,
            ) as DWORD;

            if !pwzBuffer.is_null() {
                if buffer_size >= *pcchBuffer {
                    MultiByteToWideChar(
                        CP_UTF8,
                        0,
                        version as LPCSTR,
                        -1,
                        pwzBuffer,
                        buffer_size as core::ffi::c_int,
                    );
                } else {
                    hr = E_NOT_SUFFICIENT_BUFFER;
                }
            }
        }

        assembly_release(assembly);
    }

    hr
}
unsafe extern "system" fn CLRMetaHost_EnumerateInstalledRuntimes(
    iface: *mut ICLRMetaHost,
    ppEnumerator: *mut *mut IEnumUnknown,
) -> HRESULT {
    let mut new_enum: *mut InstalledRuntimeEnum = core::ptr::null_mut();

    new_enum = malloc(core::mem::size_of::<InstalledRuntimeEnum>() as usize)
        as *mut InstalledRuntimeEnum;
    if new_enum.is_null() {
        return E_OUTOFMEMORY;
    }

    (*new_enum).IEnumUnknown_iface.lpVtbl =
        core::ptr::addr_of!(InstalledRuntimeEnum_Vtbl) as *const IEnumUnknownVtbl;
    (*new_enum).ref_ = 1;
    (*new_enum).pos = 0;

    *ppEnumerator = core::ptr::addr_of_mut!((*new_enum).IEnumUnknown_iface);

    return S_OK;
}
unsafe extern "system" fn CLRMetaHost_EnumerateLoadedRuntimes(
    iface: *mut ICLRMetaHost,
    hndProcess: HANDLE,
    ppEnumerator: *mut *mut IEnumUnknown,
) -> HRESULT {
    // FIXME("%p %p\n", hndProcess, ppEnumerator);
    E_NOTIMPL
}

unsafe extern "system" fn CLRMetaHost_RequestRuntimeLoadedNotification(
    iface: *mut ICLRMetaHost,
    pCallbackFunction: RuntimeLoadedCallbackFnPtr,
) -> HRESULT {
    WINE_TRACE!("%p\n", pCallbackFunction);
    if pCallbackFunction.is_none() {
        return E_POINTER;
    }
    if GlobalCLRMetaHost.callback.is_some() {
        return HOST_E_INVALIDOPERATION;
    }
    GlobalCLRMetaHost.callback = pCallbackFunction;
    return S_OK;
}
unsafe extern "system" fn CLRMetaHost_QueryLegacyV2RuntimeBinding(
    iface: *mut ICLRMetaHost,
    riid: REFIID,
    ppUnk: *mut LPVOID,
) -> HRESULT {
    // FIXME("%s %p\n", debugstr_guid(riid), ppUnk);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "system" fn CLRMetaHost_ExitProcess(iface: *mut ICLRMetaHost, iExitCode: INT32) -> HRESULT {
    EnterCriticalSection(&raw mut runtime_list_cs);

    if is_mono_started != 0 && is_mono_shutdown == 0 {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < NUM_RUNTIMES as ::core::ffi::c_int {
            if !runtimes[i as usize].loaded_runtime.is_null() {
                RuntimeHost_ExitProcess(
                    runtimes[i as usize].loaded_runtime as *mut RuntimeHost,
                    iExitCode as INT,
                );
            }
            i += 1;
        }
    }

    ExitProcess(iExitCode as UINT);
}
#[no_mangle]
pub unsafe extern "C" fn CLRMetaHost_CreateInstance(riid: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return ICLRMetaHost_QueryInterface(core::ptr::addr_of_mut!(GlobalCLRMetaHost.ICLRMetaHost_iface), riid, ppobj);
}
unsafe extern "system" fn metahostpolicy_QueryInterface(iface: *mut ICLRMetaHostPolicy, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ICLRMetaHostPolicy)) || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) {
        ICLRMetaHostPolicy_AddRef(iface);
        *obj = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn metahostpolicy_AddRef(iface: *mut ICLRMetaHostPolicy) -> ULONG {
    2
}
unsafe extern "system" fn metahostpolicy_Release(iface: *mut ICLRMetaHostPolicy) -> ULONG {
    1
}
unsafe extern "system" fn metahostpolicy_GetRequestedRuntime(
    mut iface: *mut ICLRMetaHostPolicy,
    mut dwPolicyFlags: METAHOST_POLICY_FLAGS,
    mut pwzBinary: LPCWSTR,
    mut pCfgStream: *mut IStream,
    mut pwzVersion: LPWSTR,
    mut pcchVersion: *mut DWORD,
    mut pwzImageVersion: LPWSTR,
    mut pcchImageVersion: *mut DWORD,
    mut pdwConfigFlags: *mut DWORD,
    riid: *const IID,
    mut ppRuntime: *mut LPVOID,
) -> HRESULT {
    let mut result: *mut ICLRRuntimeInfo = ::core::ptr::null_mut::<ICLRRuntimeInfo>();
    let mut hr: HRESULT = 0;
    let mut filename: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut path: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    WINE_TRACE!("%d %p %p %p %p %p %p %p %s %p\n", dwPolicyFlags as ::core::ffi::c_uint, pwzBinary, pCfgStream, pwzVersion, pcchVersion, pwzImageVersion, pcchImageVersion, pdwConfigFlags, debugstr_guid(riid as *const _GUID), ppRuntime);
    if !pdwConfigFlags.is_null() {
        WINE_FIXME!("ignoring config flags\n");
        *pdwConfigFlags = 0 as DWORD;
    }
    if dwPolicyFlags as ::core::ffi::c_uint
        & METAHOST_POLICY_USE_PROCESS_IMAGE_PATH as ::core::ffi::c_uint
        != 0
    {
        GetModuleFileNameW(
            ::core::ptr::null_mut::<HINSTANCE__>(),
            &raw mut filename as LPWSTR,
            MAX_PATH as DWORD,
        );
        path = &raw mut filename as *mut WCHAR;
    } else if !pwzBinary.is_null() {
        path = pwzBinary as *const WCHAR;
    }
    if dwPolicyFlags as ::core::ffi::c_uint
        & METAHOST_POLICY_APPLY_UPGRADE_POLICY as ::core::ffi::c_uint
        != 0
    {
        flags |= RUNTIME_INFO_UPGRADE_VERSION as ::core::ffi::c_int;
    }
    hr = get_runtime_info(
        path as LPCWSTR,
        pwzImageVersion as LPCWSTR,
        ::core::ptr::null::<WCHAR>(),
        pCfgStream,
        0 as DWORD,
        flags as DWORD,
        (FALSE) as BOOL,
        &raw mut result,
    );
    if hr >= 0 as HRESULT {
        if !pwzImageVersion.is_null() {
            ICLRRuntimeInfo_GetVersionString(result, pwzImageVersion, pcchImageVersion);
        }
        hr = ICLRRuntimeInfo_QueryInterface(
            result,
            riid,
            ppRuntime as *mut *mut ::core::ffi::c_void,
        );
        ICLRRuntimeInfo_Release(result);
    }
    WINE_TRACE!("<- 0x%08lx\n", hr);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn CLRMetaHostPolicy_CreateInstance(riid: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return ICLRMetaHostPolicy_QueryInterface(core::ptr::addr_of_mut!(GlobalCLRMetaHostPolicy.ICLRMetaHostPolicy_iface), riid, ppobj);
}

unsafe extern "C" fn parse_override_entry(entry: *mut override_entry, string: *const i8, string_len: i32) {
    let mut next_key: *const i8;
    let mut equals: *const i8;
    let mut value: *const i8;
    let mut kvp_len: UINT;
    let mut key_len: UINT;

    (*entry).flags = ASSEMBLY_SEARCH_DEFAULT;

    let mut string = string;
    let mut string_len = string_len;

    while !string.is_null() && string_len > 0 {
        next_key = memchr(string as *const core::ffi::c_void, ',' as i32, string_len as usize) as *const i8;

        if !next_key.is_null() {
            kvp_len = next_key.offset_from(string) as UINT;
            next_key = next_key.add(1);
        } else {
            kvp_len = string_len as UINT;
        }

        equals = memchr(string as *const core::ffi::c_void, '=' as i32, kvp_len as usize) as *const i8;

        if !equals.is_null() {
            key_len = equals.offset_from(string) as UINT;
            value = equals.add(1 as usize);
            match key_len {
                3 => {
                    if _strnicmp(string, b"gac\0".as_ptr() as *const i8, 3 as usize) == 0 { // C: `!_strnicmp` (equal)
                        if IS_OPTION_TRUE!(*value) {
                            (*entry).flags |= ASSEMBLY_SEARCH_GAC;
                        } else if IS_OPTION_FALSE!(*value) {
                            (*entry).flags &= !ASSEMBLY_SEARCH_GAC;
                        }
                    }
                }
                7 => {
                    if _strnicmp(string, b"monogac\0".as_ptr() as *const i8, 7 as usize) == 0 { // C: `!_strnicmp` (equal)
                        if IS_OPTION_TRUE!(*value) {
                            (*entry).flags |= ASSEMBLY_SEARCH_MONOGAC;
                        } else if IS_OPTION_FALSE!(*value) {
                            (*entry).flags &= !ASSEMBLY_SEARCH_MONOGAC;
                        }
                    }
                }
                11 => {
                    if _strnicmp(string, b"privatepath\0".as_ptr() as *const i8, 11 as usize) == 0 { // C: `!_strnicmp` (equal)
                        if IS_OPTION_TRUE!(*value) {
                            (*entry).flags |= ASSEMBLY_SEARCH_PRIVATEPATH;
                        } else if IS_OPTION_FALSE!(*value) {
                            (*entry).flags &= !ASSEMBLY_SEARCH_PRIVATEPATH;
                        }
                    }
                }
                _ => {}
            }
        }

        string = next_key;
        string_len -= (kvp_len + 1) as i32;
    }
}
unsafe extern "system" fn parse_env_overrides(
    once: *mut INIT_ONCE,
    param: *mut core::ffi::c_void,
    context: *mut *mut core::ffi::c_void,
) -> BOOL {
    let _ = (once, param, context);
    let override_string: *const core::ffi::c_char = getenv(b"WINE_MONO_OVERRIDES\0".as_ptr() as *const core::ffi::c_char);
    let mut entry: *mut override_entry;

    if !override_string.is_null() {
        let mut entry_start: *const core::ffi::c_char;

        entry_start = override_string;

        while !entry_start.is_null() && *entry_start != 0 {
            let mut next_entry: *const core::ffi::c_char;
            let mut basename_end: *const core::ffi::c_char;
            let mut entry_len: UINT;

            next_entry = strchr(entry_start, b';' as core::ffi::c_int);

            if !next_entry.is_null() {
                entry_len = next_entry.offset_from(entry_start) as UINT;
                next_entry = next_entry.offset(1);
            } else {
                entry_len = strlen(entry_start) as UINT;
            }

            basename_end = memchr(entry_start as *const core::ffi::c_void, b',' as core::ffi::c_int, entry_len as size_t) as *const core::ffi::c_char;

            if basename_end.is_null() {
                entry_start = next_entry;
                continue;
            }

            entry = calloc(1 as size_t, core::mem::size_of::<override_entry>() as size_t) as *mut override_entry;
            if entry.is_null() {
                ERR!("out of memory\n");
                break;
            }

            (*entry).name = calloc(
                1 as size_t,
                (basename_end.offset_from(entry_start) as usize + 1) as size_t,
            ) as *mut core::ffi::c_char;
            if (*entry).name.is_null() {
                ERR!("out of memory\n");
                free(entry as *mut core::ffi::c_void);
                break;
            }

            memcpy(
                (*entry).name as *mut core::ffi::c_void,
                entry_start as *const core::ffi::c_void,
                basename_end.offset_from(entry_start) as usize,
            );

            entry_len -= (basename_end.offset_from(entry_start) as UINT) + 1 as UINT;
            entry_start = basename_end.offset(1 as isize);

            parse_override_entry(entry, entry_start, entry_len as core::ffi::c_int);

            list_add_tail(&raw mut env_overrides, &raw mut (*entry).entry);

            entry_start = next_entry;
        }
    }

    (TRUE as i32)
}

unsafe extern "C" fn get_basename_search_flags(
    basename: *const i8,
    aname: *mut MonoAssemblyName,
    userkey: HKEY,
    appkey: HKEY,
) -> DWORD {
    let mut entry: *mut override_entry;
    let mut buffer: [i8; 256] = [0; 256];
    let mut buffer_size: DWORD;
    static mut init_once: INIT_ONCE = INIT_ONCE_STATIC_INIT;

    InitOnceExecuteOnce(
        &raw mut init_once,
        Some(parse_env_overrides),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    entry = (env_overrides.next as *mut i8)
        .offset(-(core::mem::offset_of!(override_entry, entry) as isize))
        as *mut override_entry;
    while &raw mut (*entry).entry != &raw mut env_overrides {
        if strcmp(basename, (*entry).name) == 0 {
            return (*entry).flags;
        }
        entry = ((*entry).entry.next as *mut i8)
            .offset(-(core::mem::offset_of!(override_entry, entry) as isize))
            as *mut override_entry;
    }

    buffer_size = core::mem::size_of::<[i8; 256]>() as DWORD;
    if !appkey.is_null()
        && RegQueryValueExA(
            appkey,
            basename as LPCSTR,
            0 as *mut DWORD,
            core::ptr::null_mut(),
            &raw mut buffer as *mut i8 as LPBYTE,
            &raw mut buffer_size,
        ) == 0
    {
        let mut reg_entry: override_entry = core::mem::zeroed();
        memset(
            &raw mut reg_entry as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<override_entry>(),
        );
        parse_override_entry(
            &raw mut reg_entry,
            &raw mut buffer as *mut i8,
            strlen(&raw mut buffer as *mut i8) as i32,
        );
        return reg_entry.flags;
    }

    buffer_size = core::mem::size_of::<[i8; 256]>() as DWORD;
    if !userkey.is_null()
        && RegQueryValueExA(
            userkey,
            basename as LPCSTR,
            0 as *mut DWORD,
            core::ptr::null_mut(),
            &raw mut buffer as *mut i8 as LPBYTE,
            &raw mut buffer_size,
        ) == 0
    {
        let mut reg_entry: override_entry = core::mem::zeroed();
        memset(
            &raw mut reg_entry as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<override_entry>(),
        );
        parse_override_entry(
            &raw mut reg_entry,
            &raw mut buffer as *mut i8,
            strlen(&raw mut buffer as *mut i8) as i32,
        );
        return reg_entry.flags;
    }

    if strcmp(basename, b"Microsoft.Xna.Framework.*\0".as_ptr() as *const i8) == 0
        && (mono_assembly_name_get_version.unwrap_unchecked())(aname, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) == 4
    {
        /* Use FNA as a replacement for XNA4. */
        return ASSEMBLY_SEARCH_MONOGAC;
    }

    ASSEMBLY_SEARCH_UNDEFINED
}

unsafe extern "C" fn get_app_overrides_key() -> HKEY {
    static mut subkeyW: [WCHAR; 19] = [
    0x005Cu16, 0x004D, 0x006F, 0x006E, 0x006F, 0x005C, 0x0041, 0x0073, 0x006D, 0x004F,
    0x0076, 0x0065, 0x0072, 0x0072, 0x0069, 0x0064, 0x0065, 0x0073, 0x0000,
];
    let mut bufferW: [WCHAR; (MAX_PATH+18) as _] = [0; (MAX_PATH+18) as _];
    let mut appkey: HKEY = core::ptr::null_mut();
    let mut len: DWORD;

    len = GetModuleFileNameW(core::ptr::null_mut(), &raw mut bufferW as LPWSTR, MAX_PATH);
    if len != 0 && len < MAX_PATH {
        let mut tmpkey: HKEY = core::mem::zeroed();
        let mut p: *mut WCHAR;
        let mut appname: *mut WCHAR = &raw mut bufferW as *mut WCHAR;
        p = wcsrchr(appname, '/' as i32 as wchar_t) as *mut WCHAR;
        if !p.is_null() {
            appname = p.offset(1 as isize);
        }
        p = wcsrchr(appname, '\\' as i32 as wchar_t) as *mut WCHAR;
        if !p.is_null() {
            appname = p.offset(1 as isize);
        }
        lstrcatW(appname as LPWSTR, &raw const subkeyW as LPCWSTR);
        if RegOpenKeyA(HKEY_CURRENT_USER, b"Software\\Wine\\AppDefaults\0" as *const u8 as LPCSTR, &raw mut tmpkey) == 0 {
            if RegOpenKeyW(tmpkey, appname as LPCWSTR, &raw mut appkey) != 0 {
                appkey = core::ptr::null_mut();
            }
            RegCloseKey(tmpkey);
        }
    }

    return appkey;
}

unsafe extern "C" fn get_assembly_search_flags(aname: *mut MonoAssemblyName) -> DWORD {
    let name: *const i8 = (mono_assembly_name_get_name.unwrap_unchecked())(aname);
    let mut name_copy: *mut i8;
    let mut name_end: *mut i8;
    let mut result: DWORD;
    let mut appkey: HKEY = core::ptr::null_mut();
    let mut userkey: HKEY = core::ptr::null_mut();

    if RegOpenKeyA(
        HKEY_CURRENT_USER,
        b"Software\\Wine\\Mono\\AsmOverrides\0".as_ptr() as *const i8,
        &mut userkey,
    ) != 0
    {
        userkey = core::ptr::null_mut();
    }

    appkey = get_app_overrides_key();

    result = get_basename_search_flags(name, aname, userkey, appkey);
    if result != ASSEMBLY_SEARCH_UNDEFINED {
        if !userkey.is_null() {
            RegCloseKey(userkey);
        }
        if !appkey.is_null() {
            RegCloseKey(appkey);
        }
        return result;
    }

    name_copy = malloc(strlen(name) + 3) as *mut i8;
    if name_copy.is_null() {
        ERR!("out of memory\n");
        if !userkey.is_null() {
            RegCloseKey(userkey);
        }
        if !appkey.is_null() {
            RegCloseKey(appkey);
        }
        return ASSEMBLY_SEARCH_DEFAULT;
    }

    strcpy(name_copy, name);
    name_end = name_copy.add(strlen(name));

    loop {
        strcpy(name_end, b".*\0".as_ptr() as *const i8);
        result = get_basename_search_flags(name_copy, aname, userkey, appkey);
        if result != ASSEMBLY_SEARCH_UNDEFINED {
            break;
        }

        *name_end = 0;
        name_end = strrchr(name_copy, b'.' as i32) as *mut _;
        if name_end.is_null() {
            break;
        }
    }

    /* default flags */
    if result == ASSEMBLY_SEARCH_UNDEFINED {
        result = get_basename_search_flags(b"*\0".as_ptr() as *const i8, aname, userkey, appkey);
        if result == ASSEMBLY_SEARCH_UNDEFINED {
            result = ASSEMBLY_SEARCH_DEFAULT;
        }
    }

    free(name_copy as *mut core::ffi::c_void);
    if !appkey.is_null() {
        RegCloseKey(appkey);
    }
    if !userkey.is_null() {
        RegCloseKey(userkey);
    }

    result
}
#[no_mangle]
pub unsafe extern "C" fn get_file_from_strongname(mut stringnameW: *mut WCHAR, mut assemblies_path: *mut WCHAR, mut path_length: ::core::ffi::c_int) -> HRESULT {
    let mut hr: HRESULT = S_OK as HRESULT;
    let mut asmcache: *mut IAssemblyCache = ::core::ptr::null_mut::<IAssemblyCache>();
    let mut info: ASSEMBLY_INFO = ::core::mem::zeroed::<ASSEMBLY_INFO>();
    static mut fusiondll: [u16; 7] = [0x0066u16, 0x0075, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
    let mut hfusion: HMODULE = ::core::ptr::null_mut::<HINSTANCE__>();
    static mut pCreateAssemblyCache: Option<
        unsafe extern "system" fn(*mut *mut IAssemblyCache, DWORD) -> HRESULT,
    > = None;

    if pCreateAssemblyCache.is_none() {
        hr = LoadLibraryShim(
            &raw const fusiondll as LPCWSTR,
            ::core::ptr::null::<WCHAR>(),
            NULL,
            &raw mut hfusion,
        );

        if hr >= 0 as HRESULT {
            pCreateAssemblyCache = ::core::mem::transmute::<
                *mut ::core::ffi::c_void,
                Option<unsafe extern "system" fn(*mut *mut IAssemblyCache, DWORD) -> HRESULT>,
            >(::core::mem::transmute::<
                FARPROC,
                *mut ::core::ffi::c_void,
            >(GetProcAddress(
                hfusion as HINSTANCE,
                b"CreateAssemblyCache\0" as *const u8 as LPCSTR,
            )));
            if pCreateAssemblyCache.is_none() {
                hr = E_FAIL as HRESULT;
            }
        }
    }

    if hr >= 0 as HRESULT {
        hr = (pCreateAssemblyCache.unwrap_unchecked())(&raw mut asmcache, 0 as DWORD);
    }

    if hr >= 0 as HRESULT {
        info.cbAssemblyInfo = ::core::mem::size_of::<ASSEMBLY_INFO>() as ULONG;
        info.pszCurrentAssemblyPathBuf = assemblies_path as LPWSTR;
        info.cchBuf = path_length as ULONG;
        *assemblies_path.offset(0 as isize) = 0 as WCHAR;

        hr = IAssemblyCache_QueryAssemblyInfo(
            asmcache,
            0 as DWORD,
            stringnameW as LPCWSTR,
            &raw mut info,
        );

        IAssemblyCache_Release(asmcache);
    }

    return hr;
}

unsafe extern "C" fn mono_assembly_try_load(path: *mut WCHAR) -> *mut MonoAssembly {
    let mut result: *mut MonoAssembly = core::ptr::null_mut();
    let mut stat: MonoImageOpenStatus = MONO_IMAGE_OK;
    let mut pathA: *mut i8;

    pathA = WtoA(path);
    if pathA.is_null() {
        return core::ptr::null_mut();
    }

    result = (mono_assembly_open.unwrap_unchecked())(pathA, &mut stat);
    free(pathA as *mut core::ffi::c_void);

    if !result.is_null() {
        TRACE!("found: %s\n", debugstr_w(path));
    }
    result
}

unsafe extern "C" fn mono_assembly_preload_hook_fn(
    aname: *mut MonoAssemblyName,
    assemblies_path: *mut *mut ::core::ffi::c_char,
    user_data: *mut ::core::ffi::c_void,
) -> *mut MonoAssembly {
    let mut flags: ::core::ffi::c_int = 0;
    return wine_mono_assembly_preload_hook_v2_fn(aname, assemblies_path, &mut flags, user_data);
}

unsafe extern "C" fn wine_mono_assembly_preload_hook_fn(aname: *mut MonoAssemblyName, assemblies_path: *mut *mut ::core::ffi::c_char, halt_search: *mut ::core::ffi::c_int, user_data: *mut ::core::ffi::c_void) -> *mut MonoAssembly {
    let mut flags: ::core::ffi::c_int = 0;
    let result: *mut MonoAssembly = wine_mono_assembly_preload_hook_v2_fn(aname, assemblies_path, &mut flags, user_data);
    if flags & (WINE_PRELOAD_SKIP_PRIVATE_PATH as ::core::ffi::c_int) != 0 {
        *halt_search = 1;
    }
    return result;
}

unsafe extern "C" fn wine_mono_assembly_preload_hook_v2_fn(aname: *mut MonoAssemblyName, assemblies_path: *mut *mut ::core::ffi::c_char, flags: *mut ::core::ffi::c_int, user_data: *mut ::core::ffi::c_void) -> *mut MonoAssembly {
    let mut hr: HRESULT;
    let mut result: *mut MonoAssembly = core::ptr::null_mut();
    let mut stringname: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut assemblyname: *const ::core::ffi::c_char;
    let mut culture: *const ::core::ffi::c_char;
    let mut stringnameW: LPWSTR;
    let mut cultureW: LPWSTR;
    let mut stringnameW_size: ::core::ffi::c_int;
    let mut cultureW_size: ::core::ffi::c_int;
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut pathA: *mut ::core::ffi::c_char;
    let mut stat: MonoImageOpenStatus = MONO_IMAGE_OK;
    let mut search_flags: DWORD;
    let mut i: ::core::ffi::c_int;
    static dotdllW: [u16; 5] = [0x002Eu16, 0x0064, 0x006C, 0x006C, 0x0000];
    static dotexeW: [u16; 5] = [0x002Eu16, 0x0065, 0x0078, 0x0065, 0x0000];

    stringname = (mono_stringify_assembly_name.unwrap_unchecked())(aname);
    assemblyname = (mono_assembly_name_get_name.unwrap_unchecked())(aname);
    culture = (mono_assembly_name_get_culture.unwrap_unchecked())(aname);
    if !culture.is_null() {
        cultureW_size = MultiByteToWideChar(CP_UTF8, 0, culture as LPCSTR, -1, core::ptr::null_mut(), 0);
        cultureW = malloc((cultureW_size as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if !cultureW.is_null() {
            MultiByteToWideChar(CP_UTF8, 0, culture as LPCSTR, -1, cultureW, cultureW_size);
        }
    } else {
        cultureW = core::ptr::null_mut();
    }

    if stringname.is_null() || assemblyname.is_null() {
        return core::ptr::null_mut();
    }

    search_flags = get_assembly_search_flags(aname);
    if !private_path.is_null() && (search_flags & ASSEMBLY_SEARCH_PRIVATEPATH) != 0 {
        stringnameW_size = MultiByteToWideChar(CP_UTF8, 0, assemblyname as LPCSTR, -1, core::ptr::null_mut(), 0);
        stringnameW = malloc((stringnameW_size as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if !stringnameW.is_null() {
            MultiByteToWideChar(CP_UTF8, 0, assemblyname as LPCSTR, -1, stringnameW, stringnameW_size);
            i = 0;
            while !(*private_path.offset(i as isize)).is_null() {
                /* This is the lookup order used in Mono */
                /* 1st try: [culture]/[name].dll (culture may be empty) */
                wcscpy(path.as_mut_ptr(), *private_path.offset(i as isize));
                if !cultureW.is_null() {
                    PathAppendW(path.as_mut_ptr(), cultureW);
                }
                PathAppendW(path.as_mut_ptr(), stringnameW);
                wcscat(path.as_mut_ptr(), dotdllW.as_ptr());
                result = mono_assembly_try_load(path.as_mut_ptr());
                if !result.is_null() {
                    break;
                }

                /* 2nd try: [culture]/[name].exe (culture may be empty) */
                wcscpy(path.as_mut_ptr().add(wcslen(path.as_mut_ptr()) - wcslen(dotdllW.as_ptr())), dotexeW.as_ptr());
                result = mono_assembly_try_load(path.as_mut_ptr());
                if !result.is_null() {
                    break;
                }

                /* 3rd try: [culture]/[name]/[name].dll (culture may be empty) */
                path[wcslen(path.as_mut_ptr()) - wcslen(dotexeW.as_ptr())] = 0;
                PathAppendW(path.as_mut_ptr(), stringnameW);
                wcscat(path.as_mut_ptr(), dotdllW.as_ptr());
                result = mono_assembly_try_load(path.as_mut_ptr());
                if !result.is_null() {
                    break;
                }

                /* 4th try: [culture]/[name]/[name].exe (culture may be empty) */
                wcscpy(path.as_mut_ptr().add(wcslen(path.as_mut_ptr()) - wcslen(dotdllW.as_ptr())), dotexeW.as_ptr());
                result = mono_assembly_try_load(path.as_mut_ptr());
                if !result.is_null() {
                    break;
                }

                i += 1;
            }
            free((stringnameW).cast());
            if !result.is_null() {
                // goto done
                free((cultureW).cast());
                (mono_free.unwrap_unchecked())((stringname).cast());
                return result;
            }
        }
    }

    if (search_flags & ASSEMBLY_SEARCH_GAC) != 0 {
        stringnameW_size = MultiByteToWideChar(CP_UTF8, 0, stringname as LPCSTR, -1, core::ptr::null_mut(), 0);

        stringnameW = malloc((stringnameW_size as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if !stringnameW.is_null() {
            MultiByteToWideChar(CP_UTF8, 0, stringname as LPCSTR, -1, stringnameW, stringnameW_size);

            hr = get_file_from_strongname(stringnameW as *mut WCHAR, path.as_mut_ptr(), (MAX_PATH as i32));

            free((stringnameW).cast());
        } else {
            hr = E_OUTOFMEMORY;
        }

        if hr >= 0 {
            pathA = WtoA(path.as_mut_ptr());

            if !pathA.is_null() {
                result = (mono_assembly_open.unwrap_unchecked())(pathA, &mut stat);

                if result.is_null() {
                    ERR!("Failed to load %s, status=%u\n", debugstr_w(path.as_mut_ptr()), stat);
                }

                free((pathA).cast());

                if !result.is_null() {
                    *flags |= (WINE_PRELOAD_SET_GAC as i32);
                    // goto done
                    free((cultureW).cast());
                    (mono_free.unwrap_unchecked())((stringname).cast());
                    return result;
                }
            }
        }
    } else {
        TRACE!("skipping Windows GAC search due to override setting\n");
    }

    if wine_mono_assembly_load_from_gac.is_some() {
        if search_flags & ASSEMBLY_SEARCH_MONOGAC != 0 {
            result = (wine_mono_assembly_load_from_gac.unwrap_unchecked())(aname, &mut stat, (FALSE as i32));

            if !result.is_null() {
                *flags |= (WINE_PRELOAD_SET_GAC as i32);
                // goto done
                free((cultureW).cast());
                (mono_free.unwrap_unchecked())((stringname).cast());
                return result;
            }
        } else {
            *flags |= (WINE_PRELOAD_SKIP_GAC as i32);
        }
    }

    if (search_flags & ASSEMBLY_SEARCH_PRIVATEPATH) == 0 {
        *flags |= (WINE_PRELOAD_SKIP_PRIVATE_PATH as i32);
    }

    // done:
    free((cultureW).cast());
    (mono_free.unwrap_unchecked())((stringname).cast());

    result
}
#[no_mangle]
pub unsafe extern "C" fn get_runtime_info(mut exefile: LPCWSTR, mut version: LPCWSTR, mut config_file: LPCWSTR, mut config_stream: *mut IStream, mut startup_flags: DWORD, mut runtimeinfo_flags: DWORD, mut legacy: BOOL, mut result: *mut *mut ICLRRuntimeInfo) -> HRESULT {
    static mut dotconfig: [WCHAR; 8] = [0x002Eu16, 0x0063, 0x006F, 0x006E, 0x0066, 0x0069, 0x0067, 0x0000];
    static mut supported_startup_flags: DWORD = 0;
    static mut supported_runtime_flags: DWORD = RUNTIME_INFO_UPGRADE_VERSION;
    let mut i: ::core::ffi::c_int = 0;
    let mut local_version: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut local_version_size: ULONG = MAX_PATH;
    let mut local_config_file: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hr: HRESULT = 0;
    let mut parsed_config: parsed_config_file = parsed_config_file {
        supported_runtimes: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        private_path: ::core::ptr::null_mut::<WCHAR>(),
    };
    if startup_flags & !supported_startup_flags != 0 {
        WINE_FIXME!("unsupported startup flags %lx\n", startup_flags & !supported_startup_flags);
    }
    if runtimeinfo_flags & !supported_runtime_flags != 0 {
        WINE_FIXME!("unsupported runtimeinfo flags %lx\n", runtimeinfo_flags & !supported_runtime_flags);
    }
    if !exefile.is_null() && *exefile.offset(0 as isize) == 0 {
        exefile = ::core::ptr::null::<WCHAR>();
    }
    if !exefile.is_null() && config_file.is_null() && config_stream.is_null() {
        lstrcpyW(&raw mut local_config_file as LPWSTR, exefile);
        lstrcatW(
            &raw mut local_config_file as LPWSTR,
            &raw const dotconfig as LPCWSTR,
        );
        config_file = &raw mut local_config_file as *mut WCHAR as LPCWSTR;
    }
    if !config_file.is_null() || !config_stream.is_null() {
        let mut found: BOOL = (FALSE) as BOOL;
        if !config_file.is_null() {
            hr = parse_config_file(config_file, &raw mut parsed_config);
        } else {
            hr = parse_config_stream(config_stream, &raw mut parsed_config);
        }
        if hr >= 0 {
            let mut entry: *mut supported_runtime = ::core::ptr::null_mut::<supported_runtime>();
            entry = (parsed_config.supported_runtimes.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(supported_runtime, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut supported_runtime;
            while &raw mut (*entry).entry != &raw mut parsed_config.supported_runtimes {
                hr = get_runtime(
                    (*entry).version as LPCWSTR,
                    (TRUE) as BOOL,
                    &raw const IID_ICLRRuntimeInfo,
                    result as *mut LPVOID,
                );
                if hr >= 0 {
                    found = (TRUE) as BOOL;
                    break;
                } else {
                    entry = ((*entry).entry.next as *mut ::core::ffi::c_char).offset(
                        -(core::mem::offset_of!(supported_runtime, entry)
                            as ::core::ffi::c_ulonglong as isize),
                    ) as *mut supported_runtime;
                }
            }
        } else { WINE_WARN!("failed to parse config file %s, hr=%lx\n", debugstr_w(config_file as *const WCHAR), hr); }
        free_parsed_config_file(&raw mut parsed_config);
        if found != 0 {
            return S_OK;
        }
    }
    if !exefile.is_null() && version.is_null() {
        let mut major: DWORD = 0;
        let mut minor: DWORD = 0;
        let mut build: DWORD = 0;
        hr = CLRMetaHost_GetVersionFromFile(
            ::core::ptr::null_mut::<ICLRMetaHost>(),
            exefile,
            &raw mut local_version as LPWSTR,
            &raw mut local_version_size,
        );
        version = &raw mut local_version as *mut WCHAR as LPCWSTR;
        if hr < 0 {
            return hr;
        }
        if parse_runtime_version(version, &raw mut major, &raw mut minor, &raw mut build) == 0 {
            WINE_ERR!("Cannot parse %s\n", debugstr_w(version as *const WCHAR));
            return CLR_E_SHIM_RUNTIME;
        }
        if legacy != 0 {
            i = 3;
        } else {
            i = NUM_RUNTIMES;
        }
        loop {
            let fresh21 = i;
            i = i - 1;
            if !(fresh21 != 0) {
                break;
            }
            if runtimes[i as usize].major == major
                && runtimes[i as usize].minor == minor
                && runtimes[i as usize].build >= build
            {
                return ICLRRuntimeInfo_QueryInterface(
                    &raw mut (*(&raw mut runtimes as *mut CLRRuntimeInfo).offset(i as isize))
                        .ICLRRuntimeInfo_iface,
                    &raw const IID_ICLRRuntimeInfo,
                    result as *mut *mut ::core::ffi::c_void,
                );
            }
        }
    }
    if !version.is_null() {
        hr = CLRMetaHost_GetRuntime(
            ::core::ptr::null_mut::<ICLRMetaHost>(),
            version,
            &raw const IID_ICLRRuntimeInfo,
            result as *mut LPVOID,
        );
        if hr >= 0 {
            return hr;
        }
    }
    if runtimeinfo_flags & RUNTIME_INFO_UPGRADE_VERSION != 0 {
        let mut major_0: DWORD = 0;
        let mut minor_0: DWORD = 0;
        let mut build_0: DWORD = 0;
        if !version.is_null()
            && parse_runtime_version(
                version,
                &raw mut major_0,
                &raw mut minor_0,
                &raw mut build_0,
            ) == 0
        {
            WINE_ERR!("Cannot parse %s\n", debugstr_w(version as *const WCHAR));
            return CLR_E_SHIM_RUNTIME;
        }
        if legacy != 0 {
            i = 3;
        } else {
            i = NUM_RUNTIMES;
        }
        loop {
            let fresh22 = i;
            i = i - 1;
            if !(fresh22 != 0) {
                break;
            }
            if version.is_null()
                || (runtimes[i as usize].major >= major_0
                    && runtimes[i as usize].minor >= minor_0
                    && runtimes[i as usize].build >= build_0
                    || runtimes[i as usize].major >= major_0
                        && runtimes[i as usize].minor > minor_0
                    || runtimes[i as usize].major > major_0)
            {
                return ICLRRuntimeInfo_QueryInterface(
                    &raw mut (*(&raw mut runtimes as *mut CLRRuntimeInfo).offset(i as isize))
                        .ICLRRuntimeInfo_iface,
                    &raw const IID_ICLRRuntimeInfo,
                    result as *mut *mut ::core::ffi::c_void,
                );
            }
        }
        return CLR_E_SHIM_RUNTIME;
    }
    return CLR_E_SHIM_RUNTIME;
}

// COM vtable tables — generated from metahost.c by vtbl_gen.py
/// metahost.c:685 `static const ICLRRuntimeInfoVtbl CLRRuntimeInfoVtbl`  (slot order: rust:types_amd64.rs)
pub static CLRRuntimeInfoVtbl: ICLRRuntimeInfoVtbl = ICLRRuntimeInfoVtbl {
    QueryInterface: Some(CLRRuntimeInfo_QueryInterface),
    AddRef: Some(CLRRuntimeInfo_AddRef),
    Release: Some(CLRRuntimeInfo_Release),
    GetVersionString: Some(CLRRuntimeInfo_GetVersionString),
    GetRuntimeDirectory: Some(CLRRuntimeInfo_GetRuntimeDirectory),
    IsLoaded: Some(CLRRuntimeInfo_IsLoaded),
    LoadErrorString: Some(CLRRuntimeInfo_LoadErrorString),
    LoadLibrary: Some(CLRRuntimeInfo_LoadLibrary),
    GetProcAddress: Some(CLRRuntimeInfo_GetProcAddress),
    GetInterface: Some(CLRRuntimeInfo_GetInterface),
    IsLoadable: Some(CLRRuntimeInfo_IsLoadable),
    SetDefaultStartupFlags: Some(CLRRuntimeInfo_SetDefaultStartupFlags),
    GetDefaultStartupFlags: Some(CLRRuntimeInfo_GetDefaultStartupFlags),
    BindAsLegacyV2Runtime: Some(CLRRuntimeInfo_BindAsLegacyV2Runtime),
    IsStarted: Some(CLRRuntimeInfo_IsStarted),
};

/// metahost.c:1034 `static const IEnumUnknownVtbl InstalledRuntimeEnum_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InstalledRuntimeEnum_Vtbl: IEnumUnknownVtbl = IEnumUnknownVtbl {
    QueryInterface: Some(InstalledRuntimeEnum_QueryInterface),
    AddRef: Some(InstalledRuntimeEnum_AddRef),
    Release: Some(InstalledRuntimeEnum_Release),
    Next: Some(InstalledRuntimeEnum_Next),
    Skip: Some(InstalledRuntimeEnum_Skip),
    Reset: Some(InstalledRuntimeEnum_Reset),
    Clone: Some(InstalledRuntimeEnum_Clone),
};

/// metahost.c:1263 `static const ICLRMetaHostVtbl CLRMetaHost_vtbl`  (slot order: rust:types_amd64.rs)
pub static CLRMetaHost_vtbl: ICLRMetaHostVtbl = ICLRMetaHostVtbl {
    QueryInterface: Some(CLRMetaHost_QueryInterface),
    AddRef: Some(CLRMetaHost_AddRef),
    Release: Some(CLRMetaHost_Release),
    GetRuntime: Some(CLRMetaHost_GetRuntime),
    GetVersionFromFile: Some(CLRMetaHost_GetVersionFromFile),
    EnumerateInstalledRuntimes: Some(CLRMetaHost_EnumerateInstalledRuntimes),
    EnumerateLoadedRuntimes: Some(CLRMetaHost_EnumerateLoadedRuntimes),
    RequestRuntimeLoadedNotification: Some(CLRMetaHost_RequestRuntimeLoadedNotification),
    QueryLegacyV2RuntimeBinding: Some(CLRMetaHost_QueryLegacyV2RuntimeBinding),
    ExitProcess: Some(CLRMetaHost_ExitProcess),
};

/// metahost.c:1373 `static const ICLRMetaHostPolicyVtbl CLRMetaHostPolicy_vtbl`  (slot order: rust:types_amd64.rs)
pub static CLRMetaHostPolicy_vtbl: ICLRMetaHostPolicyVtbl = ICLRMetaHostPolicyVtbl {
    QueryInterface: Some(metahostpolicy_QueryInterface),
    AddRef: Some(metahostpolicy_AddRef),
    Release: Some(metahostpolicy_Release),
    GetRequestedRuntime: Some(metahostpolicy_GetRequestedRuntime),
};
