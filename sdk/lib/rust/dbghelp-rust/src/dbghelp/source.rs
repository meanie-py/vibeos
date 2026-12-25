use crate::dbghelp::module::module_find_by_addr;
use crate::dbghelp::module::module_find_by_nameW;
use crate::dbghelp::module::module_get_debug;
use crate::dbghelp::dbghelp::process_find_by_handle;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut rb_module: *mut module = ::core::ptr::null::<module>() as *mut module;

// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp): debug-channel registration macro, not translated.


#[repr(C)]
pub struct enum_sources_files_context {
    pub callbackA: PSYM_ENUMSOURCEFILES_CALLBACK,
    pub caller_context: PVOID,
    pub conversion_buffer: *mut i8,
    pub conversion_buffer_len: DWORD,
    pub callback_error: DWORD,
}
#[no_mangle]
pub unsafe extern "C" fn source_rb_compare(key: *const ::core::ffi::c_void, entry: *const rb_entry) -> ::core::ffi::c_int {
    let t: *const source_rb = (entry as *const u8)
        .offset(-(core::mem::offset_of!(source_rb, entry) as isize))
        as *const source_rb;

    return strcmp(
        key as *const ::core::ffi::c_char,
        (*rb_module).sources.offset((*t).source as isize),
    );
}

unsafe extern "C" fn source_find(name: PCSTR) -> u32 {
    let mut e: *mut wine_rb_entry = core::ptr::null_mut();

    e = wine_rb_get(
        core::ptr::addr_of_mut!((*rb_module).sources_offsets_tree),
        name as *const core::ffi::c_void,
    );
    if e.is_null() {
        return (-(1 as i32)) as u32;
    }
    return (*WINE_RB_ENTRY_VALUE!(e, source_rb, entry)).source;
}
#[no_mangle]
pub unsafe extern "C" fn source_new(module: *mut module, base: *const ::core::ffi::c_char, name: *const ::core::ffi::c_char) -> ::core::ffi::c_uint {
    let mut ret: ::core::ffi::c_uint = -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    let mut full: *const ::core::ffi::c_char = ::core::ptr::null();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut();

    if name.is_null() {
        return ret;
    }
    if base.is_null() || (*name) as ::core::ffi::c_int == b'/' as ::core::ffi::c_int {
        full = name;
    } else {
        let mut bsz: ::core::ffi::c_uint = strlen(base) as ::core::ffi::c_uint;

        tmp = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (bsz.wrapping_add(1 as ::core::ffi::c_uint) as SIZE_T)
                .wrapping_add(strlen(name) as SIZE_T)
                .wrapping_add(1 as SIZE_T),
        ) as *mut ::core::ffi::c_char;
        if tmp.is_null() {
            return ret;
        }
        full = tmp;
        strcpy(tmp, base);
        if (*tmp.offset(bsz.wrapping_sub(1 as ::core::ffi::c_uint) as isize)) as ::core::ffi::c_int
            != b'/' as ::core::ffi::c_int
        {
            let fresh15 = bsz;
            bsz = bsz.wrapping_add(1);
            *tmp.offset(fresh15 as isize) = b'/' as ::core::ffi::c_char;
        }
        strcpy(tmp.offset(bsz as isize), name);
    }
    rb_module = module;
    if (*module).sources.is_null() || {
        ret = source_find(full);
        ret == (-(1 as ::core::ffi::c_int)) as ::core::ffi::c_uint
    } {
        let mut new: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        let mut len: ::core::ffi::c_int =
            strlen(full) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        let mut rb: *mut source_rb = ::core::ptr::null_mut();

        'done: {
            if (*module)
                .sources_used
                .wrapping_add(len as ::core::ffi::c_uint)
                .wrapping_add(1 as ::core::ffi::c_uint)
                > (*module).sources_alloc
            {
                if (*module).sources.is_null() {
                    (*module).sources_alloc = (*module)
                        .sources_used
                        .wrapping_add(len as ::core::ffi::c_uint)
                        .wrapping_add(1 as ::core::ffi::c_uint)
                        .wrapping_add(255 as ::core::ffi::c_uint)
                        & !(255 as ::core::ffi::c_uint);
                    new = HeapAlloc(
                        GetProcessHeap(),
                        0 as DWORD,
                        (*module).sources_alloc as SIZE_T,
                    ) as *mut ::core::ffi::c_char;
                } else {
                    (*module).sources_alloc = max!(
                        (*module).sources_alloc.wrapping_mul(2 as ::core::ffi::c_uint),
                        (*module)
                            .sources_used
                            .wrapping_add(len as ::core::ffi::c_uint)
                            .wrapping_add(1 as ::core::ffi::c_uint)
                            .wrapping_add(255 as ::core::ffi::c_uint)
                            & !(255 as ::core::ffi::c_uint),
                    );
                    new = HeapReAlloc(
                        GetProcessHeap(),
                        0 as DWORD,
                        (*module).sources as PVOID,
                        (*module).sources_alloc as SIZE_T,
                    ) as *mut ::core::ffi::c_char;
                }
                if new.is_null() {
                    break 'done;
                }
                (*module).sources = new;
            }
            ret = (*module).sources_used;
            memcpy(
                (*module).sources.offset((*module).sources_used as isize) as *mut ::core::ffi::c_void,
                full as *const ::core::ffi::c_void,
                len as usize,
            );
            (*module).sources_used = (*module)
                .sources_used
                .wrapping_add(len as ::core::ffi::c_uint);
            *(*module).sources.offset((*module).sources_used as isize) = 0;
            rb = pool_alloc(
                core::ptr::addr_of_mut!((*module).pool),
                ::core::mem::size_of::<source_rb>() as usize,
            ) as *mut source_rb;
            if !rb.is_null() {
                (*rb).source = ret;
                wine_rb_put(
                    core::ptr::addr_of_mut!((*module).sources_offsets_tree),
                    full as *const c_void,
                    core::ptr::addr_of_mut!((*rb).entry),
                );
            }
        }
    }
    HeapFree(GetProcessHeap(), 0 as DWORD, tmp as PVOID);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn source_get(module: *const module, idx: ::core::ffi::c_uint) -> *const ::core::ffi::c_char {
    if idx == (-(1 as i32)) as u32 {
        return b"\0".as_ptr() as *const i8;
    }
    assert!(!(*module).sources.is_null());
    return (*module).sources.offset(idx as isize);
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSourceFilesW(
    mut hProcess: HANDLE,
    mut ModBase: ULONG64,
    mut Mask: PCWSTR,
    mut cbSrcFiles: PSYM_ENUMSOURCEFILES_CALLBACKW,
    mut UserContext: PVOID,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: core::ptr::null_mut::<process>(),
        requested: core::ptr::null_mut::<module>(),
        effective: core::ptr::null_mut::<module>(),
    };
    let mut sf: SOURCEFILEW = SOURCEFILEW {
        ModBase: 0,
        FileName: core::ptr::null_mut::<WCHAR>(),
    };
    let mut ptr: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    let mut conversion_buffer: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut conversion_buffer_len: DWORD = 0 as DWORD;

    if cbSrcFiles.is_none() {
        return FALSE as BOOL;
    }
    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE as BOOL;
    }

    if ModBase != 0 {
        pair.requested = module_find_by_addr(pair.pcs, ModBase as DWORD64, DMT_UNKNOWN);
        if module_get_debug(&raw mut pair) == 0 {
            return FALSE as BOOL;
        }
    } else if *Mask.offset(0 as isize) as core::ffi::c_int == '!' as i32 {
        pair.requested = module_find_by_nameW(pair.pcs, Mask.offset(1 as isize));
        if module_get_debug(&raw mut pair) == 0 {
            return FALSE as BOOL;
        }
    } else {
        WINE_FIXME!("Unsupported yet (should get info from current context)\n");
        return FALSE as BOOL;
    }

    if (*pair.effective).sources.is_null() {
        return FALSE as BOOL;
    }
    ptr = (*pair.effective).sources;
    while *ptr != 0 {
        let mut len: DWORD = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            ptr as LPCSTR,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut::<WCHAR>(),
            0 as core::ffi::c_int,
        ) as DWORD;

        if len > conversion_buffer_len {
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                conversion_buffer as PVOID,
            );
            conversion_buffer = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as *mut WCHAR;
            if conversion_buffer.is_null() {
                return FALSE as BOOL;
            }
            conversion_buffer_len = len;
        }

        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            ptr as LPCSTR,
            -(1 as core::ffi::c_int),
            conversion_buffer as LPWSTR,
            len as core::ffi::c_int,
        );

        /* FIXME: not using Mask */
        sf.ModBase = ModBase as DWORD64;
        sf.FileName = conversion_buffer as PWSTR;
        if (cbSrcFiles.unwrap_unchecked())(&raw mut sf, UserContext) == 0 {
            break;
        }
        ptr = ptr.offset(strlen(ptr).wrapping_add(1 as size_t) as isize);
    }

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        conversion_buffer as PVOID,
    );
    return TRUE as BOOL;
}
unsafe extern "system" fn enum_source_files_W_to_A(source_file: PSOURCEFILEW, context: PVOID) -> BOOL {
    let ctx: *mut enum_sources_files_context = context as *mut enum_sources_files_context;
    let mut source_fileA: SOURCEFILE = _SOURCEFILE {
        ModBase: 0,
        FileName: ::core::ptr::null_mut::<CHAR>(),
    };
    let mut len: DWORD = 0;

    len = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        (*source_file).FileName as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as DWORD;
    if len > (*ctx).conversion_buffer_len {
        let ptr: *mut ::core::ffi::c_char = if !(*ctx).conversion_buffer.is_null() {
            HeapReAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (*ctx).conversion_buffer as PVOID,
                len as SIZE_T,
            ) as *mut ::core::ffi::c_char
        } else {
            HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                len as SIZE_T,
            ) as *mut ::core::ffi::c_char
        };

        if ptr.is_null() {
            (*ctx).callback_error = ERROR_OUTOFMEMORY as DWORD;
            return FALSE as BOOL;
        }

        (*ctx).conversion_buffer = ptr;
        (*ctx).conversion_buffer_len = len;
    }

    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        (*source_file).FileName as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        (*ctx).conversion_buffer as LPSTR,
        len as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );

    source_fileA.ModBase = (*source_file).ModBase;
    source_fileA.FileName = (*ctx).conversion_buffer as PCHAR;
    return (*ctx).callbackA.unwrap_unchecked()(
        core::ptr::addr_of_mut!(source_fileA),
        (*ctx).caller_context,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSourceFiles(
    hProcess: HANDLE,
    ModBase: ULONG64,
    Mask: PCSTR,
    cbSrcFiles: PSYM_ENUMSOURCEFILES_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    let mut maskW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut callbackW: PSYM_ENUMSOURCEFILES_CALLBACKW;
    let mut context: PVOID;
    let mut callback_context: enum_sources_files_context = enum_sources_files_context {
        callbackA: cbSrcFiles,
        caller_context: UserContext,
        conversion_buffer: core::ptr::null_mut::<::core::ffi::c_char>(),
        conversion_buffer_len: 0,
        callback_error: 0,
    };
    let mut ret: BOOL;

    if !Mask.is_null() {
        let len: DWORD = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            Mask as LPCSTR,
            -1,
            core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) as DWORD;

        maskW = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if maskW.is_null() {
            SetLastError(ERROR_OUTOFMEMORY as DWORD);
            return FALSE;
        }

        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            Mask as LPCSTR,
            -1,
            maskW as LPWSTR,
            len as ::core::ffi::c_int,
        );
    }

    if cbSrcFiles.is_some() {
        callbackW =
            Some(enum_source_files_W_to_A as unsafe extern "system" fn(PSOURCEFILEW, PVOID) -> BOOL)
                as PSYM_ENUMSOURCEFILES_CALLBACKW;
        context = core::ptr::addr_of_mut!(callback_context) as PVOID;
    } else {
        callbackW = None;
        context = UserContext;
    }

    ret = SymEnumSourceFilesW(hProcess, ModBase, maskW as PCWSTR, callbackW, context);

    if callback_context.callback_error != 0 {
        SetLastError(callback_context.callback_error);
        ret = FALSE;
    }

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        callback_context.conversion_buffer as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        maskW as PVOID,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSourceLines(
    hProcess: HANDLE,
    base: ULONG64,
    obj: PCSTR,
    file: PCSTR,
    line: DWORD,
    flags: DWORD,
    EnumLinesCallback: PSYM_ENUMLINES_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    SetLastError(ERROR_NOT_SUPPORTED as DWORD);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSourceLinesW(
    hProcess: HANDLE,
    base: ULONG64,
    obj: PCWSTR,
    file: PCWSTR,
    line: DWORD,
    flags: DWORD,
    EnumLinesCallback: PSYM_ENUMLINES_CALLBACKW,
    UserContext: PVOID,
) -> BOOL {
    WINE_FIXME!("%p %s %s %s %u %u %p %p: stub!\n", hProcess, wine_dbgstr_longlong(base as ULONGLONG), debugstr_w(obj as *const WCHAR), debugstr_w(file as *const WCHAR), line, flags, EnumLinesCallback, UserContext);
    SetLastError(ERROR_NOT_SUPPORTED);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSourceFileToken(
    hProcess: HANDLE,
    base: ULONG64,
    src: PCSTR,
    token: *mut PVOID,
    size: *mut DWORD,
) -> BOOL {
    SetLastError(ERROR_NOT_SUPPORTED);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSourceFileTokenW(
    hProcess: HANDLE,
    base: ULONG64,
    src: PCWSTR,
    token: *mut PVOID,
    size: *mut DWORD,
) -> BOOL {
    SetLastError(ERROR_NOT_SUPPORTED);
    return FALSE;
}
