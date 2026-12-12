use crate::dbghelp::symbol::copy_symbolW;
use crate::dbghelp::storage::hash_table_add;
use crate::dbghelp::storage::hash_table_iter_init;
use crate::dbghelp::storage::hash_table_iter_up;
use crate::dbghelp::module::module_find_by_addr;
use crate::dbghelp::module::module_get_debug;
use crate::dbghelp::storage::pool_alloc;
use crate::dbghelp::storage::pool_strdup;
use crate::dbghelp::dbghelp::process_find_by_handle;
use crate::dbghelp::symbol::symt_index2ptr;
use crate::dbghelp::symbol::symt_ptr2index;
use crate::dbghelp::storage::vector_add;
use crate::dbghelp::storage::vector_at;
use crate::dbghelp::storage::vector_init;
use crate::dbghelp::storage::vector_length;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// NONAMELESSUNION: no Rust equivalent needed (anonymous unions are native in Rust).
// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp) / WINE_DECLARE_DEBUG_CHANNEL(dbghelp_symt):
// debug channel objects are provided by the crate's DPRINT/WARN/ERR macros.

#[repr(C)]
pub struct enum_types_AtoW {
    pub buffer: [u8; core::mem::size_of::<SYMBOL_INFOW>() + 256 * core::mem::size_of::<WCHAR>()],
    pub user: *mut core::ffi::c_void,
    pub callback: PSYM_ENUMERATESYMBOLS_CALLBACKW,
}

unsafe extern "C" fn symt_get_tag_str(mut tag: DWORD) -> *const ::core::ffi::c_char {
    match tag {
        0 => return b"SymTagNull\0".as_ptr() as *const i8, // SymTagNull
        1 => return b"SymTagExe\0".as_ptr() as *const i8, // SymTagExe
        2 => return b"SymTagCompiland\0".as_ptr() as *const i8, // SymTagCompiland
        3 => return b"SymTagCompilandDetails\0".as_ptr() as *const i8, // SymTagCompilandDetails
        4 => return b"SymTagCompilandEnv\0".as_ptr() as *const i8, // SymTagCompilandEnv
        5 => return b"SymTagFunction\0".as_ptr() as *const i8, // SymTagFunction
        6 => return b"SymTagBlock\0".as_ptr() as *const i8, // SymTagBlock
        7 => return b"SymTagData\0".as_ptr() as *const i8, // SymTagData
        8 => return b"SymTagAnnotation\0".as_ptr() as *const i8, // SymTagAnnotation
        9 => return b"SymTagLabel\0".as_ptr() as *const i8, // SymTagLabel
        10 => return b"SymTagPublicSymbol\0".as_ptr() as *const i8, // SymTagPublicSymbol
        11 => return b"SymTagUDT\0".as_ptr() as *const i8, // SymTagUDT
        12 => return b"SymTagEnum\0".as_ptr() as *const i8, // SymTagEnum
        13 => return b"SymTagFunctionType\0".as_ptr() as *const i8, // SymTagFunctionType
        14 => return b"SymTagPointerType\0".as_ptr() as *const i8, // SymTagPointerType
        15 => return b"SymTagArrayType\0".as_ptr() as *const i8, // SymTagArrayType
        16 => return b"SymTagBaseType\0".as_ptr() as *const i8, // SymTagBaseType
        17 => return b"SymTagTypedef,\0".as_ptr() as *const i8, // SymTagTypedef
        18 => return b"SymTagBaseClass\0".as_ptr() as *const i8, // SymTagBaseClass
        19 => return b"SymTagFriend\0".as_ptr() as *const i8, // SymTagFriend
        20 => return b"SymTagFunctionArgType,\0".as_ptr() as *const i8, // SymTagFunctionArgType
        21 => return b"SymTagFuncDebugStart,\0".as_ptr() as *const i8, // SymTagFuncDebugStart
        22 => return b"SymTagFuncDebugEnd\0".as_ptr() as *const i8, // SymTagFuncDebugEnd
        23 => return b"SymTagUsingNamespace,\0".as_ptr() as *const i8, // SymTagUsingNamespace
        24 => return b"SymTagVTableShape\0".as_ptr() as *const i8, // SymTagVTableShape
        25 => return b"SymTagVTable\0".as_ptr() as *const i8, // SymTagVTable
        26 => return b"SymTagCustom\0".as_ptr() as *const i8, // SymTagCustom
        27 => return b"SymTagThunk\0".as_ptr() as *const i8, // SymTagThunk
        28 => return b"SymTagCustomType\0".as_ptr() as *const i8, // SymTagCustomType
        29 => return b"SymTagManagedType\0".as_ptr() as *const i8, // SymTagManagedType
        30 => return b"SymTagDimension\0".as_ptr() as *const i8, // SymTagDimension
        _ => return b"---\0".as_ptr() as *const i8,
    }
}
#[no_mangle]
pub unsafe extern "C" fn symt_get_name(mut sym: *const symt) -> *const ::core::ffi::c_char {
    match (*sym).tag as ::core::ffi::c_uint {
        7 => return (*(sym as *const symt_data)).hash_elt.name, // SymTagData
        5 => return (*(sym as *const symt_function)).hash_elt.name, // SymTagFunction
        10 => return (*(sym as *const symt_public)).hash_elt.name, // SymTagPublicSymbol
        16 => return (*(sym as *const symt_basic)).hash_elt.name, // SymTagBaseType
        9 => return (*(sym as *const symt_hierarchy_point)).hash_elt.name, // SymTagLabel
        27 => return (*(sym as *const symt_thunk)).hash_elt.name, // SymTagThunk
        12 => return (*(sym as *const symt_enum)).name, // SymTagEnum
        17 => return (*(sym as *const symt_typedef)).hash_elt.name, // SymTagTypedef
        11 => return (*(sym as *const symt_udt)).hash_elt.name, // SymTagUDT
        15 | 14 | 13 => {} // SymTagArrayType, SymTagPointerType, SymTagFunctionType
        _ => {
            WINE_FIXME!("Unsupported sym-tag %s\n", symt_get_tag_str((*sym).tag as DWORD));
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn symt_get_nameW(sym: *const symt) -> *mut WCHAR {
    let name: *const ::core::ffi::c_char = symt_get_name(sym);
    let mut nameW: *mut WCHAR;
    let mut sz: DWORD;

    if name.is_null() {
        return core::ptr::null_mut();
    }
    sz = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        name as PCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::null_mut(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    nameW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (sz as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if !nameW.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            name as PCSTR,
            -(1 as ::core::ffi::c_int),
            nameW as LPWSTR,
            sz as ::core::ffi::c_int,
        );
    }
    return nameW;
}
#[no_mangle]
pub unsafe extern "C" fn symt_get_address(mut type_0: *const symt, mut addr: *mut ULONG64) -> BOOL {
    match (*type_0).tag as ::core::ffi::c_uint {
        7 => match (*(type_0 as *const symt_data)).kind as ::core::ffi::c_uint {
            6 | 5 => {
                *addr = (*(type_0 as *const symt_data)).u.var.offset as ULONG64;
            }
            _ => return FALSE,
        },
        5 => {
            *addr = (*(type_0 as *const symt_function)).address as ULONG64;
        }
        10 => {
            *addr = (*(type_0 as *const symt_public)).address as ULONG64;
        }
        21 | 22 | 9 => {
            if (*(type_0 as *const symt_hierarchy_point)).parent.is_null()
                || symt_get_address((*(type_0 as *const symt_hierarchy_point)).parent, addr) == 0
            {
                return FALSE;
            }
            *addr = (*addr).wrapping_add(
                (*(type_0 as *const symt_hierarchy_point)).loc.offset as ULONG64,
            );
        }
        27 => {
            *addr = (*(type_0 as *const symt_thunk)).address as ULONG64;
        }
        2 => {
            *addr = (*(type_0 as *const symt_compiland)).address as ULONG64;
        }
        _ => {
            WINE_FIXME!("Unsupported sym-tag %s for get-address\n", symt_get_tag_str((*type_0).tag as DWORD));
            return FALSE;
        }
    }
    return TRUE;
}

unsafe extern "C" fn symt_find_type_by_name(
    module: *const module,
    sym_tag: SymTagEnum,
    typename: *const ::core::ffi::c_char,
) -> *mut symt {
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut type_0: *mut symt_ht = ::core::ptr::null_mut::<symt_ht>();
    let mut hti: hash_table_iter = hash_table_iter {
        ht: ::core::ptr::null::<hash_table>(),
        element: ::core::ptr::null_mut::<hash_table_elt>(),
        index: 0,
        last: 0,
    };
    assert!(!typename.is_null());
    assert!(!module.is_null());
    hash_table_iter_init(&raw const (*module).ht_types, &raw mut hti, typename);
    loop {
        ptr = hash_table_iter_up(&raw mut hti);
        if ptr.is_null() {
            break;
        }
        type_0 = (ptr as usize)
            .wrapping_sub(core::mem::offset_of!(symt_ht, hash_elt))
            as *mut symt_ht;
        if (sym_tag as ::core::ffi::c_uint
            == SymTagNull as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*type_0).symt.tag as ::core::ffi::c_uint == sym_tag as ::core::ffi::c_uint)
            && !(*type_0).hash_elt.name.is_null()
            && strcmp((*type_0).hash_elt.name, typename) == 0
        {
            return &raw mut (*type_0).symt;
        }
    }
    SetLastError(ERROR_INVALID_NAME as DWORD);
    return ::core::ptr::null_mut::<symt>();
}

unsafe extern "C" fn symt_add_type(module: *mut module, symt: *mut symt) {
    let mut p: *mut *mut symt = core::ptr::null_mut::<*mut symt>();
    p = vector_add(core::ptr::addr_of_mut!((*module).vtypes), core::ptr::addr_of_mut!((*module).pool)) as *mut *mut symt;
    if !(!p.is_null()) {
        assert!(!p.is_null());
    }
    *p = symt;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_basic(
    module: *mut module,
    bt: BasicType,
    typename: *const ::core::ffi::c_char,
    size: ::core::ffi::c_uint,
) -> *mut symt_basic {
    let mut sym: *mut symt_basic = ::core::ptr::null_mut::<symt_basic>();

    if !typename.is_null() {
        sym = symt_find_type_by_name(module, SymTagBaseType, typename) as *mut symt_basic;
        if !sym.is_null()
            && (*sym).bt as ::core::ffi::c_uint == bt as ::core::ffi::c_uint
            && (*sym).size == size as ULONG_PTR
        {
            return sym;
        }
    }
    sym = pool_alloc(
        core::ptr::addr_of_mut!((*module).pool),
        ::core::mem::size_of::<symt_basic>() as size_t,
    ) as *mut symt_basic;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagBaseType;
        if !typename.is_null() {
            (*sym).hash_elt.name = pool_strdup(
                core::ptr::addr_of_mut!((*module).pool),
                typename,
            );
            hash_table_add(
                core::ptr::addr_of_mut!((*module).ht_types),
                core::ptr::addr_of_mut!((*sym).hash_elt),
            );
        } else {
            (*sym).hash_elt.name = ::core::ptr::null::<::core::ffi::c_char>();
        }
        (*sym).bt = bt;
        (*sym).size = size as ULONG_PTR;
        symt_add_type(module, core::ptr::addr_of_mut!((*sym).symt));
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_udt(
    mut module: *mut module,
    mut typename: *const ::core::ffi::c_char,
    mut size: ::core::ffi::c_uint,
    mut kind: UdtKind,
) -> *mut symt_udt {
    let mut sym: *mut symt_udt = ::core::ptr::null_mut::<symt_udt>();
    WINE_TRACE_!(__wine_dbch_dbghelp_symt,
        "Adding udt %s:%s\n",
        debugstr_w(core::ptr::addr_of_mut!((*module).module.ModuleName) as *mut WCHAR),
        typename
    );
    sym = pool_alloc(
        core::ptr::addr_of_mut!((*module).pool),
        core::mem::size_of::<symt_udt>() as usize,
    ) as *mut symt_udt;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagUDT;
        (*sym).kind = kind;
        (*sym).size = size as ::core::ffi::c_int;
        if !typename.is_null() {
            (*sym).hash_elt.name = pool_strdup(
                core::ptr::addr_of_mut!((*module).pool),
                typename,
            );
            hash_table_add(
                core::ptr::addr_of_mut!((*module).ht_types),
                core::ptr::addr_of_mut!((*sym).hash_elt),
            );
        } else {
            (*sym).hash_elt.name = ::core::ptr::null::<::core::ffi::c_char>();
        }
        vector_init(
            core::ptr::addr_of_mut!((*sym).vchildren),
            core::mem::size_of::<*mut symt>() as ::core::ffi::c_uint,
            8,
        );
        symt_add_type(module, core::ptr::addr_of_mut!((*sym).symt));
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_set_udt_size(module: *mut module, udt: *mut symt_udt, size: u32) -> BOOL {
    assert!((*udt).symt.tag == SymTagUDT);
    if vector_length(core::ptr::addr_of_mut!((*udt).vchildren)) != 0 {
        if (*udt).size as u32 != size {
            WINE_FIXME_!(__wine_dbch_dbghelp_symt,
                b"Changing size for %s from %u to %u\n\0".as_ptr() as *const i8,
                (*udt).hash_elt.name,
                (*udt).size,
                size,
            );
        }
        return TRUE;
    }
    (*udt).size = size as i32;
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn symt_add_udt_element(module: *mut module, udt_type: *mut symt_udt, name: *const c_char, elt_type: *mut symt, offset: c_uint, size: c_uint) -> BOOL {
    let mut m: *mut symt_data = core::ptr::null_mut::<symt_data>();
    let mut p: *mut *mut symt = core::ptr::null_mut::<*mut symt>();

    assert!((*udt_type).symt.tag as c_uint == SymTagUDT as c_uint);

    WINE_TRACE_!(__wine_dbch_dbghelp_symt,b"Adding %s to UDT %s\n\0".as_ptr() as *const c_char, name, (*udt_type).hash_elt.name);

    if !name.is_null() {
        let mut i: c_uint = 0;
        i = 0;
        while i < vector_length(core::ptr::addr_of_mut!((*udt_type).vchildren)) {
            m = *(vector_at(core::ptr::addr_of_mut!((*udt_type).vchildren), i) as *mut *mut symt_data);
            assert!(!m.is_null());
            assert!((*m).symt.tag as c_uint == SymTagData as c_uint);
            if strcmp((*m).hash_elt.name, name) == 0 {
                return TRUE;
            }
            i = i.wrapping_add(1);
        }
    }

    m = pool_alloc(core::ptr::addr_of_mut!((*module).pool), core::mem::size_of::<symt_data>() as size_t) as *mut symt_data;
    if m.is_null() {
        return FALSE;
    }
    memset(m as *mut c_void, 0, core::mem::size_of::<symt_data>() as size_t);
    (*m).symt.tag = SymTagData;
    (*m).hash_elt.name = if !name.is_null() {
        pool_strdup(core::ptr::addr_of_mut!((*module).pool), name) as *const c_char
    } else {
        b"\0".as_ptr() as *const c_char
    };
    (*m).hash_elt.next = core::ptr::null_mut::<hash_table_elt>();

    (*m).kind = DataIsMember;
    (*m).container = core::ptr::addr_of_mut!((*udt_type).symt);
    (*m).type_ = elt_type;
    (*m).u.member.offset = offset as LONG_PTR;
    (*m).u.member.length = (if (offset & 7) != 0 || (size & 7) != 0 {
        size
    } else {
        0
    }) as ULONG_PTR;
    p = vector_add(core::ptr::addr_of_mut!((*udt_type).vchildren), core::ptr::addr_of_mut!((*module).pool)) as *mut *mut symt;
    *p = core::ptr::addr_of_mut!((*m).symt);

    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_enum(
    mut module: *mut module,
    mut typename: *const ::core::ffi::c_char,
    mut basetype: *mut symt,
) -> *mut symt_enum {
    let mut sym: *mut symt_enum = core::ptr::null_mut::<symt_enum>();
    sym = pool_alloc(
        core::ptr::addr_of_mut!((*module).pool),
        core::mem::size_of::<symt_enum>() as usize,
    ) as *mut symt_enum;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagEnum;
        (*sym).name = if !typename.is_null() {
            pool_strdup(core::ptr::addr_of_mut!((*module).pool), typename)
        } else {
            core::ptr::null_mut::<::core::ffi::c_char>()
        };
        (*sym).base_type = basetype;
        vector_init(
            core::ptr::addr_of_mut!((*sym).vchildren),
            core::mem::size_of::<*mut symt>() as ::core::ffi::c_uint,
            8 as ::core::ffi::c_uint,
        );
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_add_enum_element(
    module: *mut module,
    enum_type: *mut symt_enum,
    name: *const core::ffi::c_char,
    value: core::ffi::c_int,
) -> BOOL {
    let mut e: *mut symt_data = core::ptr::null_mut::<symt_data>();
    let mut p: *mut *mut symt = core::ptr::null_mut::<*mut symt>();
    assert!(
        (*enum_type).symt.tag as core::ffi::c_uint
            == SymTagEnum as core::ffi::c_int as core::ffi::c_uint,
    );
    e = pool_alloc(
        &raw mut (*module).pool,
        core::mem::size_of::<symt_data>() as usize,
    ) as *mut symt_data;
    if e.is_null() {
        return FALSE;
    }
    (*e).symt.tag = SymTagData;
    (*e).hash_elt.name = pool_strdup(&raw mut (*module).pool, name);
    (*e).hash_elt.next = core::ptr::null_mut::<hash_table_elt>();
    (*e).kind = DataIsConstant;
    (*e).container = &raw mut (*enum_type).symt;
    (*e).type_ = (*enum_type).base_type;
    (*e).u.value.n1.n2.vt = VT_I4 as VARTYPE;
    (*e).u.value.n1.n2.n3.lVal = value as LONG;
    p = vector_add(
        &raw mut (*enum_type).vchildren,
        &raw mut (*module).pool,
    ) as *mut *mut symt;
    if p.is_null() {
        /* FIXME we leak e */
        return FALSE;
    }
    *p = &raw mut (*e).symt;
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_array(module: *mut module, min: i32, max: i32, base: *mut symt, index: *mut symt) -> *mut symt_array {
    let mut sym: *mut symt_array = core::ptr::null_mut();

    sym = pool_alloc(core::ptr::addr_of_mut!((*module).pool), core::mem::size_of::<symt_array>()) as *mut symt_array;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagArrayType;
        (*sym).start = min;
        (*sym).end = max;
        (*sym).base_type = base;
        (*sym).index_type = index;
        symt_add_type(module, core::ptr::addr_of_mut!((*sym).symt));
    }
    return sym;
}

unsafe extern "C" fn symt_array_count(module: *mut module, array: *const symt_array) -> DWORD {
    if (*array).end < 0 {
        let mut elem_size: DWORD64 = 0;
        /* One could want to also set the array->end field in array, but we won't do it
         * as long as all the get_type() helpers use const objects
         */
        if symt_get_info(
            module,
            (*array).base_type,
            TI_GET_LENGTH,
            core::ptr::addr_of_mut!(elem_size) as *mut core::ffi::c_void,
        ) != 0
            && elem_size != 0
        {
            return (-(*array).end as DWORD) / (elem_size as DWORD);
        }
        return 0;
    }
    return ((*array).end - (*array).start + 1) as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_function_signature(
    mut module: *mut module,
    mut ret_type: *mut symt,
    mut call_conv: CV_call_e,
) -> *mut symt_function_signature {
    let mut sym: *mut symt_function_signature = ::core::ptr::null_mut::<symt_function_signature>();
    sym = pool_alloc(
        &raw mut (*module).pool,
        ::core::mem::size_of::<symt_function_signature>() as size_t,
    ) as *mut symt_function_signature;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagFunctionType;
        (*sym).rettype = ret_type;
        vector_init(
            &raw mut (*sym).vchildren,
            ::core::mem::size_of::<*mut symt>() as ::core::ffi::c_uint,
            4 as ::core::ffi::c_uint,
        );
        (*sym).call_conv = call_conv;
        symt_add_type(module, &raw mut (*sym).symt);
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_add_function_signature_parameter(module: *mut module, sig_type: *mut symt_function_signature, param: *mut symt) -> BOOL {
    let mut p: *mut *mut symt = core::ptr::null_mut();
    let mut arg: *mut symt_function_arg_type = core::ptr::null_mut();

    assert!((*sig_type).symt.tag as u32 == SymTagFunctionType as u32);
    arg = pool_alloc(core::ptr::addr_of_mut!((*module).pool), core::mem::size_of::<symt_function_arg_type>()) as *mut symt_function_arg_type;
    if arg.is_null() {
        return FALSE;
    }
    (*arg).symt.tag = SymTagFunctionArgType;
    (*arg).arg_type = param;
    (*arg).container = core::ptr::addr_of_mut!((*sig_type).symt);
    p = vector_add(core::ptr::addr_of_mut!((*sig_type).vchildren), core::ptr::addr_of_mut!((*module).pool)) as *mut *mut symt;
    if p.is_null() {
        return FALSE; /* FIXME we leak arg */
    }
    *p = core::ptr::addr_of_mut!((*arg).symt);

    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_pointer(
    module: *mut module,
    ref_type: *mut symt,
    size: ULONG_PTR,
) -> *mut symt_pointer {
    let mut sym: *mut symt_pointer = core::ptr::null_mut::<symt_pointer>();
    sym = pool_alloc(
        core::ptr::addr_of_mut!((*module).pool),
        core::mem::size_of::<symt_pointer>() as size_t,
    ) as *mut symt_pointer;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagPointerType;
        (*sym).pointsto = ref_type;
        (*sym).size = size;
        symt_add_type(module, core::ptr::addr_of_mut!((*sym).symt));
    }
    return sym;
}
#[no_mangle]
pub unsafe extern "C" fn symt_new_typedef(
    mut module: *mut module,
    mut ref_0: *mut symt,
    mut name: *const ::core::ffi::c_char,
) -> *mut symt_typedef {
    let mut sym: *mut symt_typedef = ::core::ptr::null_mut::<symt_typedef>();
    sym = pool_alloc(
        &raw mut (*module).pool,
        ::core::mem::size_of::<symt_typedef>() as usize,
    ) as *mut symt_typedef;
    if !sym.is_null() {
        (*sym).symt.tag = SymTagTypedef;
        (*sym).type_ = ref_0;
        (*sym).hash_elt.name = pool_strdup(&raw mut (*module).pool, name);
        hash_table_add(&raw mut (*module).ht_types, &raw mut (*sym).hash_elt);
        symt_add_type(module, &raw mut (*sym).symt);
    }
    return sym;
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumTypes(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    let mut pair: module_pair = core::mem::zeroed();
    let mut buffer: [::core::ffi::c_char; core::mem::size_of::<SYMBOL_INFO>() + 256] = [0 as ::core::ffi::c_char; core::mem::size_of::<SYMBOL_INFO>() + 256];
    let mut sym_info: *mut SYMBOL_INFO = core::ptr::addr_of_mut!(buffer) as *mut SYMBOL_INFO;
    let mut tmp: *const ::core::ffi::c_char = core::ptr::null();
    let mut type_: *mut symt = core::ptr::null_mut();
    let mut size: DWORD64 = 0;
    let mut i: ::core::ffi::c_uint = 0;

    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }
    pair.requested = module_find_by_addr(pair.pcs, BaseOfDll, DMT_UNKNOWN);
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        return FALSE;
    }

    (*sym_info).SizeOfStruct = core::mem::size_of::<SYMBOL_INFO>() as ULONG;
    (*sym_info).MaxNameLen = (core::mem::size_of_val(&buffer)
        .wrapping_sub(core::mem::size_of::<SYMBOL_INFO>())) as ULONG;

    i = 0;
    while i < vector_length(core::ptr::addr_of_mut!((*pair.effective).vtypes)) {
        type_ = *(vector_at(core::ptr::addr_of_mut!((*pair.effective).vtypes), i) as *mut *mut symt);
        (*sym_info).TypeIndex = symt_ptr2index(pair.effective, type_) as ULONG;
        (*sym_info).Index = 0; /* FIXME */
        symt_get_info(pair.effective, type_, TI_GET_LENGTH, core::ptr::addr_of_mut!(size) as *mut c_void);
        (*sym_info).Size = size as ULONG;
        (*sym_info).ModBase = (*pair.requested).module.BaseOfImage as ULONG64;
        (*sym_info).Flags = 0; /* FIXME */
        (*sym_info).Value = 0; /* FIXME */
        (*sym_info).Address = 0; /* FIXME */
        (*sym_info).Register = 0; /* FIXME */
        (*sym_info).Scope = 0; /* FIXME */
        (*sym_info).Tag = (*type_).tag as ULONG;
        tmp = symt_get_name(type_);
        if !tmp.is_null() {
            (*sym_info).NameLen = min!(
                strlen(tmp),
                (*sym_info).MaxNameLen.wrapping_sub(1) as size_t,
            ) as ULONG;
            memcpy(
                core::ptr::addr_of_mut!((*sym_info).Name) as *mut CHAR as *mut ::core::ffi::c_void,
                tmp as *const ::core::ffi::c_void,
                (*sym_info).NameLen as size_t,
            );
            *(core::ptr::addr_of_mut!((*sym_info).Name) as *mut CHAR).offset((*sym_info).NameLen as isize) = 0 as CHAR;
        } else {
            (*sym_info).NameLen = 0;
            *(core::ptr::addr_of_mut!((*sym_info).Name) as *mut CHAR).offset((*sym_info).NameLen as isize) = 0 as CHAR;
        }
        if (EnumSymbolsCallback.unwrap_unchecked())(sym_info, (*sym_info).Size, UserContext) == 0 {
            break;
        }
        i = i.wrapping_add(1);
    }
    return TRUE;
}

unsafe extern "system" fn enum_types_AtoW(si: PSYMBOL_INFO, addr: ULONG, _et: PVOID) -> BOOL {
    let et: *mut enum_types_AtoW = _et as *mut enum_types_AtoW;
    let siW: *mut SYMBOL_INFOW =
        core::ptr::addr_of_mut!((*et).buffer) as *mut SYMBOL_INFOW;

    copy_symbolW(siW, si as *const SYMBOL_INFO);
    return (*et).callback.unwrap_unchecked()(
        siW as PSYMBOL_INFOW,
        addr,
        (*et).user as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumTypesW(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACKW,
    UserContext: PVOID,
) -> BOOL {
    let mut et: enum_types_AtoW = core::mem::zeroed();

    et.callback = EnumSymbolsCallback;
    et.user = UserContext;

    return SymEnumTypes(
        hProcess,
        BaseOfDll,
        Some(enum_types_AtoW as unsafe extern "system" fn(PSYMBOL_INFO, ULONG, PVOID) -> BOOL),
        core::ptr::addr_of_mut!(et) as PVOID,
    );
}
#[no_mangle]
pub unsafe extern "C" fn symt_get_info(
    module: *mut module,
    type_: *const symt,
    req: IMAGEHLP_SYMBOL_TYPE_INFO,
    pInfo: *mut ::core::ffi::c_void,
) -> BOOL {
    let mut len: u32 = 0;

    if type_.is_null() {
        return FALSE;
    }

    match req {
        TI_FINDCHILDREN => {
            let mut v: *const vector = core::ptr::null();
            let mut pt: *mut *mut symt = core::ptr::null_mut();
            let mut i: u32 = 0;
            let mut tifp: *mut TI_FINDCHILDREN_PARAMS = pInfo as *mut TI_FINDCHILDREN_PARAMS;

            match (*type_).tag {
                SymTagUDT => {
                    v = core::ptr::addr_of!((*(type_ as *const symt_udt)).vchildren);
                }
                SymTagEnum => {
                    v = core::ptr::addr_of!((*(type_ as *const symt_enum)).vchildren);
                }
                SymTagFunctionType => {
                    v = core::ptr::addr_of!((*(type_ as *const symt_function_signature)).vchildren);
                }
                SymTagFunction => {
                    v = core::ptr::addr_of!((*(type_ as *const symt_function)).vchildren);
                }
                _ => {
                    FIXME!(
                        "Unsupported sym-tag %s for find-children\n",
                        symt_get_tag_str((*type_).tag as DWORD)
                    );
                    return FALSE;
                }
            }
            i = 0;
            while i < (*tifp).Count {
                pt = vector_at(v, (*tifp).Start.wrapping_add(i)) as *mut *mut symt;
                if pt.is_null() {
                    return FALSE;
                }
                (*core::ptr::addr_of_mut!((*tifp).ChildId[0]).add(i as usize)) = symt_ptr2index(module, *pt);
                i = i.wrapping_add(1);
            }
        }

        TI_GET_ADDRESS => {
            return symt_get_address(type_, pInfo as *mut ULONG64);
        }

        TI_GET_BASETYPE => {
            match (*type_).tag {
                SymTagBaseType => {
                    *(pInfo as *mut DWORD) = (*(type_ as *const symt_basic)).bt as DWORD;
                }
                SymTagEnum => {
                    *(pInfo as *mut DWORD) = btInt as DWORD;
                }
                _ => {
                    return FALSE;
                }
            }
        }

        TI_GET_BITPOSITION => {
            if (*type_).tag == SymTagData
                && (*(type_ as *const symt_data)).kind == DataIsMember
                && (*(type_ as *const symt_data)).u.member.length != 0
            {
                *(pInfo as *mut DWORD) =
                    ((*(type_ as *const symt_data)).u.member.offset & 7) as DWORD;
            } else {
                return FALSE;
            }
        }

        TI_GET_CHILDRENCOUNT => {
            match (*type_).tag {
                SymTagUDT => {
                    *(pInfo as *mut DWORD) =
                        vector_length(core::ptr::addr_of!((*(type_ as *const symt_udt)).vchildren)) as DWORD;
                }
                SymTagEnum => {
                    *(pInfo as *mut DWORD) =
                        vector_length(core::ptr::addr_of!((*(type_ as *const symt_enum)).vchildren)) as DWORD;
                }
                SymTagFunctionType => {
                    *(pInfo as *mut DWORD) = vector_length(core::ptr::addr_of!(
                        (*(type_ as *const symt_function_signature)).vchildren
                    )) as DWORD;
                }
                SymTagFunction => {
                    *(pInfo as *mut DWORD) =
                        vector_length(core::ptr::addr_of!((*(type_ as *const symt_function)).vchildren)) as DWORD;
                }
                SymTagPointerType | SymTagArrayType | SymTagThunk => {
                    *(pInfo as *mut DWORD) = 0;
                }
                SymTagData | SymTagPublicSymbol | SymTagBaseType => {
                    return FALSE;
                }
                _ => {
                    FIXME!(
                        "Unsupported sym-tag %s for get-children-count\n",
                        symt_get_tag_str((*type_).tag as DWORD)
                    );
                    return FALSE;
                }
            }
        }

        TI_GET_COUNT => {
            match (*type_).tag {
                SymTagArrayType => {
                    *(pInfo as *mut DWORD) =
                        symt_array_count(module, type_ as *const symt_array) as DWORD;
                }
                SymTagFunctionType => {
                    /* this seems to be wrong for (future) C++ methods, where 0x74686973 /* 'this' */ parameter
                     * should be included in this value (and not in GET_CHILDREN_COUNT)
                     */
                    *(pInfo as *mut DWORD) = vector_length(core::ptr::addr_of!(
                        (*(type_ as *const symt_function_signature)).vchildren
                    )) as DWORD;
                }
                _ => {
                    return FALSE;
                }
            }
        }

        TI_GET_DATAKIND => {
            if (*type_).tag != SymTagData {
                return FALSE;
            }
            *(pInfo as *mut DWORD) = (*(type_ as *const symt_data)).kind as DWORD;
        }

        TI_GET_LENGTH => {
            match (*type_).tag {
                SymTagBaseType => {
                    *(pInfo as *mut DWORD64) = (*(type_ as *const symt_basic)).size as DWORD64;
                }
                SymTagFunction => {
                    *(pInfo as *mut DWORD64) = (*(type_ as *const symt_function)).size as DWORD64;
                }
                SymTagPointerType => {
                    *(pInfo as *mut DWORD64) = (*(type_ as *const symt_pointer)).size as DWORD64;
                }
                SymTagUDT => {
                    *(pInfo as *mut DWORD64) = (*(type_ as *const symt_udt)).size as DWORD64;
                }
                SymTagEnum => {
                    /* FIXME: should be size of base-type of enum !!! */
                    *(pInfo as *mut DWORD64) =
                        ::core::mem::size_of::<::core::ffi::c_int>() as usize as DWORD64;
                }
                SymTagData => {
                    if (*(type_ as *const symt_data)).kind != DataIsMember
                        || (*(type_ as *const symt_data)).u.member.length == 0
                    {
                        return FALSE;
                    }
                    *(pInfo as *mut DWORD64) =
                        (*(type_ as *const symt_data)).u.member.length as DWORD64;
                }
                SymTagArrayType => {
                    if symt_get_info(
                        module,
                        (*(type_ as *const symt_array)).base_type,
                        TI_GET_LENGTH,
                        pInfo,
                    ) == 0
                    {
                        return FALSE;
                    }
                    *(pInfo as *mut DWORD64) = (*(pInfo as *mut DWORD64))
                        .wrapping_mul(symt_array_count(module, type_ as *const symt_array) as DWORD64);
                }
                SymTagPublicSymbol => {
                    *(pInfo as *mut DWORD64) = (*(type_ as *const symt_public)).size as DWORD64;
                }
                SymTagTypedef => {
                    return symt_get_info(
                        module,
                        (*(type_ as *const symt_typedef)).type_,
                        TI_GET_LENGTH,
                        pInfo,
                    );
                }
                SymTagThunk => {
                    *(pInfo as *mut DWORD64) = (*(type_ as *const symt_thunk)).size as DWORD64;
                }
                SymTagLabel => {
                    *(pInfo as *mut DWORD64) = 0;
                }
                SymTagFunctionType => {
                    return FALSE;
                }
                _ => {
                    FIXME!(
                        "Unsupported sym-tag %s for get-length\n",
                        symt_get_tag_str((*type_).tag as DWORD)
                    );
                    return FALSE;
                }
            }
        }

        TI_GET_LEXICALPARENT => {
            match (*type_).tag {
                SymTagBlock => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_block)).container) as DWORD;
                }
                SymTagData => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_data)).container) as DWORD;
                }
                SymTagFunction => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_function)).container) as DWORD;
                }
                SymTagThunk => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_thunk)).container) as DWORD;
                }
                SymTagFunctionArgType => {
                    *(pInfo as *mut DWORD) = symt_ptr2index(
                        module,
                        (*(type_ as *const symt_function_arg_type)).container,
                    ) as DWORD;
                }
                _ => {
                    FIXME!(
                        "Unsupported sym-tag %s for get-lexical-parent\n",
                        symt_get_tag_str((*type_).tag as DWORD)
                    );
                    return FALSE;
                }
            }
        }

        TI_GET_NESTED => {
            match (*type_).tag {
                SymTagUDT | SymTagEnum => {
                    *(pInfo as *mut DWORD) = 0;
                }
                _ => {
                    return FALSE;
                }
            }
        }

        TI_GET_OFFSET => {
            match (*type_).tag {
                SymTagData => {
                    match (*(type_ as *const symt_data)).kind {
                        DataIsParam | DataIsLocal => {
                            *(pInfo as *mut ULONG) =
                                (*(type_ as *const symt_data)).u.var.offset as ULONG;
                        }
                        DataIsMember => {
                            *(pInfo as *mut ULONG) = ((*(type_ as *const symt_data)).u.member.offset
                                >> 3) as ULONG;
                        }
                        _ => {
                            FIXME!(
                                "Unknown kind (%u) for get-offset\n",
                                (*(type_ as *const symt_data)).kind as ::core::ffi::c_uint
                            );
                            return FALSE;
                        }
                    }
                }
                _ => {
                    FIXME!(
                        "Unsupported sym-tag %s for get-offset\n",
                        symt_get_tag_str((*type_).tag as DWORD)
                    );
                    return FALSE;
                }
            }
        }

        TI_GET_SYMNAME => {
            let name: *const ::core::ffi::c_char = symt_get_name(type_);
            if name.is_null() {
                return FALSE;
            }
            len = MultiByteToWideChar(
                CP_ACP,
                0,
                name as LPCSTR,
                -1,
                core::ptr::null_mut::<WCHAR>(),
                0,
            ) as u32;
            *(pInfo as *mut *mut WCHAR) = HeapAlloc(
                GetProcessHeap(),
                0,
                (len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as *mut WCHAR;
            if (*(pInfo as *mut *mut WCHAR)).is_null() {
                return FALSE;
            }
            MultiByteToWideChar(
                CP_ACP,
                0,
                name as LPCSTR,
                -1,
                *(pInfo as *mut *mut WCHAR),
                len as ::core::ffi::c_int,
            );
        }

        TI_GET_SYMTAG => {
            *(pInfo as *mut DWORD) = (*type_).tag as DWORD;
        }

        TI_GET_TYPE | TI_GET_TYPEID => {
            match (*type_).tag {
                /* hierarchical => hierarchical */
                SymTagArrayType => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_array)).base_type) as DWORD;
                }
                SymTagPointerType => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_pointer)).pointsto) as DWORD;
                }
                SymTagFunctionType => {
                    *(pInfo as *mut DWORD) = symt_ptr2index(
                        module,
                        (*(type_ as *const symt_function_signature)).rettype,
                    ) as DWORD;
                }
                SymTagTypedef => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_typedef)).type_) as DWORD;
                }
                /* lexical => hierarchical */
                SymTagData => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_data)).type_) as DWORD;
                }
                SymTagFunction => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_function)).type_) as DWORD;
                }
                SymTagEnum => {
                    *(pInfo as *mut DWORD) =
                        symt_ptr2index(module, (*(type_ as *const symt_enum)).base_type) as DWORD;
                }
                SymTagFunctionArgType => {
                    *(pInfo as *mut DWORD) = symt_ptr2index(
                        module,
                        (*(type_ as *const symt_function_arg_type)).arg_type,
                    ) as DWORD;
                }
                SymTagPublicSymbol | SymTagThunk | SymTagLabel => {
                    return FALSE;
                }
                _ => {
                    FIXME!(
                        "Unsupported sym-tag %s for get-type\n",
                        symt_get_tag_str((*type_).tag as DWORD)
                    );
                    return FALSE;
                }
            }
        }

        TI_GET_UDTKIND => {
            if (*type_).tag != SymTagUDT {
                return FALSE;
            }
            *(pInfo as *mut DWORD) = (*(type_ as *const symt_udt)).kind as DWORD;
        }

        TI_GET_VALUE => {
            if (*type_).tag != SymTagData {
                return FALSE;
            }
            match (*(type_ as *const symt_data)).kind {
                DataIsConstant => {
                    *(pInfo as *mut VARIANT) = (*(type_ as *const symt_data)).u.value;
                }
                DataIsLocal | DataIsParam => {
                    let mut loc: location = (*(type_ as *const symt_data)).u.var;
                    let mut i_0: ::core::ffi::c_uint = 0;
                    let mut modfmt: *mut module_format = core::ptr::null_mut::<module_format>();

                    if (loc.kind() as ::core::ffi::c_int) < loc_user as ::core::ffi::c_int {
                        return FALSE;
                    }
                    i_0 = 0 as ::core::ffi::c_uint;
                    while i_0 < DFI_LAST as ::core::ffi::c_uint {
                        modfmt = (*module).format_info[i_0 as usize];
                        if !modfmt.is_null() && (*modfmt).loc_compute.is_some() {
                            (*modfmt).loc_compute.unwrap_unchecked()(
                                (*module).process,
                                modfmt,
                                (*(type_ as *const symt_data)).container as *const symt_function,
                                core::ptr::addr_of_mut!(loc),
                            );
                            break;
                        }
                        i_0 = i_0.wrapping_add(1);
                    }
                    if loc.kind() as ::core::ffi::c_int != loc_absolute as ::core::ffi::c_int {
                        return FALSE;
                    }
                    (*(pInfo as *mut VARIANT)).n1.n2.vt = VT_UI4 as VARTYPE; /* FIXME */
                    (*(pInfo as *mut VARIANT)).n1.n2.n3.uiVal = loc.offset as USHORT;
                }
                _ => {
                    return FALSE;
                }
            }
        }

        TI_GET_CALLING_CONVENTION => {
            if (*type_).tag != SymTagFunctionType {
                return FALSE;
            }
            if (*(type_ as *const symt_function_signature)).call_conv as ::core::ffi::c_uint
                == -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint
            {
                *(pInfo as *mut DWORD) = CV_CALL_FAR_C as DWORD; /* FIXME */
            } else {
                *(pInfo as *mut DWORD) =
                    (*(type_ as *const symt_function_signature)).call_conv as DWORD;
            }
        }

        TI_GET_ARRAYINDEXTYPEID => {
            if (*type_).tag != SymTagArrayType {
                return FALSE;
            }
            *(pInfo as *mut DWORD) =
                symt_ptr2index(module, (*(type_ as *const symt_array)).index_type) as DWORD;
        }

        TI_GET_CLASSPARENTID => {
            /* FIXME: we don't support properly C++ for now, pretend this symbol doesn't
             * belong to a parent class
             */
            return FALSE;
        }

        TI_GET_ADDRESSOFFSET
        | TI_GET_SYMINDEX
        | TI_GET_THISADJUST
        | TI_GET_VIRTUALBASECLASS
        | TI_GET_VIRTUALBASEPOINTEROFFSET
        | TI_GET_VIRTUALTABLESHAPEID
        | TI_IS_EQUIV_TO => {
            FIXME!("Unsupported GetInfo request (%u)\n", req as ::core::ffi::c_uint);
            return FALSE;
        }

        _ => {
            FIXME!("Unknown GetInfo request (%u)\n", req as ::core::ffi::c_uint);
            return FALSE;
        }
    }

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymGetTypeInfo(
    hProcess: HANDLE,
    ModBase: DWORD64,
    TypeId: ULONG,
    GetType: IMAGEHLP_SYMBOL_TYPE_INFO,
    pInfo: PVOID,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: core::ptr::null_mut(),
        requested: core::ptr::null_mut(),
        effective: core::ptr::null_mut(),
    };

    pair.pcs = process_find_by_handle(hProcess);
    if pair.pcs.is_null() {
        return FALSE;
    }

    pair.requested = module_find_by_addr(pair.pcs, ModBase, DMT_UNKNOWN);
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        FIXME!(
            "Someone didn't properly set ModBase (%s)\n",
            wine_dbgstr_longlong(ModBase as ULONGLONG)
        );
        return FALSE;
    }

    return symt_get_info(
        pair.effective,
        symt_index2ptr(pair.effective, TypeId as DWORD),
        GetType,
        pInfo,
    );
}

#[no_mangle]
pub unsafe extern "system" fn SymGetTypeFromName(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    Name: PCSTR,
    Symbol: PSYMBOL_INFO,
) -> BOOL {
    let mut pcs: *mut process = process_find_by_handle(hProcess);
    let mut pair: module_pair = module_pair {
        pcs: core::ptr::null_mut::<process>(),
        requested: core::ptr::null_mut::<module>(),
        effective: core::ptr::null_mut::<module>(),
    };
    let mut type_: *mut symt = core::ptr::null_mut::<symt>();

    if pcs.is_null() {
        return FALSE;
    }
    pair.requested = module_find_by_addr(pcs, BaseOfDll as DWORD64, DMT_UNKNOWN);
    if module_get_debug(core::ptr::addr_of_mut!(pair)) == 0 {
        return FALSE;
    }
    type_ = symt_find_type_by_name(
        pair.effective,
        SymTagNull,
        Name as *const core::ffi::c_char,
    );
    if type_.is_null() {
        return FALSE;
    }
    (*Symbol).TypeIndex = symt_ptr2index(pair.effective, type_) as ULONG;

    return TRUE;
}
