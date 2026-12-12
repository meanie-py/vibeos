use crate::dbghelp::dwarf::attribute;
use crate::dbghelp::module::module_reset_debug_info;
use crate::dbghelp::source::source_new;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut include_defs: *mut include_def = ::core::ptr::null::<include_def>() as *mut include_def;

static mut num_include_def: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

static mut num_alloc_include_def: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

static mut cu_include_stack: [::core::ffi::c_int; 5120] = [0; 5120];

static mut cu_include_stk_idx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

static mut cu_vector: *mut *mut symt = ::core::ptr::null::<*mut symt>() as *mut *mut symt;

static mut cu_nrofentries: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

static mut stabs_basic: [*mut symt_basic; 36] =
    [::core::ptr::null::<symt_basic>() as *mut symt_basic; 36];

pub const N_STAB: u8 = 0xe0;
pub const N_PEXT: u8 = 0x10;
pub const N_TYPE: u8 = 0x1e;
pub const N_EXT: u8 = 0x01;
pub const N_UNDF: u8 = 0x00;
pub const N_ABS: u8 = 0x02;
pub const N_INDR: u8 = 0x0a;
pub const N_SECT: u8 = 0x0e;
pub const N_GSYM: u8 = 0x20;
pub const N_FUN: u8 = 0x24;
pub const N_STSYM: u8 = 0x26;
pub const N_LCSYM: u8 = 0x28;
pub const N_MAIN: u8 = 0x2a;
pub const N_ROSYM: u8 = 0x2c;
pub const N_BNSYM: u8 = 0x2e;
pub const N_OPT: u8 = 0x3c;
pub const N_RSYM: u8 = 0x40;
pub const N_SLINE: u8 = 0x44;
pub const N_ENSYM: u8 = 0x4e;
pub const N_SO: u8 = 0x64;
pub const N_OSO: u8 = 0x66;
pub const N_LSYM: u8 = 0x80;
pub const N_BINCL: u8 = 0x82;
pub const N_SOL: u8 = 0x84;
pub const N_PSYM: u8 = 0xa0;
pub const N_EINCL: u8 = 0xa2;
pub const N_LBRAC: u8 = 0xc0;
pub const N_EXCL: u8 = 0xc2;
pub const N_RBRAC: u8 = 0xe0;

#[repr(C)]
pub struct include_def {
    pub name: *mut i8,
    pub value: ULONG_PTR,
    pub vector: *mut *mut symt,
    pub nrofentries: i32,
}

pub const MAX_INCLUDES: usize = 5120;

// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp_stabs)

// PTS_DEBUG: flag-only object-like define (no value); enables debug paths.

#[repr(C)]
pub struct PTS_Error {
    pub ptr: *const i8,
    pub line: u32,
}

#[repr(C)]
pub struct ParseTypedefData {
    pub ptr: *const i8,
    pub buf: [i8; 1024],
    pub idx: i32,
    pub module: *mut module,
    pub errors: [PTS_Error; 16],
    pub err_idx: i32,
}

#[repr(C)]
pub struct pts_range_value {
    pub val: ULONGLONG,
    pub sign: i32,
}

pub const PENDING_VAR: i32 = 0;
pub const PENDING_LINE: i32 = 1;

#[repr(C)]
pub struct pending_loc_var {
    pub name: [i8; 256],
    pub type_: *mut symt,
    pub kind: DataKind,
    pub loc: location,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct pending_line {
    pub source_idx: i32,
    pub line_num: i32,
    pub offset: ULONG_PTR,
    pub load_offset: ULONG_PTR,
}

#[repr(C)]
pub union pending_object_u {
    pub var: core::mem::ManuallyDrop<pending_loc_var>,
    pub line: pending_line,
}

#[repr(C)]
pub struct pending_object {
    pub tag: i32,
    pub u: pending_object_u,
}

#[repr(C)]
pub struct pending_list {
    pub objs: *mut pending_object,
    pub num: u32,
    pub allocated: u32,
}

unsafe extern "C" fn stab_strcpy(dest: *mut ::core::ffi::c_char, mut sz: ::core::ffi::c_int, mut source: *const ::core::ffi::c_char) {
    let mut ptr: *mut ::core::ffi::c_char = dest;
    while *source as ::core::ffi::c_int != '\0' as i32 {
        if *source.offset(0 as isize) as ::core::ffi::c_int != ':' as i32 && {
            let t = sz;
            sz = sz - 1;
            t > 0
        } {
            let c = *source;
            source = source.offset(1);
            *ptr = c;
            ptr = ptr.offset(1);
        } else if *source.offset(1 as isize) as ::core::ffi::c_int == ':' as i32 && {
            sz -= 2;
            sz > 0
        } {
            let c1 = *source;
            source = source.offset(1);
            *ptr = c1;
            ptr = ptr.offset(1);
            let c2 = *source;
            source = source.offset(1);
            *ptr = c2;
            ptr = ptr.offset(1);
        } else {
            break;
        }
    }
    *ptr = '\0' as i32 as ::core::ffi::c_char;
    ptr = ptr.offset(-1);
    /* GCC emits, in some cases, a .<digit>+ suffix.
     * This is used for static variable inside functions, so
     * that we can have several such variables with same name in
     * the same compilation unit
     * We simply ignore that suffix when present (we also get rid
     * of it in ELF symtab parsing)
     */
    if ptr >= dest && isdigit(*ptr as ::core::ffi::c_int) != 0 {
        while ptr > dest && isdigit(*ptr as ::core::ffi::c_int) != 0 {
            ptr = ptr.offset(-1);
        }
        if *ptr as ::core::ffi::c_int == '.' as i32 {
            *ptr = '\0' as i32 as ::core::ffi::c_char;
        }
    }
    assert!(sz > 0);
}

unsafe extern "C" fn stabs_new_include(file: *const ::core::ffi::c_char, val: ULONG_PTR) -> ::core::ffi::c_int {
    if num_include_def == num_alloc_include_def {
        if include_defs.is_null() {
            num_alloc_include_def = 256 as ::core::ffi::c_int;
            include_defs = HeapAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY as DWORD,
                (::core::mem::size_of::<include_def>() as SIZE_T)
                    .wrapping_mul(num_alloc_include_def as SIZE_T),
            ) as *mut include_def;
            let _sizeof_index = 0 as usize;
        } else {
            num_alloc_include_def *= 2 as ::core::ffi::c_int;
            include_defs = HeapReAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY as DWORD,
                include_defs as PVOID,
                (::core::mem::size_of::<include_def>() as SIZE_T)
                    .wrapping_mul(num_alloc_include_def as SIZE_T),
            ) as *mut include_def;
            let _sizeof_index = 0 as usize;
        }
    }
    (*include_defs.offset(num_include_def as isize)).name = strcpy(
        HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (strlen(file) as SIZE_T).wrapping_add(1 as SIZE_T),
        ) as *mut ::core::ffi::c_char,
        file,
    );
    (*include_defs.offset(num_include_def as isize)).value = val;
    (*include_defs.offset(num_include_def as isize)).vector = ::core::ptr::null_mut::<*mut symt>();
    (*include_defs.offset(num_include_def as isize)).nrofentries = 0 as ::core::ffi::c_int;

    let fresh26 = num_include_def;
    num_include_def = num_include_def + 1;
    return fresh26;
}

unsafe extern "C" fn stabs_find_include(file: *const i8, val: ULONG_PTR) -> i32 {
    let mut i: i32;
    i = 0;
    while i < num_include_def {
        if val == (*include_defs.offset(i as isize)).value
            && strcmp(file, (*include_defs.offset(i as isize)).name) == 0
        {
            return i;
        }
        i += 1;
    }
    return -(1);
}

unsafe extern "C" fn stabs_add_include(mut idx: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if idx < 0 {
        return -1;
    }
    cu_include_stk_idx += 1;

    /* if this happens, just bump MAX_INCLUDES */
    /* we could also handle this as another dynarray */
    if !(cu_include_stk_idx < MAX_INCLUDES as i32) {
        assert!(false);
    }
    cu_include_stack[cu_include_stk_idx as usize] = idx;
    return cu_include_stk_idx;
}

unsafe extern "C" fn stabs_reset_includes() {
    /*
     * The struct symt:s that we would need to use are reset when
     * we start a new file. (at least the ones in filenr == 0)
     */
    cu_include_stk_idx = 0; /* keep 0 as index for the .c file itself */
    memset(cu_vector as *mut core::ffi::c_void, 0, core::mem::size_of_val(&*cu_vector.add(0)) * (cu_nrofentries as usize));
}

unsafe extern "C" fn stabs_free_includes() {
    let mut i: ::core::ffi::c_int;

    stabs_reset_includes();
    i = 0;
    while i < num_include_def {
        HeapFree(GetProcessHeap(), 0, (*include_defs.offset(i as isize)).name as PVOID);
        HeapFree(GetProcessHeap(), 0, (*include_defs.offset(i as isize)).vector as PVOID);
        i += 1;
    }
    HeapFree(GetProcessHeap(), 0, include_defs as PVOID);
    include_defs = ::core::ptr::null_mut::<include_def>();
    num_include_def = 0;
    num_alloc_include_def = 0;
    HeapFree(GetProcessHeap(), 0, cu_vector as PVOID);
    cu_vector = ::core::ptr::null_mut::<*mut symt>();
    cu_nrofentries = 0;
}

unsafe extern "C" fn stabs_find_ref(filenr: LONG_PTR, subnr: LONG_PTR) -> *mut *mut symt {
    let mut ret: *mut *mut symt = core::ptr::null_mut::<*mut symt>();

    /* FIXME: I could perhaps create a dummy include_def for each compilation
     * unit which would allow not to handle those two cases separately
     */
    if filenr == 0 as LONG_PTR {
        if (cu_nrofentries as LONG_PTR) <= subnr {
            cu_nrofentries = max!(
                (cu_nrofentries * 2 as ::core::ffi::c_int) as LONG_PTR,
                subnr + 1 as LONG_PTR,
            ) as ::core::ffi::c_int;
            if cu_vector.is_null() {
                let _ = 0 as usize;
                cu_vector = HeapAlloc(
                    GetProcessHeap(),
                    HEAP_ZERO_MEMORY as DWORD,
                    (core::mem::size_of::<*mut symt>() as SIZE_T)
                        .wrapping_mul(cu_nrofentries as SIZE_T),
                ) as *mut *mut symt;
            } else {
                let _ = 0 as usize;
                cu_vector = HeapReAlloc(
                    GetProcessHeap(),
                    HEAP_ZERO_MEMORY as DWORD,
                    cu_vector as PVOID,
                    (core::mem::size_of::<*mut symt>() as SIZE_T)
                        .wrapping_mul(cu_nrofentries as SIZE_T),
                ) as *mut *mut symt;
            }
        }
        ret = cu_vector.offset(subnr as isize) as *mut *mut symt;
    } else {
        let mut idef: *mut include_def = core::ptr::null_mut::<include_def>();

        assert!(filenr <= cu_include_stk_idx as LONG_PTR);
        idef = include_defs.offset(
            *(core::ptr::addr_of_mut!(cu_include_stack) as *mut ::core::ffi::c_int)
                .offset(filenr as isize) as isize,
        ) as *mut include_def;

        if (*idef).nrofentries as LONG_PTR <= subnr {
            (*idef).nrofentries = max!(
                ((*idef).nrofentries * 2 as ::core::ffi::c_int) as LONG_PTR,
                subnr + 1 as LONG_PTR,
            ) as ::core::ffi::c_int;
            if (*idef).vector.is_null() {
                let _ = 0 as usize;
                (*idef).vector = HeapAlloc(
                    GetProcessHeap(),
                    HEAP_ZERO_MEMORY as DWORD,
                    (core::mem::size_of::<*mut symt>() as SIZE_T)
                        .wrapping_mul((*idef).nrofentries as SIZE_T),
                ) as *mut *mut symt;
            } else {
                let _ = 0 as usize;
                (*idef).vector = HeapReAlloc(
                    GetProcessHeap(),
                    HEAP_ZERO_MEMORY as DWORD,
                    (*idef).vector as PVOID,
                    (core::mem::size_of::<*mut symt>() as SIZE_T)
                        .wrapping_mul((*idef).nrofentries as SIZE_T),
                ) as *mut *mut symt;
            }
        }
        ret = (*idef).vector.offset(subnr as isize) as *mut *mut symt;
    }

    WINE_TRACE!("(%ld,%ld) => %p (%p)\n", filenr, subnr, ret, *ret);
    return ret;
}

unsafe extern "C" fn stabs_read_type_enum(x: *mut *const ::core::ffi::c_char) -> *mut *mut symt {
    let mut filenr: LONG_PTR = 0;
    let mut subnr: LONG_PTR = 0;
    let mut iter: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    iter = *x;
    if *iter as ::core::ffi::c_int == '(' as i32 {
        iter = iter.offset(1);
        filenr = strtol(iter, core::ptr::addr_of_mut!(end), 10) as LONG_PTR;
        end = end.offset(1);
        iter = end;
        subnr = strtol(iter, core::ptr::addr_of_mut!(end), 10) as LONG_PTR;
        end = end.offset(1);
        iter = end;
    } else {
        filenr = 0 as LONG_PTR;
        subnr = strtol(iter, core::ptr::addr_of_mut!(end), 10) as LONG_PTR;
        iter = end;
    }
    *x = iter;
    return stabs_find_ref(filenr, subnr);
}

unsafe extern "C" fn stabs_pts_push(ptd: *mut ParseTypedefData, line: u32) {
    assert!((*ptd).err_idx < (core::mem::size_of::<[PTS_Error; 16]>() / core::mem::size_of::<PTS_Error>()) as i32);
    (*ptd).errors[(*ptd).err_idx as usize].line = line;
    (*ptd).errors[(*ptd).err_idx as usize].ptr = (*ptd).ptr;
    (*ptd).err_idx += 1;
}

unsafe extern "C" fn stabs_get_basic(ptd: *mut ParseTypedefData, basic: ::core::ffi::c_uint, symt: *mut *mut symt) -> ::core::ffi::c_int {
    if basic as usize >= (::core::mem::size_of::<[*mut symt_basic; 36]>() / ::core::mem::size_of::<*mut symt_basic>()) {
        stabs_pts_push(ptd, 329 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }
    if stabs_basic[basic as usize].is_null() {
        match basic {
            1 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btInt, b"int\0" as *const u8 as *const ::core::ffi::c_char, 4); }
            2 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btChar, b"char\0" as *const u8 as *const ::core::ffi::c_char, 1); }
            3 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btInt, b"short int\0" as *const u8 as *const ::core::ffi::c_char, 2); }
            4 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btInt, b"long int\0" as *const u8 as *const ::core::ffi::c_char, 4); }
            5 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btUInt, b"unsigned char\0" as *const u8 as *const ::core::ffi::c_char, 1); }
            6 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btInt, b"signed char\0" as *const u8 as *const ::core::ffi::c_char, 1); }
            7 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btUInt, b"unsigned short int\0" as *const u8 as *const ::core::ffi::c_char, 2); }
            8 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btUInt, b"unsigned int\0" as *const u8 as *const ::core::ffi::c_char, 4); }
            9 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btUInt, b"unsigned\0" as *const u8 as *const ::core::ffi::c_char, 2); }
            10 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btUInt, b"unsigned long int\0" as *const u8 as *const ::core::ffi::c_char, 2); }
            11 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btVoid, b"void\0" as *const u8 as *const ::core::ffi::c_char, 0); }
            12 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btFloat, b"float\0" as *const u8 as *const ::core::ffi::c_char, 4); }
            13 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btFloat, b"double\0" as *const u8 as *const ::core::ffi::c_char, 8); }
            14 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btFloat, b"long double\0" as *const u8 as *const ::core::ffi::c_char, 12); }
            15 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btInt, b"integer\0" as *const u8 as *const ::core::ffi::c_char, 4); }
            16 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btBool, b"bool\0" as *const u8 as *const ::core::ffi::c_char, 1); }
            25 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btComplex, b"float complex\0" as *const u8 as *const ::core::ffi::c_char, 8); }
            26 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btComplex, b"double complex\0" as *const u8 as *const ::core::ffi::c_char, 16); }
            30 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btWChar, b"wchar_t\0" as *const u8 as *const ::core::ffi::c_char, 2); }
            31 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btInt, b"long long int\0" as *const u8 as *const ::core::ffi::c_char, 8); }
            32 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btUInt, b"long long unsigned\0" as *const u8 as *const ::core::ffi::c_char, 8); }
            35 => { stabs_basic[basic as usize] = symt_new_basic((*ptd).module, btComplex, b"long double complex\0" as *const u8 as *const ::core::ffi::c_char, 24); }
            _ => {
                if 1 != 0 {
                    stabs_pts_push(ptd, 360 as ::core::ffi::c_uint);
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    *symt = &raw mut (*stabs_basic[basic as usize]).symt;
    return 0;
}

unsafe extern "C" fn stabs_pts_read_id(mut ptd: *mut ParseTypedefData) -> c_int {
    let mut first: *const c_char = (*ptd).ptr;
    let mut template: c_uint = 0 as c_uint;
    let mut ch: c_char = 0;

    loop {
        let fresh = (*ptd).ptr;
        (*ptd).ptr = (*ptd).ptr.add(1);
        ch = *fresh;
        if !(ch as c_int != '\0' as c_int) {
            break;
        }
        match ch as c_int {
            58 => {
                if template == 0 as c_uint {
                    let mut len: c_uint =
                        ((*ptd).ptr.offset_from(first) as isize - 1 as isize)
                            as c_uint;
                    // PTS_ABORTIF(ptd, len >= sizeof(ptd->buf) - ptd->idx);
                    if len as usize
                        >= (core::mem::size_of::<[c_char; 1024]>()).wrapping_sub((*ptd).idx as usize)
                    {
                        stabs_pts_push(ptd, 384);
                        return -1;
                    }
                    memcpy(
                        (core::ptr::addr_of_mut!((*ptd).buf) as *mut c_char)
                            .offset((*ptd).idx as isize) as *mut c_void,
                        first as *const c_void,
                        len as usize,
                    );
                    (*ptd).buf[((*ptd).idx as c_uint).wrapping_add(len) as usize] = '\0' as c_char;
                    (*ptd).idx = ((*ptd).idx as c_uint)
                        .wrapping_add(len.wrapping_add(1 as c_uint))
                        as c_int;
                    return 0 as c_int;
                }
            }
            60 => {
                template = template.wrapping_add(1);
            }
            62 => {
                // PTS_ABORTIF(ptd, template == FACT_0005);
                if template == 0 as c_uint {
                    stabs_pts_push(ptd, 392);
                    return -1;
                }
                template = template.wrapping_sub(1);
            }
            _ => {}
        }
    }
    return -(1 as c_int);
}

unsafe extern "C" fn stabs_pts_read_number(ptd: *mut ParseTypedefData, v: *mut LONG_PTR) -> ::core::ffi::c_int {
    let mut last: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    *v = strtol((*ptd).ptr as *const ::core::ffi::c_char, ::core::ptr::addr_of_mut!(last), 10) as LONG_PTR;
    if last == (*ptd).ptr as *mut ::core::ffi::c_char {
        stabs_pts_push(ptd, 403 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }
    (*ptd).ptr = last;
    return 0;
}

unsafe extern "C" fn stabs_pts_read_type_reference(
    ptd: *mut ParseTypedefData,
    filenr: *mut LONG_PTR,
    subnr: *mut LONG_PTR,
) -> i32 {
    if *(*ptd).ptr as i32 == '(' as i32 {
        /* '(' <int> ',' <int> ')' */
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if stabs_pts_read_number(ptd, filenr) == -1 {
            stabs_pts_push(ptd, 415);
            return -1;
        }
        let fresh68 = (*ptd).ptr;
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if *fresh68 as i32 != ',' as i32 {
            stabs_pts_push(ptd, 416);
            return -1;
        }
        if stabs_pts_read_number(ptd, subnr) == -1 {
            stabs_pts_push(ptd, 417);
            return -1;
        }
        let fresh69 = (*ptd).ptr;
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if *fresh69 as i32 != ')' as i32 {
            stabs_pts_push(ptd, 418);
            return -1;
        }
    } else {
        *filenr = 0;
        if stabs_pts_read_number(ptd, subnr) == -1 {
            stabs_pts_push(ptd, 423);
            return -1;
        }
    }
    return 0;
}

unsafe extern "C" fn stabs_pts_read_range_value(ptd: *mut ParseTypedefData, prv: *mut pts_range_value) -> ::core::ffi::c_int {
    let mut last: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    match *(*ptd).ptr as ::core::ffi::c_int {
        48 => {
            while *(*ptd).ptr as ::core::ffi::c_int == '0' as ::core::ffi::c_int {
                (*ptd).ptr = (*ptd).ptr.offset(1);
            }
            if *(*ptd).ptr as ::core::ffi::c_int >= '1' as ::core::ffi::c_int
                && *(*ptd).ptr as ::core::ffi::c_int <= '7' as ::core::ffi::c_int
            {
                match *(*ptd).ptr.offset(1 as isize) as ::core::ffi::c_int {
                    48 => {
                        // PTS_ABORTIF(ptd, ptr[0] != '1') expanded inline
                        if (*(*ptd).ptr.offset(0 as isize) as ::core::ffi::c_int != '1' as ::core::ffi::c_int) as ::core::ffi::c_int != 0 {
                            stabs_pts_push(ptd, 447 as ::core::ffi::c_uint);
                            return -1;
                        }
                        (*prv).sign = -1;
                        (*prv).val = 0;
                        while isdigit(*(*ptd).ptr as ::core::ffi::c_int) != 0 {
                            let fresh62 = (*ptd).ptr;
                            (*ptd).ptr = (*ptd).ptr.offset(1);
                            (*prv).val = ((*prv).val << 3)
                                .wrapping_add(*fresh62 as ULONGLONG)
                                .wrapping_sub('0' as ULONGLONG);
                        }
                    }
                    55 => {
                        (*prv).sign = 1;
                        (*prv).val = 0;
                        while isdigit(*(*ptd).ptr as ::core::ffi::c_int) != 0 {
                            let fresh63 = (*ptd).ptr;
                            (*ptd).ptr = (*ptd).ptr.offset(1);
                            (*prv).val = ((*prv).val << 3)
                                .wrapping_add(*fresh63 as ULONGLONG)
                                .wrapping_sub('0' as ULONGLONG);
                        }
                    }
                    _ => {
                        // PTS_ABORTIF(ptd, COMMENT_TOKEN_ECHO____) expanded inline
                        if (1) as ::core::ffi::c_int != 0 {
                            stabs_pts_push(ptd, 457 as ::core::ffi::c_uint);
                            return -1;
                        }
                    }
                }
            } else {
                (*prv).sign = 0;
            }
        }
        45 => {
            (*prv).sign = -1;
            (*ptd).ptr = (*ptd).ptr.offset(1);
            (*prv).val = strtoull((*ptd).ptr, core::ptr::addr_of_mut!(last), 10) as ULONGLONG;
            (*ptd).ptr = last;
        }
        43 | _ => {
            (*prv).sign = 1;
            (*prv).val = strtoull((*ptd).ptr, core::ptr::addr_of_mut!(last), 10) as ULONGLONG;
            (*ptd).ptr = last;
        }
    }
    return 0;
}

unsafe extern "C" fn stabs_pts_read_range(
    mut ptd: *mut ParseTypedefData,
    mut typename: *const ::core::ffi::c_char,
    mut dt: *mut *mut symt,
) -> ::core::ffi::c_int {
    let mut ref_0: *mut symt = ::core::ptr::null_mut::<symt>();
    let mut lo: pts_range_value = pts_range_value { val: 0, sign: 0 };
    let mut hi: pts_range_value = pts_range_value { val: 0, sign: 0 };
    let mut size: ::core::ffi::c_uint = 0;
    let mut bt: BasicType = btNoType;
    let mut i: ::core::ffi::c_int = 0;
    let mut v: ULONGLONG = 0;

    /* type ';' <int> ';' <int> ';' */
    if stabs_pts_read_type_def(
        ptd,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::addr_of_mut!(ref_0),
    ) == -1
    {
        stabs_pts_push(ptd, 488 as ::core::ffi::c_uint);
        return -1;
    }
    let fresh59 = (*ptd).ptr;
    (*ptd).ptr = (*ptd).ptr.offset(1);
    if *fresh59 as ::core::ffi::c_int != ';' as i32 {
        stabs_pts_push(ptd, 489 as ::core::ffi::c_uint);
        return -1;
    }
    if stabs_pts_read_range_value(ptd, ::core::ptr::addr_of_mut!(lo)) == -1 {
        stabs_pts_push(ptd, 490 as ::core::ffi::c_uint);
        return -1;
    }
    let fresh60 = (*ptd).ptr;
    (*ptd).ptr = (*ptd).ptr.offset(1);
    if *fresh60 as ::core::ffi::c_int != ';' as i32 {
        stabs_pts_push(ptd, 491 as ::core::ffi::c_uint);
        return -1;
    }
    if stabs_pts_read_range_value(ptd, ::core::ptr::addr_of_mut!(hi)) == -1 {
        stabs_pts_push(ptd, 492 as ::core::ffi::c_uint);
        return -1;
    }
    let fresh61 = (*ptd).ptr;
    (*ptd).ptr = (*ptd).ptr.offset(1);
    if *fresh61 as ::core::ffi::c_int != ';' as i32 {
        stabs_pts_push(ptd, 493 as ::core::ffi::c_uint);
        return -1;
    }

    /* basically, we don't use ref... in some cases, for example, float is declared
     * as a derived type of int... which won't help us... so we guess the types
     * from the various formats
     */
    if lo.sign == 0 && hi.sign < 0 {
        bt = btUInt;
        size = hi.val as ::core::ffi::c_uint;
    } else if lo.sign < 0 && hi.sign == 0 {
        bt = btUInt;
        size = lo.val as ::core::ffi::c_uint;
    } else if lo.sign > 0 && hi.sign == 0 {
        bt = btFloat;
        size = lo.val as ::core::ffi::c_uint;
    } else if lo.sign < 0 && hi.sign > 0 {
        v = (1 as ULONGLONG) << 7;
        i = 7;
        while i < 64 {
            if lo.val == v && hi.val == v.wrapping_sub(1 as ULONGLONG) {
                bt = btInt;
                size = ((i + 1) / 8)
                    as ::core::ffi::c_uint;
                break;
            }
            v <<= 8;
            i += 8;
        }
        if i >= 64 {
            stabs_pts_push(ptd, 527 as ::core::ffi::c_uint);
            return -1;
        }
    } else if lo.sign == 0 && hi.sign > 0 {
        if hi.val == 127 as ULONGLONG {
            /* specific case for char... */
            bt = btChar;
            size = 1 as ::core::ffi::c_uint;
        } else {
            v = 1 as ULONGLONG;
            i = 8;
            while i <= 64 {
                v <<= 8;
                if hi.val.wrapping_add(1 as ULONGLONG) == v {
                    bt = btUInt;
                    size = ((i + 1) / 8)
                        as ::core::ffi::c_uint;
                    break;
                }
                i += 8;
            }
            if i > 64 {
                stabs_pts_push(ptd, 549 as ::core::ffi::c_uint);
                return -1;
            }
        }
    } else {
        if (1) != 0 {
            stabs_pts_push(ptd, 552 as ::core::ffi::c_uint);
            return -1;
        }
    }

    *dt = ::core::ptr::addr_of_mut!(
        (*symt_new_basic((*ptd).module, bt, typename, size)).symt
    );
    return 0;
}

unsafe extern "C" fn stabs_pts_read_method_info(mut ptd: *mut ParseTypedefData) -> ::core::ffi::c_int {
    let mut dt: *mut symt = ::core::ptr::null_mut::<symt>();
    let mut tmp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut mthd: ::core::ffi::c_char = 0;
    loop {
        if stabs_pts_read_type_def(ptd, ::core::ptr::null::<::core::ffi::c_char>(), ::core::ptr::addr_of_mut!(dt))
            == -1
        {
            stabs_pts_push(ptd, 567 as ::core::ffi::c_uint);
            return -(1 as ::core::ffi::c_int);
        }
        if *(*ptd).ptr as ::core::ffi::c_int == ';' as i32 {
            (*ptd).ptr = (*ptd).ptr.offset(1);
        }
        if *(*ptd).ptr as ::core::ffi::c_int == ':' as i32 {
            tmp = strchr(
                (*ptd).ptr.offset(1 as isize),
                ';' as i32,
            );
            if tmp.is_null() {
                stabs_pts_push(ptd, 573 as ::core::ffi::c_uint);
                return -(1 as ::core::ffi::c_int);
            }
            (*ptd).ptr = tmp.offset(1 as isize);
        }
        if !(*(*ptd).ptr as ::core::ffi::c_int >= '0' as i32
            && *(*ptd).ptr as ::core::ffi::c_int <= '9' as i32)
        {
            stabs_pts_push(ptd, 576 as ::core::ffi::c_uint);
            return -(1 as ::core::ffi::c_int);
        }
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if !(*(*ptd).ptr.offset(0 as isize) as ::core::ffi::c_int >= 'A' as i32
            && *(*ptd).ptr as ::core::ffi::c_int <= 'D' as i32)
        {
            stabs_pts_push(ptd, 578 as ::core::ffi::c_uint);
            return -(1 as ::core::ffi::c_int);
        }
        (*ptd).ptr = (*ptd).ptr.offset(1);
        mthd = *(*ptd).ptr;
        if mthd as ::core::ffi::c_int != '.' as i32
            && mthd as ::core::ffi::c_int != '?' as i32
            && mthd as ::core::ffi::c_int != '*' as i32
        {
            stabs_pts_push(ptd, 580 as ::core::ffi::c_uint);
            return -(1 as ::core::ffi::c_int);
        }
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if mthd as ::core::ffi::c_int == '*' as i32 {
            let mut ofs: LONG_PTR = 0;
            if stabs_pts_read_number(ptd, ::core::ptr::addr_of_mut!(ofs)) == -1 {
                stabs_pts_push(ptd, 586 as ::core::ffi::c_uint);
                return -(1 as ::core::ffi::c_int);
            }
            let fresh56 = (*ptd).ptr;
            (*ptd).ptr = (*ptd).ptr.offset(1);
            if *fresh56 as ::core::ffi::c_int != ';' as i32 {
                stabs_pts_push(ptd, 587 as ::core::ffi::c_uint);
                return -(1 as ::core::ffi::c_int);
            }
            if stabs_pts_read_type_def(ptd, ::core::ptr::null::<::core::ffi::c_char>(), ::core::ptr::addr_of_mut!(dt))
                == -1
            {
                stabs_pts_push(ptd, 588 as ::core::ffi::c_uint);
                return -(1 as ::core::ffi::c_int);
            }
            let fresh57 = (*ptd).ptr;
            (*ptd).ptr = (*ptd).ptr.offset(1);
            if *fresh57 as ::core::ffi::c_int != ';' as i32 {
                stabs_pts_push(ptd, 589 as ::core::ffi::c_uint);
                return -(1 as ::core::ffi::c_int);
            }
        }
        if !(*(*ptd).ptr as ::core::ffi::c_int != ';' as i32) {
            break;
        }
    }
    (*ptd).ptr = (*ptd).ptr.offset(1);
    return 0;
}

unsafe extern "C" fn stabs_pts_read_aggregate(
    mut ptd: *mut ParseTypedefData,
    mut sdt: *mut symt_udt,
) -> ::core::ffi::c_int {
    let mut sz: LONG_PTR = 0;
    let mut ofs: LONG_PTR = 0;
    let mut adt: *mut symt = ::core::ptr::null_mut::<symt>();
    let mut dt: *mut symt = ::core::ptr::null_mut::<symt>();
    let mut idx: ::core::ffi::c_int = 0;
    let mut doadd: ::core::ffi::c_int = 0;
    if stabs_pts_read_number(ptd, &raw mut sz) == -1 {
        stabs_pts_push(ptd, 606 as ::core::ffi::c_uint);
        return -1;
    }
    doadd = symt_set_udt_size((*ptd).module, sdt, sz as ::core::ffi::c_uint) as ::core::ffi::c_int;
    if *(*ptd).ptr as ::core::ffi::c_int == '!' as i32 {
        let mut num_classes: LONG_PTR = 0;
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if stabs_pts_read_number(ptd, &raw mut num_classes) == -1 {
            stabs_pts_push(ptd, 614 as ::core::ffi::c_uint);
            return -1;
        }
        let fresh41 = (*ptd).ptr;
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if *fresh41 as ::core::ffi::c_int != ',' as i32 {
            stabs_pts_push(ptd, 615 as ::core::ffi::c_uint);
            return -1;
        }
        loop {
            num_classes -= 1;
            if !(num_classes >= 0) {
                break;
            }
            (*ptd).ptr = (*ptd).ptr.offset(2 as isize);
            if stabs_pts_read_number(ptd, &raw mut ofs) == -1 {
                stabs_pts_push(ptd, 619 as ::core::ffi::c_uint);
                return -1;
            }
            let fresh42 = (*ptd).ptr;
            (*ptd).ptr = (*ptd).ptr.offset(1);
            if *fresh42 as ::core::ffi::c_int != ',' as i32 {
                stabs_pts_push(ptd, 620 as ::core::ffi::c_uint);
                return -1;
            }
            if stabs_pts_read_type_def(
                ptd,
                ::core::ptr::null::<::core::ffi::c_char>(),
                &raw mut adt,
            ) == -1
            {
                stabs_pts_push(ptd, 622 as ::core::ffi::c_uint);
                return -1;
            }
            if doadd != 0 && !adt.is_null() {
                let mut tmp: [::core::ffi::c_char; 256] =
                    [0; 256];
                let mut size: DWORD64 = 0;
                strcpy(
                    &raw mut tmp as *mut ::core::ffi::c_char,
                    b"__inherited_class_\0" as *const u8 as *const ::core::ffi::c_char,
                );
                strcat(
                    &raw mut tmp as *mut ::core::ffi::c_char,
                    symt_get_name(adt),
                );
                symt_get_info(
                    (*ptd).module,
                    adt,
                    TI_GET_LENGTH,
                    &raw mut size as *mut ::core::ffi::c_void,
                );
                symt_add_udt_element(
                    (*ptd).module,
                    sdt,
                    &raw mut tmp as *mut ::core::ffi::c_char,
                    adt,
                    ofs as ::core::ffi::c_uint,
                    (size as DWORD).wrapping_mul(8 as DWORD) as ::core::ffi::c_uint,
                );
            }
            let fresh43 = (*ptd).ptr;
            (*ptd).ptr = (*ptd).ptr.offset(1);
            if *fresh43 as ::core::ffi::c_int != ';' as i32 {
                stabs_pts_push(ptd, 641 as ::core::ffi::c_uint);
                return -1;
            }
        }
    }
    while *(*ptd).ptr as ::core::ffi::c_int != ';' as i32 {
        idx = (*ptd).idx;
        if *(*ptd).ptr.offset(0 as isize) as ::core::ffi::c_int == '$' as i32
            && *(*ptd).ptr.offset(1 as isize) as ::core::ffi::c_int
                == 'v' as i32
        {
            let mut x: LONG_PTR = 0;
            if *(*ptd).ptr.offset(2 as isize) as ::core::ffi::c_int
                == 'f' as i32
            {
                (*ptd).ptr = (*ptd).ptr.offset(3 as isize);
                stabs_read_type_enum(&raw mut (*ptd).ptr);
                let fresh44 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh44 as ::core::ffi::c_int != ':' as i32 {
                    stabs_pts_push(ptd, 665 as ::core::ffi::c_uint);
                    return -1;
                }
                if stabs_pts_read_type_def(
                    ptd,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    &raw mut dt,
                ) == -1
                {
                    stabs_pts_push(ptd, 666 as ::core::ffi::c_uint);
                    return -1;
                }
                let fresh45 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh45 as ::core::ffi::c_int != ',' as i32 {
                    stabs_pts_push(ptd, 667 as ::core::ffi::c_uint);
                    return -1;
                }
                if stabs_pts_read_number(ptd, &raw mut x) == -1 {
                    stabs_pts_push(ptd, 668 as ::core::ffi::c_uint);
                    return -1;
                }
                let fresh46 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh46 as ::core::ffi::c_int != ';' as i32 {
                    stabs_pts_push(ptd, 669 as ::core::ffi::c_uint);
                    return -1;
                }
                (*ptd).idx = idx;
                continue;
            } else if *(*ptd).ptr.offset(2 as isize) as ::core::ffi::c_int
                == 'b' as i32
            {
                (*ptd).ptr = (*ptd).ptr.offset(3 as isize);
                if stabs_pts_read_type_def(
                    ptd,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    &raw mut dt,
                ) == -1
                {
                    stabs_pts_push(ptd, 676 as ::core::ffi::c_uint);
                    return -1;
                }
                let fresh47 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh47 as ::core::ffi::c_int != ':' as i32 {
                    stabs_pts_push(ptd, 677 as ::core::ffi::c_uint);
                    return -1;
                }
                if stabs_pts_read_type_def(
                    ptd,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    &raw mut dt,
                ) == -1
                {
                    stabs_pts_push(ptd, 678 as ::core::ffi::c_uint);
                    return -1;
                }
                let fresh48 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh48 as ::core::ffi::c_int != ',' as i32 {
                    stabs_pts_push(ptd, 679 as ::core::ffi::c_uint);
                    return -1;
                }
                if stabs_pts_read_number(ptd, &raw mut x) == -1 {
                    stabs_pts_push(ptd, 680 as ::core::ffi::c_uint);
                    return -1;
                }
                let fresh49 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh49 as ::core::ffi::c_int != ';' as i32 {
                    stabs_pts_push(ptd, 681 as ::core::ffi::c_uint);
                    return -1;
                }
                (*ptd).idx = idx;
                continue;
            }
        }
        if stabs_pts_read_id(ptd) == -1 {
            stabs_pts_push(ptd, 687 as ::core::ffi::c_uint);
            return -1;
        }
        if *(*ptd).ptr as ::core::ffi::c_int == ':' as i32 {
            (*ptd).ptr = (*ptd).ptr.offset(1);
            stabs_pts_read_method_info(ptd);
            (*ptd).idx = idx;
        } else {
            if *(*ptd).ptr as ::core::ffi::c_int == '/' as i32 {
                (*ptd).ptr = (*ptd).ptr.offset(2 as isize);
            }
            if stabs_pts_read_type_def(
                ptd,
                ::core::ptr::null::<::core::ffi::c_char>(),
                &raw mut adt,
            ) == -1
            {
                stabs_pts_push(ptd, 703 as ::core::ffi::c_uint);
                return -1;
            }
            let fresh50 = (*ptd).ptr;
            (*ptd).ptr = (*ptd).ptr.offset(1);
            match *fresh50 as ::core::ffi::c_int {
                // case ','
                44 => {
                    if stabs_pts_read_number(ptd, &raw mut ofs) == -1 {
                        stabs_pts_push(ptd, 708 as ::core::ffi::c_uint);
                        return -1;
                    }
                    let fresh51 = (*ptd).ptr;
                    (*ptd).ptr = (*ptd).ptr.offset(1);
                    if *fresh51 as ::core::ffi::c_int != ',' as i32 {
                        stabs_pts_push(ptd, 709 as ::core::ffi::c_uint);
                        return -1;
                    }
                    if stabs_pts_read_number(ptd, &raw mut sz) == -1 {
                        stabs_pts_push(ptd, 710 as ::core::ffi::c_uint);
                        return -1;
                    }
                    let fresh52 = (*ptd).ptr;
                    (*ptd).ptr = (*ptd).ptr.offset(1);
                    if *fresh52 as ::core::ffi::c_int != ';' as i32 {
                        stabs_pts_push(ptd, 711 as ::core::ffi::c_uint);
                        return -1;
                    }
                    if doadd != 0 {
                        symt_add_udt_element(
                            (*ptd).module,
                            sdt,
                            (&raw mut (*ptd).buf as *mut ::core::ffi::c_char).offset(idx as isize),
                            adt,
                            ofs as ::core::ffi::c_uint,
                            sz as ::core::ffi::c_uint,
                        );
                    }
                }
                // case ':'
                58 => {
                    let mut tmp_0: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    tmp_0 = strchr((*ptd).ptr, ';' as i32);
                    if tmp_0.is_null() {
                        stabs_pts_push(ptd, 719 as ::core::ffi::c_uint);
                        return -1;
                    }
                    (*ptd).ptr = tmp_0.offset(1 as isize);
                }
                // default
                _ => {
                    if TRUE != 0 {
                        stabs_pts_push(ptd, 724 as ::core::ffi::c_uint);
                        return -1;
                    }
                }
            }
            (*ptd).idx = idx;
        }
    }
    let fresh53 = (*ptd).ptr;
    (*ptd).ptr = (*ptd).ptr.offset(1);
    if *fresh53 as ::core::ffi::c_int != ';' as i32 {
        stabs_pts_push(ptd, 728 as ::core::ffi::c_uint);
        return -1;
    }
    if *(*ptd).ptr as ::core::ffi::c_int == '~' as i32 {
        (*ptd).ptr = (*ptd).ptr.offset(1);
        let fresh54 = (*ptd).ptr;
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if *fresh54 as ::core::ffi::c_int != '%' as i32 {
            stabs_pts_push(ptd, 732 as ::core::ffi::c_uint);
            return -1;
        }
        if stabs_pts_read_type_def(
            ptd,
            ::core::ptr::null::<::core::ffi::c_char>(),
            &raw mut dt,
        ) == -1
        {
            stabs_pts_push(ptd, 733 as ::core::ffi::c_uint);
            return -1;
        }
        let fresh55 = (*ptd).ptr;
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if *fresh55 as ::core::ffi::c_int != ';' as i32 {
            stabs_pts_push(ptd, 734 as ::core::ffi::c_uint);
            return -1;
        }
    }
    return 0;
}

unsafe extern "C" fn stabs_pts_read_enum(
    ptd: *mut ParseTypedefData,
    edt: *mut symt_enum,
) -> ::core::ffi::c_int {
    let mut value: LONG_PTR = 0;
    let mut idx: ::core::ffi::c_int = 0;
    while *(*ptd).ptr as ::core::ffi::c_int != ';' as ::core::ffi::c_int {
        idx = (*ptd).idx;
        if stabs_pts_read_id(ptd) == -1 {
            stabs_pts_push(ptd, 748 as ::core::ffi::c_uint);
            return -1;
        }
        if stabs_pts_read_number(ptd, core::ptr::addr_of_mut!(value)) == -1 {
            stabs_pts_push(ptd, 749 as ::core::ffi::c_uint);
            return -1;
        }
        let fresh58 = (*ptd).ptr;
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if *fresh58 as ::core::ffi::c_int != ',' as ::core::ffi::c_int {
            stabs_pts_push(ptd, 750 as ::core::ffi::c_uint);
            return -1;
        }
        symt_add_enum_element(
            (*ptd).module,
            edt,
            (core::ptr::addr_of_mut!((*ptd).buf) as *mut ::core::ffi::c_char).offset(idx as isize),
            value as ::core::ffi::c_int,
        );
        (*ptd).idx = idx;
    }
    (*ptd).ptr = (*ptd).ptr.offset(1);
    return 0;
}

unsafe extern "C" fn stabs_pts_read_array(
    ptd: *mut ParseTypedefData,
    adt: *mut *mut symt,
) -> ::core::ffi::c_int {
    let mut lo: LONG_PTR = 0;
    let mut hi: LONG_PTR = 0;
    let mut range_dt: *mut symt = core::ptr::null_mut();
    let mut base_dt: *mut symt = core::ptr::null_mut();

    /* ar<typeinfo_nodef>;<int>;<int>;<typeinfo> */

    let fresh64 = (*ptd).ptr;
    (*ptd).ptr = (*ptd).ptr.offset(1);
    if *fresh64 as ::core::ffi::c_int != 'r' as i32 {
        stabs_pts_push(ptd, 767 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }

    if stabs_pts_read_type_def(
        ptd,
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::addr_of_mut!(range_dt),
    ) == -1
    {
        stabs_pts_push(ptd, 769 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }
    let fresh65 = (*ptd).ptr;
    (*ptd).ptr = (*ptd).ptr.offset(1);
    if *fresh65 as ::core::ffi::c_int != ';' as i32 {
        stabs_pts_push(ptd, 770 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }

    if stabs_pts_read_number(ptd, core::ptr::addr_of_mut!(lo)) == -1 {
        stabs_pts_push(ptd, 771 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }
    let fresh66 = (*ptd).ptr;
    (*ptd).ptr = (*ptd).ptr.offset(1);
    if *fresh66 as ::core::ffi::c_int != ';' as i32 {
        stabs_pts_push(ptd, 772 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }

    if stabs_pts_read_number(ptd, core::ptr::addr_of_mut!(hi)) == -1 {
        stabs_pts_push(ptd, 773 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }
    let fresh67 = (*ptd).ptr;
    (*ptd).ptr = (*ptd).ptr.offset(1);
    if *fresh67 as ::core::ffi::c_int != ';' as i32 {
        stabs_pts_push(ptd, 774 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }

    if stabs_pts_read_type_def(
        ptd,
        core::ptr::null::<::core::ffi::c_char>(),
        core::ptr::addr_of_mut!(base_dt),
    ) == -1
    {
        stabs_pts_push(ptd, 776 as ::core::ffi::c_uint);
        return -(1 as ::core::ffi::c_int);
    }

    *adt = core::ptr::addr_of_mut!(
        (*symt_new_array(
            (*ptd).module,
            lo as ::core::ffi::c_int,
            hi as ::core::ffi::c_int,
            base_dt,
            range_dt,
        ))
        .symt
    );
    return 0;
}

unsafe extern "C" fn stabs_pts_read_type_def(
    ptd: *mut ParseTypedefData,
    typename: *const core::ffi::c_char,
    ret_dt: *mut *mut symt,
) -> i32 {
    let mut idx: i32 = 0;
    let mut sz: LONG_PTR = -1;
    let mut new_dt: *mut symt = core::ptr::null_mut();
    let mut ref_dt: *mut symt = core::ptr::null_mut();
    let mut filenr1: LONG_PTR = 0;
    let mut subnr1: LONG_PTR = 0;
    let mut tmp: LONG_PTR = 0;

    if stabs_pts_read_type_reference(ptd, core::ptr::addr_of_mut!(filenr1), core::ptr::addr_of_mut!(subnr1)) == -1 {
        stabs_pts_push(ptd, 795);
        return -1;
    }

    while *(*ptd).ptr as i32 == '=' as i32 {
        (*ptd).ptr = (*ptd).ptr.offset(1);
        if !new_dt.is_null() {
            stabs_pts_push(ptd, 800);
            return -1;
        }

        match *(*ptd).ptr as i32 {
            64 => {
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *(*ptd).ptr as i32 == 's' as i32 {
                    (*ptd).ptr = (*ptd).ptr.offset(1);
                    if stabs_pts_read_number(ptd, core::ptr::addr_of_mut!(sz)) == -1 {
                        ERR!("Not an attribute... NIY\n");
                        (*ptd).ptr = (*ptd).ptr.offset(-(2 as isize));
                        return -1;
                    }
                    let fresh29 = (*ptd).ptr;
                    (*ptd).ptr = (*ptd).ptr.offset(1);
                    if *fresh29 as i32 != ';' as i32 {
                        stabs_pts_push(ptd, 815);
                        return -1;
                    }
                }
            }
            _ => {}
        }

        let fresh30 = (*ptd).ptr;
        (*ptd).ptr = (*ptd).ptr.offset(1);
        match *fresh30 as i32 {
            42 | 38 => {
                if stabs_pts_read_type_def(ptd, core::ptr::null(), core::ptr::addr_of_mut!(ref_dt)) == -1 {
                    stabs_pts_push(ptd, 824);
                    return -1;
                }
                new_dt = core::ptr::addr_of_mut!(
                    (*symt_new_pointer(
                        (*ptd).module,
                        ref_dt,
                        core::mem::size_of::<*mut core::ffi::c_void>() as ULONG_PTR,
                    ))
                    .symt
                );
            }
            107 | 66 => {
                if stabs_pts_read_type_def(ptd, typename, core::ptr::addr_of_mut!(new_dt)) == -1 {
                    stabs_pts_push(ptd, 830);
                    return -1;
                }
            }
            40 => {
                (*ptd).ptr = (*ptd).ptr.offset(-1);
                if stabs_pts_read_type_def(ptd, typename, core::ptr::addr_of_mut!(new_dt)) == -1 {
                    stabs_pts_push(ptd, 834);
                    return -1;
                }
            }
            97 => {
                if stabs_pts_read_array(ptd, core::ptr::addr_of_mut!(new_dt)) == -1 {
                    stabs_pts_push(ptd, 837);
                    return -1;
                }
            }
            114 => {
                if stabs_pts_read_range(ptd, typename, core::ptr::addr_of_mut!(new_dt)) == -1 {
                    stabs_pts_push(ptd, 840);
                    return -1;
                }
                ASSERT!((*stabs_find_ref(filenr1, subnr1)).is_null());
                *stabs_find_ref(filenr1, subnr1) = new_dt;
            }
            102 => {
                if stabs_pts_read_type_def(ptd, core::ptr::null(), core::ptr::addr_of_mut!(ref_dt)) == -1 {
                    stabs_pts_push(ptd, 845);
                    return -1;
                }
                new_dt = core::ptr::addr_of_mut!(
                    (*symt_new_function_signature(
                        (*ptd).module,
                        ref_dt,
                        (-(1) as i32) as CV_call_e,
                    ))
                    .symt
                );
            }
            101 => {
                let _ = stabs_get_basic(ptd, 1 as u32, core::ptr::addr_of_mut!(ref_dt));
                new_dt = core::ptr::addr_of_mut!(
                    (*symt_new_enum((*ptd).module, typename, ref_dt)).symt
                );
                if stabs_pts_read_enum(ptd, new_dt as *mut symt_enum) == -1 {
                    stabs_pts_push(ptd, 851);
                    return -1;
                }
            }
            115 | 117 => {
                let mut udt: *mut symt_udt = core::ptr::null_mut();
                let kind: UdtKind = if *(*ptd).ptr.offset(-(1 as isize)) as i32 == 's' as i32 {
                    UdtStruct
                } else {
                    UdtUnion
                };
                udt = *stabs_find_ref(filenr1, subnr1) as *mut symt_udt;
                if udt.is_null() {
                    udt = symt_new_udt(
                        (*ptd).module,
                        typename,
                        0 as u32,
                        kind,
                    );
                    let fresh32 = core::ptr::addr_of_mut!((*udt).symt);
                    *stabs_find_ref(filenr1, subnr1) = fresh32;
                    new_dt = fresh32;
                } else {
                    let mut l1: u32 = 0;
                    let mut l2: u32 = 0;
                    if (*udt).symt.tag as u32 != SymTagUDT as u32 {
                        ERR!(
                            "Forward declaration (%p/%s) is not an aggregate (%u)\n",
                            udt,
                            symt_get_name(core::ptr::addr_of_mut!((*udt).symt)),
                            (*udt).symt.tag as u32
                        );
                        return -1;
                    }
                    l1 = strlen((*udt).hash_elt.name) as u32;
                    l2 = strlen(typename) as u32;
                    if l1 > l2
                        || strcmp(
                            (*udt).hash_elt.name,
                            typename.offset(l2 as isize).offset(-(l1 as isize)),
                        ) != 0
                    {
                        ERR!(
                            "Forward declaration name mismatch %s <> %s\n",
                            (*udt).hash_elt.name,
                            typename
                        );
                    }
                    new_dt = core::ptr::addr_of_mut!((*udt).symt);
                }
                if stabs_pts_read_aggregate(ptd, udt) == -1 {
                    stabs_pts_push(ptd, 894);
                    return -1;
                }
            }
            120 => {
                idx = (*ptd).idx;
                let fresh33 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                tmp = *fresh33 as LONG_PTR;
                if stabs_pts_read_id(ptd) == -1 {
                    stabs_pts_push(ptd, 900);
                    return -1;
                }
                match tmp {
                    101 => {
                        // 'e'
                        let _ = stabs_get_basic(ptd, 1 as u32, core::ptr::addr_of_mut!(ref_dt));
                        new_dt = core::ptr::addr_of_mut!(
                            (*symt_new_enum(
                                (*ptd).module,
                                (core::ptr::addr_of_mut!((*ptd).buf) as *mut core::ffi::c_char).offset(idx as isize),
                                ref_dt,
                            ))
                            .symt
                        );
                    }
                    115 => {
                        // 's'
                        new_dt = core::ptr::addr_of_mut!(
                            (*symt_new_udt(
                                (*ptd).module,
                                (core::ptr::addr_of_mut!((*ptd).buf) as *mut core::ffi::c_char).offset(idx as isize),
                                0 as u32,
                                UdtStruct,
                            ))
                            .symt
                        );
                    }
                    117 => {
                        // 'u'
                        new_dt = core::ptr::addr_of_mut!(
                            (*symt_new_udt(
                                (*ptd).module,
                                (core::ptr::addr_of_mut!((*ptd).buf) as *mut core::ffi::c_char).offset(idx as isize),
                                0 as u32,
                                UdtUnion,
                            ))
                            .symt
                        );
                    }
                    _ => return -1,
                }
                (*ptd).idx = idx;
            }
            45 => {
                if stabs_pts_read_number(ptd, core::ptr::addr_of_mut!(tmp)) == -1 {
                    stabs_pts_push(ptd, 920);
                    return -1;
                }
                if stabs_get_basic(ptd, tmp as u32, core::ptr::addr_of_mut!(new_dt)) == -1 {
                    stabs_pts_push(ptd, 921);
                    return -1;
                }
                let fresh34 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh34 as i32 != ';' as i32 {
                    stabs_pts_push(ptd, 922);
                    return -1;
                }
            }
            35 => {
                if *(*ptd).ptr as i32 == '#' as i32 {
                    (*ptd).ptr = (*ptd).ptr.offset(1);
                    if stabs_pts_read_type_def(ptd, core::ptr::null(), core::ptr::addr_of_mut!(ref_dt)) == -1 {
                        stabs_pts_push(ptd, 929);
                        return -1;
                    }
                    new_dt = core::ptr::addr_of_mut!(
                        (*symt_new_function_signature(
                            (*ptd).module,
                            ref_dt,
                            (-(1) as i32) as CV_call_e,
                        ))
                        .symt
                    );
                } else {
                    let mut cls_dt: *mut symt = core::ptr::null_mut();
                    let mut pmt_dt: *mut symt = core::ptr::null_mut();

                    if stabs_pts_read_type_def(ptd, core::ptr::null(), core::ptr::addr_of_mut!(cls_dt)) == -1 {
                        stabs_pts_push(ptd, 937);
                        return -1;
                    }
                    let fresh35 = (*ptd).ptr;
                    (*ptd).ptr = (*ptd).ptr.offset(1);
                    if *fresh35 as i32 != ',' as i32 {
                        stabs_pts_push(ptd, 938);
                        return -1;
                    }
                    if stabs_pts_read_type_def(ptd, core::ptr::null(), core::ptr::addr_of_mut!(ref_dt)) == -1 {
                        stabs_pts_push(ptd, 939);
                        return -1;
                    }
                    new_dt = core::ptr::addr_of_mut!(
                        (*symt_new_function_signature(
                            (*ptd).module,
                            ref_dt,
                            (-(1) as i32) as CV_call_e,
                        ))
                        .symt
                    );
                    while *(*ptd).ptr as i32 == ',' as i32 {
                        (*ptd).ptr = (*ptd).ptr.offset(1);
                        if stabs_pts_read_type_def(ptd, core::ptr::null(), core::ptr::addr_of_mut!(pmt_dt)) == -1 {
                            stabs_pts_push(ptd, 944);
                            return -1;
                        }
                    }
                }
            }
            82 => {
                let mut type_0: LONG_PTR = 0;
                let mut len: LONG_PTR = 0;
                let mut unk: LONG_PTR = 0;
                let mut basic: i32 = 0;

                if stabs_pts_read_number(ptd, core::ptr::addr_of_mut!(type_0)) == -1 {
                    stabs_pts_push(ptd, 953);
                    return -1;
                }
                let fresh36 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh36 as i32 != ';' as i32 {
                    stabs_pts_push(ptd, 954);
                    return -1;
                }
                if stabs_pts_read_number(ptd, core::ptr::addr_of_mut!(len)) == -1 {
                    stabs_pts_push(ptd, 955);
                    return -1;
                }
                let fresh37 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh37 as i32 != ';' as i32 {
                    stabs_pts_push(ptd, 956);
                    return -1;
                }
                if stabs_pts_read_number(ptd, core::ptr::addr_of_mut!(unk)) == -1 {
                    stabs_pts_push(ptd, 957);
                    return -1;
                }
                let fresh38 = (*ptd).ptr;
                (*ptd).ptr = (*ptd).ptr.offset(1);
                if *fresh38 as i32 != ';' as i32 {
                    stabs_pts_push(ptd, 958);
                    return -1;
                }

                match type_0 {
                    1 => {
                        basic = 12;
                    }
                    2 => {
                        basic = 13;
                    }
                    3 => {
                        basic = 25;
                    }
                    4 => {
                        basic = 26;
                    }
                    5 => {
                        basic = 35;
                    }
                    6 => {
                        basic = 14;
                    }
                    _ => {
                        if (1) != 0 {
                            stabs_pts_push(ptd, 968);
                            return -1;
                        }
                    }
                }
                if stabs_get_basic(ptd, basic as u32, core::ptr::addr_of_mut!(new_dt)) == -1 {
                    stabs_pts_push(ptd, 970);
                    return -1;
                }
            }
            _ => {
                ERR!(
                    "Unknown type '%c'\n",
                    *(*ptd).ptr.offset(-(1 as isize)) as i32
                );
                return -1;
            }
        }
    }

    if new_dt.is_null() {
        /* is it a forward declaration that has been filled ? */
        new_dt = *stabs_find_ref(filenr1, subnr1);
        /* if not, this should be void (which is defined as a ref to itself, but we
         * don't correctly catch it)
         */
        if new_dt.is_null() && !typename.is_null() {
            new_dt = core::ptr::addr_of_mut!(
                (*symt_new_basic(
                    (*ptd).module,
                    btVoid,
                    typename,
                    0 as u32,
                ))
                .symt
            );
            if strcmp(typename, b"void\0".as_ptr() as *const core::ffi::c_char) != 0 {
                stabs_pts_push(ptd, 989);
                return -1;
            }
        }
    }

    *ret_dt = new_dt;
    *stabs_find_ref(filenr1, subnr1) = *ret_dt;

    TRACE!(
        "Adding (%ld,%ld) %s\n",
        filenr1,
        subnr1,
        debugstr_a(typename)
    );

    return 0;
}

unsafe extern "C" fn stabs_parse_typedef(
    module: *mut module,
    ptr: *const ::core::ffi::c_char,
    typename: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ptd: ParseTypedefData = core::mem::zeroed();
    let mut dt: *mut symt = core::ptr::null_mut();
    let mut ret: ::core::ffi::c_int = -1;
    ptd.module = module;
    ptd.idx = 0;
    ptd.err_idx = 0;
    ptd.ptr = ptr.offset(-(1) as isize);
    loop {
        ptd.ptr = strchr(
            ptd.ptr.offset(1 as isize),
            ':' as ::core::ffi::c_int,
        );
        if ptd.ptr.is_null() || {
            ptd.ptr = ptd.ptr.offset(1);
            *ptd.ptr as ::core::ffi::c_int != ':' as ::core::ffi::c_int
        } {
            break;
        }
    }
    if !ptd.ptr.is_null() {
        if *ptd.ptr as ::core::ffi::c_int != '(' as ::core::ffi::c_int {
            ptd.ptr = ptd.ptr.offset(1);
        }
        if *ptd.ptr as ::core::ffi::c_int != '(' as ::core::ffi::c_int {
            ptd.ptr = ptd.ptr.offset(1);
        }
        ret = stabs_pts_read_type_def(
            core::ptr::addr_of_mut!(ptd),
            typename,
            core::ptr::addr_of_mut!(dt),
        );
    }

    if ret == -1 || *ptd.ptr as ::core::ffi::c_int != 0 {
        let mut i: ::core::ffi::c_int = 0;
        if ret == -1 {
            i = 0;
            while i < ptd.err_idx {
                let _ = i;
                i += 1;
            }
        } else {
            TRACE!(
                "[0]: => %s\n",
                debugstr_a(ptd.ptr)
            );
        }

        return FALSE;
    }

    return TRUE;
}

unsafe extern "C" fn stabs_parse_type(stab: *const ::core::ffi::c_char) -> *mut symt {
    let mut c: *const ::core::ffi::c_char = stab.offset(-(1 as isize));
    loop {
        c = strchr(c.offset(1 as isize), ':' as ::core::ffi::c_int) as *const ::core::ffi::c_char;
        if c.is_null() {
            return core::ptr::null_mut::<symt>();
        }
        c = c.offset(1);
        if !(*c as ::core::ffi::c_int == ':' as ::core::ffi::c_int) {
            break;
        }
    }
    while *c as ::core::ffi::c_int != 0
        && *c as ::core::ffi::c_int != '(' as ::core::ffi::c_int
        && isdigit(*c as ::core::ffi::c_int) == 0
    {
        c = c.offset(1);
    }
    return *stabs_read_type_enum(core::ptr::addr_of_mut!(c));
}

unsafe extern "C" fn pending_make_room(mut pending: *mut pending_list) {
    if (*pending).num == (*pending).allocated {
        if (*pending).objs.is_null() {
            (*pending).allocated = 8 as ::core::ffi::c_uint;
            (*pending).objs = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                ((*pending).allocated as SIZE_T).wrapping_mul(
                    (0 as usize * 0 + ::core::mem::size_of::<pending_object>()) as SIZE_T,
                ),
            ) as *mut pending_object;
        } else {
            (*pending).allocated = (*pending)
                .allocated
                .wrapping_mul(2 as ::core::ffi::c_uint);
            (*pending).objs = HeapReAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (*pending).objs as PVOID,
                ((*pending).allocated as SIZE_T).wrapping_mul(
                    (0 as usize * 0 + ::core::mem::size_of::<pending_object>()) as SIZE_T,
                ),
            ) as *mut pending_object;
        }
    }
}

unsafe extern "C" fn pending_add_var(
    pending: *mut pending_list,
    name: *const ::core::ffi::c_char,
    dt: DataKind,
    loc: *const location,
) {
    pending_make_room(pending);
    (*(*pending).objs.offset((*pending).num as isize)).tag = PENDING_VAR;
    stab_strcpy(
        &raw mut (*(&raw mut (*(*pending).objs.offset((*pending).num as isize)).u.var as *mut pending_loc_var)).name as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as ::core::ffi::c_int,
        name,
    );
    let ref mut fresh28 = (*(&raw mut (*(*pending).objs.offset((*pending).num as isize)).u.var as *mut pending_loc_var)).type_;
    *fresh28 = stabs_parse_type(name);
    (*(&raw mut (*(*pending).objs.offset((*pending).num as isize)).u.var as *mut pending_loc_var)).kind = dt;
    (*(&raw mut (*(*pending).objs.offset((*pending).num as isize)).u.var as *mut pending_loc_var)).loc = *loc;
    (*pending).num = (*pending).num.wrapping_add(1);
}

unsafe extern "C" fn pending_add_line(
    pending: *mut pending_list,
    source_idx: core::ffi::c_int,
    line_num: core::ffi::c_int,
    offset: ULONG_PTR,
    load_offset: ULONG_PTR,
) {
    pending_make_room(pending);
    (*(*pending).objs.add((*pending).num as usize)).tag = PENDING_LINE;
    (*(*pending).objs.add((*pending).num as usize)).u.line.source_idx = source_idx;
    (*(*pending).objs.add((*pending).num as usize)).u.line.line_num = line_num;
    (*(*pending).objs.add((*pending).num as usize)).u.line.offset = offset;
    (*(*pending).objs.add((*pending).num as usize)).u.line.load_offset = load_offset;
    (*pending).num = (*pending).num.wrapping_add(1);
}

unsafe extern "C" fn pending_flush(
    pending: *mut pending_list,
    module: *mut module,
    func: *mut symt_function,
    block: *mut symt_block,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*pending).num {
        match (*(*pending).objs.offset(i as isize)).tag as i32 {
            PENDING_VAR => {
                symt_add_func_local(
                    module,
                    func,
                    (*(&raw mut (*(*pending).objs.offset(i as isize)).u.var as *mut pending_loc_var)).kind,
                    &raw mut (*(&raw mut (*(*pending).objs.offset(i as isize)).u.var as *mut pending_loc_var)).loc,
                    block,
                    (*(&raw mut (*(*pending).objs.offset(i as isize)).u.var as *mut pending_loc_var)).type_,
                    &raw mut (*(&raw mut (*(*pending).objs.offset(i as isize)).u.var as *mut pending_loc_var)).name
                        as *mut ::core::ffi::c_char,
                );
            }
            PENDING_LINE => {
                if (*module).type_() as ::core::ffi::c_int
                    == DMT_MACHO as ::core::ffi::c_int
                {
                    (*(*pending).objs.offset(i as isize)).u.line.offset =
                        (*(*pending).objs.offset(i as isize))
                            .u
                            .line
                            .offset
                            .wrapping_sub(
                                (*func).address.wrapping_sub(
                                    (*(*pending).objs.offset(i as isize)).u.line.load_offset,
                                ),
                            );
                }
                symt_add_func_line(
                    module,
                    func,
                    (*(*pending).objs.offset(i as isize)).u.line.source_idx
                        as ::core::ffi::c_uint,
                    (*(*pending).objs.offset(i as isize)).u.line.line_num,
                    (*(*pending).objs.offset(i as isize)).u.line.offset,
                );
            }
            _ => {
                ERR!(
                    "Unknown pending object tag %u\n",
                    (*(*pending).objs.offset(i as isize)).tag as ::core::ffi::c_uint
                );
            }
        }
        i = i.wrapping_add(1);
    }
    (*pending).num = 0 as ::core::ffi::c_uint;
}

unsafe extern "C" fn stabs_finalize_function(module: *mut module, func: *mut symt_function, size: ULONG_PTR) {
    let mut il: IMAGEHLP_LINE64 = core::mem::zeroed();
    let mut loc: location = core::mem::zeroed();

    if func.is_null() { return; }
    symt_normalize_function(module, func);
    if symt_fill_func_line_info(module, func, (*func).address as DWORD64, core::ptr::addr_of_mut!(il)) != 0
        && symt_get_func_line_next(module, core::ptr::addr_of_mut!(il)) != 0
    {
        loc.set_kind(loc_absolute as ::core::ffi::c_int as ::core::ffi::c_uint as ::core::ffi::c_uint);
        loc.offset = (il.Address as ULONG_PTR).wrapping_sub((*func).address);
        symt_add_function_point(
            module,
            func,
            SymTagFuncDebugStart,
            core::ptr::addr_of_mut!(loc),
            core::ptr::null::<::core::ffi::c_char>(),
        );
    }
    if size != 0 { (*func).size = size; }
}

unsafe extern "C" fn stabbuf_append(buf: *mut *mut ::core::ffi::c_char, buf_size: *mut ::core::ffi::c_uint, str: *const ::core::ffi::c_char) {
    let mut str_len: ::core::ffi::c_uint = 0;
    let mut buf_len: ::core::ffi::c_uint = 0;
    str_len = strlen(str) as ::core::ffi::c_uint;
    buf_len = strlen(*buf) as ::core::ffi::c_uint;
    if str_len.wrapping_add(buf_len) >= *buf_size {
        *buf_size = (*buf_size).wrapping_add(buf_len.wrapping_add(str_len));
        *buf = HeapReAlloc(
            GetProcessHeap(),
            0,
            *buf as *mut ::core::ffi::c_void,
            (*buf_size as usize) as SIZE_T,
        ) as *mut ::core::ffi::c_char;
    }
    strcpy((*buf).add(buf_len as usize), str);
}
#[no_mangle]
pub unsafe extern "C" fn stabs_parse(
    mut module: *mut module,
    mut load_offset: ULONG_PTR,
    mut pv_stab_ptr: *const c_char,
    mut nstab: size_t,
    mut stabsize: size_t,
    mut strs: *const c_char,
    mut strtablen: c_int,
    mut callback: stabs_def_cb,
    mut user: *mut c_void,
) -> BOOL {
    let mut curr_func: *mut symt_function = core::ptr::null_mut();
    let mut block: *mut symt_block = core::ptr::null_mut();
    let mut compiland: *mut symt_compiland = core::ptr::null_mut();
    let mut srcpath: *mut c_char = core::ptr::null_mut();
    let mut i: c_int = 0;
    let mut ptr: *const c_char = core::ptr::null();
    let mut stabbuff: *mut c_char = core::ptr::null_mut();
    let mut stabbufflen: c_uint = 0;
    let mut stab_ptr: *const stab_nlist = core::ptr::null();
    let mut strs_end: *const c_char = core::ptr::null();
    let mut strtabinc: c_int = 0;
    let mut symname: [c_char; 4096] = [0; 4096];
    let mut incl: [c_uint; 32] = [0; 32];
    let mut incl_stk: c_int = -(1);
    let mut source_idx: c_int = -(1);
    let mut pending_block: pending_list = pending_list {
        objs: core::ptr::null_mut(),
        num: 0,
        allocated: 0,
    };
    let mut pending_func: pending_list = pending_list {
        objs: core::ptr::null_mut(),
        num: 0,
        allocated: 0,
    };
    let mut ret: BOOL = TRUE;
    let mut loc: location = core::mem::zeroed(); // dbghelp_private.h:151 `= {0}`
    let mut type_0: c_uchar = 0;
    let mut n_value: uint64_t = 0;
    let mut goto_done: bool = false;

    strs_end = strs.offset(strtablen as isize);

    memset(
        addr_of_mut!(stabs_basic) as *mut c_void,
        0,
        core::mem::size_of::<[*mut symt_basic; 36]>() as size_t,
    );
    memset(
        addr_of_mut!(pending_block) as *mut c_void,
        0,
        core::mem::size_of::<pending_list>() as size_t,
    );
    memset(
        addr_of_mut!(pending_func) as *mut c_void,
        0,
        core::mem::size_of::<pending_list>() as size_t,
    );

    /*
     * Allocate a buffer into which we can build stab strings for cases
     * where the stab is continued over multiple lines.
     */
    stabbufflen = 65536;
    stabbuff = HeapAlloc(
        GetProcessHeap(),
        0,
        stabbufflen as SIZE_T,
    ) as *mut c_char;

    strtabinc = 0;
    *stabbuff.offset(0 as isize) = '\0' as c_char;
    i = 0;
    'lp: while (i as size_t) < nstab {
        'body: {
            stab_ptr = pv_stab_ptr.offset((i as size_t).wrapping_mul(stabsize) as isize)
                as *const stab_nlist;
            n_value = (if stabsize == core::mem::size_of::<macho64_nlist>() as size_t {
                (*(stab_ptr as *const macho64_nlist)).n_value
            } else {
                (*stab_ptr).n_value as uint64_t
            }) as uint64_t;
            ptr = strs.offset((*stab_ptr).n_strx as isize);
            if (ptr > strs_end)
                || (ptr.offset(strlen(ptr) as isize) > strs_end)
            {
                WARN!("Bad stabs string %p\n", ptr);
                break 'body;
            }
            if *ptr != 0
                && (*ptr.offset(
                    (strlen(ptr) as isize) - (1 as isize),
                ) == '\\' as c_char)
            {
                /*
                 * Indicates continuation.  Append this to the buffer, and go onto the
                 * next record.  Repeat the process until we find a stab without the
                 * '/' character, as this indicates we have the whole thing.
                 */
                stabbuf_append(addr_of_mut!(stabbuff), addr_of_mut!(stabbufflen), ptr);
                break 'body;
            } else if *stabbuff.offset(0 as isize) != '\0' as c_char {
                stabbuf_append(addr_of_mut!(stabbuff), addr_of_mut!(stabbufflen), ptr);
                ptr = stabbuff as *const c_char;
            }

            if ((*stab_ptr).n_type as c_int & (N_STAB as c_int)) != 0 {
                type_0 = (*stab_ptr).n_type;
            } else {
                type_0 = ((*stab_ptr).n_type as c_int & (N_TYPE as c_int)) as c_uchar;
                if ((*module).type_() as u32) == DMT_MACHO {
                    type_0 = (type_0 as c_int & !(N_PEXT as c_int)) as c_uchar;
                }
            }

            /* only symbol entries contain a typedef */
            match type_0 as u8 {
                N_GSYM
                | N_LCSYM
                | N_STSYM
                | N_RSYM
                | N_LSYM
                | N_ROSYM
                | N_PSYM => {
                    if !strchr(ptr, '=' as c_int).is_null() {
                        /*
                         * The stabs aren't in writable memory, so copy it over so we are
                         * sure we can scribble on it.
                         */
                        if ptr != stabbuff as *const c_char {
                            *stabbuff.offset(0 as isize) =
                                0 as c_char;
                            stabbuf_append(
                                addr_of_mut!(stabbuff),
                                addr_of_mut!(stabbufflen),
                                ptr,
                            );
                            ptr = stabbuff as *const c_char;
                        }
                        stab_strcpy(
                            addr_of_mut!(symname) as *mut c_char,
                            core::mem::size_of::<[c_char; 4096]>() as c_int,
                            ptr,
                        );
                        if stabs_parse_typedef(
                            module,
                            ptr,
                            addr_of_mut!(symname) as *mut c_char,
                        ) == 0
                        {
                            /* skip this definition */
                            *stabbuff.offset(0 as isize) = '\0' as c_char;
                            break 'body;
                        }
                    }
                }
                _ => {}
            }

            match type_0 as u8 {
                N_GSYM => {
                    /*
                     * These are useless with ELF.  They have no value, and you have to
                     * read the normal symbol table to get the address.  Thus we
                     * ignore them, and when we process the normal symbol table
                     * we should do the right thing.
                     *
                     * With a.out or mingw, they actually do make some amount of sense.
                     */
                    stab_strcpy(
                        addr_of_mut!(symname) as *mut c_char,
                        core::mem::size_of::<[c_char; 4096]>() as c_int,
                        ptr,
                    );
                    loc.set_kind(loc_absolute as c_uint);
                    loc.reg = 0 as c_uint;
                    loc.offset = (load_offset as uint64_t).wrapping_add(n_value) as ULONG_PTR;
                    symt_new_global_variable(
                        module,
                        compiland,
                        addr_of_mut!(symname) as *mut c_char,
                        TRUE as c_uint, /* FIXME */
                        loc,
                        0 as ULONG_PTR,
                        stabs_parse_type(ptr),
                    );
                }
                N_LCSYM | N_STSYM => {
                    /* These are static symbols and BSS symbols. */
                    stab_strcpy(
                        addr_of_mut!(symname) as *mut c_char,
                        core::mem::size_of::<[c_char; 4096]>() as c_int,
                        ptr,
                    );
                    loc.set_kind(loc_absolute as c_uint);
                    loc.reg = 0 as c_uint;
                    loc.offset = (load_offset as uint64_t).wrapping_add(n_value) as ULONG_PTR;
                    symt_new_global_variable(
                        module,
                        compiland,
                        addr_of_mut!(symname) as *mut c_char,
                        TRUE as c_uint, /* FIXME */
                        loc,
                        0 as ULONG_PTR,
                        stabs_parse_type(ptr),
                    );
                }
                N_LBRAC => {
                    if !curr_func.is_null() {
                        block = symt_open_func_block(
                            module,
                            curr_func,
                            block,
                            n_value as c_uint,
                            0 as c_uint,
                        );
                        pending_flush(addr_of_mut!(pending_block), module, curr_func, block);
                    }
                }
                N_RBRAC => {
                    if !curr_func.is_null() {
                        block = symt_close_func_block(module, curr_func, block, n_value as c_uint);
                    }
                }
                N_PSYM => {
                    /* These are function parameters. */
                    if !curr_func.is_null() {
                        let mut param_type: *mut symt = stabs_parse_type(ptr);
                        stab_strcpy(
                            addr_of_mut!(symname) as *mut c_char,
                            core::mem::size_of::<[c_char; 4096]>() as c_int,
                            ptr,
                        );
                        loc.set_kind(loc_regrel as c_uint);
                        loc.reg = (*dbghelp_current_cpu).frame_regno as c_uint;
                        loc.offset = n_value as ULONG_PTR;
                        symt_add_func_local(
                            module,
                            curr_func,
                            (if (n_value as c_int) >= (0) {
                                DataIsParam
                            } else {
                                DataIsLocal
                            }) as DataKind,
                            addr_of_mut!(loc),
                            core::ptr::null_mut(),
                            param_type,
                            addr_of_mut!(symname) as *mut c_char,
                        );
                        symt_add_function_signature_parameter(
                            module,
                            (*curr_func).type_ as *mut symt_function_signature,
                            param_type,
                        );
                    }
                }
                N_RSYM => {
                    /* These are registers (as local variables) */
                    if !curr_func.is_null() {
                        loc.set_kind(loc_register as c_uint);
                        loc.offset = 0 as ULONG_PTR;

                        match n_value {
                            0 => {
                                loc.reg = CV_REG_EAX as c_uint;
                            }
                            1 => {
                                loc.reg = CV_REG_ECX as c_uint;
                            }
                            2 => {
                                loc.reg = CV_REG_EDX as c_uint;
                            }
                            3 => {
                                loc.reg = CV_REG_EBX as c_uint;
                            }
                            4 => {
                                loc.reg = CV_REG_ESP as c_uint;
                            }
                            5 => {
                                loc.reg = CV_REG_EBP as c_uint;
                            }
                            6 => {
                                loc.reg = CV_REG_ESI as c_uint;
                            }
                            7 => {
                                loc.reg = CV_REG_EDI as c_uint;
                            }
                            11
                            | 12
                            | 13
                            | 14
                            | 15
                            | 16
                            | 17
                            | 18
                            | 19 => {
                                loc.reg = (CV_REG_ST0 as uint64_t)
                                    .wrapping_add(n_value)
                                    .wrapping_sub(12 as uint64_t)
                                    as c_uint;
                            }
                            21
                            | 22
                            | 23
                            | 24
                            | 25
                            | 26
                            | 27
                            | 28 => {
                                loc.reg = (CV_REG_XMM0 as uint64_t)
                                    .wrapping_add(n_value)
                                    .wrapping_sub(21 as uint64_t)
                                    as c_uint;
                            }
                            29
                            | 30
                            | 31
                            | 32
                            | 33
                            | 34
                            | 35
                            | 36 => {
                                loc.reg = (CV_REG_MM0 as uint64_t)
                                    .wrapping_add(n_value)
                                    .wrapping_sub(29 as uint64_t)
                                    as c_uint;
                            }
                            _ => {
                                FIXME!("Unknown register value (%lu)\n", n_value as ULONG_PTR);
                                loc.reg = CV_REG_NONE as c_uint;
                            }
                        }
                        stab_strcpy(
                            addr_of_mut!(symname) as *mut c_char,
                            core::mem::size_of::<[c_char; 4096]>() as c_int,
                            ptr,
                        );
                        if *ptr.offset(
                            (strlen(addr_of_mut!(symname) as *const c_char) as isize)
                                + (1 as isize),
                        ) == 'P' as c_char
                        {
                            let mut param_type_0: *mut symt = stabs_parse_type(ptr);
                            stab_strcpy(
                                addr_of_mut!(symname) as *mut c_char,
                                core::mem::size_of::<[c_char; 4096]>() as c_int,
                                ptr,
                            );
                            symt_add_func_local(
                                module,
                                curr_func,
                                DataIsParam,
                                addr_of_mut!(loc),
                                core::ptr::null_mut(),
                                param_type_0,
                                addr_of_mut!(symname) as *mut c_char,
                            );
                            symt_add_function_signature_parameter(
                                module,
                                (*curr_func).type_ as *mut symt_function_signature,
                                param_type_0,
                            );
                        } else {
                            pending_add_var(
                                addr_of_mut!(pending_block),
                                ptr,
                                DataIsLocal,
                                addr_of_mut!(loc),
                            );
                        }
                    }
                }
                N_LSYM => {
                    /* These are local variables */
                    loc.set_kind(loc_regrel as c_uint);
                    loc.reg = (*dbghelp_current_cpu).frame_regno as c_uint;
                    loc.offset = n_value as ULONG_PTR;
                    if !curr_func.is_null() {
                        pending_add_var(
                            addr_of_mut!(pending_block),
                            ptr,
                            DataIsLocal,
                            addr_of_mut!(loc),
                        );
                    }
                }
                N_SLINE => {
                    /*
                     * This is a line number.  These are always relative to the start
                     * of the function (N_FUN), and this makes the lookup easier.
                     */
                    assert!(source_idx >= 0);
                    if !curr_func.is_null() {
                        let mut offset: ULONG_PTR = n_value as ULONG_PTR;
                        if ((*module).type_() as u32) == DMT_MACHO {
                            offset = offset.wrapping_sub(
                                (*curr_func).address.wrapping_sub(load_offset),
                            );
                        }
                        symt_add_func_line(
                            module,
                            curr_func,
                            source_idx as c_uint,
                            (*stab_ptr).n_desc as c_int,
                            offset,
                        );
                    } else {
                        pending_add_line(
                            addr_of_mut!(pending_func),
                            source_idx,
                            (*stab_ptr).n_desc as c_int,
                            n_value as ULONG_PTR,
                            load_offset,
                        );
                    }
                }
                N_FUN => {
                    /*
                     * For now, just declare the various functions.  Later
                     * on, we will add the line number information and the
                     * local symbols.
                     */
                    /*
                     * Copy the string to a temp buffer so we
                     * can kill everything after the ':'.  We do
                     * it this way because otherwise we end up dirtying
                     * all of the pages related to the stabs, and that
                     * sucks up swap space like crazy.
                     */
                    stab_strcpy(
                        addr_of_mut!(symname) as *mut c_char,
                        core::mem::size_of::<[c_char; 4096]>() as c_int,
                        ptr,
                    );
                    if *(addr_of_mut!(symname) as *mut c_char) != 0 {
                        let mut func_type: *mut symt_function_signature =
                            core::ptr::null_mut();

                        if !curr_func.is_null() {
                            /* First, clean up the previous function we were working on.
                             * Assume size of the func is the delta between current offset
                             * and offset of last function
                             */
                            stabs_finalize_function(
                                module,
                                curr_func,
                                if n_value != 0 {
                                    load_offset
                                        .wrapping_add(n_value as ULONG_PTR)
                                        .wrapping_sub((*curr_func).address)
                                } else {
                                    0 as ULONG_PTR
                                },
                            );
                        }
                        func_type = symt_new_function_signature(
                            module,
                            stabs_parse_type(ptr),
                            (-(1 as c_int)) as u32 as CV_call_e,
                        );
                        curr_func = symt_new_function(
                            module,
                            compiland,
                            addr_of_mut!(symname) as *mut c_char,
                            load_offset.wrapping_add(n_value as ULONG_PTR),
                            0 as ULONG_PTR,
                            addr_of_mut!((*func_type).symt),
                        );
                        pending_flush(
                            addr_of_mut!(pending_func),
                            module,
                            curr_func,
                            core::ptr::null_mut(),
                        );
                    } else {
                        /* some versions of GCC to use a N_FUN "" to mark the end of a function
                         * and n_value contains the size of the func
                         */
                        stabs_finalize_function(module, curr_func, n_value as ULONG_PTR);
                        curr_func = core::ptr::null_mut();
                    }
                }
                N_SO => {
                    /*
                     * This indicates a new source file.  Append the records
                     * together, to build the correct path name.
                     */
                    if *ptr == '\0' as c_char {
                        /* end of N_SO file */
                        /* Nuke old path. */
                        HeapFree(
                            GetProcessHeap(),
                            0 as DWORD,
                            srcpath as PVOID,
                        );
                        srcpath = core::ptr::null_mut();
                        stabs_finalize_function(module, curr_func, 0 as ULONG_PTR);
                        curr_func = core::ptr::null_mut();
                        source_idx = -(1);
                        incl_stk = -(1);
                        assert!(block.is_null());
                        compiland = core::ptr::null_mut();
                    } else {
                        let mut len: c_int = strlen(ptr) as c_int;
                        if *ptr.offset((len - 1) as isize) != '/' as c_char {
                            stabs_reset_includes();
                            source_idx =
                                source_new(module, srcpath, ptr) as c_int;
                            compiland = symt_new_compiland(
                                module,
                                0 as ULONG_PTR, /* FIXME */
                                source_idx as c_uint,
                            );
                        } else {
                            srcpath = HeapAlloc(
                                GetProcessHeap(),
                                0 as DWORD,
                                (len + 1) as SIZE_T,
                            ) as *mut c_char;
                            strcpy(srcpath, ptr);
                        }
                    }
                }
                N_SOL => {
                    source_idx = source_new(module, srcpath, ptr) as c_int;
                }
                N_UNDF => {
                    strs = strs.offset(strtabinc as isize);
                    strtabinc = n_value as c_int;
                    /* I'm not sure this is needed, so trace it before we obsolete it */
                    if !curr_func.is_null() {
                        stabs_finalize_function(module, curr_func, 0 as ULONG_PTR); /* FIXME */
                        curr_func = core::ptr::null_mut();
                    }
                }
                N_OPT => {
                    /* Ignore this. We don't care what it points to. */
                }
                N_BINCL => {
                    stabs_add_include(stabs_new_include(ptr, n_value as ULONG_PTR));
                    assert!(
                        incl_stk
                            < (ARRAY_SIZE!(incl) as c_int) - 1,
                    );
                    incl_stk += 1;
                    incl[incl_stk as usize] = source_idx as c_uint;
                    source_idx = source_new(
                        module,
                        core::ptr::null::<c_char>(),
                        ptr,
                    ) as c_int;
                }
                N_EINCL => {
                    assert!(incl_stk >= 0);
                    let fresh15 = incl_stk;
                    incl_stk = incl_stk - 1;
                    source_idx = incl[fresh15 as usize] as c_int;
                }
                N_EXCL => {
                    if stabs_add_include(stabs_find_include(ptr, n_value as ULONG_PTR))
                        < 0
                    {
                        ERR!(
                            "Excluded header not found (%s,%ld)\n",
                            ptr,
                            n_value as ULONG_PTR,
                        );
                        module_reset_debug_info(module);
                        ret = FALSE;
                        goto_done = true;
                        break 'body;
                    }
                }
                N_MAIN => {
                    /* Always ignore these. GCC doesn't even generate them. */
                }
                N_BNSYM
                | N_ENSYM
                | N_OSO
                | N_INDR => {
                    /* Always ignore these, they seem to be used only on Darwin. */
                }
                N_ABS | N_SECT => {
                    /* FIXME: Other definition types (N_TEXT, N_DATA, N_BSS, ...)? */
                    if callback.is_some() {
                        let mut is_public: BOOL =
                            ((*stab_ptr).n_type as BOOL) & (N_EXT as c_int);
                        let mut is_global: BOOL = is_public;

                        /* "private extern"; shared among compilation units in a shared
                         * library, but not accessible from outside the library. */
                        if ((*stab_ptr).n_type as c_int & (N_PEXT as c_int)) != 0 {
                            is_public = FALSE;
                            is_global = TRUE;
                        }

                        if *ptr == '_' as c_char {
                            ptr = ptr.offset(1);
                        }
                        stab_strcpy(
                            addr_of_mut!(symname) as *mut c_char,
                            core::mem::size_of::<[c_char; 4096]>() as c_int,
                            ptr,
                        );

                        (callback.unwrap_unchecked())(
                            module,
                            load_offset,
                            addr_of_mut!(symname) as *mut c_char,
                            n_value as ULONG_PTR,
                            is_public,
                            is_global,
                            (*stab_ptr).n_other as c_uchar,
                            compiland,
                            user,
                        );
                    }
                }
                _ => {
                    ERR!("Unknown stab type 0x%02x\n", type_0 as c_int);
                }
            }
            *stabbuff.offset(0 as isize) = '\0' as c_char;
        }
        if goto_done {
            break 'lp;
        }
        i += 1;
    }

    if !goto_done {
        (*module).module.SymType = SymDia;
        (*module).module.CVSig = ('S' as c_int
            | ('T' as c_int) << 8
            | ('A' as c_int) << 16
            | ('B' as c_int) << 24) as DWORD;
        /* FIXME: we could have a finer grain here */
        (*module).module.LineNumbers = TRUE;
        (*module).module.GlobalSymbols = TRUE;
        (*module).module.TypeInfo = TRUE;
        (*module).module.SourceIndexed = TRUE;
        (*module).module.Publics = TRUE;
    }

    /* done: */
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        stabbuff as PVOID,
    );
    stabs_free_includes();
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        pending_block.objs as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        pending_func.objs as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        srcpath as PVOID,
    );

    return ret;
}
