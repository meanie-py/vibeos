use crate::dbghelp::cpu_arm64::cpu_arm64;
use crate::dbghelp::cpu_i386::cpu_i386;
use crate::dbghelp::cpu_x86_64::cpu_x86_64;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_27DF84CC0A11: [u16; 16] = [
    0x005Fu16, 0x004E, 0x0054, 0x005F, 0x0053, 0x0059, 0x004D, 0x0042, 0x004F, 0x004C,
    0x005F, 0x0050, 0x0041, 0x0054, 0x0048, 0x0000,
];
pub static RUSTCONV_WSTR_C7979BE7816E: [u16; 20] = [
    0x005Fu16, 0x004E, 0x0054, 0x005F, 0x0041, 0x004C, 0x0054, 0x005F, 0x0053, 0x0059,
    0x004D, 0x0042, 0x004F, 0x004C, 0x005F, 0x0050, 0x0041, 0x0054, 0x0048, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub wProcessorArchitecture: WORD,
    pub wReserved: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub dwOemId: DWORD,
    pub c2rust_unnamed: C2RustUnnamed_19,
}

#[no_mangle]
pub static mut dbghelp_options: ::core::ffi::c_uint = SYMOPT_UNDNAME as ::core::ffi::c_uint;

#[no_mangle]
pub static mut dbghelp_opt_native: BOOL = FALSE;

#[no_mangle]
pub static mut sysinfo: SYSTEM_INFO = _SYSTEM_INFO {
    __bindgen_anon_1: _SYSTEM_INFO__bindgen_ty_1 { dwOemId: 0 },
    dwPageSize: 0,
    lpMinimumApplicationAddress: ::core::ptr::null::<::core::ffi::c_void>()
        as *mut ::core::ffi::c_void,
    lpMaximumApplicationAddress: ::core::ptr::null::<::core::ffi::c_void>()
        as *mut ::core::ffi::c_void,
    dwActiveProcessorMask: 0,
    dwNumberOfProcessors: 0,
    dwProcessorType: 0,
    dwAllocationGranularity: 0,
    wProcessorLevel: 0,
    wProcessorRevision: 0,
};

static mut process_first: *mut process = ::core::ptr::null::<process>() as *mut process;

static mut dbghelp_cpus: [*mut cpu; 5] = unsafe {
    [
        &raw const cpu_i386 as *mut cpu,
        &raw const cpu_x86_64 as *mut cpu,
        &raw const cpu_arm as *mut cpu,
        &raw const cpu_arm64 as *mut cpu,
        ::core::ptr::null::<cpu>() as *mut cpu,
    ]
};

// dbghelp.c:169-181 picks the walker for the arch dbghelp is BUILT for, by `#if`. The
// translation came from the arm64 preprocessing and hard-wired `cpu_arm64` everywhere, so on
// amd64 SymFunctionTableAccess64 read arm64's NULL find_runtime_function, .pdata was never
// used, and StackWalk64 stopped after frame 0 (modrun dbghelp.logic, 20261208-113250-T04luj).
// The same pointer drives minidump thread/module records and DWARF register mapping.
// (`DBGHELP_STATIC_LIB` -> cpu_i386 is the host-tool build, which this crate never is.)
#[cfg(target_arch = "x86")]
#[no_mangle]
pub static mut dbghelp_current_cpu: *mut cpu = unsafe { &raw const cpu_i386 as *mut cpu };
#[cfg(target_arch = "x86_64")]
#[no_mangle]
pub static mut dbghelp_current_cpu: *mut cpu = unsafe { &raw const cpu_x86_64 as *mut cpu };
#[cfg(target_arch = "arm")]
#[no_mangle]
pub static mut dbghelp_current_cpu: *mut cpu = unsafe { &raw const cpu_arm as *mut cpu };
#[cfg(target_arch = "aarch64")]
#[no_mangle]
pub static mut dbghelp_current_cpu: *mut cpu = unsafe { &raw const cpu_arm64 as *mut cpu };

static mut api_version: API_VERSION = API_VERSION {
    MajorVersion: 4 as USHORT,
    MinorVersion: 0 as USHORT,
    Revision: 2 as USHORT,
    Reserved: 0 as USHORT,
};
#[no_mangle]
pub unsafe extern "system" fn DllMain(instance: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            GetSystemInfo(core::ptr::addr_of_mut!(sysinfo));
            DisableThreadLibraryCalls(instance);
        }
        _ => {}
    }
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn process_find_by_handle(hProcess: HANDLE) -> *mut process {
    let mut p: *mut process = process_first;
    while !p.is_null() && (*p).handle != hProcess {
        p = (*p).next;
    }
    if p.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
    }
    return p;
}

#[no_mangle]
pub unsafe extern "C" fn validate_addr64(mut addr: DWORD64) -> BOOL {
    if core::mem::size_of::<*mut core::ffi::c_void>() as usize
        == core::mem::size_of::<core::ffi::c_int>() as usize
        && (addr >> 32) != 0
    {
        WINE_FIXME!("Unsupported address %s\n", wine_dbgstr_longlong(addr as ULONGLONG));
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE;
    }
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn fetch_buffer(pcs: *mut process, size: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void {
    if size > (*pcs).buffer_size {
        if !(*pcs).buffer.is_null() {
            (*pcs).buffer = HeapReAlloc(
                GetProcessHeap(),
                0,
                (*pcs).buffer as PVOID,
                size as SIZE_T,
            ) as *mut core::ffi::c_void;
        } else {
            (*pcs).buffer = HeapAlloc(
                GetProcessHeap(),
                0,
                size as SIZE_T,
            ) as *mut core::ffi::c_void;
        }
        (*pcs).buffer_size = if !(*pcs).buffer.is_null() {
            size
        } else {
            0
        };
    }
    return (*pcs).buffer;
}
#[no_mangle]
pub unsafe extern "C" fn wine_dbgstr_addr(
    addr: *const ADDRESS64,
) -> *const ::core::ffi::c_char {
    if addr.is_null() {
        return b"(null)\0".as_ptr() as *const ::core::ffi::c_char;
    }
    match (*addr).Mode as ::core::ffi::c_uint {
        AddrModeFlat => {
            return wine_dbg_sprintf(
                b"flat<%s>\0".as_ptr() as *const ::core::ffi::c_char,
                wine_dbgstr_longlong((*addr).Offset as ULONGLONG),
            );
        }
        AddrMode1616 => {
            return wine_dbg_sprintf(
                b"1616<%04x:%04x>\0".as_ptr() as *const ::core::ffi::c_char,
                (*addr).Segment as ::core::ffi::c_int,
                (*addr).Offset as DWORD,
            );
        }
        AddrMode1632 => {
            return wine_dbg_sprintf(
                b"1632<%04x:%08x>\0".as_ptr() as *const ::core::ffi::c_char,
                (*addr).Segment as ::core::ffi::c_int,
                (*addr).Offset as DWORD,
            );
        }
        AddrModeReal => {
            return wine_dbg_sprintf(
                b"real<%04x:%04x>\0".as_ptr() as *const ::core::ffi::c_char,
                (*addr).Segment as ::core::ffi::c_int,
                (*addr).Offset as DWORD,
            );
        }
        _ => return b"unknown\0".as_ptr() as *const ::core::ffi::c_char,
    };
}
#[no_mangle]
pub unsafe extern "C" fn cpu_find(mut machine: DWORD) -> *mut cpu {
    let mut cpu: *mut *mut cpu = ::core::ptr::null_mut::<*mut cpu>();
    cpu = core::ptr::addr_of_mut!(dbghelp_cpus) as *mut *mut cpu;
    while !(*cpu).is_null() {
        if (**cpu.offset(0 as isize)).machine == machine {
            return *cpu.offset(0 as isize);
        }
        cpu = cpu.offset(1);
    }
    return ::core::ptr::null_mut::<cpu>();
}

unsafe extern "C" fn make_default_search_path() -> *mut WCHAR {
    let mut search_path: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut p: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut sym_path_len: u32;
    let mut alt_sym_path_len: u32;

    sym_path_len = GetEnvironmentVariableW(RUSTCONV_WSTR_27DF84CC0A11.as_ptr(), core::ptr::null_mut::<WCHAR>(), 0) as u32;
    alt_sym_path_len = GetEnvironmentVariableW(RUSTCONV_WSTR_C7979BE7816E.as_ptr(), core::ptr::null_mut::<WCHAR>(), 0) as u32;

    /* The default symbol path is ".[;%_NT_SYMBOL_PATH%][;%_NT_ALT_SYMBOL_PATH%]".
     * If the variables exist, the lengths include a null-terminator. We use that
     * space for the semicolons, and only add the initial dot and the final null. */
    search_path = HeapAlloc(
        GetProcessHeap(),
        0,
        ((1 + sym_path_len + alt_sym_path_len + 1) as SIZE_T)
            * core::mem::size_of::<WCHAR>() as SIZE_T,
    ) as *mut WCHAR;
    if search_path.is_null() {
        return core::ptr::null_mut::<WCHAR>();
    }

    p = search_path;
    let fresh15 = p;
    p = p.add(1);
    *fresh15 = 0x002Eu16;
    if sym_path_len != 0 {
        let fresh16 = p;
        p = p.add(1);
        *fresh16 = 0x003Bu16;
        GetEnvironmentVariableW(RUSTCONV_WSTR_27DF84CC0A11.as_ptr(), p, sym_path_len);
        p = p.add((sym_path_len - 1) as usize);
    }

    if alt_sym_path_len != 0 {
        let fresh17 = p;
        p = p.add(1);
        *fresh17 = 0x003Bu16;
        GetEnvironmentVariableW(RUSTCONV_WSTR_C7979BE7816E.as_ptr(), p, alt_sym_path_len);
        p = p.add((alt_sym_path_len - 1) as usize);
    }
    *p = 0x0000u16;

    return search_path;
}

#[no_mangle]
pub unsafe extern "system" fn SymSetSearchPathW(hProcess: HANDLE, searchPath: PCWSTR) -> BOOL {
    let pcs: *mut process = process_find_by_handle(hProcess);
    let mut search_path_buffer: *mut WCHAR = core::ptr::null_mut();

    if pcs.is_null() {
        return FALSE;
    }

    if !searchPath.is_null() {
        search_path_buffer = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            ((lstrlenW(searchPath as LPCWSTR) + 1) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if search_path_buffer.is_null() {
            return FALSE;
        }
        lstrcpyW(search_path_buffer as LPWSTR, searchPath as LPCWSTR);
    } else {
        search_path_buffer = make_default_search_path();
        if search_path_buffer.is_null() {
            return FALSE;
        }
    }
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        (*pcs).search_path as PVOID,
    );
    (*pcs).search_path = search_path_buffer;
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymSetSearchPath(hProcess: HANDLE, searchPath: PCSTR) -> BOOL {
    let mut ret: BOOL = FALSE as BOOL;
    let mut len: ::core::ffi::c_uint = 0;
    let mut sp: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    if !searchPath.is_null() {
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            searchPath as LPCSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_uint;
        sp = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if sp.is_null() {
            return FALSE as BOOL;
        }
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            searchPath as LPCSTR,
            -(1 as ::core::ffi::c_int),
            sp as LPWSTR,
            len as ::core::ffi::c_int,
        );
    }
    ret = SymSetSearchPathW(hProcess, sp as PCWSTR);

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        sp as PVOID,
    );
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSearchPathW(hProcess: HANDLE, szSearchPath: PWSTR, SearchPathLength: DWORD) -> BOOL {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    if pcs.is_null() {
        return FALSE;
    }

    lstrcpynW(szSearchPath, (*pcs).search_path, SearchPathLength as core::ffi::c_int);
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSearchPath(
    hProcess: HANDLE,
    szSearchPath: PSTR,
    SearchPathLength: DWORD,
) -> BOOL {
    let mut buffer: *mut WCHAR = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (SearchPathLength as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    let mut ret: BOOL = FALSE as BOOL;

    if !buffer.is_null() {
        ret = SymGetSearchPathW(hProcess, buffer as PWSTR, SearchPathLength);
        if ret != 0 {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                buffer as LPCWSTR,
                SearchPathLength as ::core::ffi::c_int,
                szSearchPath as LPSTR,
                SearchPathLength as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            buffer as PVOID,
        );
    }
    return ret;
}
unsafe extern "system" fn process_invade_cb(name: PCWSTR, base: ULONG64, size: ULONG, user: PVOID) -> BOOL {
    let mut tmp: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut hProcess: HANDLE = user as HANDLE;

    if GetModuleFileNameExW(hProcess, base as DWORD_PTR as HMODULE, tmp.as_mut_ptr(), ARRAY_SIZE!(tmp)) == 0 {
        lstrcpynW(tmp.as_mut_ptr(), name, ARRAY_SIZE!(tmp) as c_int);
    }

    SymLoadModuleExW(hProcess, core::ptr::null_mut(), tmp.as_mut_ptr(), name, base, size, core::ptr::null_mut(), 0);
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn process_getenv(process: *const process, name: *const WCHAR) -> *const WCHAR {
    let mut name_len: size_t = 0;
    let mut iter: *const WCHAR = core::ptr::null::<WCHAR>();
    if (*process).environment.is_null() {
        return core::ptr::null::<WCHAR>();
    }
    name_len = lstrlenW(name) as size_t;
    iter = (*process).environment;
    while *iter != 0 {
        if wcsnicmp(iter, name, name_len) == 0 && *iter.add(name_len) == '=' as WCHAR {
            return iter.add(name_len).add(1 as usize);
        }
        iter = iter.add((lstrlenW(iter) as usize) + 1);
    }
    return core::ptr::null::<WCHAR>();
}

unsafe extern "C" fn check_live_target(pcs: *mut process) -> BOOL {
    let mut pbi: PROCESS_BASIC_INFORMATION = core::mem::zeroed();
    let mut base: ULONG_PTR = 0 as ULONG_PTR;
    let mut env: ULONG_PTR = 0 as ULONG_PTR;

    if GetProcessId((*pcs).handle) == 0 {
        return FALSE as BOOL;
    }
    if GetEnvironmentVariableA(
        b"DBGHELP_NOLIVE\0".as_ptr() as LPCSTR,
        core::ptr::null_mut(),
        0 as DWORD,
    ) != 0
    {
        return FALSE as BOOL;
    }

    if NtQueryInformationProcess(
        (*pcs).handle,
        ProcessBasicInformation,
        &raw mut pbi as PVOID,
        core::mem::size_of::<PROCESS_BASIC_INFORMATION>() as ULONG,
        core::ptr::null_mut(),
    ) != 0
    {
        return FALSE as BOOL;
    }

    if (*pcs).is_64bit == 0 {
        let mut env32: DWORD = 0;
        let mut peb32: PEB32 = core::mem::zeroed();
        C_ASSERT!(
            core::mem::size_of::<*mut core::ffi::c_void>() != 4 as usize
                || core::mem::offset_of!(RTL_USER_PROCESS_PARAMETERS, Environment)
                    == 0x48 as usize,
        );
        if ReadProcessMemory(
            (*pcs).handle,
            pbi.PebBaseAddress as LPCVOID,
            &raw mut peb32 as LPVOID,
            core::mem::size_of::<PEB32>() as SIZE_T,
            core::ptr::null_mut(),
        ) == 0
        {
            return FALSE as BOOL;
        }
        base = peb32.Reserved as ULONG_PTR;
        if read_process_memory(
            pcs,
            (peb32.ProcessParameters as UINT64)
                + (0x48 as UINT64),
            &raw mut env32 as *mut core::ffi::c_void,
            core::mem::size_of::<DWORD>() as size_t,
        ) != 0
        {
            env = env32 as ULONG_PTR;
        }
    } else {
        let mut peb: PEB = core::mem::zeroed();
        if ReadProcessMemory(
            (*pcs).handle,
            pbi.PebBaseAddress as LPCVOID,
            &raw mut peb as LPVOID,
            core::mem::size_of::<PEB>() as SIZE_T,
            core::ptr::null_mut(),
        ) == 0
        {
            return FALSE as BOOL;
        }
        base = peb.Reserved as ULONG_PTR;
        ReadProcessMemory(
            (*pcs).handle,
            &raw mut (*peb.ProcessParameters).Environment as LPCVOID,
            &raw mut env as LPVOID,
            core::mem::size_of::<ULONG_PTR>() as SIZE_T,
            core::ptr::null_mut(),
        );
    }

    // __REACTOS__ is defined for this build
    base = 1 as ULONG_PTR;

    /* read debuggee environment block */
    if env != 0 {
        let mut buf_size: size_t = 0 as size_t;
        let mut i: size_t = 0;
        let mut last_null: size_t = (-(1 as i32)) as size_t;
        let mut buf: *mut WCHAR = core::ptr::null_mut();

        loop {
            let mut read_size: size_t = (sysinfo.dwAllocationGranularity as size_t).wrapping_sub(
                (env as size_t)
                    & (sysinfo
                        .dwAllocationGranularity
                        .wrapping_sub(1 as DWORD) as size_t),
            );
            if !buf.is_null() {
                let mut new_buf: *mut WCHAR = core::ptr::null_mut();
                new_buf = realloc(
                    buf as *mut core::ffi::c_void,
                    buf_size.wrapping_add(read_size),
                ) as *mut WCHAR;
                if new_buf.is_null() {
                    break;
                }
                buf = new_buf;
            } else {
                buf = malloc(read_size) as *mut WCHAR;
                if buf.is_null() {
                    break;
                }
            }

            if read_process_memory(
                pcs,
                env as UINT64,
                (buf as *mut core::ffi::c_char).offset(buf_size as isize)
                    as *mut core::ffi::c_void,
                read_size,
            ) == 0
            {
                break;
            }

            i = (buf_size as usize).wrapping_div(core::mem::size_of::<WCHAR>() as usize)
                as size_t;
            while (i as usize)
                < (buf_size as usize)
                    .wrapping_add(read_size as usize)
                    .wrapping_div(core::mem::size_of::<WCHAR>() as usize)
            {
                if !(*buf.offset(i as isize) != 0) {
                    if last_null.wrapping_add(1 as size_t) == i {
                        (*pcs).environment = realloc(
                            buf as *mut core::ffi::c_void,
                            i.wrapping_add(1 as size_t)
                                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
                        ) as *mut WCHAR;
                        buf = core::ptr::null_mut();
                        break;
                    } else {
                        last_null = i;
                    }
                }
                i = i.wrapping_add(1);
            }
            env = (env as core::ffi::c_ulonglong)
                .wrapping_add(read_size as core::ffi::c_ulonglong) as ULONG_PTR;
            buf_size = buf_size.wrapping_add(read_size);
            if buf.is_null() {
                break;
            }
        }
        free(buf as *mut core::ffi::c_void);
    }

    if base == 0 {
        return FALSE as BOOL;
    }

    TRACE!(
        "got debug info address %#lx from PEB %p\n",
        base,
        pbi.PebBaseAddress
    );
    // dbghelp.c `#ifndef __REACTOS__`: dead in this build (__REACTOS__ is defined), kept verbatim.
    // The wine loader lookups it calls live in elf_module.c / macho_module.c, which are not compiled here.
    #[cfg(any())]
    if false {
        if elf_read_wine_loader_dbg_info(pcs, base) == 0 && macho_read_wine_loader_dbg_info(pcs, base) == 0 {
            WARN!("couldn't load process debug info at %#lx\n", base);
        }
    }
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SymInitializeW(hProcess: HANDLE, UserSearchPath: PCWSTR, fInvadeProcess: BOOL) -> BOOL {
    let mut pcs: *mut process = core::ptr::null_mut::<process>();
    let mut wow64: BOOL = 0;
    let mut child_wow64: BOOL = 0;

    if !process_find_by_handle(hProcess).is_null() {
        WARN!("the symbols for this process have already been initialized!\n");

        /* MSDN says to only call this function once unless SymCleanup() has been called since the last call.
           It also says to call SymRefreshModuleList() instead if you just want the module list refreshed.
           Native still returns TRUE even if the process has already been initialized. */
        return TRUE;
    }

    IsWow64Process(GetCurrentProcess(), core::ptr::addr_of_mut!(wow64));

    if GetProcessId(hProcess) != 0 && IsWow64Process(hProcess, core::ptr::addr_of_mut!(child_wow64)) == 0 {
        return FALSE;
    }

    pcs = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<process>() as SIZE_T,
    ) as *mut process;
    if pcs.is_null() {
        return FALSE;
    }

    (*pcs).handle = hProcess;
    (*pcs).is_64bit = ((core::mem::size_of::<*mut core::ffi::c_void>() == 8 || wow64 != 0)
        && child_wow64 == 0) as BOOL;
    (*pcs).loader = core::ptr::addr_of_mut!(crate::dbghelp::module::no_loader_ops); /* platform-specific initialization will override it if loader debug info can be found */

    if !UserSearchPath.is_null() {
        (*pcs).search_path = lstrcpyW(
            HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                ((lstrlenW(UserSearchPath) + 1) as SIZE_T)
                    * (core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR,
            UserSearchPath as LPCWSTR,
        ) as *mut WCHAR;
    } else {
        (*pcs).search_path = make_default_search_path();
    }

    (*pcs).lmodules = core::ptr::null_mut::<module>();
    (*pcs).dbg_hdr_addr = 0 as ULONG_PTR;
    (*pcs).next = process_first;
    process_first = pcs;

    if check_live_target(pcs) != 0 {
        if fInvadeProcess != 0 {
            EnumerateLoadedModulesW64(
                hProcess,
                Some(process_invade_cb as unsafe extern "system" fn(PCWSTR, ULONG64, ULONG, PVOID) -> BOOL),
                hProcess as PVOID,
            );
        }
        if !(*pcs).loader.is_null() {
            (((*(*pcs).loader).synchronize_module_list).unwrap_unchecked())(pcs);
        }
    } else if fInvadeProcess != 0 {
        SymCleanup(hProcess);
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE;
    }

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymInitialize(
    hProcess: HANDLE,
    UserSearchPath: PCSTR,
    fInvadeProcess: BOOL,
) -> BOOL {
    let mut sp: *mut WCHAR = core::ptr::null_mut();
    let mut ret: BOOL;

    if !UserSearchPath.is_null() {
        let mut len: u32;

        len = MultiByteToWideChar(
            CP_ACP,
            0,
            UserSearchPath,
            -1,
            core::ptr::null_mut(),
            0,
        ) as u32;
        sp = HeapAlloc(
            GetProcessHeap(),
            0,
            ((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as SIZE_T,
        ) as *mut WCHAR;
        MultiByteToWideChar(
            CP_ACP,
            0,
            UserSearchPath,
            -1,
            sp,
            len as i32,
        );
    }

    ret = SymInitializeW(hProcess, sp as PCWSTR, fInvadeProcess);
    HeapFree(
        GetProcessHeap(),
        0,
        sp as PVOID,
    );
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SymCleanup(hProcess: HANDLE) -> BOOL {
    let mut ppcs: *mut *mut process = core::ptr::addr_of_mut!(process_first);
    let mut next: *mut process = core::ptr::null_mut();
    while !(*ppcs).is_null() {
        if (**ppcs).handle == hProcess {
            while !(**ppcs).lmodules.is_null() {
                module_remove(*ppcs, (**ppcs).lmodules);
            }
            HeapFree(GetProcessHeap(), 0, (**ppcs).search_path as PVOID);
            free((**ppcs).environment as *mut core::ffi::c_void);
            next = (**ppcs).next;
            HeapFree(GetProcessHeap(), 0, *ppcs as PVOID);
            *ppcs = next;
            return TRUE;
        }
        ppcs = core::ptr::addr_of_mut!((**ppcs).next);
    }

    ERR!("this process has not had SymInitialize() called for it!\n");
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymSetOptions(mut opts: DWORD) -> DWORD {
    let mut pcs: *mut process = core::ptr::null_mut();
    pcs = process_first;
    while !pcs.is_null() {
        pcs_callback(
            pcs,
            CBA_SET_OPTIONS as ULONG,
            core::ptr::addr_of_mut!(opts) as *mut core::ffi::c_void,
        );
        pcs = (*pcs).next;
    }
    dbghelp_options = opts;
    return dbghelp_options;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetOptions() -> DWORD {
    return dbghelp_options;
}

#[no_mangle]
pub unsafe extern "system" fn SymSetExtendedOption(option: IMAGEHLP_EXTENDED_OPTIONS, value: BOOL) -> BOOL {
    let mut old: BOOL = FALSE;

    match option {
        SYMOPT_EX_WINE_NATIVE_MODULES => {
            old = dbghelp_opt_native;
            dbghelp_opt_native = value;
        }
        _ => {
            FIXME!("Unsupported option %d with value %d\n", option, value);
        }
    }

    return old;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetExtendedOption(option: IMAGEHLP_EXTENDED_OPTIONS) -> BOOL {
    match option {
        SYMOPT_EX_WINE_NATIVE_MODULES => {
            return dbghelp_opt_native;
        }
        _ => {
            FIXME!("Unsupported option %d\n", option);
        }
    }

    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymSetParentWindow(hwnd: HWND) -> BOOL {
    // FIXME("(%p): stub\n", hwnd);
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn SymSetContext(
    hProcess: HANDLE,
    StackFrame: PIMAGEHLP_STACK_FRAME,
    Context: PIMAGEHLP_CONTEXT,
) -> BOOL {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    if pcs.is_null() {
        return FALSE;
    }

    if (*pcs).ctx_frame.ReturnOffset == (*StackFrame).ReturnOffset
        && (*pcs).ctx_frame.FrameOffset == (*StackFrame).FrameOffset
        && (*pcs).ctx_frame.StackOffset == (*StackFrame).StackOffset
    {
        TRACE!(
            "Setting same frame {rtn=%s frm=%s stk=%s}\n",
            wine_dbgstr_longlong((*pcs).ctx_frame.ReturnOffset as ULONGLONG),
            wine_dbgstr_longlong((*pcs).ctx_frame.FrameOffset as ULONGLONG),
            wine_dbgstr_longlong((*pcs).ctx_frame.StackOffset as ULONGLONG)
        );
        (*pcs).ctx_frame.InstructionOffset = (*StackFrame).InstructionOffset;
        SetLastError(ERROR_ACCESS_DENIED); /* latest MSDN says ERROR_SUCCESS */
        return FALSE;
    }

    (*pcs).ctx_frame = *StackFrame;
    /* MSDN states that Context is not (no longer?) used */
    return TRUE;
}

unsafe extern "system" fn reg_cb64to32(
    mut hProcess: HANDLE,
    mut action: ULONG,
    mut data: ULONG64,
    mut user: ULONG64,
) -> BOOL {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    let mut data32: *mut ::core::ffi::c_void = core::ptr::null_mut::<::core::ffi::c_void>();
    let mut idsl64: *mut IMAGEHLP_DEFERRED_SYMBOL_LOAD64 = core::ptr::null_mut::<IMAGEHLP_DEFERRED_SYMBOL_LOAD64>();
    let mut idsl: IMAGEHLP_DEFERRED_SYMBOL_LOAD = core::mem::zeroed();

    if pcs.is_null() {
        return FALSE;
    }
    match action {
        CBA_DEBUG_INFO | CBA_DEFERRED_SYMBOL_LOAD_CANCEL | CBA_SET_OPTIONS | CBA_SYMBOLS_UNLOADED => {
            data32 = data as *mut ::core::ffi::c_void;
        }
        CBA_DEFERRED_SYMBOL_LOAD_COMPLETE | CBA_DEFERRED_SYMBOL_LOAD_FAILURE | CBA_DEFERRED_SYMBOL_LOAD_PARTIAL | CBA_DEFERRED_SYMBOL_LOAD_START => {
            idsl64 = data as *mut IMAGEHLP_DEFERRED_SYMBOL_LOAD64;
            if validate_addr64((*idsl64).BaseOfImage) == 0 {
                return FALSE;
            }
            idsl.SizeOfStruct = core::mem::size_of::<IMAGEHLP_DEFERRED_SYMBOL_LOAD>() as DWORD;
            idsl.BaseOfImage = (*idsl64).BaseOfImage as DWORD;
            idsl.CheckSum = (*idsl64).CheckSum;
            idsl.TimeDateStamp = (*idsl64).TimeDateStamp;
            memcpy(
                core::ptr::addr_of_mut!(idsl.FileName) as *mut CHAR as *mut ::core::ffi::c_void,
                core::ptr::addr_of_mut!((*idsl64).FileName) as *mut CHAR as *const ::core::ffi::c_void,
                core::mem::size_of::<[CHAR; 260]>() as size_t,
            );
            idsl.Reparse = (*idsl64).Reparse;
            data32 = core::ptr::addr_of_mut!(idsl) as *mut ::core::ffi::c_void;
        }
        CBA_DUPLICATE_SYMBOL | CBA_EVENT | CBA_READ_MEMORY | _ => {
            FIXME!("No mapping for action %u\n", action);
            return FALSE;
        }
    }
    return (*pcs).reg_cb32.unwrap_unchecked()(
        hProcess,
        action,
        data32 as PVOID,
        user as PVOID,
    );
}
#[no_mangle]
pub unsafe extern "C" fn pcs_callback(pcs: *const process, action: ULONG, data: *mut ::core::ffi::c_void) -> BOOL {
    let mut data = data;
    let mut idsl: IMAGEHLP_DEFERRED_SYMBOL_LOAD64 = core::mem::zeroed();
    TRACE!("%p %u %p\n", pcs, action, data);
    if (*pcs).reg_cb.is_none() {
        return FALSE as BOOL;
    }
    if (*pcs).reg_is_unicode == 0 {
        let mut idslW: *mut IMAGEHLP_DEFERRED_SYMBOL_LOADW64 = core::ptr::null_mut();
        match action {
            CBA_DEBUG_INFO | CBA_DEFERRED_SYMBOL_LOAD_CANCEL | CBA_SET_OPTIONS | CBA_SYMBOLS_UNLOADED => {}
            CBA_DEFERRED_SYMBOL_LOAD_COMPLETE | CBA_DEFERRED_SYMBOL_LOAD_FAILURE | CBA_DEFERRED_SYMBOL_LOAD_PARTIAL | CBA_DEFERRED_SYMBOL_LOAD_START => {
                idslW = data as *mut IMAGEHLP_DEFERRED_SYMBOL_LOADW64;
                idsl.SizeOfStruct = ::core::mem::size_of::<IMAGEHLP_DEFERRED_SYMBOL_LOAD64>() as DWORD;
                idsl.BaseOfImage = (*idslW).BaseOfImage;
                idsl.CheckSum = (*idslW).CheckSum;
                idsl.TimeDateStamp = (*idslW).TimeDateStamp;
                WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    &raw mut (*idslW).FileName as *mut WCHAR as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    &raw mut idsl.FileName as LPSTR,
                    ::core::mem::size_of::<[CHAR; 260]>() as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
                idsl.Reparse = (*idslW).Reparse;
                data = &raw mut idsl as *mut ::core::ffi::c_void;
            }
            CBA_DUPLICATE_SYMBOL | CBA_EVENT | CBA_READ_MEMORY | _ => {
                FIXME!("No mapping for action %u\n", action);
                return FALSE as BOOL;
            }
        }
    }
    return (*pcs).reg_cb.unwrap_unchecked()(
        (*pcs).handle,
        action,
        data as DWORD64,
        (*pcs).reg_user as ULONG64,
    );
}

unsafe extern "C" fn sym_register_cb(hProcess: HANDLE, cb: PSYMBOL_REGISTERED_CALLBACK64, cb32: PSYMBOL_REGISTERED_CALLBACK, user: DWORD64, unicode: BOOL) -> BOOL {
    let pcs: *mut process = process_find_by_handle(hProcess);

    if pcs.is_null() { return FALSE; }
    (*pcs).reg_cb = cb;
    (*pcs).reg_cb32 = cb32;
    (*pcs).reg_is_unicode = unicode;
    (*pcs).reg_user = user;

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymRegisterCallback(
    hProcess: HANDLE,
    CallbackFunction: PSYMBOL_REGISTERED_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    return sym_register_cb(
        hProcess,
        Some(reg_cb64to32 as unsafe extern "system" fn(HANDLE, ULONG, ULONG64, ULONG64) -> BOOL),
        CallbackFunction,
        UserContext as DWORD_PTR as DWORD64,
        FALSE,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymRegisterCallback64(
    hProcess: HANDLE,
    CallbackFunction: PSYMBOL_REGISTERED_CALLBACK64,
    UserContext: ULONG64,
) -> BOOL {
    TRACE!(
        "(%p, %p, %s)\n",
        hProcess,
        CallbackFunction,
        wine_dbgstr_longlong(UserContext as ULONGLONG)
    );
    return sym_register_cb(
        hProcess,
        CallbackFunction,
        None,
        UserContext as DWORD64,
        FALSE,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymRegisterCallbackW64(
    hProcess: HANDLE,
    CallbackFunction: PSYMBOL_REGISTERED_CALLBACK64,
    UserContext: ULONG64,
) -> BOOL {
    return sym_register_cb(hProcess, CallbackFunction, None, UserContext, TRUE);
}

#[no_mangle]
pub unsafe extern "system" fn ImagehlpApiVersion() -> LPAPI_VERSION {
    return core::ptr::addr_of_mut!(api_version);
}

#[no_mangle]
pub unsafe extern "system" fn ImagehlpApiVersionEx(AppVersion: LPAPI_VERSION) -> LPAPI_VERSION {
    if AppVersion.is_null() {
        return core::ptr::null_mut();
    }

    (*AppVersion).MajorVersion = api_version.MajorVersion;
    (*AppVersion).MinorVersion = api_version.MinorVersion;
    (*AppVersion).Revision = api_version.Revision;
    (*AppVersion).Reserved = api_version.Reserved;

    AppVersion
}

#[no_mangle]
pub unsafe extern "system" fn ExtensionApiVersion() -> LPEXT_API_VERSION {
    static mut eav: EXT_API_VERSION = EXT_API_VERSION {
        MajorVersion: 5 as USHORT,
        MinorVersion: 5 as USHORT,
        Revision: 5 as USHORT,
        Reserved: 0 as USHORT,
    };
    return core::ptr::addr_of_mut!(eav);
}

#[no_mangle]
pub unsafe extern "system" fn WinDbgExtensionDllInit(
    lpExtensionApis: PWINDBG_EXTENSION_APIS,
    major: u16,
    minor: u16,
) {}
#[no_mangle]
pub unsafe extern "C" fn calc_crc32(handle: HANDLE) -> DWORD {
    let mut buffer: [BYTE; 8192] = [0; 8192];
    let mut crc: DWORD = 0;
    let mut len: DWORD = 0;

    SetFilePointer(handle, 0, core::ptr::null_mut(), FILE_BEGIN);
    while ReadFile(handle, core::ptr::addr_of_mut!(buffer) as *mut BYTE as PVOID, core::mem::size_of_val(&buffer) as DWORD, core::ptr::addr_of_mut!(len), core::ptr::null_mut::<_OVERLAPPED>()) != 0 && len != 0 {
        crc = RtlComputeCrc32(crc, core::ptr::addr_of_mut!(buffer) as *mut BYTE, len as DWORD);
    }
    return crc;
}
