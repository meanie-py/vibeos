use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp_rsym): debug channel declaration, handled by the crate's DPRINT/ERR/WARN macros.

#[repr(C)]
pub struct rsym_file_entry_s {
    pub File: *const i8,
    pub Source: u32,
}
pub type rsym_file_entry_t = rsym_file_entry_s;
pub type Prsym_file_entry_t = *mut rsym_file_entry_t;

#[repr(C)]
pub struct rsym_func_entry_s {
    pub Address: usize,
    pub func: *mut symt_function,
    pub next: *mut rsym_func_entry_s,
}
pub type rsym_func_entry_t = rsym_func_entry_s;
pub type Prsym_func_entry_t = *mut rsym_func_entry_t;

unsafe extern "C" fn rsym_finalize_function(module: *mut module, func: *mut symt_function) {
    let mut il: IMAGEHLP_LINE64 = core::mem::zeroed();
    let mut loc: location = core::mem::zeroed();

    if func.is_null() {
        return;
    }
    symt_normalize_function(module, func);
    /* To define the debug-start of the function, we use the second line number.
     * Not 100% bullet proof, but better than nothing
     */
    if symt_fill_func_line_info(module, func, (*func).address as DWORD64, &mut il) != 0
        && symt_get_func_line_next(module, &mut il) != 0
    {
        loc.set_kind(loc_absolute as _);
        loc.offset = (il.Address as ULONG_PTR).wrapping_sub((*func).address);
        symt_add_function_point(
            module,
            func,
            SymTagFuncDebugStart,
            &mut loc,
            core::ptr::null(),
        );
    }
}

unsafe extern "C" fn is_metadata_sym(name: *const core::ffi::c_char) -> core::ffi::c_int {
    let len: ULONG = if !name.is_null() {
        strlen(name) as ULONG
    } else {
        0
    };
    return (len > 3
        && *name.offset(0 as isize) as core::ffi::c_int == '_' as core::ffi::c_int
        && *name.offset(1 as isize) as core::ffi::c_int != '_' as core::ffi::c_int
        && *name.offset(len.wrapping_sub(1) as isize) as core::ffi::c_int == '_' as core::ffi::c_int
        && *name.offset(len.wrapping_sub(2) as isize) as core::ffi::c_int == '_' as core::ffi::c_int)
        as core::ffi::c_int;
}

unsafe extern "C" fn use_raw_address(name: *const i8) -> i32 {
    if name.is_null() {
        return 0;
    }
    if strcmp(name, b"__ImageBase\0".as_ptr() as *const i8) == 0 {
        return 1;
    }
    if strcmp(name, b"__RUNTIME_PSEUDO_RELOC_LIST__\0".as_ptr() as *const i8) == 0 {
        return 1;
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn rsym_parse(
    module: *mut module,
    load_offset: ::core::ffi::c_ulong,
    rsym_ptr: *const ::core::ffi::c_void,
    rsymlen: ::core::ffi::c_int,
) -> BOOL {
    let mut RosSymHeader: *const ROSSYM_HEADER = ::core::ptr::null();
    let mut First: *const ROSSYM_ENTRY = ::core::ptr::null();
    let mut Last: *const ROSSYM_ENTRY = ::core::ptr::null();
    let mut Entry: *const ROSSYM_ENTRY = ::core::ptr::null();
    let mut Strings: *const CHAR = ::core::ptr::null();

    let mut pool: pool = ::core::mem::zeroed();
    let mut file_table: sparse_array = ::core::mem::zeroed();
    let mut func_table: sparse_array = ::core::mem::zeroed();
    let mut first_func: *mut rsym_func_entry_t = ::core::ptr::null_mut();

    RosSymHeader = rsym_ptr as *const ROSSYM_HEADER;

    if ((*RosSymHeader).SymbolsOffset as usize)
        < ::core::mem::size_of::<ROSSYM_HEADER>() as usize
        || (*RosSymHeader).StringsOffset
            < (*RosSymHeader)
                .SymbolsOffset
                .wrapping_add((*RosSymHeader).SymbolsLength)
        || (rsymlen as ::core::ffi::c_ulong)
            < (*RosSymHeader)
                .StringsOffset
                .wrapping_add((*RosSymHeader).StringsLength)
        || 0
            != ((*RosSymHeader).SymbolsLength as usize)
                .wrapping_rem(::core::mem::size_of::<ROSSYM_ENTRY>() as usize)
    {
        WARN!("Invalid ROSSYM_HEADER\n");
        return FALSE;
    }

    First = (rsym_ptr as *const ::core::ffi::c_char)
        .offset((*RosSymHeader).SymbolsOffset as isize)
        as *const ROSSYM_ENTRY;
    Last = First.offset(
        ((*RosSymHeader).SymbolsLength as usize)
            .wrapping_div(::core::mem::size_of::<ROSSYM_ENTRY>() as usize) as isize,
    );
    Strings = (rsym_ptr as *const CHAR)
        .offset((*RosSymHeader).StringsOffset as isize);

    pool_init(
        ::core::ptr::addr_of_mut!(pool),
        65536 as size_t,
    );
    sparse_array_init(
        ::core::ptr::addr_of_mut!(file_table),
        ::core::mem::size_of::<rsym_file_entry_t>() as ::core::ffi::c_uint,
        64 as ::core::ffi::c_uint,
    );
    sparse_array_init(
        ::core::ptr::addr_of_mut!(func_table),
        ::core::mem::size_of::<rsym_func_entry_t>() as ::core::ffi::c_uint,
        128 as ::core::ffi::c_uint,
    );

    Entry = First;
    while Entry != Last {
        let mut Address: ULONG = (load_offset as ULONG).wrapping_add((*Entry).Address);
        if (*Entry).FileOffset == 0 {
            let mut func: *mut rsym_func_entry_t = sparse_array_find(
                ::core::ptr::addr_of_mut!(func_table),
                (*Entry).FunctionOffset as ULONG_PTR,
            ) as *mut rsym_func_entry_t;

            /* We do not want to define a data point where there is already a function! */
            if func.is_null() || (*func).Address != Address as usize {
                let mut SymbolName: *const ::core::ffi::c_char =
                    Strings.offset((*Entry).FunctionOffset as isize) as *const ::core::ffi::c_char;
                if is_metadata_sym(SymbolName) == 0 {
                    /* TODO: How should we determine the size? */
                    let mut Size: ULONG = ::core::mem::size_of::<ULONG>() as ULONG;
                    if use_raw_address(SymbolName) != 0 {
                        Address = (*Entry).Address;
                    }

                    symt_new_public(
                        module,
                        ::core::ptr::null_mut::<symt_compiland>(),
                        SymbolName,
                        FALSE,
                        Address as ULONG_PTR,
                        Size as ::core::ffi::c_uint,
                    );
                } else {
                    /* Maybe use it to fill some metadata? */
                }
            }
        } else {
            let mut file: *mut rsym_file_entry_t = sparse_array_find(
                ::core::ptr::addr_of_mut!(file_table),
                (*Entry).FileOffset as ULONG_PTR,
            ) as *mut rsym_file_entry_t;
            let mut func_0: *mut rsym_func_entry_t = sparse_array_find(
                ::core::ptr::addr_of_mut!(func_table),
                (*Entry).FunctionOffset as ULONG_PTR,
            ) as *mut rsym_func_entry_t;

            if file.is_null() {
                file = sparse_array_add(
                    ::core::ptr::addr_of_mut!(file_table),
                    (*Entry).FileOffset as ULONG_PTR,
                    ::core::ptr::addr_of_mut!(pool),
                ) as *mut rsym_file_entry_t;
                (*file).File = Strings.offset((*Entry).FileOffset as isize) as *const ::core::ffi::c_char;
                (*file).Source = source_new(
                    module,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    Strings.offset((*Entry).FileOffset as isize),
                );
            }

            if func_0.is_null() {
                func_0 = sparse_array_add(
                    ::core::ptr::addr_of_mut!(func_table),
                    (*Entry).FunctionOffset as ULONG_PTR,
                    ::core::ptr::addr_of_mut!(pool),
                ) as *mut rsym_func_entry_t;
                (*func_0).func = symt_new_function(
                    module,
                    ::core::ptr::null_mut::<symt_compiland>(),
                    Strings.offset((*Entry).FunctionOffset as isize),
                    Address as ULONG_PTR,
                    0 as ULONG_PTR,
                    ::core::ptr::null_mut::<symt>(),
                );
                (*func_0).Address = Address as usize;
                (*func_0).next = first_func as *mut rsym_func_entry_s;
                first_func = func_0;
            }

            /* TODO: What if we have multiple chunks scattered around? */
            symt_add_func_line(
                module,
                (*func_0).func,
                (*file).Source,
                (*Entry).SourceLine as ::core::ffi::c_int,
                (Address as ULONG_PTR).wrapping_sub(((*func_0).Address) as ULONG_PTR),
            );
        }
        Entry = Entry.offset(1);
    }

    while !first_func.is_null() {
        /* TODO: Size of function? */
        rsym_finalize_function(module, (*first_func).func);
        first_func = (*first_func).next as *mut rsym_func_entry_t;
    }

    (*module).module.SymType = SymDia;
    (*module).module.CVSig = ('R' as i32
        | ('S' as i32) << 8
        | ('Y' as i32) << 16
        | ('M' as i32) << 24) as DWORD;
    (*module).module.LineNumbers = TRUE as BOOL;
    (*module).module.GlobalSymbols = TRUE as BOOL;
    (*module).module.TypeInfo = FALSE as BOOL;
    (*module).module.SourceIndexed = TRUE as BOOL;
    (*module).module.Publics = TRUE as BOOL;

    pool_destroy(::core::ptr::addr_of_mut!(pool));

    return TRUE;
}
