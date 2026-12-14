use crate::dbghelp::dbghelp::fetch_buffer;
use crate::dbghelp::storage::hash_table_add;
use crate::dbghelp::storage::hash_table_iter_init;
use crate::dbghelp::storage::hash_table_iter_up;
use crate::dbghelp::module::module_find_by_addr;
use crate::dbghelp::module::module_find_by_nameA;
use crate::dbghelp::module::module_get_containee;
use crate::dbghelp::module::module_get_debug;
use crate::dbghelp::storage::pool_alloc;
use crate::dbghelp::storage::pool_strdup;
use crate::dbghelp::dbghelp::process_find_by_handle;
use crate::dbghelp::source::source_get;
use crate::dbghelp::storage::vector_add;
use crate::dbghelp::storage::vector_at;
use crate::dbghelp::storage::vector_init;
use crate::dbghelp::storage::vector_length;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut starW: [WCHAR; 2] = ['*' as i32 as WCHAR, '\0' as i32 as WCHAR];



#[repr(C)]
pub struct sym_enum {
    pub cb: PSYM_ENUMERATESYMBOLS_CALLBACK,
    pub user: PVOID,
    pub sym_info: *mut SYMBOL_INFO,
    pub index: DWORD,
    pub tag: DWORD,
    pub addr: DWORD64,
    pub buffer: [i8; core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize],
}

#[repr(C)]
pub struct sym_enumW {
    pub cb: PSYM_ENUMERATESYMBOLS_CALLBACKW,
    pub ctx: *mut core::ffi::c_void,
    pub sym_info: PSYMBOL_INFOW,
    pub buffer: [i8; core::mem::size_of::<SYMBOL_INFOW>() + MAX_SYM_NAME as usize],
}

#[repr(C)]
pub struct sym_enumerate {
    pub ctx: *mut core::ffi::c_void,
    pub cb: PSYM_ENUMSYMBOLS_CALLBACK,
}

#[repr(C)]
pub struct sym_enumerate64 {
    pub ctx: *mut core::ffi::c_void,
    pub cb: PSYM_ENUMSYMBOLS_CALLBACK64,
}

unsafe extern "C" fn cmp_addr(mut a1: ULONG64, mut a2: ULONG64) -> ::core::ffi::c_int {
    if a1 > a2 {
        return 1;
    }
    if a1 < a2 {
        return -1;
    }
    return 0;
}

unsafe extern "C" fn cmp_sorttab_addr(
    module: *mut module,
    idx: i32,
    addr: ULONG64,
) -> i32 {
    let mut Ref: ULONG64 = 0;
    symt_get_address(
        core::ptr::addr_of_mut!((**(*module).addr_sorttab.offset(idx as isize)).symt),
        core::ptr::addr_of_mut!(Ref),
    );
    return cmp_addr(Ref, addr);
}
#[no_mangle]
pub unsafe extern "C" fn symt_cmp_addr(p1: *const ::core::ffi::c_void, p2: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    let sym1: *const symt = *(p1 as *const *const symt);
    let sym2: *const symt = *(p2 as *const *const symt);
    let mut a1: ULONG64 = 0;
    let mut a2: ULONG64 = 0;
    symt_get_address(sym1, core::ptr::addr_of_mut!(a1));
    symt_get_address(sym2, core::ptr::addr_of_mut!(a2));
    return cmp_addr(a1, a2);
}
#[no_mangle]
pub unsafe extern "C" fn symt_ptr2index(module: *mut module, sym: *const symt) -> DWORD {
    // symbol.c:72 `#ifdef _WIN64`: on 32-bit a pointer fits a DWORD and IS the index.
    #[cfg(not(target_pointer_width = "64"))]
    {
        return sym as usize as DWORD;
    }
    #[cfg(target_pointer_width = "64")]
    {
    let mut c: *mut *const symt = core::ptr::null_mut();
    let len: i32 = vector_length(core::ptr::addr_of_mut!((*module).vsymt)) as i32;
    let mut hti: hash_table_iter = core::mem::zeroed();
    let mut ptr: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut idx_to_ptr: *mut symt_idx_to_ptr = core::ptr::null_mut();
    /* place enough storage on the stack to represent a pointer in %p form */
    let mut ptrbuf = [0i8; (3 + (core::mem::size_of::<*mut core::ffi::c_void>() * 2))];

    /* make a string representation of the pointer to use as a hash key */
    sprintf(ptrbuf.as_mut_ptr(), b"%p\0".as_ptr() as *const i8, sym);
    hash_table_iter_init(core::ptr::addr_of_mut!((*module).ht_symaddr), core::ptr::addr_of_mut!(hti), ptrbuf.as_mut_ptr());

    /* try to find the pointer in our ht */
    loop {
        ptr = hash_table_iter_up(core::ptr::addr_of_mut!(hti));
        if ptr.is_null() {
            break;
        }
        idx_to_ptr = CONTAINING_RECORD!(ptr, symt_idx_to_ptr, hash_elt);
        if (*idx_to_ptr).sym == sym {
            return (*idx_to_ptr).idx;
        }
    }

    /* not found */
    /* add the symbol to our symbol vector */
    c = vector_add(core::ptr::addr_of_mut!((*module).vsymt), core::ptr::addr_of_mut!((*module).pool)) as *mut *const symt;

    /* add an idx to ptr mapping so we can find it again by address */
    idx_to_ptr = pool_alloc(core::ptr::addr_of_mut!((*module).pool), core::mem::size_of::<symt_idx_to_ptr>()) as *mut symt_idx_to_ptr;
    if !idx_to_ptr.is_null() {
        (*idx_to_ptr).hash_elt.name = pool_strdup(core::ptr::addr_of_mut!((*module).pool), ptrbuf.as_mut_ptr());
        (*idx_to_ptr).sym = sym;
        (*idx_to_ptr).idx = (len + 1) as DWORD;
        hash_table_add(core::ptr::addr_of_mut!((*module).ht_symaddr), core::ptr::addr_of_mut!((*idx_to_ptr).hash_elt));
    }

    if !c.is_null() {
        *c = sym;
    }
    return (len + 1) as DWORD;
    }
}
#[no_mangle]
pub unsafe extern "C" fn symt_index2ptr(module: *mut module, id: DWORD) -> *mut symt {
    // symbol.c:114 `#ifdef _WIN64`: on 32-bit a pointer fits a DWORD and IS the index.
    #[cfg(not(target_pointer_width = "64"))]
    {
        return id as usize as *mut symt;
    }
    #[cfg(target_pointer_width = "64")]
    {
    let mut id = id;
    let fresh15 = id;
    id = id.wrapping_sub(1);
    if fresh15 == 0 || id >= vector_length(core::ptr::addr_of_mut!((*module).vsymt)) as DWORD {
        return core::ptr::null_mut();
    }
    return *(vector_at(core::ptr::addr_of_mut!((*module).vsymt), id) as *mut *mut symt);
    }
}

unsafe extern "C" fn symt_grow_sorttab(
    mut module: *mut module,
    mut sz: ::core::ffi::c_uint,
) -> BOOL {
    let mut new: *mut *mut symt_ht = ::core::ptr::null_mut::<*mut symt_ht>();
    let mut size: ::core::ffi::c_uint = 0;
    if sz <= (*module).sorttab_size {
        return TRUE;
    }
    if !(*module).addr_sorttab.is_null() {
        size = (*module)
            .sorttab_size
            .wrapping_mul(2 as ::core::ffi::c_uint);
        new = HeapReAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (*module).addr_sorttab as PVOID,
            (size as SIZE_T).wrapping_mul(::core::mem::size_of::<*mut symt_ht>() as SIZE_T),
        ) as *mut *mut symt_ht;
    } else {
        size = 64 as ::core::ffi::c_uint;
        new = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (size as SIZE_T).wrapping_mul(::core::mem::size_of::<*mut symt_ht>() as SIZE_T),
        ) as *mut *mut symt_ht;
    }
    if new.is_null() {
        return FALSE;
    }
    (*module).sorttab_size = size;
    (*module).addr_sorttab = new;
    return TRUE;
}

unsafe extern "C" fn symt_add_module_ht(module: *mut module, ht: *mut symt_ht) {
    let mut addr: ULONG64 = 0;
    hash_table_add(core::ptr::addr_of_mut!((*module).ht_symbols), core::ptr::addr_of_mut!((*ht).hash_elt));
    if symt_get_address(core::ptr::addr_of_mut!((*ht).symt), core::ptr::addr_of_mut!(addr)) != 0
        && symt_grow_sorttab(module, (*module).num_symbols.wrapping_add(1)) != 0
    {
        let fresh29 = (*module).num_symbols;
        (*module).num_symbols = (*module).num_symbols.wrapping_add(1);
        let fresh30 = (*module).addr_sorttab.offset(fresh29 as isize);
        *fresh30 = ht;
        (*module).sortlist_valid = FALSE;
    }
}

unsafe extern "C" fn file_regex(srcfile: *const ::core::ffi::c_char) -> *mut WCHAR {
    let mut mask: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut p: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    if srcfile.is_null() || *srcfile == 0 {
        mask = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (3 as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        p = mask;
        if p.is_null() {
            return ::core::ptr::null_mut::<WCHAR>();
        }
        let fresh20 = p;
        p = p.offset(1);
        *fresh20 = '?' as i32 as WCHAR;
        let fresh21 = p;
        p = p.offset(1);
        *fresh21 = '#' as i32 as WCHAR;
    } else {
        let mut sz: DWORD = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            srcfile as LPCSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) as DWORD;
        let mut srcfileW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

        /* FIXME: we use here the largest conversion for every char... could be optimized */
        mask = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (5 as SIZE_T)
                .wrapping_mul(strlen(srcfile) as SIZE_T)
                .wrapping_add(1 as SIZE_T)
                .wrapping_add(sz as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        p = mask;
        if mask.is_null() {
            return ::core::ptr::null_mut::<WCHAR>();
        }
        srcfileW = mask
            .offset((5 as usize).wrapping_mul(strlen(srcfile)) as isize)
            .offset(1 as isize);
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            srcfile as LPCSTR,
            -(1 as ::core::ffi::c_int),
            srcfileW as LPWSTR,
            sz as ::core::ffi::c_int,
        );

        while *srcfileW != 0 {
            match *srcfileW as ::core::ffi::c_int {
                92 | 47 => {
                    let fresh22 = p;
                    p = p.offset(1);
                    *fresh22 = '[' as i32 as WCHAR;
                    let fresh23 = p;
                    p = p.offset(1);
                    *fresh23 = '\\' as i32 as WCHAR;
                    let fresh24 = p;
                    p = p.offset(1);
                    *fresh24 = '\\' as i32 as WCHAR;
                    let fresh25 = p;
                    p = p.offset(1);
                    *fresh25 = '/' as i32 as WCHAR;
                    let fresh26 = p;
                    p = p.offset(1);
                    *fresh26 = ']' as i32 as WCHAR;
                }
                46 => {
                    let fresh27 = p;
                    p = p.offset(1);
                    *fresh27 = '?' as i32 as WCHAR;
                }
                _ => {
                    let fresh28 = p;
                    p = p.offset(1);
                    *fresh28 = *srcfileW;
                }
            }
            srcfileW = srcfileW.offset(1);
        }
    }
    *p = 0 as WCHAR;
    return mask;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_compiland(module: *mut module, address: ULONG_PTR, src_idx: ::core::ffi::c_uint) -> *mut symt_compiland {
    let mut sym: *mut symt_compiland = core::ptr::null_mut();
    WINE_TRACE_!(__wine_dbch_dbghelp_symt, "Adding compiland symbol %s:%s\n",
        debugstr_w(core::ptr::addr_of_mut!((*module).module.ModuleName) as PCWSTR),
        source_get(module, src_idx));
    sym = pool_alloc(core::ptr::addr_of_mut!((*module).pool), core::mem::size_of::<symt_compiland>() as size_t) as *mut symt_compiland;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagCompiland;
        (*sym).address = address;
        (*sym).source = src_idx;
        vector_init(core::ptr::addr_of_mut!((*sym).vchildren), core::mem::size_of::<*mut symt>() as ::core::ffi::c_uint, 32);
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_public(
    mut module: *mut module,
    mut compiland: *mut symt_compiland,
    mut name: *const ::core::ffi::c_char,
    mut is_function: BOOL,
    mut address: ULONG_PTR,
    mut size: ::core::ffi::c_uint,
) -> *mut symt_public {
    let mut sym: *mut symt_public = ::core::ptr::null_mut::<symt_public>();
    let mut p: *mut *mut symt = ::core::ptr::null_mut::<*mut symt>();
    TRACE_!(__wine_dbch_dbghelp_symt, // symbol.c:235 `TRACE_(dbghelp_symt)`
        "Adding public symbol %s:%s @%lx\n",
        debugstr_w(addr_of_mut!((*module).module.ModuleName) as *mut WCHAR),
        name,
        address
    );
    if (dbghelp_options & SYMOPT_AUTO_PUBLICS) != 0
        && !symt_find_nearest(module, address as DWORD_PTR).is_null()
    {
        return ::core::ptr::null_mut::<symt_public>();
    }
    sym = pool_alloc(
        addr_of_mut!((*module).pool),
        ::core::mem::size_of::<symt_public>() as size_t,
    ) as *mut symt_public;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagPublicSymbol;
        (*sym).hash_elt.name = pool_strdup(addr_of_mut!((*module).pool), name);
        (*sym).container = if !compiland.is_null() {
            addr_of_mut!((*compiland).symt)
        } else {
            ::core::ptr::null_mut::<symt>()
        };
        (*sym).is_function = is_function;
        (*sym).address = address;
        (*sym).size = size as ULONG_PTR;
        symt_add_module_ht(module, sym as *mut symt_ht);
        if !compiland.is_null() {
            p = vector_add(
                addr_of_mut!((*compiland).vchildren),
                addr_of_mut!((*module).pool),
            ) as *mut *mut symt;
            *p = addr_of_mut!((*sym).symt);
        }
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_global_variable(
    module: *mut module,
    compiland: *mut symt_compiland,
    name: *const core::ffi::c_char,
    is_static: core::ffi::c_uint,
    loc: location,
    size: ULONG_PTR,
    type_0: *mut symt,
) -> *mut symt_data {
    let mut sym: *mut symt_data = core::ptr::null_mut::<symt_data>();
    let mut p: *mut *mut symt = core::ptr::null_mut::<*mut symt>();
    let mut tsz: DWORD64 = 0;
    WINE_TRACE_!(__wine_dbch_dbghelp_symt,
        "Adding global symbol %s:%s %d@%lx %p\n",
        debugstr_w(core::ptr::addr_of_mut!((*module).module.ModuleName) as *mut WCHAR),
        name,
        loc.kind() as core::ffi::c_int,
        loc.offset,
        type_0
    );
    sym = pool_alloc(
        core::ptr::addr_of_mut!((*module).pool),
        core::mem::size_of::<symt_data>() as size_t,
    ) as *mut symt_data;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagData;
        (*sym).hash_elt.name = pool_strdup(core::ptr::addr_of_mut!((*module).pool), name);
        (*sym).kind = (if is_static != 0 {
            DataIsFileStatic as core::ffi::c_int
        } else {
            DataIsGlobal as core::ffi::c_int
        }) as DataKind;
        (*sym).container = if !compiland.is_null() {
            core::ptr::addr_of_mut!((*compiland).symt)
        } else {
            core::ptr::null_mut::<symt>()
        };
        (*sym).type_ = type_0;
        (*sym).u.var = loc;
        if !type_0.is_null()
            && size != 0
            && symt_get_info(
                module,
                type_0,
                TI_GET_LENGTH,
                core::ptr::addr_of_mut!(tsz) as *mut core::ffi::c_void,
            ) != 0
        {
            if tsz != size as DWORD64 {
                FIXME!(
                    "Size mismatch for %s.%s between type (%s) and src (%lu)\n",
                    debugstr_w(core::ptr::addr_of_mut!((*module).module.ModuleName) as *mut WCHAR),
                    name,
                    wine_dbgstr_longlong(tsz as ULONGLONG),
                    size
                );
            }
        }
        symt_add_module_ht(module, sym as *mut symt_ht);
        if !compiland.is_null() {
            p = vector_add(
                core::ptr::addr_of_mut!((*compiland).vchildren),
                core::ptr::addr_of_mut!((*module).pool),
            ) as *mut *mut symt;
            *p = core::ptr::addr_of_mut!((*sym).symt);
        }
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_function(mut module: *mut module, mut compiland: *mut symt_compiland, mut name: *const ::core::ffi::c_char, mut addr: ULONG_PTR, mut size: ULONG_PTR, mut sig_type: *mut symt) -> *mut symt_function {
    let mut sym: *mut symt_function = ::core::ptr::null_mut::<symt_function>();
    let mut p: *mut *mut symt = ::core::ptr::null_mut::<*mut symt>();
    if __wine_dbch_dbghelp_symt.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = &raw mut __wine_dbch_dbghelp_symt;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl as u32,
            __dbch,
            b"dll/win32/dbghelp/symbol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"symt_new_function\0" as *const u8 as *const ::core::ffi::c_char,
            305 as ::core::ffi::c_int,
            b"Adding global function %s:%s @%lx-%lx\n\0" as *const u8 as *const ::core::ffi::c_char,
            debugstr_w(&raw mut (*module).module.ModuleName as *mut WCHAR),
            name,
            addr,
            addr.wrapping_add(size).wrapping_sub(1 as ULONG_PTR),
        );
    }
    (sig_type.is_null()
        || (*sig_type).tag as ::core::ffi::c_uint
            == SymTagFunctionType as ::core::ffi::c_int as ::core::ffi::c_uint
        || {
            _assert(
                b"!sig_type || sig_type->tag == SymTagFunctionType\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"dll/win32/dbghelp/symbol.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                307 as ::core::ffi::c_uint,
            );
            0 as ::core::ffi::c_int != 0
        }) as ::core::ffi::c_int;
    sym = pool_alloc(
        &raw mut (*module).pool,
        ::core::mem::size_of::<symt_function>() as size_t,
    ) as *mut symt_function;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagFunction;
        (*sym).hash_elt.name = pool_strdup(&raw mut (*module).pool, name);
        (*sym).container = &raw mut (*compiland).symt;
        (*sym).address = addr;
        (*sym).type_ = sig_type;
        (*sym).size = size;
        vector_init(
            &raw mut (*sym).vlines,
            ::core::mem::size_of::<line_info>() as ::core::ffi::c_uint,
            64 as ::core::ffi::c_uint,
        );
        vector_init(
            &raw mut (*sym).vchildren,
            ::core::mem::size_of::<*mut symt>() as ::core::ffi::c_uint,
            8 as ::core::ffi::c_uint,
        );
        symt_add_module_ht(module, sym as *mut symt_ht);
        if !compiland.is_null() {
            p = vector_add(&raw mut (*compiland).vchildren, &raw mut (*module).pool)
                as *mut *mut symt;
            *p = &raw mut (*sym).symt;
        }
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_add_func_line(
    mut module: *mut module,
    mut func: *mut symt_function,
    mut source_idx: ::core::ffi::c_uint,
    mut line_num: ::core::ffi::c_int,
    mut offset: ULONG_PTR,
) {
    let mut dli: *mut line_info = ::core::ptr::null_mut::<line_info>();
    let mut last_matches: BOOL = FALSE;
    let mut i: ::core::ffi::c_int = 0;
    if func.is_null() || dbghelp_options & SYMOPT_LOAD_LINES as ::core::ffi::c_uint == 0 {
        return;
    }
    WINE_TRACE_!(__wine_dbch_dbghelp_symt,
        "(%p)%s:%lx %s:%u\n",
        func,
        (*func).hash_elt.name,
        offset,
        source_get(module, source_idx),
        line_num
    );
    assert!(
        (*func).symt.tag as ::core::ffi::c_uint
            == SymTagFunction as ::core::ffi::c_int as ::core::ffi::c_uint
    );
    i = vector_length(core::ptr::addr_of_mut!((*func).vlines))
        .wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        dli = vector_at(core::ptr::addr_of_mut!((*func).vlines), i as ::core::ffi::c_uint)
            as *mut line_info;
        if (*dli).is_source_file() != 0 {
            last_matches = (source_idx == (*dli).u.source_file) as ::core::ffi::c_int as BOOL;
            break;
        } else {
            i -= 1;
        }
    }
    if last_matches == 0 {
        dli = vector_add(
            core::ptr::addr_of_mut!((*func).vlines),
            core::ptr::addr_of_mut!((*module).pool),
        ) as *mut line_info;
        (*dli).set_is_source_file(1 as ULONG_PTR as ULONG_PTR);
        let mut rhs = {
            (*dli).set_is_last(0 as ULONG_PTR as ULONG_PTR);
            (*dli).is_last()
        } as ULONG_PTR;
        (*dli).set_is_first(rhs);
        (*dli).line_number = 0 as ULONG_PTR;
        (*dli).u.source_file = source_idx;
    }
    dli = vector_add(
        core::ptr::addr_of_mut!((*func).vlines),
        core::ptr::addr_of_mut!((*module).pool),
    ) as *mut line_info;
    (*dli).set_is_source_file(0 as ULONG_PTR as ULONG_PTR);
    let mut rhs_0 = {
        (*dli).set_is_last(0 as ULONG_PTR as ULONG_PTR);
        (*dli).is_last()
    } as ULONG_PTR;
    (*dli).set_is_first(rhs_0);
    (*dli).line_number = line_num as ULONG_PTR;
    (*dli).u.pc_offset = (*func).address.wrapping_add(offset);
}
#[no_mangle]
pub unsafe extern "C" fn symt_add_func_local(
    module: *mut module,
    func: *mut symt_function,
    dt: DataKind,
    loc: *const location,
    block: *mut symt_block,
    type_0: *mut symt,
    name: *const ::core::ffi::c_char,
) -> *mut symt_data {
    let mut locsym: *mut symt_data = core::ptr::null_mut::<symt_data>();
    let mut p: *mut *mut symt = core::ptr::null_mut::<*mut symt>();

    WINE_TRACE_!(__wine_dbch_dbghelp_symt,
        "Adding local symbol (%s:%s): %s %p\n",
        debugstr_w(&raw mut (*module).module.ModuleName as *mut WCHAR),
        (*func).hash_elt.name,
        name,
        type_0,
    );

    assert!(!func.is_null());
    assert!((*func).symt.tag as ::core::ffi::c_uint == SymTagFunction as ::core::ffi::c_uint);
    assert!(
        dt as ::core::ffi::c_uint == DataIsParam as ::core::ffi::c_uint
            || dt as ::core::ffi::c_uint == DataIsLocal as ::core::ffi::c_uint,
    );

    locsym = pool_alloc(
        &raw mut (*module).pool,
        ::core::mem::size_of::<symt_data>() as size_t,
    ) as *mut symt_data;
    (*locsym).symt.tag = SymTagData;
    (*locsym).hash_elt.name = pool_strdup(&raw mut (*module).pool, name);
    (*locsym).hash_elt.next = core::ptr::null_mut::<hash_table_elt>();
    (*locsym).kind = dt;
    (*locsym).container = if !block.is_null() {
        &raw mut (*block).symt
    } else {
        &raw mut (*func).symt
    };
    (*locsym).type_ = type_0;
    (*locsym).u.var = *loc;
    if !block.is_null() {
        p = vector_add(&raw mut (*block).vchildren, &raw mut (*module).pool) as *mut *mut symt;
    } else {
        p = vector_add(&raw mut (*func).vchildren, &raw mut (*module).pool) as *mut *mut symt;
    }
    *p = &raw mut (*locsym).symt;
    return locsym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_open_func_block(
    module: *mut module,
    func: *mut symt_function,
    parent_block: *mut symt_block,
    pc: ::core::ffi::c_uint,
    len: ::core::ffi::c_uint,
) -> *mut symt_block {
    let mut block: *mut symt_block = core::ptr::null_mut();
    let p: *mut *mut symt;

    assert!(!func.is_null());
    assert!((*func).symt.tag as ::core::ffi::c_uint == SymTagFunction as ::core::ffi::c_uint);

    assert!(parent_block.is_null() || (*parent_block).symt.tag as ::core::ffi::c_uint == SymTagBlock as ::core::ffi::c_uint);
    block = pool_alloc(
        &raw mut (*module).pool,
        core::mem::size_of::<symt_block>() as size_t,
    ) as *mut symt_block;
    (*block).symt.tag = SymTagBlock;
    (*block).address = (*func).address.wrapping_add(pc as ULONG_PTR);
    (*block).size = len as ULONG_PTR;
    (*block).container = if !parent_block.is_null() {
        &raw mut (*parent_block).symt
    } else {
        &raw mut (*func).symt
    };
    vector_init(
        &raw mut (*block).vchildren,
        core::mem::size_of::<*mut symt>() as ::core::ffi::c_uint,
        4 as ::core::ffi::c_uint,
    );
    if !parent_block.is_null() {
        p = vector_add(&raw mut (*parent_block).vchildren, &raw mut (*module).pool)
            as *mut *mut symt;
    } else {
        p = vector_add(&raw mut (*func).vchildren, &raw mut (*module).pool) as *mut *mut symt;
    }
    *p = &raw mut (*block).symt;

    return block;
}
#[no_mangle]
pub unsafe extern "C" fn symt_close_func_block(
    module: *mut module,
    func: *const symt_function,
    block: *mut symt_block,
    pc: ::core::ffi::c_uint,
) -> *mut symt_block {
    ASSERT!(!func.is_null());
    ASSERT!((*func).symt.tag as ::core::ffi::c_uint == SymTagFunction as ::core::ffi::c_uint);
    if pc != 0 {
        (*block).size = (*func)
            .address
            .wrapping_add(pc as ULONG_PTR)
            .wrapping_sub((*block).address);
    }
    return if (*(*block).container).tag as ::core::ffi::c_uint
        == SymTagBlock as ::core::ffi::c_uint
    {
        ((*block).container as ULONG_PTR)
            .wrapping_sub(core::mem::offset_of!(symt_block, symt) as ULONG_PTR)
            as *mut symt_block
    } else {
        ::core::ptr::null_mut::<symt_block>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn symt_add_function_point(
    module: *mut module,
    func: *mut symt_function,
    point: SymTagEnum,
    loc: *const location,
    name: *const i8,
) -> *mut symt_hierarchy_point {
    let mut sym: *mut symt_hierarchy_point = core::ptr::null_mut();
    let mut p: *mut *mut symt;

    sym = pool_alloc(
        core::ptr::addr_of_mut!((*module).pool),
        core::mem::size_of::<symt_hierarchy_point>(),
    ) as *mut symt_hierarchy_point;
    if !sym.is_null() {
        (*sym).symt.tag = point;
        (*sym).parent = core::ptr::addr_of_mut!((*func).symt);
        (*sym).loc = *loc;
        (*sym).hash_elt.name = if !name.is_null() {
            pool_strdup(core::ptr::addr_of_mut!((*module).pool), name)
        } else {
            core::ptr::null_mut()
        };
        p = vector_add(
            core::ptr::addr_of_mut!((*func).vchildren),
            core::ptr::addr_of_mut!((*module).pool),
        ) as *mut *mut symt;
        *p = core::ptr::addr_of_mut!((*sym).symt);
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_normalize_function(
    mut module: *mut module,
    mut func: *const symt_function,
) -> BOOL {
    let mut len: ::core::ffi::c_uint = 0;
    let mut dli: *mut line_info = core::ptr::null_mut::<line_info>();
    assert!(!func.is_null());
    assert!((*func).symt.tag as ::core::ffi::c_uint == SymTagFunction as ::core::ffi::c_uint);
    len = vector_length(core::ptr::addr_of!((*func).vlines));
    let fresh31 = len;
    len = len.wrapping_sub(1);
    if fresh31 != 0 {
        dli = vector_at(core::ptr::addr_of!((*func).vlines), 0) as *mut line_info;
        (*dli).set_is_first(1);
        dli = vector_at(core::ptr::addr_of!((*func).vlines), len) as *mut line_info;
        (*dli).set_is_last(1);
    }
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_thunk(
    module: *mut module,
    compiland: *mut symt_compiland,
    name: *const core::ffi::c_char,
    ord: THUNK_ORDINAL,
    addr: ULONG_PTR,
    size: ULONG_PTR,
) -> *mut symt_thunk {
    let mut sym: *mut symt_thunk = core::ptr::null_mut::<symt_thunk>();
    WINE_TRACE_!(__wine_dbch_dbghelp_symt,
        "Adding global thunk %s:%s @%lx-%lx\n",
        debugstr_w(core::ptr::addr_of_mut!((*module).module.ModuleName) as *mut WCHAR),
        name,
        addr,
        addr.wrapping_add(size).wrapping_sub(1),
    );
    sym = pool_alloc(
        core::ptr::addr_of_mut!((*module).pool),
        core::mem::size_of::<symt_thunk>(),
    ) as *mut symt_thunk;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagThunk;
        (*sym).hash_elt.name = pool_strdup(core::ptr::addr_of_mut!((*module).pool), name);
        (*sym).container = core::ptr::addr_of_mut!((*compiland).symt);
        (*sym).address = addr;
        (*sym).size = size;
        (*sym).ordinal = ord;
        symt_add_module_ht(module, sym as *mut symt_ht);
        if !compiland.is_null() {
            let mut p: *mut *mut symt = core::ptr::null_mut::<*mut symt>();
            p = vector_add(
                core::ptr::addr_of_mut!((*compiland).vchildren),
                core::ptr::addr_of_mut!((*module).pool),
            ) as *mut *mut symt;
            *p = core::ptr::addr_of_mut!((*sym).symt);
        }
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_constant(
    module: *mut module,
    compiland: *mut symt_compiland,
    name: *const ::core::ffi::c_char,
    type_0: *mut symt,
    v: *const VARIANT,
) -> *mut symt_data {
    let mut sym: *mut symt_data = ::core::ptr::null_mut::<symt_data>();
    WINE_TRACE_!(__wine_dbch_dbghelp_symt,
        "Adding constant value %s:%s\n",
        debugstr_w(&raw mut (*module).module.ModuleName as *mut WCHAR),
        name
    );
    sym = pool_alloc(
        &raw mut (*module).pool,
        ::core::mem::size_of::<symt_data>() as size_t,
    ) as *mut symt_data;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagData;
        (*sym).hash_elt.name = pool_strdup(&raw mut (*module).pool, name);
        (*sym).kind = DataIsConstant;
        (*sym).container = if !compiland.is_null() {
            &raw mut (*compiland).symt
        } else {
            ::core::ptr::null_mut::<symt>()
        };
        (*sym).type_ = type_0;
        (*sym).u.value = *v;
        symt_add_module_ht(module, sym as *mut symt_ht);
        if !compiland.is_null() {
            let mut p: *mut *mut symt = ::core::ptr::null_mut::<*mut symt>();
            p = vector_add(&raw mut (*compiland).vchildren, &raw mut (*module).pool)
                as *mut *mut symt;
            *p = &raw mut (*sym).symt;
        }
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_label(
    module: *mut module,
    compiland: *mut symt_compiland,
    name: *const ::core::ffi::c_char,
    address: ULONG_PTR,
) -> *mut symt_hierarchy_point {
    let mut sym: *mut symt_hierarchy_point = ::core::ptr::null_mut::<symt_hierarchy_point>();

    WINE_TRACE_!(__wine_dbch_dbghelp_symt,
        b"Adding global label value %s:%s\n\0".as_ptr() as *const ::core::ffi::c_char,
        debugstr_w(&raw mut (*module).module.ModuleName as *mut WCHAR),
        name,
    );

    sym = pool_alloc(
        &raw mut (*module).pool,
        ::core::mem::size_of::<symt_hierarchy_point>() as size_t,
    ) as *mut symt_hierarchy_point;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagLabel;
        (*sym).hash_elt.name = pool_strdup(&raw mut (*module).pool, name);
        (*sym).loc.set_kind(
            loc_absolute as ::core::ffi::c_int as ::core::ffi::c_uint as ::core::ffi::c_uint,
        );
        (*sym).loc.offset = address;
        (*sym).parent = if !compiland.is_null() {
            &raw mut (*compiland).symt
        } else {
            ::core::ptr::null_mut::<symt>()
        };
        symt_add_module_ht(module, sym as *mut symt_ht);
        if !compiland.is_null() {
            let mut p: *mut *mut symt = ::core::ptr::null_mut::<*mut symt>();
            p = vector_add(
                &raw mut (*compiland).vchildren,
                &raw mut (*module).pool,
            ) as *mut *mut symt;
            *p = &raw mut (*sym).symt;
        }
    }
    return sym;
}

unsafe extern "C" fn symt_fill_sym_info(
    mut pair: *mut module_pair,
    mut func: *const symt_function,
    mut sym: *const symt,
    mut sym_info: *mut SYMBOL_INFO,
) {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut size: DWORD64 = 0;
    if symt_get_info(
        (*pair).effective,
        sym,
        TI_GET_TYPE,
        &raw mut (*sym_info).TypeIndex as *mut ::core::ffi::c_void,
    ) == 0
    {
        (*sym_info).TypeIndex = 0 as ULONG;
    }
    (*sym_info).Index = symt_ptr2index((*pair).effective, sym) as ULONG;
    (*sym_info).Reserved[1 as usize] = 0 as ULONG64;
    (*sym_info).Reserved[0 as usize] =
        (*sym_info).Reserved[1 as usize];
    if symt_get_info(
        (*pair).effective,
        sym,
        TI_GET_LENGTH,
        &raw mut size as *mut ::core::ffi::c_void,
    ) == 0
        && ((*sym_info).TypeIndex == 0
            || symt_get_info(
                (*pair).effective,
                symt_index2ptr((*pair).effective, (*sym_info).TypeIndex as DWORD),
                TI_GET_LENGTH,
                &raw mut size as *mut ::core::ffi::c_void,
            ) == 0)
    {
        size = 0 as DWORD64;
    }
    (*sym_info).Size = size as DWORD as ULONG;
    (*sym_info).ModBase = (*(*pair).requested).module.BaseOfImage as ULONG64;
    (*sym_info).Flags = 0 as ULONG;
    (*sym_info).Value = 0 as ULONG64;

    match (*sym).tag as ::core::ffi::c_uint {
        7 => {
            let mut data: *const symt_data = sym as *const symt_data;
            let mut current_block_70: u64;
            match (*data).kind as ::core::ffi::c_uint {
                3 => {
                    (*sym_info).Flags |= SYMFLAG_PARAMETER as ULONG;
                    current_block_70 = 5664143056893955969;
                }
                1 => {
                    current_block_70 = 5664143056893955969;
                }
                6 | 5 => {
                    let mut current_block_48: u64;
                    match (*data).u.var.kind() as ::core::ffi::c_int {
                        5 => {
                            (*sym_info).Flags |= SYMFLAG_TLSREL as ULONG;
                            current_block_48 = 6875366703253427621;
                        }
                        2 => {
                            current_block_48 = 6875366703253427621;
                        }
                        _ => {
                            WINE_FIXME!("Shouldn't happen (kind=%d), debug reader backend is broken\n", (*data).u.var.kind() as ::core::ffi::c_int);
                            (0 as ::core::ffi::c_int != 0
                                || {
                                    _assert(
                                        b"0\0" as *const u8 as *const ::core::ffi::c_char,
                                        b"dll/win32/dbghelp/symbol.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        675 as ::core::ffi::c_uint,
                                    );
                                    0 as ::core::ffi::c_int != 0
                                }) as ::core::ffi::c_int;
                            current_block_48 = 13321564401369230990;
                        }
                    }
                    match current_block_48 {
                        6875366703253427621 => {
                            symt_get_address(sym, &raw mut (*sym_info).Address);
                            (*sym_info).Register = 0 as ULONG;
                        }
                        _ => {}
                    }
                    current_block_70 = 8464383504555462953;
                }
                9 => {
                    (*sym_info).Flags |= SYMFLAG_VALUEPRESENT as ULONG;
                    match (*data).u.value.n1.n2.vt as ::core::ffi::c_int {
                        VT_I4 => {
                            (*sym_info).Value = (*data).u.value.n1.n2.n3.lVal as ULONG as ULONG64;
                        }
                        VT_I2 => {
                            (*sym_info).Value =
                                (*data).u.value.n1.n2.n3.iVal as LONG_PTR as ULONG as ULONG64;
                        }
                        VT_I1 => {
                            (*sym_info).Value =
                                (*data).u.value.n1.n2.n3.cVal as LONG_PTR as ULONG as ULONG64;
                        }
                        VT_UI4 => {
                            (*sym_info).Value = (*data).u.value.n1.n2.n3.ulVal as ULONG64;
                        }
                        VT_UI2 => {
                            (*sym_info).Value = (*data).u.value.n1.n2.n3.uiVal as ULONG as ULONG64;
                        }
                        VT_UI1 => {
                            (*sym_info).Value = (*data).u.value.n1.n2.n3.bVal as ULONG as ULONG64;
                        }
                        x if x == (VT_I1 as i32 | VT_BYREF as i32) => {
                            (*sym_info).Value = (*data).u.value.n1.n2.n3.byref as DWORD_PTR as ULONG64;
                        }
                        VT_EMPTY => {
                            (*sym_info).Value = 0 as ULONG64;
                        }
                        _ => {
                            WINE_FIXME!("Unsupported variant type (%u)\n", (*data).u.value.n1.n2.vt as ::core::ffi::c_int);
                            (*sym_info).Value = 0 as ULONG64;
                        }
                    }
                    current_block_70 = 8464383504555462953;
                }
                _ => {
                    WINE_FIXME!("Unhandled kind (%u) in sym data\n", (*data).kind as ::core::ffi::c_uint);
                    current_block_70 = 8464383504555462953;
                }
            }
            match current_block_70 {
                5664143056893955969 => {
                    (*sym_info).Flags |= SYMFLAG_LOCAL as ULONG;
                    let mut loc: location = (*data).u.var;
                    if loc.kind() as ::core::ffi::c_int >= loc_user as ::core::ffi::c_int {
                        let mut i: ::core::ffi::c_uint = 0;
                        let mut modfmt: *mut module_format =
                            ::core::ptr::null_mut::<module_format>();
                        i = 0 as ::core::ffi::c_uint;
                        while i < DFI_LAST as ::core::ffi::c_uint {
                            modfmt = (*(*pair).effective).format_info[i as usize];
                            if !modfmt.is_null() && (*modfmt).loc_compute.is_some() {
                                (*modfmt).loc_compute.unwrap_unchecked()(
                                    (*pair).pcs,
                                    modfmt,
                                    func,
                                    &raw mut loc,
                                );
                                break;
                            } else {
                                i = i.wrapping_add(1);
                            }
                        }
                    }
                    match loc.kind() as ::core::ffi::c_int {
                        0 | 3 => {
                            (*sym_info).Flags |= SYMFLAG_REGISTER as ULONG;
                            (*sym_info).Register = loc.reg as ULONG;
                            (*sym_info).Address = 0 as ULONG64;
                        }
                        4 => {
                            (*sym_info).Flags |= SYMFLAG_REGREL as ULONG;
                            (*sym_info).Register = loc.reg as ULONG;
                            if loc.reg == CV_REG_NONE as ::core::ffi::c_uint
                                || (loc.reg as ::core::ffi::c_int)
                                    < 0 as ::core::ffi::c_int
                            {
                                WINE_FIXME!("suspicious register value %x\n", loc.reg);
                            }
                            (*sym_info).Address = loc.offset as ULONG64;
                        }
                        2 => {
                            (*sym_info).Flags |= SYMFLAG_VALUEPRESENT as ULONG;
                            (*sym_info).Value = loc.offset as ULONG64;
                        }
                        _ => {
                            WINE_FIXME!("Shouldn't happen (kind=%d), debug reader backend is broken\n", loc.kind() as ::core::ffi::c_int);
                            (0 as ::core::ffi::c_int != 0
                                || {
                                    _assert(
                                        b"0\0" as *const u8 as *const ::core::ffi::c_char,
                                        b"dll/win32/dbghelp/symbol.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        658 as ::core::ffi::c_uint,
                                    );
                                    0 as ::core::ffi::c_int != 0
                                }) as ::core::ffi::c_int;
                        }
                    }
                }
                _ => {}
            }
        }
        10 => {
            let mut pub_0: *const symt_public = sym as *const symt_public;
            if (*pub_0).is_function != 0 {
                (*sym_info).Flags |= SYMFLAG_PUBLIC_CODE as ULONG;
            } else {
                (*sym_info).Flags |= SYMFLAG_EXPORT as ULONG;
            }
            symt_get_address(sym, &raw mut (*sym_info).Address);
        }
        5 => {
            symt_get_address(sym, &raw mut (*sym_info).Address);
        }
        27 => {
            (*sym_info).Flags |= SYMFLAG_THUNK as ULONG;
            symt_get_address(sym, &raw mut (*sym_info).Address);
        }
        _ => {
            symt_get_address(sym, &raw mut (*sym_info).Address);
            (*sym_info).Register = 0 as ULONG;
        }
    }
    (*sym_info).Scope = 0 as ULONG;
    (*sym_info).Tag = (*sym).tag as ULONG;
    name = symt_get_name(sym);
    if (*sym_info).MaxNameLen != 0 {
        if (*sym).tag as ::core::ffi::c_uint
            != SymTagPublicSymbol as ::core::ffi::c_int as ::core::ffi::c_uint
            || dbghelp_options & SYMOPT_UNDNAME as ::core::ffi::c_uint == 0
            || {
                (*sym_info).NameLen = UnDecorateSymbolName(
                    name,
                    &raw mut (*sym_info).Name as *mut ::core::ffi::c_char,
                    (*sym_info).MaxNameLen as DWORD,
                    UNDNAME_NAME_ONLY as DWORD,
                ) as ULONG;
                (*sym_info).NameLen == 0 as ULONG
            }
        {
            (*sym_info).NameLen = (if strlen(name)
                < (*sym_info).MaxNameLen.wrapping_sub(1 as ULONG) as size_t
            {
                strlen(name)
            } else {
                (*sym_info).MaxNameLen.wrapping_sub(1 as ULONG) as size_t
            }) as ULONG;
            memcpy(
                &raw mut (*sym_info).Name as *mut CHAR as *mut ::core::ffi::c_void,
                name as *const ::core::ffi::c_void,
                (*sym_info).NameLen as size_t,
            );
            *(&raw mut (*sym_info).Name as *mut CHAR).offset((*sym_info).NameLen as isize) =
                '\0' as i32 as CHAR;
        }
    }
    if __wine_dbch_dbghelp_symt.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch_4: *mut __wine_debug_channel = &raw mut __wine_dbch_dbghelp_symt;
        let __dbcl_4: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_4 as u32,
            __dbch_4,
            b"dll/win32/dbghelp/symbol.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"symt_fill_sym_info\0" as *const u8 as *const ::core::ffi::c_char,
            739 as ::core::ffi::c_int,
            b"%p => %s %u %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
            &raw mut (*sym_info).Name as *mut CHAR,
            (*sym_info).Size,
            wine_dbgstr_longlong((*sym_info).Address as ULONGLONG),
        );
    }
}

unsafe extern "C" fn send_symbol(
    se: *const sym_enum,
    pair: *mut module_pair,
    func: *const symt_function,
    sym: *const symt,
) -> BOOL {
    symt_fill_sym_info(pair, func, sym, (*se).sym_info);
    if (*se).index != 0 && (*(*se).sym_info).Index != (*se).index {
        return FALSE;
    }
    if (*se).tag != 0 && (*(*se).sym_info).Tag != (*se).tag {
        return FALSE;
    }
    if (*se).addr != 0
        && !((*se).addr >= (*(*se).sym_info).Address
            && (*se).addr
                < (*(*se).sym_info)
                    .Address
                    .wrapping_add((*(*se).sym_info).Size as ULONG64))
    {
        return FALSE;
    }
    return ((*se).cb.unwrap_unchecked()(
        (*se).sym_info as PSYMBOL_INFO,
        (*(*se).sym_info).Size,
        (*se).user,
    ) == 0) as BOOL;
}

unsafe extern "C" fn symt_enum_module(
    pair: *mut module_pair,
    match_: *const WCHAR,
    se: *const sym_enum,
) -> BOOL {
    let mut ptr: *mut ::core::ffi::c_void = core::ptr::null_mut::<::core::ffi::c_void>();
    let mut sym: *mut symt_ht = core::ptr::null_mut::<symt_ht>();
    let mut hti: hash_table_iter = hash_table_iter {
        ht: core::ptr::null::<hash_table>(),
        element: core::ptr::null_mut::<hash_table_elt>(),
        index: 0,
        last: 0,
    };
    let mut nameW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = 0;
    hash_table_iter_init(
        core::ptr::addr_of_mut!((*(*pair).effective).ht_symbols),
        core::ptr::addr_of_mut!(hti),
        core::ptr::null::<::core::ffi::c_char>(),
    );
    loop {
        ptr = hash_table_iter_up(core::ptr::addr_of_mut!(hti));
        if ptr.is_null() {
            break;
        }
        sym = CONTAINING_RECORD!(ptr, symt_ht, hash_elt);
        nameW = symt_get_nameW(core::ptr::addr_of_mut!((*sym).symt));
        ret = SymMatchStringW(nameW as PCWSTR, match_ as PCWSTR, FALSE);
        HeapFree(GetProcessHeap(), 0 as DWORD, nameW as PVOID);
        if ret != 0 {
            (*(*se).sym_info).SizeOfStruct =
                core::mem::size_of::<SYMBOL_INFO>() as ULONG;
            (*(*se).sym_info).MaxNameLen = (core::mem::size_of::<[::core::ffi::c_char; 2088]>()
                as usize)
                .wrapping_sub(core::mem::size_of::<SYMBOL_INFO>() as usize)
                as ULONG;
            if send_symbol(
                se,
                pair,
                core::ptr::null::<symt_function>(),
                core::ptr::addr_of_mut!((*sym).symt),
            ) != 0
            {
                return TRUE;
            }
        }
    }
    return FALSE;
}

unsafe extern "C" fn where_to_insert(
    mut module: *mut module,
    mut high: ::core::ffi::c_uint,
    mut elt: *const symt_ht,
) -> ::core::ffi::c_uint {
    let mut low: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut mid: ::core::ffi::c_uint = high.wrapping_div(2 as ::core::ffi::c_uint);
    let mut addr: ULONG64 = 0;
    if high == 0 {
        return 0 as ::core::ffi::c_uint;
    }
    symt_get_address(&raw const (*elt).symt, &raw mut addr);
    loop {
        match cmp_sorttab_addr(module, mid as ::core::ffi::c_int, addr) {
            0 => return mid,
            -1 => {
                low = mid.wrapping_add(1 as ::core::ffi::c_uint);
            }
            1 => {
                high = mid;
            }
            _ => {}
        }
        mid = low.wrapping_add(
            high.wrapping_sub(low)
                .wrapping_div(2 as ::core::ffi::c_uint),
        );
        if !(low < high) {
            break;
        }
    }
    return mid;
}

unsafe extern "C" fn resort_symbols(module: *mut module) -> BOOL {
    let mut delta: ::core::ffi::c_int = 0;

    (*module).module.NumSyms = (*module).num_symbols as DWORD;
    if (*module).module.NumSyms == 0 {
        return FALSE;
    }

    /* we know that set from 0 up to num_sorttab is already sorted
     * so sort the remaining (new) symbols, and merge the two sets
     * (unless the first set is empty)
     */
    delta = (*module).num_symbols.wrapping_sub((*module).num_sorttab) as ::core::ffi::c_int;
    qsort(
        (*module)
            .addr_sorttab
            .offset((*module).num_sorttab as isize) as *mut *mut symt_ht
            as *mut ::core::ffi::c_void,
        delta as size_t,
        ::core::mem::size_of::<*mut symt_ht>() as size_t,
        Some(
            symt_cmp_addr
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );

    if (*module).num_sorttab != 0 {
        let mut i: ::core::ffi::c_int = 0;
        let mut ins_idx: ::core::ffi::c_int = (*module).num_sorttab as ::core::ffi::c_int;
        let mut prev_ins_idx: ::core::ffi::c_int = 0;
        static mut tmp: *mut *mut symt_ht =
            ::core::ptr::null::<*mut symt_ht>() as *mut *mut symt_ht;
        static mut num_tmp: ::core::ffi::c_uint = 0;

        if num_tmp < delta as ::core::ffi::c_uint {
            static mut new: *mut *mut symt_ht =
                ::core::ptr::null::<*mut symt_ht>() as *mut *mut symt_ht;
            if !tmp.is_null() {
                new = HeapReAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    tmp as PVOID,
                    (delta as SIZE_T).wrapping_mul(::core::mem::size_of::<*mut symt_ht>() as SIZE_T),
                ) as *mut *mut symt_ht;
            } else {
                new = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    (delta as SIZE_T).wrapping_mul(::core::mem::size_of::<*mut symt_ht>() as SIZE_T),
                ) as *mut *mut symt_ht;
            }
            if new.is_null() {
                (*module).num_sorttab = 0 as ::core::ffi::c_uint;
                return resort_symbols(module);
            }
            tmp = new;
            num_tmp = delta as ::core::ffi::c_uint;
        }

        memcpy(
            tmp as *mut ::core::ffi::c_void,
            (*module)
                .addr_sorttab
                .offset((*module).num_sorttab as isize) as *mut *mut symt_ht
                as *const ::core::ffi::c_void,
            (delta as size_t).wrapping_mul(::core::mem::size_of::<*mut symt_ht>() as size_t),
        );
        qsort(
            tmp as *mut ::core::ffi::c_void,
            delta as size_t,
            ::core::mem::size_of::<*mut symt_ht>() as size_t,
            Some(
                symt_cmp_addr
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        );

        i = delta - 1 as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            prev_ins_idx = ins_idx;
            ins_idx = where_to_insert(
                module,
                ins_idx as ::core::ffi::c_uint,
                *tmp.offset(i as isize),
            ) as ::core::ffi::c_int;
            memmove(
                (*module)
                    .addr_sorttab
                    .offset((ins_idx + i + 1 as ::core::ffi::c_int) as isize)
                    as *mut *mut symt_ht as *mut ::core::ffi::c_void,
                (*module).addr_sorttab.offset(ins_idx as isize) as *mut *mut symt_ht
                    as *const ::core::ffi::c_void,
                ((prev_ins_idx - ins_idx) as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut symt_ht>() as size_t),
            );
            *(*module).addr_sorttab.offset((ins_idx + i) as isize) = *tmp.offset(i as isize);
            i -= 1;
        }
    }

    (*module).num_sorttab = (*module).num_symbols;
    (*module).sortlist_valid = TRUE as BOOL;
    return (*module).sortlist_valid;
}

unsafe extern "C" fn symt_get_length(module: *mut module, symt: *const symt, size: *mut ULONG64) {
    let mut type_index: DWORD = 0;
    if symt_get_info(
        module,
        symt,
        TI_GET_LENGTH,
        size as *mut ::core::ffi::c_void,
    ) != 0
        && *size != 0
    {
        return;
    }
    if symt_get_info(
        module,
        symt,
        TI_GET_TYPE,
        core::ptr::addr_of_mut!(type_index) as *mut ::core::ffi::c_void,
    ) != 0
        && symt_get_info(
            module,
            symt_index2ptr(module, type_index),
            TI_GET_LENGTH,
            size as *mut ::core::ffi::c_void,
        ) != 0
    {
        return;
    }
    *size = 0x1000 as ULONG64; /* arbitrary value */
}

unsafe extern "C" fn symt_get_best_at(mut module: *mut module, mut idx_sorttab: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut ref_addr: ULONG64 = 0;
    let mut idx_sorttab_orig: ::core::ffi::c_int = idx_sorttab;
    if (**(*module).addr_sorttab.offset(idx_sorttab as isize))
        .symt
        .tag as ::core::ffi::c_uint
        == SymTagPublicSymbol as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        symt_get_address(
            core::ptr::addr_of_mut!((**(*module).addr_sorttab.offset(idx_sorttab as isize)).symt),
            core::ptr::addr_of_mut!(ref_addr),
        );
        while idx_sorttab > 0
            && (**(*module).addr_sorttab.offset(idx_sorttab as isize))
                .symt
                .tag as ::core::ffi::c_uint
                == SymTagPublicSymbol as ::core::ffi::c_int as ::core::ffi::c_uint
            && cmp_sorttab_addr(module, idx_sorttab - 1, ref_addr) == 0
        {
            idx_sorttab -= 1;
        }
        if (**(*module).addr_sorttab.offset(idx_sorttab as isize))
            .symt
            .tag as ::core::ffi::c_uint
            == SymTagPublicSymbol as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            idx_sorttab = idx_sorttab_orig;
            while (idx_sorttab as ::core::ffi::c_uint)
                < (*module).num_sorttab.wrapping_sub(1)
                && (**(*module).addr_sorttab.offset(idx_sorttab as isize))
                    .symt
                    .tag as ::core::ffi::c_uint
                    == SymTagPublicSymbol as ::core::ffi::c_int as ::core::ffi::c_uint
                && cmp_sorttab_addr(module, idx_sorttab + 1, ref_addr) == 0
            {
                idx_sorttab += 1;
            }
        }
        /* if no better symbol was found restore the original */
        if (**(*module).addr_sorttab.offset(idx_sorttab as isize))
            .symt
            .tag as ::core::ffi::c_uint
            == SymTagPublicSymbol as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            idx_sorttab = idx_sorttab_orig;
        }
    }
    return idx_sorttab;
}
#[no_mangle]
pub unsafe extern "C" fn symt_find_nearest(module: *mut module, addr: DWORD_PTR) -> *mut symt_ht {
    let mut mid: i32;
    let mut high: i32;
    let mut low: i32;
    let mut ref_addr: ULONG64 = 0;
    let mut ref_size: ULONG64 = 0;

    if (*module).sortlist_valid == 0 || (*module).addr_sorttab.is_null() {
        if resort_symbols(module) == 0 {
            return core::ptr::null_mut();
        }
    }

    /*
     * Binary search to find closest symbol.
     */
    low = 0 as i32;
    high = (*module).num_sorttab as i32;

    symt_get_address(
        core::ptr::addr_of_mut!((**(*module).addr_sorttab.offset(0 as isize)).symt),
        core::ptr::addr_of_mut!(ref_addr),
    );
    if (addr as ULONG64) <= ref_addr {
        low = symt_get_best_at(module, 0 as i32);
        return *(*module).addr_sorttab.offset(low as isize);
    }

    if high != 0 {
        symt_get_address(
            core::ptr::addr_of_mut!((**(*module).addr_sorttab.offset((high - 1) as isize)).symt),
            core::ptr::addr_of_mut!(ref_addr),
        );
        symt_get_length(
            module,
            core::ptr::addr_of_mut!((**(*module).addr_sorttab.offset((high - 1) as isize)).symt),
            core::ptr::addr_of_mut!(ref_size),
        );
        if (addr as ULONG64) >= ref_addr.wrapping_add(ref_size) {
            return core::ptr::null_mut();
        }
    }

    while high > low + 1 as i32 {
        mid = (high + low) / 2 as i32;
        if cmp_sorttab_addr(module, mid, addr as ULONG64) < 0 as i32 {
            low = mid;
        } else {
            high = mid;
        }
    }
    if low != high
        && high as u32 != (*module).num_sorttab
        && cmp_sorttab_addr(module, high, addr as ULONG64) <= 0 as i32
    {
        low = high;
    }

    /* If found symbol is a public symbol, check if there are any other entries that
     * might also have the same address, but would get better information
     */
    low = symt_get_best_at(module, low);

    return *(*module).addr_sorttab.offset(low as isize);
}

unsafe extern "C" fn symt_enum_locals_helper(
    mut pair: *mut module_pair,
    mut match_0: *const WCHAR,
    mut se: *const sym_enum,
    mut func: *mut symt_function,
    mut v: *const vector,
) -> BOOL {
    let mut lsym: *mut symt = core::ptr::null_mut::<symt>();
    let mut pc: DWORD = (*(*pair).pcs).ctx_frame.InstructionOffset as DWORD;
    let mut i: core::ffi::c_uint = 0 as core::ffi::c_uint;
    let mut nameW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = 0;
    while i < vector_length(v) {
        lsym = *(vector_at(v, i) as *mut *mut symt);
        match (*lsym).tag as core::ffi::c_uint {
            6 => {
                let mut block: *mut symt_block = lsym as *mut symt_block;
                if !((pc as ULONG_PTR) < (*block).address
                    || (*block).address.wrapping_add((*block).size) <= pc as ULONG_PTR)
                {
                    if symt_enum_locals_helper(pair, match_0, se, func, &raw mut (*block).vchildren)
                        == 0
                    {
                        return FALSE as BOOL;
                    }
                }
            }
            7 => {
                nameW = symt_get_nameW(lsym);
                ret = SymMatchStringW(
                    nameW as PCWSTR,
                    match_0 as PCWSTR,
                    (dbghelp_options & SYMOPT_CASE_INSENSITIVE as core::ffi::c_uint == 0)
                        as core::ffi::c_int,
                );
                HeapFree(GetProcessHeap(), 0 as DWORD, nameW as PVOID);
                if ret != 0 {
                    if send_symbol(se, pair, func, lsym) != 0 {
                        return FALSE as BOOL;
                    }
                }
            }
            9 | 21 | 22 | 26 => {}
            _ => {
                FIXME!("Unknown type: %u (%x)\n", (*lsym).tag, (*lsym).tag);
                assert!(false);
            }
        }
        i = i.wrapping_add(1);
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn symt_enum_locals(pcs: *mut process, mask: *const WCHAR, se: *const sym_enum) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: core::ptr::null_mut(),
        requested: core::ptr::null_mut(),
        effective: core::ptr::null_mut(),
    };
    let mut sym: *mut symt_ht = core::ptr::null_mut();
    let mut pc: DWORD_PTR = (*pcs).ctx_frame.InstructionOffset as DWORD_PTR;

    (*(*se).sym_info).SizeOfStruct = core::mem::size_of::<SYMBOL_INFO>() as ULONG;
    (*(*se).sym_info).MaxNameLen = (core::mem::size_of_val(&(*se).buffer) as usize)
        .wrapping_sub(core::mem::size_of::<SYMBOL_INFO>() as usize) as ULONG;

    pair.pcs = pcs;
    pair.requested = module_find_by_addr(pair.pcs, pc as DWORD64, DMT_UNKNOWN);
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        return FALSE;
    }
    sym = symt_find_nearest(pair.effective, pc);
    if sym.is_null() {
        return FALSE;
    }

    if (*sym).symt.tag as core::ffi::c_uint == SymTagFunction as core::ffi::c_uint {
        return symt_enum_locals_helper(
            core::ptr::addr_of_mut!(pair),
            if !mask.is_null() {
                mask
            } else {
                core::ptr::addr_of!(starW) as *const WCHAR
            },
            se,
            sym as *mut symt_function,
            core::ptr::addr_of_mut!((*(sym as *mut symt_function)).vchildren),
        );
    }
    return FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn copy_symbolW(siw: *mut SYMBOL_INFOW, si: *const SYMBOL_INFO) {
    (*siw).SizeOfStruct = (*si).SizeOfStruct;
    (*siw).TypeIndex = (*si).TypeIndex;
    (*siw).Reserved[0] = (*si).Reserved[0];
    (*siw).Reserved[1] = (*si).Reserved[1];
    (*siw).Index = (*si).Index;
    (*siw).Size = (*si).Size;
    (*siw).ModBase = (*si).ModBase;
    (*siw).Flags = (*si).Flags;
    (*siw).Value = (*si).Value;
    (*siw).Address = (*si).Address;
    (*siw).Register = (*si).Register;
    (*siw).Scope = (*si).Scope;
    (*siw).Tag = (*si).Tag;
    (*siw).NameLen = (*si).NameLen;
    (*siw).MaxNameLen = (*si).MaxNameLen;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of!((*si).Name) as LPCSTR,
        -(1 as c_int),
        core::ptr::addr_of_mut!((*siw).Name) as LPWSTR,
        (*siw).MaxNameLen as c_int,
    );
}

unsafe extern "C" fn sym_enum(
    mut hProcess: HANDLE,
    mut BaseOfDll: ULONG64,
    mut Mask: PCWSTR,
    mut se: *const sym_enum,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: ::core::ptr::null_mut::<process>(),
        requested: ::core::ptr::null_mut::<module>(),
        effective: ::core::ptr::null_mut::<module>(),
    };
    let mut bang: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut mod_0: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }
    if BaseOfDll == 0 as ULONG64 {
        if Mask.is_null() || {
            bang = wcschr(Mask as *const wchar_t, '!' as i32 as wchar_t);
            bang.is_null()
        } {
            return symt_enum_locals(pair.pcs, Mask as *const WCHAR, se);
        }
        if bang == Mask {
            return FALSE;
        }
        mod_0 = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            ((bang.offset_from(Mask) as ::core::ffi::c_longlong
                + 1 as ::core::ffi::c_longlong) as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if mod_0.is_null() {
            return FALSE;
        }
        memcpy(
            mod_0 as *mut ::core::ffi::c_void,
            Mask as *const ::core::ffi::c_void,
            (bang.offset_from(Mask) as ::core::ffi::c_longlong as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        *mod_0.offset(bang.offset_from(Mask) as ::core::ffi::c_longlong as isize) =
            0 as WCHAR;
        pair.requested = (*pair.pcs).lmodules;
        while !pair.requested.is_null() {
            if (*pair.requested).type_() as ::core::ffi::c_int
                == DMT_PE as ::core::ffi::c_int
                && module_get_debug(&raw mut pair) != 0
            {
                if SymMatchStringW(
                    &raw mut (*pair.requested).module.ModuleName as *mut WCHAR as PCWSTR,
                    mod_0 as PCWSTR,
                    FALSE,
                ) != 0
                    && symt_enum_module(
                        &raw mut pair,
                        bang.offset(1 as isize),
                        se,
                    ) != 0
                {
                    break;
                }
            }
            pair.requested = (*pair.requested).next;
        }
        if pair.requested.is_null() && dbghelp_opt_native != 0 {
            pair.requested = (*pair.pcs).lmodules;
            while !pair.requested.is_null() {
                if ((*pair.requested).type_() as ::core::ffi::c_int
                    == DMT_ELF as ::core::ffi::c_int
                    || (*pair.requested).type_() as ::core::ffi::c_int
                        == DMT_MACHO as ::core::ffi::c_int)
                    && module_get_containee(pair.pcs, pair.requested).is_null()
                    && module_get_debug(&raw mut pair) != 0
                {
                    if SymMatchStringW(
                        &raw mut (*pair.requested).module.ModuleName as *mut WCHAR as PCWSTR,
                        mod_0 as PCWSTR,
                        FALSE,
                    ) != 0
                        && symt_enum_module(
                            &raw mut pair,
                            bang.offset(1 as isize),
                            se,
                        ) != 0
                    {
                        break;
                    }
                }
                pair.requested = (*pair.requested).next;
            }
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            mod_0 as PVOID,
        );
        return TRUE;
    }
    pair.requested = module_find_by_addr(
        pair.pcs,
        BaseOfDll as DWORD64,
        DMT_UNKNOWN,
    );
    if module_get_debug(&raw mut pair) == 0 {
        return FALSE;
    }

    /* we always ignore module name from Mask when BaseOfDll is defined */
    if !Mask.is_null() && {
        bang = wcschr(Mask as *const wchar_t, '!' as i32 as wchar_t);
        !bang.is_null()
    } {
        if bang == Mask {
            return FALSE;
        }
        Mask = bang.offset(1 as isize) as PCWSTR;
    }

    symt_enum_module(
        &raw mut pair,
        if !Mask.is_null() {
            Mask as *const WCHAR
        } else {
            &raw const starW as *const WCHAR
        },
        se,
    );

    return TRUE;
}

unsafe extern "C" fn doSymEnumSymbols(
    mut hProcess: HANDLE,
    mut BaseOfDll: ULONG64,
    mut Mask: PCWSTR,
    mut EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACK,
    mut UserContext: PVOID,
) -> BOOL {
    let mut se: sym_enum = sym_enum {
        cb: None,
        user: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        sym_info: ::core::ptr::null_mut::<SYMBOL_INFO>(),
        index: 0,
        tag: 0,
        addr: 0,
        buffer: [0; 2088],
    };
    se.cb = EnumSymbolsCallback;
    se.user = UserContext;
    se.index = 0 as DWORD;
    se.tag = 0 as DWORD;
    se.addr = 0 as DWORD64;
    se.sym_info =
        core::ptr::addr_of_mut!(se.buffer) as *mut ::core::ffi::c_char as PSYMBOL_INFO as *mut SYMBOL_INFO;
    return sym_enum(hProcess, BaseOfDll, Mask, core::ptr::addr_of_mut!(se));
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSymbols(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    Mask: PCSTR,
    EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut maskW: PWSTR = core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("(%p %s %s %p %p)\n", hProcess, wine_dbgstr_longlong(BaseOfDll as ULONGLONG), debugstr_a(Mask as *const core::ffi::c_char), EnumSymbolsCallback, UserContext);
    if !Mask.is_null() {
        let mut sz: DWORD = MultiByteToWideChar(
            CP_ACP,
            0,
            Mask as LPCSTR,
            -1,
            core::ptr::null_mut::<WCHAR>(),
            0,
        ) as DWORD;
        maskW = HeapAlloc(
            GetProcessHeap(),
            0,
            (sz as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as PWSTR;
        if maskW.is_null() {
            return FALSE;
        }
        MultiByteToWideChar(
            CP_ACP,
            0,
            Mask as LPCSTR,
            -1,
            maskW as LPWSTR,
            sz as i32,
        );
    }
    ret = doSymEnumSymbols(
        hProcess,
        BaseOfDll,
        maskW as PCWSTR,
        EnumSymbolsCallback,
        UserContext,
    );
    HeapFree(
        GetProcessHeap(),
        0,
        maskW as PVOID,
    );
    return ret;
}

unsafe extern "system" fn sym_enumW(si: PSYMBOL_INFO, size: ULONG, ctx: PVOID) -> BOOL {
    let mut sew: *mut sym_enumW = ctx as *mut sym_enumW;

    copy_symbolW(
        (*sew).sym_info as *mut SYMBOL_INFOW,
        si as *const SYMBOL_INFO,
    );

    return (*sew).cb.unwrap_unchecked()(
        (*sew).sym_info,
        size,
        (*sew).ctx as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSymbolsW(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    Mask: PCWSTR,
    EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACKW,
    UserContext: PVOID,
) -> BOOL {
    let mut sew: sym_enumW = sym_enumW {
        cb: None,
        ctx: core::ptr::null_mut::<core::ffi::c_void>(),
        sym_info: core::ptr::null_mut::<_SYMBOL_INFOW>(),
        buffer: [0; 2088],
    };
    sew.ctx = UserContext as *mut core::ffi::c_void;
    sew.cb = EnumSymbolsCallback;
    sew.sym_info = core::ptr::addr_of_mut!(sew.buffer) as *mut core::ffi::c_char as PSYMBOL_INFOW;
    return doSymEnumSymbols(
        hProcess,
        BaseOfDll,
        Mask,
        Some(sym_enumW as unsafe extern "system" fn(PSYMBOL_INFO, ULONG, PVOID) -> BOOL),
        core::ptr::addr_of_mut!(sew) as PVOID,
    );
}

unsafe extern "system" fn sym_enumerate_cb(
    syminfo: PSYMBOL_INFO,
    size: ULONG,
    ctx: *mut ::core::ffi::c_void,
) -> BOOL {
    let mut se: *mut sym_enumerate = ctx as *mut sym_enumerate;
    return ((*se).cb.unwrap_unchecked())(
        &raw mut (*syminfo).Name as *mut CHAR as PCSTR,
        (*syminfo).Address as ULONG,
        (*syminfo).Size,
        (*se).ctx as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumerateSymbols(
    hProcess: HANDLE,
    BaseOfDll: DWORD,
    EnumSymbolsCallback: PSYM_ENUMSYMBOLS_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    let mut se: sym_enumerate = core::mem::zeroed();

    se.ctx = UserContext;
    se.cb = EnumSymbolsCallback;

    return SymEnumSymbols(
        hProcess,
        BaseOfDll as DWORD64,
        core::ptr::null::<CHAR>(),
        Some(sym_enumerate_cb as unsafe extern "system" fn(PSYMBOL_INFO, ULONG, PVOID) -> BOOL),
        &mut se as *mut sym_enumerate as PVOID,
    );
}
unsafe extern "system" fn sym_enumerate_cb64(
    mut syminfo: PSYMBOL_INFO,
    mut size: ULONG,
    mut ctx: *mut core::ffi::c_void,
) -> BOOL {
    let mut se: *mut sym_enumerate64 = ctx as *mut sym_enumerate64;
    return ((*se).cb.unwrap_unchecked())(
        core::ptr::addr_of_mut!((*syminfo).Name) as *mut CHAR as PCSTR,
        (*syminfo).Address as DWORD64,
        (*syminfo).Size,
        (*se).ctx as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumerateSymbols64(
    hProcess: HANDLE,
    BaseOfDll: DWORD64,
    EnumSymbolsCallback: PSYM_ENUMSYMBOLS_CALLBACK64,
    UserContext: PVOID,
) -> BOOL {
    let mut se: sym_enumerate64 = core::mem::zeroed();

    se.ctx = UserContext;
    se.cb = EnumSymbolsCallback;

    return SymEnumSymbols(
        hProcess,
        BaseOfDll,
        core::ptr::null_mut(),
        Some(sym_enumerate_cb64 as unsafe extern "system" fn(PSYMBOL_INFO, ULONG, PVOID) -> BOOL),
        &mut se as *mut sym_enumerate64 as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymFromAddr(
    hProcess: HANDLE,
    Address: DWORD64,
    Displacement: *mut DWORD64,
    Symbol: PSYMBOL_INFO,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: core::ptr::null_mut::<process>(),
        requested: core::ptr::null_mut::<module>(),
        effective: core::ptr::null_mut::<module>(),
    };
    let mut sym: *mut symt_ht = core::ptr::null_mut::<symt_ht>();

    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }
    pair.requested = module_find_by_addr(pair.pcs, Address, DMT_UNKNOWN);
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        return FALSE;
    }
    sym = symt_find_nearest(pair.effective, Address as DWORD_PTR);
    if sym.is_null() {
        return FALSE;
    }

    symt_fill_sym_info(
        core::ptr::addr_of_mut!(pair),
        core::ptr::null::<symt_function>(),
        core::ptr::addr_of_mut!((*sym).symt),
        Symbol as *mut SYMBOL_INFO,
    );
    if !Displacement.is_null() {
        *Displacement = (if Address >= (*Symbol).Address {
            (Address as ::core::ffi::c_ulonglong)
                .wrapping_sub((*Symbol).Address as ::core::ffi::c_ulonglong)
        } else {
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong
        }) as DWORD64;
    }
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymFromAddrW(
    hProcess: HANDLE,
    Address: DWORD64,
    Displacement: *mut DWORD64,
    Symbol: PSYMBOL_INFOW,
) -> BOOL {
    let mut si: PSYMBOL_INFO = core::ptr::null_mut();
    let mut len: u32;
    let mut ret: BOOL;

    len = (core::mem::size_of::<SYMBOL_INFO>() as u32)
        .wrapping_add((*Symbol).MaxNameLen.wrapping_mul(core::mem::size_of::<WCHAR>() as u32));
    si = HeapAlloc(GetProcessHeap(), 0, len as SIZE_T) as PSYMBOL_INFO;
    if si.is_null() {
        return FALSE;
    }

    (*si).SizeOfStruct = core::mem::size_of::<SYMBOL_INFO>() as ULONG;
    (*si).MaxNameLen = (*Symbol).MaxNameLen;
    ret = SymFromAddr(hProcess, Address, Displacement, si);
    if ret != 0 {
        copy_symbolW(Symbol, si as *const SYMBOL_INFO);
    }
    HeapFree(GetProcessHeap(), 0, si as PVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymFromAddr(
    hProcess: HANDLE,
    Address: DWORD,
    Displacement: PDWORD,
    Symbol: PIMAGEHLP_SYMBOL,
) -> BOOL {
    let mut buffer: [u8; core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize] =
        [0u8; core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize];
    let mut si: *mut SYMBOL_INFO = buffer.as_mut_ptr() as *mut SYMBOL_INFO;
    let mut len: size_t = 0;
    let mut Displacement64: DWORD64 = 0;

    if ((*Symbol).SizeOfStruct as usize) < core::mem::size_of::<IMAGEHLP_SYMBOL>() {
        return FALSE;
    }
    (*si).SizeOfStruct = core::mem::size_of::<SYMBOL_INFO>() as ULONG;
    (*si).MaxNameLen = MAX_SYM_NAME as ULONG;
    let mut Displacement64: DWORD64 = 0; // C: DWORD64 Displacement, read by SymFromAddr
    if SymFromAddr(
        hProcess,
        Address as DWORD64,
        core::ptr::addr_of_mut!(Displacement64),
        si as PSYMBOL_INFO,
    ) == 0
    {
        return FALSE;
    }

    if !Displacement.is_null() {
        *Displacement = Displacement64 as DWORD;
    }
    (*Symbol).Address = (*si).Address as DWORD;
    (*Symbol).Size = (*si).Size as DWORD;
    (*Symbol).Flags = (*si).Flags as DWORD;
    len = min!((*Symbol).MaxNameLength as size_t, (*si).MaxNameLen as size_t) as size_t;
    lstrcpynA(
        core::ptr::addr_of_mut!((*Symbol).Name) as LPSTR,
        core::ptr::addr_of_mut!((*si).Name) as *mut CHAR as LPCSTR,
        len as core::ffi::c_int,
    );
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymFromAddr64(
    hProcess: HANDLE,
    Address: DWORD64,
    Displacement: PDWORD64,
    Symbol: PIMAGEHLP_SYMBOL64,
) -> BOOL {
    let mut buffer: [c_char; core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize] =
        [0; core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize];
    let mut si: *mut SYMBOL_INFO =
        core::ptr::addr_of_mut!(buffer) as *mut SYMBOL_INFO;
    let mut len: size_t;
    let mut Displacement64: DWORD64 = 0;

    if ((*Symbol).SizeOfStruct as usize) < core::mem::size_of::<IMAGEHLP_SYMBOL64>() {
        return FALSE;
    }
    (*si).SizeOfStruct = core::mem::size_of::<SYMBOL_INFO>() as ULONG;
    (*si).MaxNameLen = MAX_SYM_NAME;
    if SymFromAddr(
        hProcess,
        Address,
        core::ptr::addr_of_mut!(Displacement64),
        si as PSYMBOL_INFO,
    ) == 0
    {
        return FALSE;
    }

    if !Displacement.is_null() {
        *Displacement = Displacement64;
    }
    (*Symbol).Address = (*si).Address;
    (*Symbol).Size = (*si).Size;
    (*Symbol).Flags = (*si).Flags;
    len = min!((*Symbol).MaxNameLength as size_t, (*si).MaxNameLen as size_t);
    lstrcpynA(
        core::ptr::addr_of_mut!((*Symbol).Name) as LPSTR,
        core::ptr::addr_of_mut!((*si).Name) as LPCSTR,
        len as c_int,
    );
    return TRUE;
}

unsafe extern "C" fn find_name(
    mut pcs: *mut process,
    mut module: *mut module,
    mut name: *const ::core::ffi::c_char,
    mut symbol: *mut SYMBOL_INFO,
) -> BOOL {
    let mut hti: hash_table_iter = core::mem::zeroed();
    let mut ptr: *mut ::core::ffi::c_void = core::ptr::null_mut::<::core::ffi::c_void>();
    let mut sym: *mut symt_ht = core::ptr::null_mut::<symt_ht>();
    let mut pair: module_pair = core::mem::zeroed();

    pair.pcs = pcs;
    pair.requested = module;
    if pair.requested.is_null() {
        return FALSE;
    }
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        return FALSE;
    }

    hash_table_iter_init(
        core::ptr::addr_of_mut!((*pair.effective).ht_symbols),
        core::ptr::addr_of_mut!(hti),
        name,
    );
    loop {
        ptr = hash_table_iter_up(core::ptr::addr_of_mut!(hti));
        if ptr.is_null() {
            break;
        }
        sym = (ptr as ULONG_PTR)
            .wrapping_sub(core::mem::offset_of!(symt_ht, hash_elt) as ULONG_PTR)
            as *mut symt_ht;
        if strcmp((*sym).hash_elt.name, name) == 0 {
            symt_fill_sym_info(
                core::ptr::addr_of_mut!(pair),
                core::ptr::null::<symt_function>(),
                core::ptr::addr_of_mut!((*sym).symt),
                symbol,
            );
            return TRUE;
        }
    }
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymFromName(hProcess: HANDLE, Name: PCSTR, Symbol: PSYMBOL_INFO) -> BOOL {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    let mut module: *mut module = core::ptr::null_mut::<module>();
    let mut name: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
    WINE_TRACE!("(%p, %s, %p)\n", hProcess, Name, Symbol);
    if pcs.is_null() {
        return FALSE;
    }
    if ((*Symbol).SizeOfStruct as usize) < core::mem::size_of::<SYMBOL_INFO>() as usize {
        return FALSE;
    }
    name = strchr(Name as *const core::ffi::c_char, '!' as core::ffi::c_int);
    if !name.is_null() {
        let mut tmp: [core::ffi::c_char; 128] = [0; 128];
        assert!(
            (name.offset_from(Name as *const core::ffi::c_char) as core::ffi::c_longlong as usize)
                < core::mem::size_of::<[core::ffi::c_char; 128]>() as usize,
        );
        memcpy(
            &raw mut tmp as *mut core::ffi::c_char as *mut core::ffi::c_void,
            Name as *const core::ffi::c_void,
            name.offset_from(Name as *const core::ffi::c_char) as core::ffi::c_longlong as usize,
        );
        tmp[name.offset_from(Name as *const core::ffi::c_char) as core::ffi::c_longlong as usize] =
            0 as core::ffi::c_char;
        module = module_find_by_nameA(pcs, &raw mut tmp as *mut core::ffi::c_char);
        return find_name(
            pcs,
            module,
            name.offset(1 as isize),
            Symbol,
        );
    }
    module = (*pcs).lmodules;
    while !module.is_null() {
        if (*module).type_() as core::ffi::c_int == DMT_PE as core::ffi::c_int
            && find_name(pcs, module, Name, Symbol) != 0
        {
            return TRUE;
        }
        module = (*module).next;
    }
    /* not found in PE modules, retry on the ELF ones
     */
    if dbghelp_opt_native != 0 {
        module = (*pcs).lmodules;
        while !module.is_null() {
            if ((*module).type_() as core::ffi::c_int == DMT_ELF as core::ffi::c_int
                || (*module).type_() as core::ffi::c_int == DMT_MACHO as core::ffi::c_int)
                && module_get_containee(pcs, module).is_null()
                && find_name(pcs, module, Name, Symbol) != 0
            {
                return TRUE;
            }
            module = (*module).next;
        }
    }
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymFromName64(hProcess: HANDLE, Name: PCSTR, Symbol: PIMAGEHLP_SYMBOL64) -> BOOL {
    let mut buffer: [::core::ffi::c_char; ::core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize] = [0; ::core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize];
    let mut si: *mut SYMBOL_INFO = &raw mut buffer as *mut ::core::ffi::c_char as *mut SYMBOL_INFO;
    let mut len: size_t = 0;

    if ((*Symbol).SizeOfStruct as usize) < ::core::mem::size_of::<IMAGEHLP_SYMBOL64>() as usize {
        return FALSE;
    }
    (*si).SizeOfStruct = ::core::mem::size_of::<SYMBOL_INFO>() as ULONG;
    (*si).MaxNameLen = MAX_SYM_NAME as ULONG;
    if SymFromName(hProcess, Name, si as PSYMBOL_INFO) == 0 {
        return FALSE;
    }

    (*Symbol).Address = (*si).Address as DWORD64;
    (*Symbol).Size = (*si).Size as DWORD;
    (*Symbol).Flags = (*si).Flags as DWORD;
    len = min!((*Symbol).MaxNameLength as size_t, (*si).MaxNameLen as size_t) as size_t;
    lstrcpynA(
        ::core::ptr::addr_of_mut!((*Symbol).Name) as LPSTR,
        ::core::ptr::addr_of_mut!((*si).Name) as *mut CHAR as LPCSTR,
        len as ::core::ffi::c_int,
    );
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymFromName(hProcess: HANDLE, Name: PCSTR, Symbol: PIMAGEHLP_SYMBOL) -> BOOL {
    let mut buffer: [::core::ffi::c_char; core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize] = [0; core::mem::size_of::<SYMBOL_INFO>() + MAX_SYM_NAME as usize];
    let mut si: *mut SYMBOL_INFO = buffer.as_mut_ptr() as *mut SYMBOL_INFO;
    let mut len: usize;

    if ((*Symbol).SizeOfStruct as usize) < core::mem::size_of::<IMAGEHLP_SYMBOL>() {
        return FALSE;
    }
    (*si).SizeOfStruct = core::mem::size_of::<SYMBOL_INFO>() as ULONG;
    (*si).MaxNameLen = MAX_SYM_NAME;
    if SymFromName(hProcess, Name, si as PSYMBOL_INFO) == 0 {
        return FALSE;
    }

    (*Symbol).Address = (*si).Address as DWORD;
    (*Symbol).Size = (*si).Size as DWORD;
    (*Symbol).Flags = (*si).Flags as DWORD;
    len = min!((*Symbol).MaxNameLength as ULONG, (*si).MaxNameLen) as usize;
    lstrcpynA(
        core::ptr::addr_of_mut!((*Symbol).Name) as LPSTR,
        core::ptr::addr_of_mut!((*si).Name) as *mut CHAR as LPCSTR,
        len as ::core::ffi::c_int,
    );
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn symt_fill_func_line_info(
    module: *const module,
    func: *const symt_function,
    addr: DWORD64,
    line: *mut IMAGEHLP_LINE64,
) -> BOOL {
    let mut dli: *mut line_info = ::core::ptr::null_mut::<line_info>();
    let mut found: BOOL = FALSE;
    let mut i: ::core::ffi::c_int = 0;
    assert!(
        (*func).symt.tag as ::core::ffi::c_uint == SymTagFunction as ::core::ffi::c_int as ::core::ffi::c_uint
    );
    i = vector_length(&raw const (*func).vlines).wrapping_sub(1 as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        dli = vector_at(&raw const (*func).vlines, i as ::core::ffi::c_uint) as *mut line_info;
        if (*dli).is_source_file() == 0 {
            if !(found != 0 || ((*dli).u.pc_offset as DWORD64) > addr) {
                (*line).LineNumber = (*dli).line_number as DWORD;
                (*line).Address = (*dli).u.pc_offset as DWORD64;
                (*line).Key = dli as PVOID;
                found = TRUE;
            }
        } else if found != 0 {
            if dbghelp_opt_native != 0 {
                (*line).FileName =
                    source_get(module, (*dli).u.source_file) as *mut ::core::ffi::c_char as PCHAR;
            } else {
                let mut dospath: *mut WCHAR = wine_get_dos_file_name(
                    source_get(module, (*dli).u.source_file) as LPCSTR,
                );
                let mut len: DWORD = WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    dospath as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    ::core::ptr::null_mut::<CHAR>(),
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                ) as DWORD;
                (*line).FileName = fetch_buffer((*module).process, len as ::core::ffi::c_uint) as PCHAR;
                WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    dospath as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    (*line).FileName as LPSTR,
                    len as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
                HeapFree(
                    GetProcessHeap(),
                    0 as DWORD,
                    dospath as PVOID,
                );
            }
            return TRUE;
        }
        i -= 1;
    }
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymNext64(mut hProcess: HANDLE, mut Symbol: PIMAGEHLP_SYMBOL64) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymNext(hProcess: HANDLE, Symbol: PIMAGEHLP_SYMBOL) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymPrev64(hProcess: HANDLE, Symbol: PIMAGEHLP_SYMBOL64) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymPrev(hProcess: HANDLE, Symbol: PIMAGEHLP_SYMBOL) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return FALSE;
}

unsafe extern "C" fn copy_line_64_from_32(l64: *mut IMAGEHLP_LINE64, l32: *const IMAGEHLP_LINE) {
    (*l64).Key = (*l32).Key;
    (*l64).LineNumber = (*l32).LineNumber;
    (*l64).FileName = (*l32).FileName;
    (*l64).Address = (*l32).Address as DWORD64;
}

unsafe extern "C" fn copy_line_W64_from_64(
    mut pcs: *mut process,
    mut l64w: *mut IMAGEHLP_LINEW64,
    mut l64: *const IMAGEHLP_LINE64,
) {
    let mut len: ::core::ffi::c_uint = 0;
    (*l64w).Key = (*l64).Key;
    (*l64w).LineNumber = (*l64).LineNumber;
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        (*l64).FileName as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as ::core::ffi::c_uint;
    (*l64w).FileName = fetch_buffer(
        pcs,
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
            as ::core::ffi::c_uint,
    ) as PWSTR;
    if !(*l64w).FileName.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*l64).FileName as LPCSTR,
            -(1 as ::core::ffi::c_int),
            (*l64w).FileName as LPWSTR,
            len as ::core::ffi::c_int,
        );
    }
    (*l64w).Address = (*l64).Address;
}

unsafe extern "C" fn copy_line_32_from_64(l32: *mut IMAGEHLP_LINE, l64: *const IMAGEHLP_LINE64) {
    (*l32).Key = (*l64).Key;
    (*l32).LineNumber = (*l64).LineNumber;
    (*l32).FileName = (*l64).FileName;
    (*l32).Address = (*l64).Address as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineFromAddr(
    hProcess: HANDLE,
    dwAddr: DWORD,
    pdwDisplacement: PDWORD,
    Line: PIMAGEHLP_LINE,
) -> BOOL {
    let mut il64: IMAGEHLP_LINE64 = IMAGEHLP_LINE64 {
        SizeOfStruct: 0,
        Key: core::ptr::null_mut::<core::ffi::c_void>(),
        LineNumber: 0,
        FileName: core::ptr::null_mut::<CHAR>(),
        Address: 0,
    };

    il64.SizeOfStruct = core::mem::size_of::<IMAGEHLP_LINE64>() as DWORD;
    if SymGetLineFromAddr64(hProcess, dwAddr as DWORD64, pdwDisplacement, core::ptr::addr_of_mut!(il64)) == 0 {
        return FALSE;
    }
    copy_line_32_from_64(Line as *mut IMAGEHLP_LINE, core::ptr::addr_of_mut!(il64));
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineFromAddr64(
    hProcess: HANDLE,
    dwAddr: DWORD64,
    pdwDisplacement: PDWORD,
    Line: PIMAGEHLP_LINE64,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: core::ptr::null_mut(),
        requested: core::ptr::null_mut(),
        effective: core::ptr::null_mut(),
    };
    let mut symt: *mut symt_ht = core::ptr::null_mut();
    WINE_TRACE!("%p %s %p %p\n", hProcess, wine_dbgstr_longlong(dwAddr as ULONGLONG), pdwDisplacement, Line);
    if ((*Line).SizeOfStruct as usize) < core::mem::size_of::<_IMAGEHLP_LINE64>() as usize {
        return FALSE;
    }
    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }
    pair.requested = module_find_by_addr(pair.pcs, dwAddr, DMT_UNKNOWN);
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        return FALSE;
    }
    symt = symt_find_nearest(pair.effective, dwAddr as DWORD_PTR);
    if symt.is_null() {
        return FALSE;
    }
    if (*symt).symt.tag as u32 != SymTagFunction as i32 as u32 {
        return FALSE;
    }
    if symt_fill_func_line_info(
        pair.effective,
        symt as *mut symt_function,
        dwAddr,
        Line as *mut IMAGEHLP_LINE64,
    ) == 0
    {
        return FALSE;
    }
    *pdwDisplacement = dwAddr.wrapping_sub((*Line).Address) as DWORD;
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineFromAddrW64(
    hProcess: HANDLE,
    dwAddr: DWORD64,
    pdwDisplacement: PDWORD,
    Line: PIMAGEHLP_LINEW64,
) -> BOOL {
    let mut il64: IMAGEHLP_LINE64 = core::mem::zeroed();

    il64.SizeOfStruct = core::mem::size_of::<IMAGEHLP_LINE64>() as DWORD;
    if SymGetLineFromAddr64(hProcess, dwAddr, pdwDisplacement, core::ptr::addr_of_mut!(il64)) == 0 {
        return FALSE;
    }
    copy_line_W64_from_64(
        process_find_by_handle(hProcess),
        Line,
        core::ptr::addr_of_mut!(il64),
    );
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLinePrev64(mut hProcess: HANDLE, mut Line: PIMAGEHLP_LINE64) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: ::core::ptr::null_mut::<process>(),
        requested: ::core::ptr::null_mut::<module>(),
        effective: ::core::ptr::null_mut::<module>(),
    };
    let mut li: *mut line_info = ::core::ptr::null_mut::<line_info>();
    let mut in_search: BOOL = FALSE;
    WINE_TRACE!("(%p %p)\n", hProcess, Line);
    if ((*Line).SizeOfStruct as usize) < ::core::mem::size_of::<_IMAGEHLP_LINE64>() as usize {
        return FALSE;
    }
    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }
    pair.requested = module_find_by_addr(pair.pcs, (*Line).Address, DMT_UNKNOWN);
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        return FALSE;
    }
    if (*Line).Key == core::ptr::null_mut() {
        return FALSE;
    }
    li = (*Line).Key as *mut line_info;
    while (*li).is_first() == 0 {
        li = li.offset(-1);
        if (*li).is_source_file() == 0 {
            (*Line).LineNumber = (*li).line_number as DWORD;
            (*Line).Address = (*li).u.pc_offset as DWORD64;
            (*Line).Key = li as PVOID;
            if in_search == 0 {
                return TRUE;
            }
        } else {
            if in_search != 0 {
                (*Line).FileName = source_get(pair.effective, (*li).u.source_file)
                    as *mut ::core::ffi::c_char as PCHAR;
                return TRUE;
            }
            in_search = TRUE;
        }
    }
    SetLastError(ERROR_NO_MORE_ITEMS);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLinePrev(hProcess: HANDLE, Line: PIMAGEHLP_LINE) -> BOOL {
    let mut line64: IMAGEHLP_LINE64 = core::mem::zeroed();

    line64.SizeOfStruct = core::mem::size_of::<IMAGEHLP_LINE64>() as DWORD;
    copy_line_64_from_32(core::ptr::addr_of_mut!(line64), Line as *const IMAGEHLP_LINE);
    if SymGetLinePrev64(hProcess, core::ptr::addr_of_mut!(line64)) == 0 {
        return FALSE;
    }
    copy_line_32_from_64(Line as *mut IMAGEHLP_LINE, core::ptr::addr_of_mut!(line64));
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn symt_get_func_line_next(module: *const module, line: PIMAGEHLP_LINE64) -> BOOL {
    let mut li: *mut line_info = ::core::ptr::null_mut::<line_info>();
    if (*line).Key == core::ptr::null_mut() {
        return FALSE;
    }
    li = (*line).Key as *mut line_info;
    while (*li).is_last() == 0 {
        li = li.offset(1);
        if (*li).is_source_file() == 0 {
            (*line).LineNumber = (*li).line_number as DWORD;
            (*line).Address = (*li).u.pc_offset as DWORD64;
            (*line).Key = li as PVOID;
            return TRUE;
        }
        (*line).FileName =
            source_get(module, (*li).u.source_file) as *mut ::core::ffi::c_char as PCHAR;
    }
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineNext64(
    mut hProcess: HANDLE,
    mut Line: PIMAGEHLP_LINE64,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: core::ptr::null_mut::<process>(),
        requested: core::ptr::null_mut::<module>(),
        effective: core::ptr::null_mut::<module>(),
    };
    WINE_TRACE!("(%p %p)\n", hProcess, Line);
    if ((*Line).SizeOfStruct as usize) < core::mem::size_of::<IMAGEHLP_LINE64>() as usize {
        return FALSE;
    }
    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }
    pair.requested = module_find_by_addr(pair.pcs, (*Line).Address, DMT_UNKNOWN);
    if module_get_debug(&raw mut pair) == 0 {
        return FALSE;
    }

    if symt_get_func_line_next(pair.effective, Line) != 0 {
        return TRUE;
    }
    SetLastError(ERROR_NO_MORE_ITEMS as DWORD); /* FIXME */
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineNext(hProcess: HANDLE, Line: PIMAGEHLP_LINE) -> BOOL {
    let mut line64: IMAGEHLP_LINE64 = core::mem::zeroed();

    line64.SizeOfStruct = core::mem::size_of::<IMAGEHLP_LINE64>() as DWORD;
    copy_line_64_from_32(core::ptr::addr_of_mut!(line64), Line as *const IMAGEHLP_LINE);
    if SymGetLineNext64(hProcess, core::ptr::addr_of_mut!(line64)) == 0 {
        return FALSE;
    }
    copy_line_32_from_64(Line as *mut IMAGEHLP_LINE, core::ptr::addr_of_mut!(line64));
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymUnDName(sym: PIMAGEHLP_SYMBOL, UnDecName: PSTR, UnDecNameLength: DWORD) -> BOOL {
    return (UnDecorateSymbolName(
        core::ptr::addr_of!((*sym).Name) as *const i8,
        UnDecName,
        UnDecNameLength,
        UNDNAME_COMPLETE,
    ) != 0) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SymUnDName64(sym: PIMAGEHLP_SYMBOL64, UnDecName: PSTR, UnDecNameLength: DWORD) -> BOOL {
    return (UnDecorateSymbolName(
        core::ptr::addr_of_mut!((*sym).Name) as *const i8,
        UnDecName,
        UnDecNameLength,
        UNDNAME_COMPLETE,
    ) != 0) as BOOL;
}

unsafe extern "C" fn und_alloc(mut len: size_t) -> *mut ::core::ffi::c_void {
    return HeapAlloc(GetProcessHeap(), 0 as DWORD, len as SIZE_T) as *mut ::core::ffi::c_void;
}

unsafe extern "C" fn und_free(ptr: *mut core::ffi::c_void) {
    HeapFree(GetProcessHeap(), 0 as DWORD, ptr as PVOID);
}

unsafe extern "C" fn und_name(
    mut buffer: *mut ::core::ffi::c_char,
    mut mangled: *const ::core::ffi::c_char,
    mut buflen: ::core::ffi::c_int,
    mut flags: ::core::ffi::c_ushort,
) -> *mut ::core::ffi::c_char {
    static mut hMsvcrt: HANDLE =
        ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;
    static mut p_undname: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
            ::core::ffi::c_ushort,
        ) -> *mut ::core::ffi::c_char,
    > = None;
    static mut szMsvcrt: [WCHAR; 11] = [
    0x006Du16, 0x0073, 0x0076, 0x0063, 0x0072, 0x0074, 0x002E, 0x0064, 0x006C, 0x006C,
    0x0000,
];
    if p_undname.is_none() {
        if hMsvcrt.is_null() {
            hMsvcrt = LoadLibraryW(::core::ptr::addr_of!(szMsvcrt) as LPCWSTR) as HANDLE;
        }
        if !hMsvcrt.is_null() {
            p_undname = ::core::mem::transmute::<
                *mut ::core::ffi::c_void,
                Option<
                    unsafe extern "C" fn(
                        *mut ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                        ::core::ffi::c_int,
                        Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
                        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                        ::core::ffi::c_ushort,
                    ) -> *mut ::core::ffi::c_char,
                >,
            >(::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
                GetProcAddress(hMsvcrt as HINSTANCE, b"__unDName\0" as *const u8 as LPCSTR), // nolint: procaddr-cdecl (CDECL in the C)
            ));
        }
        if p_undname.is_none() {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    // The C returns NULL when __unDName cannot be found (just above); same here.
    let Some(undname) = p_undname else {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    };
    return undname(
        buffer,
        mangled,
        buflen,
        Some(und_alloc as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void),
        Some(und_free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
        flags,
    );
}

#[no_mangle]
pub unsafe extern "system" fn UnDecorateSymbolName(
    decorated_name: *const core::ffi::c_char,
    undecorated_name: *mut core::ffi::c_char,
    undecorated_length: DWORD,
    flags: DWORD,
) -> DWORD {
    if undecorated_name.is_null() || undecorated_length == 0 {
        return 0;
    }
    if und_name(
        undecorated_name,
        decorated_name,
        undecorated_length as core::ffi::c_int,
        flags as core::ffi::c_ushort,
    )
    .is_null()
    {
        return 0;
    }
    return strlen(undecorated_name) as DWORD;
}
#[no_mangle]
pub unsafe extern "system" fn UnDecorateSymbolNameW(
    mut decorated_name: *const WCHAR,
    mut undecorated_name: *mut WCHAR,
    mut undecorated_length: DWORD,
    mut flags: DWORD,
) -> DWORD {
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    WINE_TRACE!("(%s, %p, %d, 0x%08x)\n", debugstr_w(decorated_name), undecorated_name, undecorated_length, flags);
    if undecorated_name.is_null() || undecorated_length == 0 {
        return 0 as DWORD;
    }
    len = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        decorated_name as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    buf = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        len as SIZE_T,
    ) as *mut ::core::ffi::c_char;
    if !buf.is_null() {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            decorated_name as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            buf as LPSTR,
            len,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        ptr = und_name(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buf,
            0 as ::core::ffi::c_int,
            flags as ::core::ffi::c_ushort,
        );
        if !ptr.is_null() {
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                ptr as LPCSTR,
                -(1 as ::core::ffi::c_int),
                undecorated_name as LPWSTR,
                undecorated_length as ::core::ffi::c_int,
            );
            *undecorated_name.offset(
                undecorated_length.wrapping_sub(1 as DWORD) as isize,
            ) = 0 as WCHAR;
            ret = lstrlenW(undecorated_name as LPCWSTR);
            und_free(ptr as *mut ::core::ffi::c_void);
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            buf as PVOID,
        );
    }
    return ret as DWORD;
}

unsafe extern "C" fn re_fetch_char(re: *mut *const WCHAR) -> core::ffi::c_int {
    match **re as core::ffi::c_int {
        92 => {
            *re = (*re).offset(1);
            let fresh17 = *re;
            *re = (*re).offset(1);
            return *fresh17 as core::ffi::c_int;
        }
        42 | 91 | 63 | 43 | 35 | 93 => {
            let fresh18 = *re;
            *re = (*re).offset(1);
            return -(*fresh18 as core::ffi::c_int);
        }
        _ => {
            let fresh19 = *re;
            *re = (*re).offset(1);
            return *fresh19 as core::ffi::c_int;
        }
    }
}

unsafe extern "C" fn re_match_char(ch1: WCHAR, ch2: WCHAR, _case: BOOL) -> ::core::ffi::c_int {
    return if _case != 0 {
        ch1 as ::core::ffi::c_int - ch2 as ::core::ffi::c_int
    } else {
        towupper(ch1 as wint_t) as ::core::ffi::c_int
            - towupper(ch2 as wint_t) as ::core::ffi::c_int
    };
}

unsafe extern "C" fn re_match_one(mut string: *const WCHAR, mut elt: *const WCHAR, mut _case: BOOL) -> *const WCHAR {
    let mut ch1: i32;
    let mut prev: i32 = 0;
    let mut state: u32 = 0;

    ch1 = re_fetch_char(core::ptr::addr_of_mut!(elt));
    if ch1 == WILDCHAR!('?') {
        return if *string != 0 {
            string = string.add(1);
            string
        } else {
            core::ptr::null()
        };
    } else if ch1 == WILDCHAR!('*') {
        assert!(false);
    } else if ch1 == WILDCHAR!('[') {
    } else {
        return if ch1 >= 0 && re_match_char(*string, ch1 as WCHAR, _case) == 0 {
            string = string.add(1);
            string
        } else {
            core::ptr::null()
        };
    }

    loop {
        ch1 = re_fetch_char(core::ptr::addr_of_mut!(elt));
        if ch1 == WILDCHAR!(']') {
            return core::ptr::null();
        }
        if state == 1 && ch1 == '-' as i32 {
            state = 2;
        } else {
            if re_match_char(*string, ch1 as WCHAR, _case) == 0 {
                string = string.add(1);
                return string;
            }
            if state == 0 {
                state = 1;
                prev = ch1;
            } else if state == 1 {
                state = 0;
            } else if state == 2 {
                if prev >= 0
                    && ch1 >= 0
                    && re_match_char(prev as WCHAR, *string, _case) <= 0
                    && re_match_char(*string, ch1 as WCHAR, _case) <= 0
                {
                    string = string.add(1);
                    return string;
                }
                state = 0;
            }
        }
    }
}

unsafe extern "C" fn re_match_multi(
    pstring: *mut *const WCHAR,
    pre: *mut *const WCHAR,
    _case: BOOL,
) -> BOOL {
    let mut re_end: *const WCHAR = *pre;
    let mut string_end: *const WCHAR = *pstring;
    let mut re_beg: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut string_beg: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut next: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut ch: ::core::ffi::c_int = 0;

    'found: {
        while *re_end != 0 && *string_end != 0 {
            string_beg = string_end;
            re_beg = re_end;
            let mut goto_closure: bool = false;

            ch = re_fetch_char(&raw mut re_end);
            match ch {
                -93 | -43 | -35 => {
                    return FALSE;
                }
                -42 => {
                    #[allow(non_upper_case_globals)]
                    static qmW: [WCHAR; 2] = [0x003Fu16, 0x0000];
                    re_beg = &raw const qmW as *const WCHAR;
                    goto_closure = true;
                }
                -91 => {
                    loop {
                        ch = re_fetch_char(&raw mut re_end);
                        if ch == 0 {
                            return FALSE;
                        }
                        if ch == -(']' as ::core::ffi::c_int) {
                            break;
                        }
                    }
                }
                _ => {}
            }

            if !goto_closure {
                match *re_end as ::core::ffi::c_int {
                    43 => {
                        next = re_match_one(string_end, re_beg, _case);
                        if next.is_null() {
                            return FALSE;
                        }
                        string_beg = string_beg.offset(1);
                        re_end = re_end.offset(1);
                        goto_closure = true;
                    }
                    35 => {
                        re_end = re_end.offset(1);
                        goto_closure = true;
                    }
                    _ => {
                        next = re_match_one(string_end, re_beg, _case);
                        if next.is_null() {
                            return FALSE;
                        }
                        string_end = next;
                    }
                }
            }

            if goto_closure {
                loop {
                    next = re_match_one(string_end, re_beg, _case);
                    if next.is_null() {
                        break;
                    }
                    string_end = next;
                }
                while string_end >= string_beg {
                    if re_match_multi(&raw mut string_end, &raw mut re_end, _case) != 0 {
                        break 'found;
                    }
                    string_end = string_end.offset(-1);
                }
                return FALSE;
            }
        }

        if *re_end != 0 || *string_end != 0 {
            return FALSE;
        }
    }

    *pre = re_end;
    *pstring = string_end;
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymMatchStringA(string: PCSTR, re: PCSTR, _case: BOOL) -> BOOL {
    let mut strW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut reW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = FALSE;
    let mut sz: DWORD = 0;

    if string.is_null() || re.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return FALSE;
    }

    WINE_TRACE!("%s %s %c\n", string, re, if _case != 0 { 'Y' as i32 } else { 'N' as i32 });

    sz = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        string as LPCSTR,
        -1,
        core::ptr::null_mut::<WCHAR>(),
        0 as core::ffi::c_int,
    ) as DWORD;
    strW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (sz as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if !strW.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            string as LPCSTR,
            -1,
            strW as LPWSTR,
            sz as core::ffi::c_int,
        );
    }

    sz = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        re as LPCSTR,
        -1,
        core::ptr::null_mut::<WCHAR>(),
        0 as core::ffi::c_int,
    ) as DWORD;
    reW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (sz as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if !reW.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            re as LPCSTR,
            -1,
            reW as LPWSTR,
            sz as core::ffi::c_int,
        );
    }

    if !strW.is_null() && !reW.is_null() {
        ret = SymMatchStringW(strW as PCWSTR, reW as PCWSTR, _case);
    }
    HeapFree(GetProcessHeap(), 0 as DWORD, strW as PVOID);
    HeapFree(GetProcessHeap(), 0 as DWORD, reW as PVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SymMatchStringW(mut string: PCWSTR, mut re: PCWSTR, mut _case: BOOL) -> BOOL {
    WINE_TRACE!("%s %s %c\n", debugstr_w(string as *const WCHAR), debugstr_w(re as *const WCHAR), if _case != 0 { 'Y' as i32 } else { 'N' as i32 });
    if string.is_null() || re.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return FALSE;
    }
    return re_match_multi(core::ptr::addr_of_mut!(string), core::ptr::addr_of_mut!(re), _case);
}

unsafe extern "C" fn doSymSearch(hProcess: HANDLE, BaseOfDll: ULONG64, Index: DWORD, SymTag: DWORD, Mask: PCWSTR, Address: DWORD64, EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACK, UserContext: PVOID, Options: DWORD) -> BOOL {
    let mut se: sym_enum = core::mem::zeroed();

    if Options != SYMSEARCH_GLOBALSONLY {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }

    se.cb = EnumSymbolsCallback;
    se.user = UserContext;
    se.index = Index;
    se.tag = SymTag;
    se.addr = Address;
    se.sym_info = core::ptr::addr_of_mut!(se.buffer) as *mut SYMBOL_INFO;

    return sym_enum(hProcess, BaseOfDll, Mask, core::ptr::addr_of_mut!(se));
}

#[no_mangle]
pub unsafe extern "system" fn SymSearch(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    Index: DWORD,
    SymTag: DWORD,
    Mask: PCSTR,
    Address: DWORD64,
    EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACK,
    UserContext: PVOID,
    Options: DWORD,
) -> BOOL {
    let mut maskW: LPWSTR = core::ptr::null_mut();
    let mut ret: BOOLEAN;

    if !Mask.is_null() {
        let sz: DWORD = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            Mask,
            -(1 as i32),
            core::ptr::null_mut::<WCHAR>(),
            0 as i32,
        ) as DWORD;

        maskW = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (sz as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if maskW.is_null() {
            return FALSE;
        }
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            Mask,
            -(1 as i32),
            maskW,
            sz as i32,
        );
    }
    ret = doSymSearch(
        hProcess,
        BaseOfDll,
        Index,
        SymTag,
        maskW as PCWSTR,
        Address,
        EnumSymbolsCallback,
        UserContext,
        Options,
    ) as BOOLEAN;
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        maskW as PVOID,
    );
    return ret as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SymSearchW(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    Index: DWORD,
    SymTag: DWORD,
    Mask: PCWSTR,
    Address: DWORD64,
    EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACKW,
    UserContext: PVOID,
    Options: DWORD,
) -> BOOL {
    let mut sew: sym_enumW = core::mem::zeroed();

    sew.ctx = UserContext;
    sew.cb = EnumSymbolsCallback;
    sew.sym_info = core::ptr::addr_of_mut!(sew.buffer) as PSYMBOL_INFOW;

    return doSymSearch(
        hProcess,
        BaseOfDll,
        Index,
        SymTag,
        Mask,
        Address,
        Some(sym_enumW as unsafe extern "system" fn(PSYMBOL_INFO, ULONG, PVOID) -> BOOL),
        core::ptr::addr_of_mut!(sew) as PVOID,
        Options,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymAddSymbol(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    name: PCSTR,
    addr: DWORD64,
    size: DWORD,
    flags: DWORD,
) -> BOOL {
    let mut nameW: [WCHAR; MAX_SYM_NAME as usize] = [0; MAX_SYM_NAME as usize];
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        name as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!(nameW) as LPWSTR,
        ARRAY_SIZE!(nameW) as ::core::ffi::c_int,
    );
    return SymAddSymbolW(
        hProcess,
        BaseOfDll,
        core::ptr::addr_of_mut!(nameW) as *mut WCHAR as PCWSTR,
        addr,
        size,
        flags,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymAddSymbolW(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    name: PCWSTR,
    addr: DWORD64,
    size: DWORD,
    flags: DWORD,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: core::ptr::null_mut(),
        requested: core::ptr::null_mut(),
        effective: core::ptr::null_mut(),
    };
    WINE_TRACE!("(%p %s %s %u)\n", hProcess, wine_dbgstr_w(name as *const WCHAR), wine_dbgstr_longlong(addr as ULONGLONG), size);
    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }
    pair.requested = module_find_by_addr(pair.pcs, BaseOfDll as DWORD64, DMT_UNKNOWN);
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        return FALSE;
    }

    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymSetScopeFromAddr(hProcess: HANDLE, addr: ULONG64) -> BOOL {
    let mut pcs: *mut process = core::ptr::null_mut();

    pcs = process_find_by_handle(hProcess);
    if pcs.is_null() {
        return FALSE;
    }
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumLines(
    mut hProcess: HANDLE,
    mut base: ULONG64,
    mut compiland: PCSTR,
    mut srcfile: PCSTR,
    mut cb: PSYM_ENUMLINES_CALLBACK,
    mut user: PVOID,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: ::core::ptr::null_mut::<process>(),
        requested: ::core::ptr::null_mut::<module>(),
        effective: ::core::ptr::null_mut::<module>(),
    };
    let mut hti: hash_table_iter = hash_table_iter {
        ht: ::core::ptr::null::<hash_table>(),
        element: ::core::ptr::null_mut::<hash_table_elt>(),
        index: 0,
        last: 0,
    };
    let mut sym: *mut symt_ht = ::core::ptr::null_mut::<symt_ht>();
    let mut srcmask: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut dli: *mut line_info = ::core::ptr::null_mut::<line_info>();
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut sci: SRCCODEINFO = _SRCCODEINFO {
        SizeOfStruct: 0,
        Key: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ModBase: 0,
        Obj: [0; 261],
        FileName: [0; 261],
        LineNumber: 0,
        Address: 0,
    };
    let mut file: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();

    if cb.is_none() {
        return FALSE;
    }
    if (dbghelp_options & SYMOPT_LOAD_LINES as ::core::ffi::c_uint) == 0 {
        return TRUE;
    }

    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }
    if !compiland.is_null() {
        WINE_FIXME!("Unsupported yet (filtering on compiland %s)\n", compiland);
    }
    pair.requested = module_find_by_addr(pair.pcs, base as DWORD64, DMT_UNKNOWN);
    if module_get_debug(&raw mut pair) == 0 {
        return FALSE;
    }
    srcmask = file_regex(srcfile as *const ::core::ffi::c_char);
    if srcmask.is_null() {
        return FALSE;
    }

    sci.SizeOfStruct = ::core::mem::size_of::<SRCCODEINFO>() as DWORD;
    sci.ModBase = base as DWORD64;

    hash_table_iter_init(
        &raw mut (*pair.effective).ht_symbols,
        &raw mut hti,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    loop {
        ptr = hash_table_iter_up(&raw mut hti);
        if ptr.is_null() {
            break;
        }
        let mut i: ::core::ffi::c_uint = 0;
        sym = (ptr as ULONG_PTR)
            .wrapping_sub(core::mem::offset_of!(symt_ht, hash_elt) as ULONG_PTR)
            as *mut symt_ht;
        if (*sym).symt.tag as ::core::ffi::c_uint
            != SymTagFunction as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            continue;
        }

        sci.FileName[0 as usize] = '\0' as i32 as CHAR;
        i = 0 as ::core::ffi::c_uint;
        while i < vector_length(&raw mut (*(sym as *mut symt_function)).vlines) {
            dli = vector_at(&raw mut (*(sym as *mut symt_function)).vlines, i)
                as *mut line_info;
            if (*dli).is_source_file() != 0 {
                file = source_get(pair.effective, (*dli).u.source_file);
                if file.is_null() {
                    sci.FileName[0 as usize] = '\0' as i32 as CHAR;
                } else {
                    let mut sz: DWORD = MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        file as LPCSTR,
                        -(1 as ::core::ffi::c_int),
                        ::core::ptr::null_mut::<WCHAR>(),
                        0 as ::core::ffi::c_int,
                    ) as DWORD;
                    let mut fileW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

                    fileW = HeapAlloc(
                        GetProcessHeap(),
                        0 as DWORD,
                        (sz as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
                    ) as *mut WCHAR;
                    if !fileW.is_null() {
                        MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            file as LPCSTR,
                            -(1 as ::core::ffi::c_int),
                            fileW as LPWSTR,
                            sz as ::core::ffi::c_int,
                        );
                    }
                    if SymMatchStringW(
                        fileW as PCWSTR,
                        srcmask as PCWSTR,
                        FALSE as BOOL,
                    ) != 0
                    {
                        strcpy(
                            &raw mut sci.FileName as *mut ::core::ffi::c_char,
                            file,
                        );
                    } else {
                        sci.FileName[0 as usize] = '\0' as i32 as CHAR;
                    }
                    HeapFree(
                        GetProcessHeap(),
                        0 as DWORD,
                        fileW as PVOID,
                    );
                }
            } else if sci.FileName[0 as usize] != 0 {
                sci.Key = dli as PVOID;
                sci.Obj[0 as usize] = '\0' as i32 as CHAR;
                sci.LineNumber = (*dli).line_number as DWORD;
                sci.Address = (*dli).u.pc_offset as DWORD64;
                if (cb.unwrap_unchecked())(&raw mut sci, user) == 0 {
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
    }
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        srcmask as PVOID,
    );
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineFromName(
    hProcess: HANDLE,
    ModuleName: PCSTR,
    FileName: PCSTR,
    dwLineNumber: DWORD,
    plDisplacement: PLONG,
    Line: PIMAGEHLP_LINE,
) -> BOOL {
    // FIXME("(%p) (%s, %s, %d %p %p): stub\n", hProcess, ModuleName, FileName, dwLineNumber, plDisplacement, Line);
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineFromName64(
    hProcess: HANDLE,
    ModuleName: PCSTR,
    FileName: PCSTR,
    dwLineNumber: DWORD,
    lpDisplacement: PLONG,
    Line: PIMAGEHLP_LINE64,
) -> BOOL {
    // FIXME("(%p) (%s, %s, %d %p %p): stub\n", hProcess, ModuleName, FileName, dwLineNumber, lpDisplacement, Line);
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineFromNameW64(
    hProcess: HANDLE,
    ModuleName: PCWSTR,
    FileName: PCWSTR,
    dwLineNumber: DWORD,
    plDisplacement: PLONG,
    Line: PIMAGEHLP_LINEW64,
) -> BOOL {
    // FIXME("(%p) (%s, %s, %d %p %p): stub\n", hProcess, debugstr_w(ModuleName), debugstr_w(FileName), dwLineNumber, plDisplacement, Line);
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymFromIndex(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    index: DWORD,
    symbol: PSYMBOL_INFO,
) -> BOOL {
    // FIXME("hProcess = %p, BaseOfDll = %s, index = %d, symbol = %p\n", hProcess, wine_dbgstr_longlong(BaseOfDll), index, symbol);
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymFromIndexW(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    index: DWORD,
    symbol: PSYMBOL_INFOW,
) -> BOOL {
    // FIXME("hProcess = %p, BaseOfDll = %s, index = %d, symbol = %p\n", hProcess, wine_dbgstr_longlong(BaseOfDll), index, symbol);
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSetHomeDirectory(hProcess: HANDLE, dir: PCSTR) -> PCHAR {
    // FIXME("(%p, %s): stub\n", hProcess, dir);
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymSetHomeDirectoryW(hProcess: HANDLE, dir: PCWSTR) -> PWSTR {
    // FIXME("(%p, %s): stub\n", hProcess, debugstr_w(dir));
    core::ptr::null_mut()
}
