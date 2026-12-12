use crate::dbghelp::dbghelp::calc_crc32;
use crate::dbghelp::dbghelp::pcs_callback;
use crate::dbghelp::dbghelp::process_find_by_handle;
use crate::dbghelp::dbghelp::validate_addr64;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut S_ElfW: [WCHAR; 6] = [
    '<' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    '>' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut S_DotSoW: [WCHAR; 4] = [
    '.' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

#[no_mangle]
pub static mut S_SlashW: [WCHAR; 2] = ['/' as i32 as WCHAR, '\0' as i32 as WCHAR];

static mut S_AcmW: [WCHAR; 5] = [
    '.' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut S_DllW: [WCHAR; 5] = [
    '.' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut S_DrvW: [WCHAR; 5] = [
    '.' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut S_ExeW: [WCHAR; 5] = [
    '.' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut S_OcxW: [WCHAR; 5] = [
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut S_VxdW: [WCHAR; 5] = [
    '.' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

static mut ext: [*const WCHAR; 7] = unsafe {
    [
        &raw const S_AcmW as *const WCHAR,
        &raw const S_DllW as *const WCHAR,
        &raw const S_DrvW as *const WCHAR,
        &raw const S_ExeW as *const WCHAR,
        &raw const S_OcxW as *const WCHAR,
        &raw const S_VxdW as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
    ]
};

#[no_mangle]
pub static mut no_loader_ops: loader_ops = unsafe {
    loader_ops {
        synchronize_module_list: Some(
            native_synchronize_module_list as unsafe extern "C" fn(*mut process) -> BOOL,
        ),
        load_module: Some(
            native_load_module
                as unsafe extern "C" fn(*mut process, *const WCHAR, ULONG_PTR) -> *mut module,
        ),
        load_debug_info: Some(
            native_load_debug_info as unsafe extern "C" fn(*mut process, *mut module) -> BOOL,
        ),
        enum_modules: Some(
            native_enum_modules
                as unsafe extern "C" fn(
                    *mut process,
                    enum_modules_cb,
                    *mut ::core::ffi::c_void,
                ) -> BOOL,
        ),
        fetch_file_info: Some(
            native_fetch_file_info
                as unsafe extern "C" fn(
                    *mut process,
                    *const WCHAR,
                    ULONG_PTR,
                    *mut DWORD_PTR,
                    *mut DWORD,
                    *mut DWORD,
                ) -> BOOL,
        ),
    }
};

pub const NOTE_GNU_BUILD_ID: i32 = 3;

#[no_mangle]
pub static S_WineLoaderW: [WCHAR; 14] = [
    0x003Cu16, 0x0077, 0x0069, 0x006E, 0x0065, 0x002D, 0x006C, 0x006F, 0x0061, 0x0064,
    0x0065, 0x0072, 0x003E, 0x0000,
];

#[repr(C)]
pub struct enum_modW64_32 {
    pub cb: PSYM_ENUMMODULES_CALLBACK,
    pub user: PVOID,
    pub module: [i8; MAX_PATH as usize],
}

#[repr(C)]
pub struct enum_modW64_64 {
    pub cb: PSYM_ENUMMODULES_CALLBACK64,
    pub user: PVOID,
    pub module: [i8; MAX_PATH as usize],
}

#[repr(C)]
pub struct enum_load_modW64_64 {
    pub cb: PENUMLOADED_MODULES_CALLBACK64,
    pub user: PVOID,
    pub module: [i8; MAX_PATH as usize],
}

#[repr(C)]
pub struct enum_load_modW64_32 {
    pub cb: PENUMLOADED_MODULES_CALLBACK,
    pub user: PVOID,
    pub module: [i8; MAX_PATH as usize],
}

unsafe extern "C" fn match_ext(ptr: *const WCHAR, len: size_t) -> ::core::ffi::c_int {
    let mut e: *const *const WCHAR = core::ptr::addr_of!(ext) as *const *const WCHAR;
    let mut l: size_t = 0;
    while !(*e).is_null() {
        l = lstrlenW(*e) as size_t;
        if l >= len {
            return 0;
        }
        if wcsnicmp(ptr.add(len - l), *e, l) != 0 {
            e = e.add(1);
        } else {
            return l as ::core::ffi::c_int;
        }
    }
    return 0;
}

unsafe extern "C" fn get_filename(mut name: *const WCHAR, mut endptr: *const WCHAR) -> *const WCHAR {
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    if endptr.is_null() {
        endptr = name.offset(lstrlenW(name) as isize);
    }
    ptr = endptr.offset(-(1 as isize));
    while ptr >= name {
        if *ptr == '/' as u16 || *ptr == '\\' as u16 {
            break;
        }
        ptr = ptr.offset(-1);
    }
    ptr = ptr.offset(1);
    return ptr;
}

// module.c:82-116 `static BOOL is_wine_loader` is itself inside `#ifndef __REACTOS__`, dead in
// this build, as is its only caller (module.c:129-132): both are kept as `#[cfg(any())]`.
#[cfg(any())]
use crate::dbghelp::path::file_nameA;

#[cfg(any())]
unsafe extern "C" fn is_wine_loader(module: *const WCHAR) -> BOOL {
    static wineW: [WCHAR; 5] = ['w' as WCHAR, 'i' as WCHAR, 'n' as WCHAR, 'e' as WCHAR, 0];
    static suffixW: [WCHAR; 3] = ['6' as WCHAR, '4' as WCHAR, 0];
    let filename: *const WCHAR = get_filename(module, core::ptr::null());
    let mut ret: BOOL = FALSE;
    let buffer: *mut WCHAR;
    let envp = getenv(c"WINELOADER".as_ptr());
    if !envp.is_null() {
        let ptr = file_nameA(envp as *const core::ffi::c_char);
        let len: c_int = 2 + MultiByteToWideChar(CP_UNIXCP, 0, ptr, -1, core::ptr::null_mut(), 0);
        buffer = heap_alloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        MultiByteToWideChar(CP_UNIXCP, 0, ptr, -1, buffer, len);
    } else {
        buffer = heap_alloc(core::mem::size_of_val(&wineW) + 2 * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        lstrcpyW(buffer, wineW.as_ptr());
    }
    if wcscmp(filename, buffer) == 0 {
        ret = TRUE;
    }
    lstrcatW(buffer, suffixW.as_ptr());
    if wcscmp(filename, buffer) == 0 {
        ret = TRUE;
    }
    heap_free(buffer as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn module_fill_module(in_: *const WCHAR, mut out: *mut WCHAR, size: size_t) {
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut endptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut len: size_t = 0;
    let mut l: size_t = 0;
    endptr = in_.offset(lstrlenW(in_) as isize);
    ptr = get_filename(in_, endptr) as *const WCHAR;
    len = min!(
        endptr.offset_from(ptr) as usize,
        size.wrapping_sub(1),
    );
    memcpy(
        out as *mut core::ffi::c_void,
        ptr as *const core::ffi::c_void,
        len.wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    *out.add(len) = '\0' as WCHAR;
    if len > 4 && {
        l = match_ext(out as *const WCHAR, len) as size_t;
        l != 0
    } {
        *out.add(len.wrapping_sub(l)) = '\0' as WCHAR;
    } else {
        // module.c's `#ifndef __REACTOS__` wine-loader arm: never compiled for ReactOS.
        #[cfg(any())]
        if is_wine_loader(out as *const WCHAR) != 0 {
            lstrcpynW(out, &raw const S_WineLoaderW as *const WCHAR, size as c_int);
            // (the C's else-chain: the .so arm below is skipped)
            while { *out = towlower(*out); *out != 0 } { out = out.add(1); }
            return;
        }
        if len > 3
            && wcsicmp(
                out.add(len.wrapping_sub(3)) as *const WCHAR,
                &raw const S_DotSoW as *const WCHAR,
            ) == 0
            && {
                l = match_ext(
                    out as *const WCHAR,
                    len.wrapping_sub(3),
                ) as size_t;
                l != 0
            }
        {
            lstrcpyW(
                out.add(len.wrapping_sub(l).wrapping_sub(3)) as *mut WCHAR,
                &raw const S_ElfW as *const WCHAR,
            );
        }
    }
    loop {
        *out = towlower(*out) as WCHAR;
        if *out == 0 {
            break;
        }
        out = out.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn module_set_module(module: *mut module, name: *const WCHAR) {
    module_fill_module(name, core::ptr::addr_of_mut!((*module).module.ModuleName) as *mut WCHAR, (core::mem::size_of::<[WCHAR; 32]>() / core::mem::size_of::<WCHAR>()) as size_t);
    module_fill_module(name, core::ptr::addr_of_mut!((*module).modulename) as *mut WCHAR, (core::mem::size_of::<[WCHAR; 64]>() / core::mem::size_of::<WCHAR>()) as size_t);
}

unsafe extern "C" fn get_module_type(type_: module_type, virtual_: BOOL) -> *const ::core::ffi::c_char {
    match type_ as ::core::ffi::c_uint {
        DMT_ELF => {
            return if virtual_ != 0 {
                b"Virtual ELF\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"ELF\0" as *const u8 as *const ::core::ffi::c_char
            };
        }
        DMT_PE => {
            return if virtual_ != 0 {
                b"Virtual PE\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"PE\0" as *const u8 as *const ::core::ffi::c_char
            };
        }
        DMT_MACHO => {
            return if virtual_ != 0 {
                b"Virtual Mach-O\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"Mach-O\0" as *const u8 as *const ::core::ffi::c_char
            };
        }
        _ => return b"---\0" as *const u8 as *const ::core::ffi::c_char,
    }
}
#[no_mangle]
pub unsafe extern "C" fn module_new(pcs: *mut process, name: *const WCHAR, type_0: module_type, virtual_0: BOOL, mod_addr: DWORD64, size: DWORD64, stamp: ULONG_PTR, checksum: ULONG_PTR) -> *mut module {
    let mut module: *mut module = core::ptr::null_mut::<module>();
    let mut i: core::ffi::c_uint = 0;

    assert!(type_0 == DMT_ELF || type_0 == DMT_PE || type_0 == DMT_MACHO);
    module = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        core::mem::size_of::<module>() as SIZE_T,
    ) as *mut module;
    if module.is_null() {
        return core::ptr::null_mut::<module>();
    }

    (*module).next = (*pcs).lmodules;
    (*pcs).lmodules = module;

    WINE_TRACE!("=> %s %s-%s %s\n", get_module_type(type_0, virtual_0), wine_dbgstr_longlong(mod_addr as ULONGLONG), wine_dbgstr_longlong((mod_addr as ULONGLONG).wrapping_add(size as ULONGLONG)), debugstr_w(name));

    pool_init(core::ptr::addr_of_mut!((*module).pool), 65536);

    (*module).process = pcs;
    (*module).module.SizeOfStruct = core::mem::size_of::<IMAGEHLP_MODULEW64>() as DWORD;
    (*module).module.BaseOfImage = mod_addr;
    (*module).module.ImageSize = size as DWORD;
    module_set_module(module, name);
    (*module).module.ImageName[0 as usize] = '\0' as i32 as WCHAR;
    lstrcpynW(
        core::ptr::addr_of_mut!((*module).module.LoadedImageName) as LPWSTR,
        name as LPCWSTR,
        (core::mem::size_of::<[WCHAR; 256]>() as usize)
            .wrapping_div(core::mem::size_of::<WCHAR>() as usize) as core::ffi::c_int,
    );
    (*module).module.SymType = SymNone;
    (*module).module.NumSyms = 0 as DWORD;
    (*module).module.TimeDateStamp = stamp as DWORD;
    (*module).module.CheckSum = checksum as DWORD;

    memset(
        core::ptr::addr_of_mut!((*module).module.LoadedPdbName) as *mut WCHAR as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<[WCHAR; 256]>() as size_t,
    );
    (*module).module.CVSig = 0 as DWORD;
    memset(
        core::ptr::addr_of_mut!((*module).module.CVData) as *mut WCHAR as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<[WCHAR; 780]>() as size_t,
    );
    (*module).module.PdbSig = 0 as DWORD;
    memset(
        core::ptr::addr_of_mut!((*module).module.PdbSig70) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<GUID>() as size_t,
    );
    (*module).module.PdbAge = 0 as DWORD;
    (*module).module.PdbUnmatched = FALSE as BOOL;
    (*module).module.DbgUnmatched = FALSE as BOOL;
    (*module).module.LineNumbers = FALSE as BOOL;
    (*module).module.GlobalSymbols = FALSE as BOOL;
    (*module).module.TypeInfo = FALSE as BOOL;
    (*module).module.SourceIndexed = FALSE as BOOL;
    (*module).module.Publics = FALSE as BOOL;

    (*module).reloc_delta = 0 as DWORD64;
    (*module).set_type(type_0 as module_type);
    (*module).set_is_virtual(virtual_0 as core::ffi::c_ushort as core::ffi::c_ushort);
    i = 0 as core::ffi::c_uint;
    while i < DFI_LAST as core::ffi::c_uint {
        (*module).format_info[i as usize] = core::ptr::null_mut::<module_format>();
        i = i.wrapping_add(1);
    }
    (*module).sortlist_valid = FALSE as _;
    (*module).sorttab_size = 0 as core::ffi::c_uint;
    (*module).addr_sorttab = core::ptr::null_mut::<*mut symt_ht>();
    (*module).num_sorttab = 0 as core::ffi::c_uint;
    (*module).num_symbols = 0 as core::ffi::c_uint;

    vector_init(
        core::ptr::addr_of_mut!((*module).vsymt),
        core::mem::size_of::<*mut symt>() as core::ffi::c_uint,
        128 as core::ffi::c_uint,
    );
    hash_table_init(
        core::ptr::addr_of_mut!((*module).pool),
        core::ptr::addr_of_mut!((*module).ht_symbols),
        4096 as core::ffi::c_uint,
    );
    hash_table_init(
        core::ptr::addr_of_mut!((*module).pool),
        core::ptr::addr_of_mut!((*module).ht_types),
        4096 as core::ffi::c_uint,
    );
    #[cfg(target_pointer_width = "64")] // module.c:262 `#ifdef _WIN64`
    hash_table_init(
        core::ptr::addr_of_mut!((*module).pool),
        core::ptr::addr_of_mut!((*module).ht_symaddr),
        4096 as core::ffi::c_uint,
    );
    vector_init(
        core::ptr::addr_of_mut!((*module).vtypes),
        core::mem::size_of::<*mut symt>() as core::ffi::c_uint,
        32 as core::ffi::c_uint,
    );

    (*module).sources_used = 0 as core::ffi::c_uint;
    (*module).sources_alloc = 0 as core::ffi::c_uint;
    (*module).sources = core::ptr::null_mut();
    wine_rb_init(
        core::ptr::addr_of_mut!((*module).sources_offsets_tree),
        Some(source_rb_compare),
    );

    return module;
}
#[no_mangle]
pub unsafe extern "C" fn module_find_by_nameW(pcs: *const process, name: *const WCHAR) -> *mut module {
    let mut module: *mut module = core::ptr::null_mut::<module>();
    module = (*pcs).lmodules;
    while !module.is_null() {
        if wcsicmp(name as *const wchar_t, core::ptr::addr_of_mut!((*module).module.ModuleName) as *mut WCHAR) == 0 {
            return module;
        }
        module = (*module).next;
    }
    SetLastError(ERROR_INVALID_NAME);
    return core::ptr::null_mut::<module>();
}
#[no_mangle]
pub unsafe extern "C" fn module_find_by_nameA(pcs: *const process, name: *const ::core::ffi::c_char) -> *mut module {
    let mut wname: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];

    MultiByteToWideChar(
        CP_ACP as u32,
        0 as u32,
        name as PCSTR,
        -(1 as i32),
        core::ptr::addr_of_mut!(wname) as PWSTR,
        ARRAY_SIZE!(wname) as i32,
    );
    return module_find_by_nameW(pcs, core::ptr::addr_of_mut!(wname) as *mut WCHAR);
}
#[no_mangle]
pub unsafe extern "C" fn module_is_already_loaded(pcs: *const process, name: *const WCHAR) -> *mut module {
    let mut module: *mut module = core::ptr::null_mut::<module>();
    let mut filename: *const WCHAR = core::ptr::null::<WCHAR>();
    module = (*pcs).lmodules;
    while !module.is_null() {
        if wcsicmp(name as *const wchar_t, &raw mut (*module).module.LoadedImageName as *mut WCHAR as *const wchar_t) == 0 {
            return module;
        }
        module = (*module).next;
    }
    filename = get_filename(name, core::ptr::null::<WCHAR>());
    module = (*pcs).lmodules;
    while !module.is_null() {
        if wcsicmp(
            filename as *const wchar_t,
            get_filename(&raw mut (*module).module.LoadedImageName as *mut WCHAR, core::ptr::null::<WCHAR>()) as *const wchar_t,
        ) == 0
        {
            return module;
        }
        module = (*module).next;
    }
    SetLastError(ERROR_INVALID_NAME as DWORD);
    return core::ptr::null_mut::<module>();
}

unsafe extern "C" fn module_get_container(
    pcs: *const process,
    inner: *const module,
) -> *mut module {
    let mut module: *mut module = core::ptr::null_mut();
    module = (*pcs).lmodules;
    while !module.is_null() {
        if module != inner as *mut module
            && (*module).module.BaseOfImage <= (*inner).module.BaseOfImage
            && (*module).module.BaseOfImage.wrapping_add((*module).module.ImageSize as DWORD64)
                >= (*inner).module.BaseOfImage.wrapping_add((*inner).module.ImageSize as DWORD64)
        {
            return module;
        }
        module = (*module).next;
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn module_get_containee(pcs: *const process, outer: *const module) -> *mut module {
    let mut module: *mut module = core::ptr::null_mut::<module>();
    module = (*pcs).lmodules;
    while !module.is_null() {
        if module != outer as *mut module
            && (*outer).module.BaseOfImage <= (*module).module.BaseOfImage
            && (*outer)
                .module
                .BaseOfImage
                .wrapping_add((*outer).module.ImageSize as DWORD64)
                >= (*module)
                    .module
                    .BaseOfImage
                    .wrapping_add((*module).module.ImageSize as DWORD64)
        {
            return module;
        }
        module = (*module).next;
    }
    return core::ptr::null_mut::<module>();
}
#[no_mangle]
pub unsafe extern "C" fn module_get_debug(mut pair: *mut module_pair) -> BOOL {
    let mut idslW64: IMAGEHLP_DEFERRED_SYMBOL_LOADW64 = _IMAGEHLP_DEFERRED_SYMBOL_LOADW64 {
        SizeOfStruct: 0,
        BaseOfImage: 0,
        CheckSum: 0,
        TimeDateStamp: 0,
        FileName: [0; 261],
        Reparse: 0,
        hFile: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        Flags: 0,
    };
    if (*pair).requested.is_null() {
        return FALSE;
    }
    (*pair).effective = module_get_container((*pair).pcs, (*pair).requested);
    if (*pair).effective.is_null() {
        (*pair).effective = (*pair).requested;
    }
    if (*(*pair).effective).module.SymType as ::core::ffi::c_uint
        == SymDeferred as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut ret: BOOL = 0;
        if (*(*pair).effective).is_virtual() != 0 {
            ret = FALSE as BOOL;
        } else if (*(*pair).effective).type_() as ::core::ffi::c_int
            == DMT_PE as ::core::ffi::c_int
        {
            idslW64.SizeOfStruct =
                ::core::mem::size_of::<IMAGEHLP_DEFERRED_SYMBOL_LOADW64>() as DWORD;
            idslW64.BaseOfImage = (*(*pair).effective).module.BaseOfImage;
            idslW64.CheckSum = (*(*pair).effective).module.CheckSum;
            idslW64.TimeDateStamp = (*(*pair).effective).module.TimeDateStamp;
            memcpy(
                &raw mut idslW64.FileName as *mut WCHAR as *mut ::core::ffi::c_void,
                &raw mut (*(*pair).effective).module.ImageName as *mut WCHAR
                    as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[WCHAR; 256]>() as size_t,
            );
            idslW64.Reparse = FALSE as BOOLEAN;
            idslW64.hFile = INVALID_HANDLE_VALUE;
            pcs_callback(
                (*pair).pcs,
                CBA_DEFERRED_SYMBOL_LOAD_START as ULONG,
                &raw mut idslW64 as *mut ::core::ffi::c_void,
            );
            ret = pe_load_debug_info((*pair).pcs, (*pair).effective);
            pcs_callback(
                (*pair).pcs,
                (if ret != 0 {
                    CBA_DEFERRED_SYMBOL_LOAD_COMPLETE
                } else {
                    CBA_DEFERRED_SYMBOL_LOAD_FAILURE
                }) as ULONG,
                &raw mut idslW64 as *mut ::core::ffi::c_void,
            );
        } else {
            ret = (*(*(*pair).pcs).loader)
                .load_debug_info
                .unwrap_unchecked()(
                (*pair).pcs, (*pair).effective
            );
        }
        if ret == 0 {
            (*(*pair).effective).module.SymType = SymNone;
        }
        if (*(*pair).effective).module.SymType as ::core::ffi::c_uint
            == SymDeferred as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            _assert(
                b"pair->effective->module.SymType != SymDeferred\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"dll/win32/dbghelp/module.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                408 as ::core::ffi::c_uint,
            );
        }
        (*(*pair).effective).module.NumSyms = (*(*pair).effective).ht_symbols.num_elts as DWORD;
    }
    return ((*(*pair).effective).module.SymType as ::core::ffi::c_uint
        != SymNone as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn module_find_by_addr(mut pcs: *const process, mut addr: DWORD64, mut type_0: module_type) -> *mut module {
    let mut module: *mut module = ::core::ptr::null_mut::<module>();
    if type_0 as ::core::ffi::c_uint == DMT_UNKNOWN as ::core::ffi::c_int as ::core::ffi::c_uint {
        module = module_find_by_addr(pcs, addr, DMT_PE as module_type);
        if !module.is_null()
            || {
                module = module_find_by_addr(pcs, addr, DMT_ELF as module_type);
                !module.is_null()
            }
            || {
                module = module_find_by_addr(pcs, addr, DMT_MACHO as module_type);
                !module.is_null()
            }
        {
            return module;
        }
    } else {
        module = (*pcs).lmodules;
        while !module.is_null() {
            if type_0 as ::core::ffi::c_uint == (*module).type_() as ::core::ffi::c_uint
                && addr >= (*module).module.BaseOfImage
                && addr
                    < (*module)
                        .module
                        .BaseOfImage
                        .wrapping_add((*module).module.ImageSize as DWORD64)
            {
                return module;
            }
            module = (*module).next;
        }
    }
    SetLastError(ERROR_MOD_NOT_FOUND as DWORD);
    return module;
}

unsafe extern "C" fn module_is_container_loaded(
    mut pcs: *const process,
    mut ImageName: *const WCHAR,
    mut base: DWORD64,
) -> BOOL {
    let mut len: size_t = 0;
    let mut module: *mut module = ::core::ptr::null_mut::<module>();
    let mut filename: PCWSTR = ::core::ptr::null::<WCHAR>();
    let mut modname: PCWSTR = ::core::ptr::null::<WCHAR>();
    if base == 0 {
        return FALSE;
    }
    filename = get_filename(ImageName, ::core::ptr::null::<WCHAR>()) as PCWSTR;
    len = lstrlenW(filename as LPCWSTR) as size_t;
    module = (*pcs).lmodules;
    while !module.is_null() {
        if ((*module).type_() as ::core::ffi::c_int == DMT_ELF as ::core::ffi::c_int
            || (*module).type_() as ::core::ffi::c_int == DMT_MACHO as ::core::ffi::c_int)
            && base >= (*module).module.BaseOfImage
            && base
                < (*module)
                    .module
                    .BaseOfImage
                    .wrapping_add((*module).module.ImageSize as DWORD64)
        {
            modname = get_filename(
                &raw mut (*module).module.LoadedImageName as *mut WCHAR,
                ::core::ptr::null::<WCHAR>(),
            ) as PCWSTR;
            if wcsnicmp(modname as *const wchar_t, filename as *const wchar_t, len) == 0
                && memcmp(
                    modname.offset(len as isize) as *const ::core::ffi::c_void,
                    &raw const S_DotSoW as *const WCHAR as *const ::core::ffi::c_void,
                    (3 as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                ) == 0
            {
                return TRUE;
            }
        }
        module = (*module).next;
    }
    /* likely a native PE module */
    WARN!("Couldn't find container for %s\n", debugstr_w(ImageName));
    return FALSE;
}

unsafe extern "C" fn image_check_debug_link(file: *const WCHAR, fmap: *mut image_file_map, link_crc: DWORD) -> BOOL {
    let mut read_bytes: DWORD = 0;
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut magic: WORD = 0;
    let mut ret: BOOL = 0;

    path = get_dos_file_name(file);
    handle = CreateFileW(
        path as PCWSTR,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        0,
        core::ptr::null_mut(),
    );
    heap_free(path as *mut core::ffi::c_void);

    if handle == INVALID_HANDLE_VALUE {
        return FALSE;
    }

    if link_crc != 0 {
        let mut crc: DWORD = calc_crc32(handle);
        if crc != link_crc {
            WARN!(
                "Bad CRC for file %s (got %08x while expecting %08x)\n",
                debugstr_w(file),
                crc,
                link_crc
            );
            CloseHandle(handle);
            return FALSE;
        }
    }

    SetFilePointer(
        handle,
        0,
        core::ptr::null_mut(),
        FILE_BEGIN,
    );
    if ReadFile(
        handle,
        core::ptr::addr_of_mut!(magic) as PVOID,
        core::mem::size_of::<WORD>() as DWORD,
        core::ptr::addr_of_mut!(read_bytes),
        core::ptr::null_mut(),
    ) != 0
        && magic == IMAGE_DOS_SIGNATURE as u16
    {
        ret = pe_map_file(handle, fmap, DMT_PE);
    } else {
        #[cfg(any())] // module.c:515 `#ifndef __REACTOS__`: dead in this build (__REACTOS__ is defined); elf_map_handle is not compiled
        {
            ret = elf_map_handle(handle, fmap);
        }
        #[cfg(all())] // module.c:517 `#else`: the live arm
        {
            ret = FALSE;
        }
    }
    CloseHandle(handle);
    return ret;
}

unsafe extern "C" fn image_locate_debug_link(
    module: *const module,
    fmap: *mut image_file_map,
    filename: *const ::core::ffi::c_char,
    crc: DWORD,
) -> BOOL {
    static globalDebugDirW: [u16; 15] = [
    0x002Fu16, 0x0075, 0x0073, 0x0072, 0x002F, 0x006C, 0x0069, 0x0062, 0x002F, 0x0064,
    0x0065, 0x0062, 0x0075, 0x0067, 0x002F,
];
    static dotDebugW: [u16; 7] = [0x002Eu16, 0x0064, 0x0065, 0x0062, 0x0075, 0x0067, 0x002F];
    let globalDebugDirLen: size_t = ARRAY_SIZE!(globalDebugDirW) as usize;
    let mut filename_len: size_t = 0;
    let mut path_len: size_t = 0;
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut slash: *mut WCHAR = core::ptr::null_mut();
    let mut slash2: *mut WCHAR = core::ptr::null_mut();
    let mut fmap_link: *mut image_file_map = core::ptr::null_mut();

    fmap_link = HeapAlloc(
        GetProcessHeap(),
        0,
        core::mem::size_of::<image_file_map>() as SIZE_T,
    ) as *mut image_file_map;
    if fmap_link.is_null() {
        return FALSE;
    }

    filename_len = MultiByteToWideChar(
        CP_UNIXCP,
        0,
        filename as LPCSTR,
        -1,
        core::ptr::null_mut(),
        0,
    ) as size_t;
    path_len = lstrlenW(
        core::ptr::addr_of!((*module).module.LoadedImageName) as LPCWSTR,
    ) as size_t;
    if !(*module).real_path.is_null() {
        path_len = max!(
            path_len,
            lstrlenW((*module).real_path as LPCWSTR) as size_t,
        );
    }
    p = HeapAlloc(
        GetProcessHeap(),
        0,
        ((globalDebugDirLen
            + path_len
            + 6
            + 1
            + filename_len
            + 1)
            * core::mem::size_of::<WCHAR>() as size_t) as SIZE_T,
    ) as *mut WCHAR;

    'found: {
        if p.is_null() {
            break 'found;
        }

        /* we prebuild the string with "execdir" */
        lstrcpyW(
            p,
            core::ptr::addr_of!((*module).module.LoadedImageName) as LPCWSTR,
        );
        slash = p;
        slash2 = wcsrchr(slash, '/' as WCHAR) as *mut WCHAR;
        if !slash2.is_null() {
            slash = slash2.offset(1 as isize);
        }
        slash2 = wcsrchr(slash, '\\' as WCHAR) as *mut WCHAR;
        if !slash2.is_null() {
            slash = slash2.offset(1 as isize);
        }

        /* testing execdir/filename */
        MultiByteToWideChar(
            CP_UNIXCP,
            0,
            filename as LPCSTR,
            -1,
            slash as LPWSTR,
            filename_len as core::ffi::c_int,
        );
        if image_check_debug_link(p, fmap_link, crc) != 0 {
            break 'found;
        }

        /* testing execdir/.debug/filename */
        memcpy(
            slash as *mut core::ffi::c_void,
            core::ptr::addr_of!(dotDebugW) as *const core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 7]>() as size_t,
        );
        MultiByteToWideChar(
            CP_UNIXCP,
            0,
            filename as LPCSTR,
            -1,
            slash.offset(ARRAY_SIZE!(dotDebugW) as isize) as LPWSTR,
            filename_len as core::ffi::c_int,
        );
        if image_check_debug_link(p, fmap_link, crc) != 0 {
            break 'found;
        }

        if !(*module).real_path.is_null() {
            lstrcpyW(p, (*module).real_path as LPCWSTR);
            slash = p;
            slash2 = wcsrchr(slash, '/' as WCHAR) as *mut WCHAR;
            if !slash2.is_null() {
                slash = slash2.offset(1 as isize);
            }
            slash2 = wcsrchr(slash, '\\' as WCHAR) as *mut WCHAR;
            if !slash2.is_null() {
                slash = slash2.offset(1 as isize);
            }
            MultiByteToWideChar(
                CP_UNIXCP,
                0,
                filename as LPCSTR,
                -1,
                slash as LPWSTR,
                filename_len as core::ffi::c_int,
            );
            if image_check_debug_link(p, fmap_link, crc) != 0 {
                break 'found;
            }
        }

        /* testing globaldebugdir/execdir/filename */
        memmove(
            p.offset(globalDebugDirLen as isize) as *mut core::ffi::c_void,
            p as *const core::ffi::c_void,
            (slash.offset_from(p) as size_t) * core::mem::size_of::<WCHAR>() as size_t,
        );
        memcpy(
            p as *mut core::ffi::c_void,
            core::ptr::addr_of!(globalDebugDirW) as *const core::ffi::c_void,
            globalDebugDirLen * core::mem::size_of::<WCHAR>() as size_t,
        );
        slash = slash.offset(globalDebugDirLen as isize);
        MultiByteToWideChar(
            CP_UNIXCP,
            0,
            filename as LPCSTR,
            -1,
            slash as LPWSTR,
            filename_len as core::ffi::c_int,
        );
        if image_check_debug_link(p, fmap_link, crc) != 0 {
            break 'found;
        }

        /* finally testing filename */
        if image_check_debug_link(slash, fmap_link, crc) != 0 {
            break 'found;
        }

        WARN!("Couldn't locate or map %s\n", filename);
        HeapFree(GetProcessHeap(), 0, p as PVOID);
        HeapFree(GetProcessHeap(), 0, fmap_link as PVOID);
        return FALSE;
    }

    TRACE!(
        "Located debug information file %s at %s\n",
        filename,
        debugstr_w(p)
    );
    HeapFree(GetProcessHeap(), 0, p as PVOID);
    (*fmap).alternate = fmap_link;
    return TRUE;
}

unsafe extern "C" fn image_locate_build_id_target(mut fmap: *mut image_file_map, mut id: *const BYTE, mut idlen: u32) -> BOOL {
    static globalDebugDirW: [u16; 15] = [
    0x002Fu16, 0x0075, 0x0073, 0x0072, 0x002F, 0x006C, 0x0069, 0x0062, 0x002F, 0x0064,
    0x0065, 0x0062, 0x0075, 0x0067, 0x002F,
];
    static buildidW: [u16; 10] = [0x002Eu16, 0x0062, 0x0075, 0x0069, 0x006C, 0x0064, 0x002D, 0x0069, 0x0064, 0x002F];
    static dotDebug0W: [u16; 7] = [0x002Eu16, 0x0064, 0x0065, 0x0062, 0x0075, 0x0067, 0x0000];
    let mut fmap_link: *mut image_file_map = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut z: *mut WCHAR = core::ptr::null_mut();
    let mut idend: *const BYTE = id.offset(idlen as isize);

    fmap_link = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<image_file_map>() as SIZE_T) as *mut image_file_map;
    if fmap_link.is_null() {
        return FALSE;
    }

    p = HeapAlloc(GetProcessHeap(), 0,
        (core::mem::size_of::<[u16; 15]>() as SIZE_T)
            .wrapping_add(core::mem::size_of::<[u16; 10]>() as SIZE_T)
            .wrapping_add(
                ((idlen * 2 + 1) as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            )
            .wrapping_add(core::mem::size_of::<[u16; 7]>() as SIZE_T),
    ) as *mut WCHAR;
    z = p;
    memcpy(z as *mut core::ffi::c_void, core::ptr::addr_of!(globalDebugDirW) as *const core::ffi::c_void, core::mem::size_of::<[u16; 15]>() as usize);
    z = z.add(ARRAY_SIZE!(globalDebugDirW) as usize);
    memcpy(z as *mut core::ffi::c_void, core::ptr::addr_of!(buildidW) as *const core::ffi::c_void, core::mem::size_of::<[u16; 10]>() as usize);
    z = z.add(ARRAY_SIZE!(buildidW) as usize);

    if id < idend {
        *z = b"0123456789abcdef"[(*id >> 4) as usize] as WCHAR;
        z = z.add(1);
        *z = b"0123456789abcdef"[(*id & 0x0F) as usize] as WCHAR;
        z = z.add(1);
        id = id.offset(1);
    }
    if id < idend {
        *z = '/' as u16;
        z = z.add(1);
    }
    while id < idend {
        *z = b"0123456789abcdef"[(*id >> 4) as usize] as WCHAR;
        z = z.add(1);
        *z = b"0123456789abcdef"[(*id & 0x0F) as usize] as WCHAR;
        z = z.add(1);
        id = id.offset(1);
    }
    memcpy(z as *mut core::ffi::c_void, core::ptr::addr_of!(dotDebug0W) as *const core::ffi::c_void, core::mem::size_of::<[u16; 7]>() as usize);

    if image_check_debug_link(p, fmap_link, 0) != 0 {
        let mut buildid_sect: image_section_map = core::mem::zeroed();
        if image_find_section(fmap_link, b".note.gnu.build-id\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(buildid_sect)) != 0 {
            let mut note: *const UINT32 = core::ptr::null();

            note = image_map_section(core::ptr::addr_of_mut!(buildid_sect)) as *const UINT32;
            if note != IMAGE_NO_MAP as *const UINT32 {
                /* the usual ELF note structure: name-size desc-size type <name> <desc> */
                if *note.offset(2 as isize) == NOTE_GNU_BUILD_ID as ::core::ffi::c_uint {
                    if *note.offset(1 as isize) == idlen
                        && memcmp(
                            note.offset(3 as isize).offset(
                                ((*note.offset(0 as isize)).wrapping_add(3) >> 2) as isize,
                            ) as *const core::ffi::c_void,
                            idend.offset(-(idlen as isize)) as *const core::ffi::c_void,
                            idlen as usize,
                        ) == 0
                    {
                        HeapFree(GetProcessHeap(), 0, p as PVOID);
                        (*fmap).alternate = fmap_link;
                        return TRUE;
                    }
                    WARN!("mismatch in buildid information for %s\n", wine_dbgstr_w(p));
                }
            }
            image_unmap_section(core::ptr::addr_of_mut!(buildid_sect));
        }
        image_unmap_file(fmap_link);
    }

    HeapFree(GetProcessHeap(), 0, p as PVOID);
    HeapFree(GetProcessHeap(), 0, fmap_link as PVOID);
    return FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn image_check_alternate(fmap: *mut image_file_map, module: *const module) -> BOOL {
    let mut ret: BOOL = FALSE;
    let mut found: BOOL = FALSE;
    let mut buildid_sect: image_section_map = core::mem::zeroed();
    let mut debuglink_sect: image_section_map = core::mem::zeroed();

    /* if present, add the .gnu_debuglink file as an alternate to current one */
    if image_find_section(fmap, b".note.gnu.build-id\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(buildid_sect)) != 0 {
        let mut note: *const UINT32 = core::ptr::null();

        found = TRUE;
        note = image_map_section(core::ptr::addr_of_mut!(buildid_sect)) as *const UINT32;
        if note != IMAGE_NO_MAP as *const u32 {
            /* the usual ELF note structure: name-size desc-size type <name> <desc> */
            if *note.add(2 as usize) == NOTE_GNU_BUILD_ID as ::core::ffi::c_uint {
                ret = image_locate_build_id_target(
                    fmap,
                    note.add(3 as usize)
                        .add(((*note.add(0 as usize)).wrapping_add(3) >> 2) as usize)
                        as *const BYTE,
                    *note.add(1 as usize),
                );
            }
        }
        image_unmap_section(core::ptr::addr_of_mut!(buildid_sect));
    }
    /* if present, add the .gnu_debuglink file as an alternate to current one */
    if ret == 0 && image_find_section(fmap, b".gnu_debuglink\0".as_ptr() as *const i8, core::ptr::addr_of_mut!(debuglink_sect)) != 0 {
        let mut dbg_link: *const i8 = core::ptr::null();

        found = TRUE;
        dbg_link = image_map_section(core::ptr::addr_of_mut!(debuglink_sect)) as *const i8;
        if dbg_link != IMAGE_NO_MAP as *const i8 {
            /* The content of a debug link section is:
             * 1/ a NULL terminated string, containing the file name for the
             *    debug info
             * 2/ padding on 4 byte boundary
             * 3/ CRC of the linked file
             */
            let crc: DWORD = *(dbg_link.offset(
                (((strlen(dbg_link) as DWORD_PTR) + (4 as DWORD_PTR))
                    & !(3 as DWORD_PTR)) as isize,
            ) as *const DWORD);
            ret = image_locate_debug_link(module, fmap, dbg_link, crc);
            if ret == 0 {
                WARN!("Couldn't load linked debug file for %s\n",
                    debugstr_w(core::ptr::addr_of!((*module).module.ModuleName) as *const WCHAR));
            }
        }
        image_unmap_section(core::ptr::addr_of_mut!(debuglink_sect));
    }
    if found != 0 { ret } else { TRUE }
}

#[no_mangle]
pub unsafe extern "system" fn SymLoadModule(
    hProcess: HANDLE,
    hFile: HANDLE,
    ImageName: PCSTR,
    ModuleName: PCSTR,
    BaseOfDll: DWORD,
    SizeOfDll: DWORD,
) -> DWORD {
    return SymLoadModuleEx(
        hProcess,
        hFile,
        ImageName,
        ModuleName,
        BaseOfDll as DWORD64,
        SizeOfDll,
        core::ptr::null_mut(),
        0 as DWORD,
    ) as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn SymLoadModuleEx(
    hProcess: HANDLE,
    hFile: HANDLE,
    ImageName: PCSTR,
    ModuleName: PCSTR,
    BaseOfDll: DWORD64,
    DllSize: DWORD,
    Data: PMODLOAD_DATA,
    Flags: DWORD,
) -> DWORD64 {
    let mut wImageName: PWSTR;
    let mut wModuleName: PWSTR;
    let mut len: u32 = 0;
    let mut ret: DWORD64;

    if !ImageName.is_null() {
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            ImageName as LPCSTR,
            -(1 as i32),
            core::ptr::null_mut(),
            0 as i32,
        ) as u32;
        wImageName = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as PWSTR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            ImageName as LPCSTR,
            -(1 as i32),
            wImageName as LPWSTR,
            len as i32,
        );
    } else {
        wImageName = core::ptr::null_mut();
    }

    if !ModuleName.is_null() {
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            ModuleName as LPCSTR,
            -(1 as i32),
            core::ptr::null_mut(),
            0 as i32,
        ) as u32;
        wModuleName = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as PWSTR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            ModuleName as LPCSTR,
            -(1 as i32),
            wModuleName as LPWSTR,
            len as i32,
        );
    } else {
        wModuleName = core::ptr::null_mut();
    }

    ret = SymLoadModuleExW(
        hProcess,
        hFile,
        wImageName as PCWSTR,
        wModuleName as PCWSTR,
        BaseOfDll,
        DllSize,
        Data,
        Flags,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        wImageName as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        wModuleName as PVOID,
    );
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SymLoadModuleExW(
    hProcess: HANDLE,
    hFile: HANDLE,
    wImageName: PCWSTR,
    wModuleName: PCWSTR,
    BaseOfDll: DWORD64,
    SizeOfDll: DWORD,
    Data: PMODLOAD_DATA,
    Flags: DWORD,
) -> DWORD64 {
    let mut pcs: *mut process = core::ptr::null_mut();
    let mut module: *mut module = core::ptr::null_mut();

    if !Data.is_null() {
        FIXME!("Unsupported load data parameter %p for %s\n",
              Data, debugstr_w(wImageName));
    }
    if validate_addr64(BaseOfDll) == 0 {
        return 0; // C: return FALSE (0)
    }

    pcs = process_find_by_handle(hProcess);
    if pcs.is_null() {
        return 0; // C: return FALSE (0)
    }

    if (Flags & SLMFLAG_VIRTUAL) != 0 {
        if wImageName.is_null() {
            return 0; // C: return FALSE (0)
        }
        module = module_new(pcs, wImageName, DMT_PE, TRUE, BaseOfDll, SizeOfDll as DWORD64, 0, 0);
        if module.is_null() {
            return 0; // C: return FALSE (0)
        }
        if !wModuleName.is_null() {
            module_set_module(module, wModuleName);
        }
        (*module).module.SymType = SymVirtual;

        return TRUE as DWORD64; // C: return TRUE (1)
    }
    if (Flags & !(SLMFLAG_VIRTUAL)) != 0 {
        FIXME!("Unsupported Flags %08x for %s\n", Flags, debugstr_w(wImageName));
    }

    (*(*pcs).loader)
        .synchronize_module_list
        .unwrap_unchecked()(pcs);

    /* this is a Wine extension to the API just to redo the synchronisation */
    if wImageName.is_null() && hFile.is_null() {
        return 0;
    }

    /* check if the module is already loaded, or if it's a builtin PE module with
     * an containing ELF module
     */
    if !wImageName.is_null() {
        module = module_is_already_loaded(pcs, wImageName);
        if module.is_null() && module_is_container_loaded(pcs, wImageName, BaseOfDll) != 0 {
            /* force the loading of DLL as builtin */
            module = pe_load_builtin_module(pcs, wImageName, BaseOfDll, SizeOfDll as DWORD64);
        }
    }
    if module.is_null() {
        /* otherwise, try a regular PE module */
        module = pe_load_native_module(pcs, wImageName, hFile, BaseOfDll, SizeOfDll);
        if module.is_null() && !wImageName.is_null() {
            /* and finally an ELF or Mach-O module */
            module = (*(*pcs).loader)
                .load_module
                .unwrap_unchecked()(pcs, wImageName, BaseOfDll as ULONG_PTR);
        }
    }
    if module.is_null() {
        WARN!("Couldn't locate %s\n", debugstr_w(wImageName));
        return 0;
    }
    (*module).module.NumSyms = (*module).ht_symbols.num_elts as DWORD;
    /* by default module_new fills module.ModuleName from a derivation
     * of LoadedImageName. Overwrite it, if we have better information
     */
    if !wModuleName.is_null() {
        module_set_module(module, wModuleName);
    }
    if !wImageName.is_null() {
        lstrcpynW(
            core::ptr::addr_of_mut!((*module).module.ImageName) as LPWSTR,
            wImageName,
            ARRAY_SIZE!((*module).module.ImageName) as core::ffi::c_int,
        );
    }

    return (*module).module.BaseOfImage;
}

#[no_mangle]
pub unsafe extern "system" fn SymLoadModule64(
    hProcess: HANDLE,
    hFile: HANDLE,
    ImageName: PCSTR,
    ModuleName: PCSTR,
    BaseOfDll: DWORD64,
    SizeOfDll: DWORD,
) -> DWORD64 {
    return SymLoadModuleEx(
        hProcess,
        hFile,
        ImageName,
        ModuleName,
        BaseOfDll,
        SizeOfDll,
        core::ptr::null_mut(),
        0 as DWORD,
    );
}
#[no_mangle]
pub unsafe extern "C" fn module_remove(mut pcs: *mut process, mut module: *mut module) -> BOOL {
    let mut modfmt: *mut module_format = core::ptr::null_mut::<module_format>();
    let mut p: *mut *mut module = core::ptr::null_mut::<*mut module>();
    let mut i: u32 = 0;
    WINE_TRACE!("%s (%p)\n", debugstr_w(core::ptr::addr_of_mut!((*module).module.ModuleName) as *mut WCHAR), module);
    i = 0;
    while i < DFI_LAST {
        modfmt = (*module).format_info[i as usize];
        if !modfmt.is_null() && (*modfmt).remove.is_some() {
            (*modfmt).remove.unwrap_unchecked()(
                pcs,
                (*module).format_info[i as usize],
            );
        }
        i = i.wrapping_add(1);
    }
    hash_table_destroy(core::ptr::addr_of_mut!((*module).ht_symbols));
    hash_table_destroy(core::ptr::addr_of_mut!((*module).ht_types));
    HeapFree(
        GetProcessHeap(),
        0,
        (*module).sources as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0,
        (*module).addr_sorttab as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0,
        (*module).real_path as PVOID,
    );
    pool_destroy(core::ptr::addr_of_mut!((*module).pool));
    /* native dbghelp doesn't invoke registered callback(,CBA_SYMBOLS_UNLOADED,) here
     * so do we
     */
    p = core::ptr::addr_of_mut!((*pcs).lmodules);
    while !(*p).is_null() {
        if *p == module {
            *p = (*module).next;
            HeapFree(
                GetProcessHeap(),
                0,
                module as PVOID,
            );
            return TRUE;
        }
        p = core::ptr::addr_of_mut!((**p).next);
    }
    WINE_FIXME!("This shouldn't happen\n");
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymUnloadModule(hProcess: HANDLE, BaseOfDll: DWORD) -> BOOL {
    let mut pcs: *mut process;
    let mut module: *mut module;
    pcs = process_find_by_handle(hProcess);
    if pcs.is_null() {
        return FALSE;
    }
    module = module_find_by_addr(pcs, BaseOfDll as DWORD64, DMT_UNKNOWN);
    if module.is_null() {
        return FALSE;
    }
    return module_remove(pcs, module);
}

#[no_mangle]
pub unsafe extern "system" fn SymUnloadModule64(hProcess: HANDLE, BaseOfDll: DWORD64) -> BOOL {
    let mut pcs: *mut process;
    let mut module: *mut module;

    pcs = process_find_by_handle(hProcess);
    if pcs.is_null() { return FALSE; }
    if validate_addr64(BaseOfDll) == 0 { return FALSE; }
    module = module_find_by_addr(pcs, BaseOfDll, DMT_UNKNOWN);
    if module.is_null() { return FALSE; }
    return module_remove(pcs, module);
}

unsafe extern "system" fn enum_modW64_32(name: PCWSTR, base: DWORD64, user: PVOID) -> BOOL {
    let x: *mut enum_modW64_32 = user as *mut enum_modW64_32;

    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        name as LPCWSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!((*x).module) as LPSTR,
        core::mem::size_of::<[core::ffi::c_char; 260]>() as core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );
    return (((*x).cb).unwrap_unchecked())(
        core::ptr::addr_of_mut!((*x).module) as *mut core::ffi::c_char as PCSTR,
        base as DWORD,
        (*x).user,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumerateModules(
    hProcess: HANDLE,
    EnumModulesCallback: PSYM_ENUMMODULES_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    let mut x: enum_modW64_32 = core::mem::zeroed();

    x.cb = EnumModulesCallback;
    x.user = UserContext;

    return SymEnumerateModulesW64(hProcess, Some(enum_modW64_32 as unsafe extern "system" fn(PCWSTR, DWORD64, PVOID) -> BOOL), &mut x as *mut enum_modW64_32 as PVOID);
}

unsafe extern "system" fn enum_modW64_64(name: PCWSTR, base: DWORD64, user: PVOID) -> BOOL {
    let x: *mut enum_modW64_64 = user as *mut enum_modW64_64;

    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        name as LPCWSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!((*x).module) as LPSTR,
        core::mem::size_of::<[core::ffi::c_char; MAX_PATH as usize]>() as core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );
    return (*x).cb.unwrap_unchecked()(
        core::ptr::addr_of_mut!((*x).module) as *mut core::ffi::c_char as PCSTR,
        base,
        (*x).user,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumerateModules64(
    hProcess: HANDLE,
    EnumModulesCallback: PSYM_ENUMMODULES_CALLBACK64,
    UserContext: PVOID,
) -> BOOL {
    let mut x: enum_modW64_64 = enum_modW64_64 {
        cb: None,
        user: core::ptr::null_mut(),
        module: [0; 260],
    };

    x.cb = EnumModulesCallback;
    x.user = UserContext;

    return SymEnumerateModulesW64(
        hProcess,
        Some(enum_modW64_64 as unsafe extern "system" fn(PCWSTR, DWORD64, PVOID) -> BOOL),
        core::ptr::addr_of_mut!(x) as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumerateModulesW64(
    hProcess: HANDLE,
    EnumModulesCallback: PSYM_ENUMMODULES_CALLBACKW64,
    UserContext: PVOID,
) -> BOOL {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    let mut module: *mut module = core::ptr::null_mut::<module>();

    if pcs.is_null() {
        return FALSE;
    }

    module = (*pcs).lmodules;
    while !module.is_null() {
        if !(dbghelp_opt_native == 0
            && ((*module).type_() as ::core::ffi::c_int == DMT_ELF as ::core::ffi::c_int
                || (*module).type_() as ::core::ffi::c_int == DMT_MACHO as ::core::ffi::c_int))
        {
            if (EnumModulesCallback.unwrap_unchecked())(
                &raw mut (*module).modulename as *mut WCHAR as PCWSTR,
                (*module).module.BaseOfImage,
                UserContext,
            ) == 0
            {
                break;
            }
        }
        module = (*module).next;
    }
    return TRUE;
}
unsafe extern "system" fn enum_load_modW64_64(
    mut name: PCWSTR,
    mut base: DWORD64,
    mut size: ULONG,
    mut user: PVOID,
) -> BOOL {
    let mut x: *mut enum_load_modW64_64 = user as *mut enum_load_modW64_64;

    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        name as LPCWSTR,
        -1,
        (*x).module.as_mut_ptr() as LPSTR,
        core::mem::size_of::<[i8; 260]>() as i32,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );
    return (*x).cb.unwrap_unchecked()(
        (*x).module.as_mut_ptr() as PCSTR,
        base,
        size,
        (*x).user,
    );
}

#[no_mangle]
pub unsafe extern "system" fn EnumerateLoadedModules64(
    hProcess: HANDLE,
    EnumLoadedModulesCallback: PENUMLOADED_MODULES_CALLBACK64,
    UserContext: PVOID,
) -> BOOL {
    let mut x: enum_load_modW64_64 = core::mem::zeroed();

    x.cb = EnumLoadedModulesCallback;
    x.user = UserContext;

    return EnumerateLoadedModulesW64(
        hProcess,
        Some(enum_load_modW64_64 as unsafe extern "system" fn(PCWSTR, DWORD64, ULONG, PVOID) -> BOOL),
        core::ptr::addr_of_mut!(x) as PVOID,
    );
}
unsafe extern "system" fn enum_load_modW64_32(name: PCWSTR, base: DWORD64, size: ULONG, user: PVOID) -> BOOL {
    let x: *mut enum_load_modW64_32 = user as *mut enum_load_modW64_32;
    WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, name as LPCWSTR, -(1 as core::ffi::c_int), core::ptr::addr_of_mut!((*x).module) as LPSTR, core::mem::size_of::<[core::ffi::c_char; 260]>() as core::ffi::c_int, core::ptr::null::<CHAR>(), core::ptr::null_mut::<BOOL>());
    return (*x).cb.unwrap_unchecked()(core::ptr::addr_of_mut!((*x).module) as *mut core::ffi::c_char as PCSTR, base as ULONG, size, (*x).user);
}

#[no_mangle]
pub unsafe extern "system" fn EnumerateLoadedModules(
    hProcess: HANDLE,
    EnumLoadedModulesCallback: PENUMLOADED_MODULES_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    let mut x: enum_load_modW64_32 = enum_load_modW64_32 {
        cb: None,
        user: core::ptr::null_mut::<core::ffi::c_void>(),
        module: [0; MAX_PATH as usize],
    };
    x.cb = EnumLoadedModulesCallback;
    x.user = UserContext;
    return EnumerateLoadedModulesW64(
        hProcess,
        Some(enum_load_modW64_32 as unsafe extern "system" fn(PCWSTR, DWORD64, ULONG, PVOID) -> BOOL),
        core::ptr::addr_of_mut!(x) as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn EnumerateLoadedModulesW64(
    hProcess: HANDLE,
    EnumLoadedModulesCallback: PENUMLOADED_MODULES_CALLBACKW64,
    UserContext: PVOID,
) -> BOOL {
    let mut hMods: *mut HMODULE = core::ptr::null_mut();
    let mut baseW: [WCHAR; 256] = [0; 256];
    let mut modW: [WCHAR; 256] = [0; 256];
    let mut i: DWORD = 0;
    let mut sz: DWORD = 0;
    let mut mi: MODULEINFO = core::mem::zeroed();

    // Index token 0005 is the element index of hMods[...]; hMods is still null here,
    // so the element size is taken from the type without dereferencing.
    let _elem_index: usize = 0 as usize;
    hMods = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (256 as SIZE_T)
            .wrapping_mul(core::mem::size_of::<HMODULE>() as SIZE_T),
    ) as *mut HMODULE;
    if hMods.is_null() {
        return FALSE as BOOL;
    }

    if EnumProcessModules(
        hProcess,
        hMods,
        (256 as usize)
            .wrapping_mul(core::mem::size_of_val(&*hMods.offset(0 as isize)))
            as DWORD,
        &raw mut sz,
    ) == 0
    {
        /* hProcess should also be a valid process handle !! */

        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            hMods as PVOID,
        );
        return FALSE as BOOL;
    }
    sz /= core::mem::size_of::<HMODULE>() as DWORD;
    i = 0 as DWORD;
    while i < sz {
        'body: {
            if GetModuleInformation(
                hProcess,
                *hMods.offset(i as isize),
                &raw mut mi,
                core::mem::size_of::<MODULEINFO>() as DWORD,
            ) == 0
                || GetModuleBaseNameW(
                    hProcess,
                    *hMods.offset(i as isize),
                    &raw mut baseW as LPWSTR,
                    ARRAY_SIZE!(baseW) as DWORD,
                ) == 0
            {
                break 'body;
            }
            module_fill_module(
                &raw mut baseW as *mut WCHAR,
                &raw mut modW as *mut WCHAR,
                ARRAY_SIZE!(modW) as size_t,
            );
            (EnumLoadedModulesCallback.unwrap_unchecked())(
                &raw mut modW as *mut WCHAR as PCWSTR,
                mi.lpBaseOfDll as DWORD64,
                mi.SizeOfImage as ULONG,
                UserContext,
            );
        }
        i = i.wrapping_add(1);
    }
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        hMods as PVOID,
    );

    return (sz != (0 as DWORD) && i == sz) as BOOL;
}

unsafe extern "C" fn dbghelp_str_WtoA(src: *const WCHAR, dst: *mut c_char, dst_len: c_int) {
    WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, src as LPCWSTR, -(1 as c_int), dst as LPSTR, dst_len - (1 as c_int), core::ptr::null::<CHAR>(), core::ptr::null_mut::<BOOL>());
    *dst.offset((dst_len - (1 as c_int)) as isize) = 0 as c_char;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetModuleInfo(
    hProcess: HANDLE,
    dwAddr: DWORD,
    ModuleInfo: PIMAGEHLP_MODULE,
) -> BOOL {
    let mut mi: IMAGEHLP_MODULE = core::mem::zeroed();
    let mut miw64: IMAGEHLP_MODULEW64 = core::mem::zeroed();

    if core::mem::size_of::<IMAGEHLP_MODULE>() < (*ModuleInfo).SizeOfStruct as usize {
        FIXME!("Wrong size\n");
    }

    miw64.SizeOfStruct = core::mem::size_of::<IMAGEHLP_MODULEW64>() as DWORD;
    if SymGetModuleInfoW64(hProcess, dwAddr as DWORD64, core::ptr::addr_of_mut!(miw64)) == 0 {
        return FALSE;
    }

    mi.SizeOfStruct = (*ModuleInfo).SizeOfStruct;
    mi.BaseOfImage = miw64.BaseOfImage as DWORD;
    mi.ImageSize = miw64.ImageSize;
    mi.TimeDateStamp = miw64.TimeDateStamp;
    mi.CheckSum = miw64.CheckSum;
    mi.NumSyms = miw64.NumSyms;
    mi.SymType = miw64.SymType;
    dbghelp_str_WtoA(
        core::ptr::addr_of_mut!(miw64.ModuleName) as *mut WCHAR,
        core::ptr::addr_of_mut!(mi.ModuleName) as *mut i8,
        core::mem::size_of::<[CHAR; 32]>() as i32,
    );
    dbghelp_str_WtoA(
        core::ptr::addr_of_mut!(miw64.ImageName) as *mut WCHAR,
        core::ptr::addr_of_mut!(mi.ImageName) as *mut i8,
        core::mem::size_of::<[CHAR; 256]>() as i32,
    );
    dbghelp_str_WtoA(
        core::ptr::addr_of_mut!(miw64.LoadedImageName) as *mut WCHAR,
        core::ptr::addr_of_mut!(mi.LoadedImageName) as *mut i8,
        core::mem::size_of::<[CHAR; 256]>() as i32,
    );

    memcpy(
        ModuleInfo as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(mi) as *const core::ffi::c_void,
        (*ModuleInfo).SizeOfStruct as usize,
    );

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetModuleInfoW(
    hProcess: HANDLE,
    dwAddr: DWORD,
    ModuleInfo: PIMAGEHLP_MODULEW,
) -> BOOL {
    let mut miw64: IMAGEHLP_MODULEW64 = core::mem::zeroed();
    let mut miw: IMAGEHLP_MODULEW = core::mem::zeroed();

    if (core::mem::size_of::<IMAGEHLP_MODULEW>() as usize) < (*ModuleInfo).SizeOfStruct as usize {
        FIXME!("Wrong size\n");
    }

    miw64.SizeOfStruct = core::mem::size_of::<IMAGEHLP_MODULEW64>() as DWORD;
    if SymGetModuleInfoW64(hProcess, dwAddr as DWORD64, core::ptr::addr_of_mut!(miw64)) == 0 {
        return FALSE;
    }

    miw.SizeOfStruct = (*ModuleInfo).SizeOfStruct;
    miw.BaseOfImage = miw64.BaseOfImage as DWORD;
    miw.ImageSize = miw64.ImageSize;
    miw.TimeDateStamp = miw64.TimeDateStamp;
    miw.CheckSum = miw64.CheckSum;
    miw.NumSyms = miw64.NumSyms;
    miw.SymType = miw64.SymType;
    lstrcpyW(
        core::ptr::addr_of_mut!(miw.ModuleName) as *mut WCHAR as LPWSTR,
        core::ptr::addr_of_mut!(miw64.ModuleName) as *mut WCHAR as LPCWSTR,
    );
    lstrcpyW(
        core::ptr::addr_of_mut!(miw.ImageName) as *mut WCHAR as LPWSTR,
        core::ptr::addr_of_mut!(miw64.ImageName) as *mut WCHAR as LPCWSTR,
    );
    lstrcpyW(
        core::ptr::addr_of_mut!(miw.LoadedImageName) as *mut WCHAR as LPWSTR,
        core::ptr::addr_of_mut!(miw64.LoadedImageName) as *mut WCHAR as LPCWSTR,
    );
    memcpy(
        ModuleInfo as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(miw) as *const core::ffi::c_void,
        (*ModuleInfo).SizeOfStruct as usize,
    );

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetModuleInfo64(
    hProcess: HANDLE,
    dwAddr: DWORD64,
    ModuleInfo: PIMAGEHLP_MODULE64,
) -> BOOL {
    let mut mi64: IMAGEHLP_MODULE64 = core::mem::zeroed();
    let mut miw64: IMAGEHLP_MODULEW64 = core::mem::zeroed();

    if core::mem::size_of::<IMAGEHLP_MODULE64>() < (*ModuleInfo).SizeOfStruct as usize {
        SetLastError(ERROR_MOD_NOT_FOUND); /* NOTE: native returns this error */
        WARN!("Wrong size %u\n", (*ModuleInfo).SizeOfStruct);
        return FALSE;
    }

    miw64.SizeOfStruct = core::mem::size_of::<IMAGEHLP_MODULEW64>() as DWORD;
    if SymGetModuleInfoW64(hProcess, dwAddr, core::ptr::addr_of_mut!(miw64)) == 0 {
        return FALSE;
    }

    mi64.SizeOfStruct = (*ModuleInfo).SizeOfStruct;
    mi64.BaseOfImage = miw64.BaseOfImage;
    mi64.ImageSize = miw64.ImageSize;
    mi64.TimeDateStamp = miw64.TimeDateStamp;
    mi64.CheckSum = miw64.CheckSum;
    mi64.NumSyms = miw64.NumSyms;
    mi64.SymType = miw64.SymType;
    dbghelp_str_WtoA(
        core::ptr::addr_of_mut!(miw64.ModuleName) as *mut WCHAR,
        core::ptr::addr_of_mut!(mi64.ModuleName) as *mut core::ffi::c_char,
        core::mem::size_of::<[CHAR; 32]>() as core::ffi::c_int,
    );
    dbghelp_str_WtoA(
        core::ptr::addr_of_mut!(miw64.ImageName) as *mut WCHAR,
        core::ptr::addr_of_mut!(mi64.ImageName) as *mut core::ffi::c_char,
        core::mem::size_of::<[CHAR; 256]>() as core::ffi::c_int,
    );
    dbghelp_str_WtoA(
        core::ptr::addr_of_mut!(miw64.LoadedImageName) as *mut WCHAR,
        core::ptr::addr_of_mut!(mi64.LoadedImageName) as *mut core::ffi::c_char,
        core::mem::size_of::<[CHAR; 256]>() as core::ffi::c_int,
    );
    dbghelp_str_WtoA(
        core::ptr::addr_of_mut!(miw64.LoadedPdbName) as *mut WCHAR,
        core::ptr::addr_of_mut!(mi64.LoadedPdbName) as *mut core::ffi::c_char,
        core::mem::size_of::<[CHAR; 256]>() as core::ffi::c_int,
    );

    mi64.CVSig = miw64.CVSig;
    dbghelp_str_WtoA(
        core::ptr::addr_of_mut!(miw64.CVData) as *mut WCHAR,
        core::ptr::addr_of_mut!(mi64.CVData) as *mut core::ffi::c_char,
        core::mem::size_of::<[CHAR; 780]>() as core::ffi::c_int,
    );
    mi64.PdbSig = miw64.PdbSig;
    mi64.PdbSig70 = miw64.PdbSig70;
    mi64.PdbAge = miw64.PdbAge;
    mi64.PdbUnmatched = miw64.PdbUnmatched;
    mi64.DbgUnmatched = miw64.DbgUnmatched;
    mi64.LineNumbers = miw64.LineNumbers;
    mi64.GlobalSymbols = miw64.GlobalSymbols;
    mi64.TypeInfo = miw64.TypeInfo;
    mi64.SourceIndexed = miw64.SourceIndexed;
    mi64.Publics = miw64.Publics;

    memcpy(
        ModuleInfo as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(mi64) as *const core::ffi::c_void,
        (*ModuleInfo).SizeOfStruct as usize,
    );

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetModuleInfoW64(
    hProcess: HANDLE,
    dwAddr: DWORD64,
    ModuleInfo: PIMAGEHLP_MODULEW64,
) -> BOOL {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    let mut module: *mut module = core::ptr::null_mut::<module>();
    let mut miw64: IMAGEHLP_MODULEW64 = core::mem::zeroed();

    TRACE!(
        "%p %s %p\n",
        hProcess,
        wine_dbgstr_longlong(dwAddr),
        ModuleInfo
    );

    if pcs.is_null() {
        return FALSE;
    }
    if (*ModuleInfo).SizeOfStruct as usize > core::mem::size_of::<IMAGEHLP_MODULEW64>() as usize {
        return FALSE;
    }
    module = module_find_by_addr(pcs, dwAddr, DMT_UNKNOWN);
    if module.is_null() {
        return FALSE;
    }

    miw64 = (*module).module;

    /* update debug information from container if any */
    if (*module).module.SymType as ::core::ffi::c_uint
        == SymNone as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        module = module_get_container(pcs, module);
        if !module.is_null()
            && (*module).module.SymType as ::core::ffi::c_uint
                != SymNone as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            miw64.SymType = (*module).module.SymType;
            miw64.NumSyms = (*module).module.NumSyms;
        }
    }
    memcpy(
        ModuleInfo as *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!(miw64) as *const ::core::ffi::c_void,
        (*ModuleInfo).SizeOfStruct as usize,
    );
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetModuleBase(hProcess: HANDLE, dwAddr: DWORD) -> DWORD {
    let mut ret: DWORD64 = 0;
    ret = SymGetModuleBase64(hProcess, dwAddr as DWORD64);
    return (if validate_addr64(ret) != 0 {
        ret
    } else {
        0
    }) as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetModuleBase64(hProcess: HANDLE, dwAddr: DWORD64) -> DWORD64 {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    let mut module: *mut module;

    if pcs.is_null() {
        return 0;
    }
    module = module_find_by_addr(pcs, dwAddr, DMT_UNKNOWN);
    if module.is_null() {
        return 0;
    }
    return (*module).module.BaseOfImage;
}
#[no_mangle]
pub unsafe extern "C" fn module_reset_debug_info(mut module: *mut module) {
    (*module).sortlist_valid = TRUE;
    (*module).sorttab_size = 0;
    (*module).addr_sorttab = core::ptr::null_mut();
    (*module).num_symbols = 0;
    (*module).num_sorttab = (*module).num_symbols;
    hash_table_destroy(core::ptr::addr_of_mut!((*module).ht_symbols));
    (*module).ht_symbols.num_buckets = 0;
    (*module).ht_symbols.buckets = core::ptr::null_mut();
    hash_table_destroy(core::ptr::addr_of_mut!((*module).ht_types));
    (*module).ht_types.num_buckets = 0;
    (*module).ht_types.buckets = core::ptr::null_mut();
    (*module).vtypes.num_elts = 0;
    hash_table_destroy(core::ptr::addr_of_mut!((*module).ht_symbols));
    (*module).sources_alloc = 0;
    (*module).sources_used = (*module).sources_alloc;
    (*module).sources = core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn SymRefreshModuleList(hProcess: HANDLE) -> BOOL {
    let mut pcs: *mut process = core::ptr::null_mut();

    pcs = process_find_by_handle(hProcess);
    if pcs.is_null() {
        return FALSE;
    }

    return ((*(*pcs).loader).synchronize_module_list).unwrap_unchecked()(pcs);
}

#[no_mangle]
pub unsafe extern "system" fn SymFunctionTableAccess(hProcess: HANDLE, AddrBase: DWORD) -> PVOID {
    SymFunctionTableAccess64(hProcess, AddrBase as DWORD64)
}

#[no_mangle]
pub unsafe extern "system" fn SymFunctionTableAccess64(hProcess: HANDLE, AddrBase: DWORD64) -> PVOID {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    let mut module: *mut module;

    if pcs.is_null() || (*dbghelp_current_cpu).find_runtime_function.is_none() {
        return core::ptr::null_mut();
    }
    module = module_find_by_addr(pcs, AddrBase, DMT_UNKNOWN);
    if module.is_null() {
        return core::ptr::null_mut();
    }

    return (*dbghelp_current_cpu)
        .find_runtime_function
        .unwrap_unchecked()(module, AddrBase) as PVOID;
}

unsafe extern "C" fn native_synchronize_module_list(pcs: *mut process) -> BOOL {
    FALSE
}

unsafe extern "C" fn native_load_module(
    pcs: *mut process,
    name: *const WCHAR,
    addr: ULONG_PTR,
) -> *mut module {
    core::ptr::null_mut() // C: return NULL
}

unsafe extern "C" fn native_load_debug_info(
    process: *mut process,
    module: *mut module,
) -> BOOL {
    FALSE
}

unsafe extern "C" fn native_enum_modules(
    process: *mut process,
    cb: enum_modules_cb,
    user: *mut core::ffi::c_void,
) -> BOOL {
    FALSE
}

unsafe extern "C" fn native_fetch_file_info(
    process: *mut process,
    name: *const WCHAR,
    load_addr: ULONG_PTR,
    base: *mut DWORD_PTR,
    size: *mut DWORD,
    checksum: *mut DWORD,
) -> BOOL {
    FALSE
}
