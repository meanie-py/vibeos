use crate::dbghelp::dwarf::attribute;
use crate::dbghelp::coff::coff_process_info;
use crate::dbghelp::module::module_find_by_addr;
use crate::dbghelp::module::module_get_debug;
use crate::dbghelp::dbghelp::process_find_by_handle;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut cv_basic_types: [*mut symt; 1791] = [::core::ptr::null::<symt>() as *mut symt; 1791];

static mut cv_zmodules: [cv_defined_module; 32] = [cv_defined_module {
    allowed: 0,
    num_defined_types: 0,
    defined_types: ::core::ptr::null::<*mut symt>() as *mut *mut symt,
}; 32];

static mut cv_current_module: *mut cv_defined_module =
    ::core::ptr::null::<cv_defined_module>() as *mut cv_defined_module;

static mut PDB_JG_IDENT: [::core::ffi::c_char; 44] = unsafe {
    ::core::mem::transmute::<[u8; 44], [::core::ffi::c_char; 44]>(
        *b"Microsoft C/C++ program database 2.00\r\n\x1AJG\0\0",
    )
};

static mut PDB_DS_IDENT: [::core::ffi::c_char; 31] = unsafe {
    ::core::mem::transmute::<[u8; 31], [::core::ffi::c_char; 31]>(
        *b"Microsoft C/C++ MSF 7.00\r\n\x1ADS\0\0",
    )
};



#[repr(C)]
pub struct pdb_stream_name {
    pub name: *const i8,
    pub index: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdb_file_info_u_jg {
    pub timestamp: DWORD,
    pub toc: *mut PDB_JG_TOC,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdb_file_info_u_ds {
    pub guid: GUID,
    pub toc: *mut PDB_DS_TOC,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union pdb_file_info_u {
    pub jg: core::mem::ManuallyDrop<pdb_file_info_u_jg>,
    pub ds: core::mem::ManuallyDrop<pdb_file_info_u_ds>,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdb_file_info {
    pub kind: pdb_kind,
    pub age: DWORD,
    pub hMap: HANDLE,
    pub image: *const i8,
    pub stream_dict: *mut pdb_stream_name,
    pub fpoext_stream: u32,
    pub u: pdb_file_info_u,
}

pub const CV_MAX_MODULES: usize = 32;

pub const MAX_BUILTIN_TYPES: usize = 0x06FF;

pub const FIRST_DEFINABLE_TYPE: u32 = 0x1000;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cv_defined_module {
    pub allowed: BOOL,
    pub num_defined_types: u32,
    pub defined_types: *mut *mut symt,
}

#[repr(C)]
pub struct codeview_type_parse {
    pub module: *mut module,
    pub table: *const BYTE,
    pub offset: *const DWORD,
    pub num: DWORD,
}

pub const PEV_MAX_LEN: u32 = 32;

#[repr(C)]
pub struct pevaluator {
    pub csw: *mut cpu_stack_walk,
    pub pool: pool,
    pub stack: vector,
    pub stk_index: u32,
    pub values: hash_table,
    pub error: [i8; 64],
}

#[repr(C)]
pub struct zvalue {
    pub value: DWORD_PTR,
    pub elt: hash_table_elt,
}

pub const CODEVIEW_NB09_SIG: u32 = 0x3930424e as u32;
pub const CODEVIEW_NB10_SIG: u32 = 0x3031424e as u32;
pub const CODEVIEW_NB11_SIG: u32 = 0x3131424e as u32;
pub const CODEVIEW_RSDS_SIG: u32 = 0x53445352;

unsafe extern "C" fn dump(ptr: *const ::core::ffi::c_void, len: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut msg: [::core::ffi::c_char; 128] = [0; 128];
    let hexof: *const ::core::ffi::c_char =
        b"0123456789abcdef\0".as_ptr() as *const ::core::ffi::c_char;
    let x: *const BYTE = ptr as *const BYTE;

    i = 0 as ::core::ffi::c_uint;
    while i < len {
        sprintf(
            msg.as_mut_ptr(),
            b"%08x: \0".as_ptr() as *const ::core::ffi::c_char,
            i,
        );
        memset(
            msg.as_mut_ptr().add(10) as *mut ::core::ffi::c_void,
            b' ' as ::core::ffi::c_int,
            (3 * 16 + 1 + 16) as usize,
        );
        j = 0 as ::core::ffi::c_uint;
        while j < min!(16, len.wrapping_sub(i)) {
            msg[(10 as ::core::ffi::c_uint)
                .wrapping_add((3 as ::core::ffi::c_uint).wrapping_mul(j))
                .wrapping_add(0 as ::core::ffi::c_uint) as usize] = *hexof.add(
                (*x.add(i.wrapping_add(j) as usize) >> 4) as usize,
            );
            msg[(10 as ::core::ffi::c_uint)
                .wrapping_add((3 as ::core::ffi::c_uint).wrapping_mul(j))
                .wrapping_add(1 as ::core::ffi::c_uint) as usize] = *hexof.add(
                (*x.add(i.wrapping_add(j) as usize) & 15) as usize,
            );
            msg[(10 as ::core::ffi::c_uint)
                .wrapping_add((3 as ::core::ffi::c_uint).wrapping_mul(j))
                .wrapping_add(2 as ::core::ffi::c_uint) as usize] =
                b' ' as ::core::ffi::c_char;
            msg[((10 as ::core::ffi::c_uint)
                .wrapping_add((3 as ::core::ffi::c_uint).wrapping_mul(16 as ::core::ffi::c_uint))
                .wrapping_add(1 as ::core::ffi::c_uint))
                .wrapping_add(j) as usize] = (if *x.add(i.wrapping_add(j) as usize) >= 0x20
                && *x.add(i.wrapping_add(j) as usize) < 0x7f
            {
                *x.add(i.wrapping_add(j) as usize) as ::core::ffi::c_int
            } else {
                b'.' as ::core::ffi::c_int
            }) as ::core::ffi::c_char;
            j = j.wrapping_add(1);
        }
        msg[(10 as ::core::ffi::c_uint)
            .wrapping_add((3 as ::core::ffi::c_uint).wrapping_mul(16 as ::core::ffi::c_uint)) as usize] =
            b' ' as ::core::ffi::c_char;
        msg[(10 as ::core::ffi::c_uint)
            .wrapping_add((3 as ::core::ffi::c_uint).wrapping_mul(16 as ::core::ffi::c_uint))
            .wrapping_add(1 as ::core::ffi::c_uint)
            .wrapping_add(16 as ::core::ffi::c_uint) as usize] = 0;
        TRACE!("%s\n", msg.as_mut_ptr());
        i = i.wrapping_add(16 as ::core::ffi::c_uint);
    }
}

unsafe extern "C" fn codeview_init_basic_types(module: *mut module) {
    /*
     * These are the common builtin types that are used by VC++.
     */
    cv_basic_types[(T_NOTYPE) as usize] = core::ptr::null_mut();
    cv_basic_types[(T_ABS) as usize] = core::ptr::null_mut();
    cv_basic_types[(T_VOID) as usize] = &raw mut (*symt_new_basic(module, btVoid, b"void\0".as_ptr() as *const i8, 0)).symt;
    cv_basic_types[(T_CHAR) as usize] = &raw mut (*symt_new_basic(module, btChar, b"char\0".as_ptr() as *const i8, 1)).symt;
    cv_basic_types[(T_SHORT) as usize] = &raw mut (*symt_new_basic(module, btInt, b"short int\0".as_ptr() as *const i8, 2)).symt;
    cv_basic_types[(T_LONG) as usize] = &raw mut (*symt_new_basic(module, btInt, b"long int\0".as_ptr() as *const i8, 4)).symt;
    cv_basic_types[(T_QUAD) as usize] = &raw mut (*symt_new_basic(module, btInt, b"long long int\0".as_ptr() as *const i8, 8)).symt;
    cv_basic_types[(T_UCHAR) as usize] = &raw mut (*symt_new_basic(module, btUInt, b"unsigned char\0".as_ptr() as *const i8, 1)).symt;
    cv_basic_types[(T_USHORT) as usize] = &raw mut (*symt_new_basic(module, btUInt, b"unsigned short\0".as_ptr() as *const i8, 2)).symt;
    cv_basic_types[(T_ULONG) as usize] = &raw mut (*symt_new_basic(module, btUInt, b"unsigned long\0".as_ptr() as *const i8, 4)).symt;
    cv_basic_types[(T_UQUAD) as usize] = &raw mut (*symt_new_basic(module, btUInt, b"unsigned long long\0".as_ptr() as *const i8, 8)).symt;
    cv_basic_types[(T_BOOL08) as usize] = &raw mut (*symt_new_basic(module, btBool, b"BOOL08\0".as_ptr() as *const i8, 1)).symt;
    cv_basic_types[(T_BOOL16) as usize] = &raw mut (*symt_new_basic(module, btBool, b"BOOL16\0".as_ptr() as *const i8, 2)).symt;
    cv_basic_types[(T_BOOL32) as usize] = &raw mut (*symt_new_basic(module, btBool, b"BOOL32\0".as_ptr() as *const i8, 4)).symt;
    cv_basic_types[(T_BOOL64) as usize] = &raw mut (*symt_new_basic(module, btBool, b"BOOL64\0".as_ptr() as *const i8, 8)).symt;
    cv_basic_types[(T_REAL32) as usize] = &raw mut (*symt_new_basic(module, btFloat, b"float\0".as_ptr() as *const i8, 4)).symt;
    cv_basic_types[(T_REAL64) as usize] = &raw mut (*symt_new_basic(module, btFloat, b"double\0".as_ptr() as *const i8, 8)).symt;
    cv_basic_types[(T_REAL80) as usize] = &raw mut (*symt_new_basic(module, btFloat, b"long double\0".as_ptr() as *const i8, 10)).symt;
    cv_basic_types[(T_RCHAR) as usize] = &raw mut (*symt_new_basic(module, btInt, b"signed char\0".as_ptr() as *const i8, 1)).symt;
    cv_basic_types[(T_WCHAR) as usize] = &raw mut (*symt_new_basic(module, btWChar, b"wchar_t\0".as_ptr() as *const i8, 2)).symt;
    cv_basic_types[(T_CHAR16) as usize] = &raw mut (*symt_new_basic(module, btChar16, b"char16_t\0".as_ptr() as *const i8, 2)).symt;
    cv_basic_types[(T_CHAR32) as usize] = &raw mut (*symt_new_basic(module, btChar32, b"char32_t\0".as_ptr() as *const i8, 4)).symt;
    cv_basic_types[(T_INT2) as usize] = &raw mut (*symt_new_basic(module, btInt, b"INT2\0".as_ptr() as *const i8, 2)).symt;
    cv_basic_types[(T_UINT2) as usize] = &raw mut (*symt_new_basic(module, btUInt, b"UINT2\0".as_ptr() as *const i8, 2)).symt;
    cv_basic_types[(T_INT4) as usize] = &raw mut (*symt_new_basic(module, btInt, b"INT4\0".as_ptr() as *const i8, 4)).symt;
    cv_basic_types[(T_UINT4) as usize] = &raw mut (*symt_new_basic(module, btUInt, b"UINT4\0".as_ptr() as *const i8, 4)).symt;
    cv_basic_types[(T_INT8) as usize] = &raw mut (*symt_new_basic(module, btInt, b"INT8\0".as_ptr() as *const i8, 8)).symt;
    cv_basic_types[(T_UINT8) as usize] = &raw mut (*symt_new_basic(module, btUInt, b"UINT8\0".as_ptr() as *const i8, 8)).symt;
    cv_basic_types[(T_HRESULT) as usize] = &raw mut (*symt_new_basic(module, btUInt, b"HRESULT\0".as_ptr() as *const i8, 4)).symt;

    cv_basic_types[(T_32PVOID) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_VOID) as usize], 4)).symt;
    cv_basic_types[(T_32PCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR) as usize], 4)).symt;
    cv_basic_types[(T_32PSHORT) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_SHORT) as usize], 4)).symt;
    cv_basic_types[(T_32PLONG) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_LONG) as usize], 4)).symt;
    cv_basic_types[(T_32PQUAD) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_QUAD) as usize], 4)).symt;
    cv_basic_types[(T_32PUCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UCHAR) as usize], 4)).symt;
    cv_basic_types[(T_32PUSHORT) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_USHORT) as usize], 4)).symt;
    cv_basic_types[(T_32PULONG) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_ULONG) as usize], 4)).symt;
    cv_basic_types[(T_32PUQUAD) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UQUAD) as usize], 4)).symt;
    cv_basic_types[(T_32PBOOL08) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL08) as usize], 4)).symt;
    cv_basic_types[(T_32PBOOL16) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL16) as usize], 4)).symt;
    cv_basic_types[(T_32PBOOL32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL32) as usize], 4)).symt;
    cv_basic_types[(T_32PBOOL64) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL64) as usize], 4)).symt;
    cv_basic_types[(T_32PREAL32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL32) as usize], 4)).symt;
    cv_basic_types[(T_32PREAL64) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL64) as usize], 4)).symt;
    cv_basic_types[(T_32PREAL80) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL80) as usize], 4)).symt;
    cv_basic_types[(T_32PRCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_RCHAR) as usize], 4)).symt;
    cv_basic_types[(T_32PWCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_WCHAR) as usize], 4)).symt;
    cv_basic_types[(T_32PCHAR16) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR16) as usize], 4)).symt;
    cv_basic_types[(T_32PCHAR32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR32) as usize], 4)).symt;
    cv_basic_types[(T_32PINT2) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT2) as usize], 4)).symt;
    cv_basic_types[(T_32PUINT2) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT2) as usize], 4)).symt;
    cv_basic_types[(T_32PINT4) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT4) as usize], 4)).symt;
    cv_basic_types[(T_32PUINT4) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT4) as usize], 4)).symt;
    cv_basic_types[(T_32PINT8) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT8) as usize], 4)).symt;
    cv_basic_types[(T_32PUINT8) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT8) as usize], 4)).symt;
    cv_basic_types[(T_32PHRESULT) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_HRESULT) as usize], 4)).symt;

    cv_basic_types[(T_64PVOID) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_VOID) as usize], 8)).symt;
    cv_basic_types[(T_64PCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR) as usize], 8)).symt;
    cv_basic_types[(T_64PSHORT) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_SHORT) as usize], 8)).symt;
    cv_basic_types[(T_64PLONG) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_LONG) as usize], 8)).symt;
    cv_basic_types[(T_64PQUAD) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_QUAD) as usize], 8)).symt;
    cv_basic_types[(T_64PUCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UCHAR) as usize], 8)).symt;
    cv_basic_types[(T_64PUSHORT) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_USHORT) as usize], 8)).symt;
    cv_basic_types[(T_64PULONG) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_ULONG) as usize], 8)).symt;
    cv_basic_types[(T_64PUQUAD) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UQUAD) as usize], 8)).symt;
    cv_basic_types[(T_64PBOOL08) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL08) as usize], 8)).symt;
    cv_basic_types[(T_64PBOOL16) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL16) as usize], 8)).symt;
    cv_basic_types[(T_64PBOOL32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL32) as usize], 8)).symt;
    cv_basic_types[(T_64PBOOL64) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL64) as usize], 8)).symt;
    cv_basic_types[(T_64PREAL32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL32) as usize], 8)).symt;
    cv_basic_types[(T_64PREAL64) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL64) as usize], 8)).symt;
    cv_basic_types[(T_64PREAL80) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL80) as usize], 8)).symt;
    cv_basic_types[(T_64PRCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_RCHAR) as usize], 8)).symt;
    cv_basic_types[(T_64PWCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_WCHAR) as usize], 8)).symt;
    cv_basic_types[(T_64PCHAR16) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR16) as usize], 8)).symt;
    cv_basic_types[(T_64PCHAR32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR32) as usize], 8)).symt;
    cv_basic_types[(T_64PINT2) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT2) as usize], 8)).symt;
    cv_basic_types[(T_64PUINT2) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT2) as usize], 8)).symt;
    cv_basic_types[(T_64PINT4) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT4) as usize], 8)).symt;
    cv_basic_types[(T_64PUINT4) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT4) as usize], 8)).symt;
    cv_basic_types[(T_64PINT8) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT8) as usize], 8)).symt;
    cv_basic_types[(T_64PUINT8) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT8) as usize], 8)).symt;
    cv_basic_types[(T_64PHRESULT) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_HRESULT) as usize], 8)).symt;

    cv_basic_types[(T_PVOID) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_VOID) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PSHORT) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_SHORT) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PLONG) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_LONG) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PQUAD) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_QUAD) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PUCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UCHAR) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PUSHORT) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_USHORT) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PULONG) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_ULONG) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PUQUAD) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UQUAD) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PBOOL08) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL08) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PBOOL16) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL16) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PBOOL32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL32) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PBOOL64) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_BOOL64) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PREAL32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL32) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PREAL64) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL64) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PREAL80) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_REAL80) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PRCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_RCHAR) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PWCHAR) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_WCHAR) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PCHAR16) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR16) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PCHAR32) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_CHAR32) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PINT2) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT2) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PUINT2) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT2) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PINT4) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT4) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PUINT4) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT4) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PINT8) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_INT8) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
    cv_basic_types[(T_PUINT8) as usize] = &raw mut (*symt_new_pointer(module, cv_basic_types[(T_UINT8) as usize], ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR)).symt;
}

unsafe extern "C" fn leaf_as_variant(
    v: *mut VARIANT,
    mut leaf: *const ::core::ffi::c_ushort,
) -> ::core::ffi::c_int {
    let mut type_0: ::core::ffi::c_ushort = *leaf;
    leaf = leaf.add(1);
    let mut length: ::core::ffi::c_int = 2 as ::core::ffi::c_int;

    if (type_0 as ::core::ffi::c_int) < LF_NUMERIC as ::core::ffi::c_int {
        (*v).n1.n2.vt = VT_UINT as ::core::ffi::c_int as VARTYPE;
        (*v).n1.n2.n3.uintVal = type_0 as UINT;
    } else {
        match type_0 as u32 {
            LF_CHAR => {
                length += 1 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_I1 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.cVal = *(leaf as *const ::core::ffi::c_char) as ::core::ffi::c_schar;
            }
            LF_SHORT => {
                length += 2 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_I2 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.iVal = *(leaf as *const ::core::ffi::c_short) as SHORT;
            }
            LF_USHORT => {
                length += 2 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_UI2 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.uiVal = *leaf as USHORT;
            }
            LF_LONG => {
                length += 4 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_I4 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.lVal = *(leaf as *const ::core::ffi::c_int) as LONG;
            }
            LF_ULONG => {
                length += 4 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_UI4 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.uiVal = *(leaf as *const ::core::ffi::c_uint) as USHORT;
            }
            LF_QUADWORD => {
                length += 8 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_I8 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.llVal = *(leaf as *const ::core::ffi::c_longlong) as LONGLONG;
            }
            LF_UQUADWORD => {
                length += 8 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_UI8 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.ullVal = *(leaf as *const ::core::ffi::c_ulonglong) as ULONGLONG;
            }
            LF_REAL32 => {
                length += 4 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_R4 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.fltVal = *(leaf as *const ::core::ffi::c_float) as FLOAT;
            }
            LF_REAL48 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 6 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
            LF_REAL64 => {
                length += 8 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_R8 as ::core::ffi::c_int as VARTYPE;
                (*v).n1.n2.n3.fltVal = *(leaf as *const ::core::ffi::c_double) as FLOAT;
            }
            LF_REAL80 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 10 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
            LF_REAL128 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 16 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
            LF_COMPLEX32 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 4 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
            LF_COMPLEX64 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 8 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
            LF_COMPLEX80 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 10 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
            LF_COMPLEX128 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 16 as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
            LF_VARSTRING => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 2 as ::core::ffi::c_int + *leaf as ::core::ffi::c_int;
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
            _ => {
                WINE_FIXME!("Unknown numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                (*v).n1.n2.vt = VT_EMPTY as ::core::ffi::c_int as VARTYPE;
            }
        }
    }
    return length;
}

unsafe extern "C" fn numeric_leaf(
    mut value: *mut ::core::ffi::c_int,
    mut leaf: *const ::core::ffi::c_ushort,
) -> ::core::ffi::c_int {
    let fresh19 = leaf;
    leaf = leaf.offset(1);
    let mut type_0: ::core::ffi::c_ushort = *fresh19;
    let mut length: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    if (type_0 as u32) < LF_NUMERIC {
        *value = type_0 as ::core::ffi::c_int;
    } else {
        match type_0 as u32 {
            LF_CHAR => {
                length += 1 as ::core::ffi::c_int;
                *value = *(leaf as *const ::core::ffi::c_char) as ::core::ffi::c_int;
            }
            LF_SHORT => {
                length += 2 as ::core::ffi::c_int;
                *value = *(leaf as *const ::core::ffi::c_short) as ::core::ffi::c_int;
            }
            LF_USHORT => {
                length += 2 as ::core::ffi::c_int;
                *value = *leaf as ::core::ffi::c_int;
            }
            LF_LONG => {
                length += 4 as ::core::ffi::c_int;
                *value = *(leaf as *const ::core::ffi::c_int);
            }
            LF_ULONG => {
                length += 4 as ::core::ffi::c_int;
                *value = *(leaf as *const ::core::ffi::c_uint) as ::core::ffi::c_int;
            }
            LF_QUADWORD | LF_UQUADWORD => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 8 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_REAL32 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 4 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_REAL48 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 6 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_REAL64 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 8 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_REAL80 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 10 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_REAL128 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 16 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_COMPLEX32 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 4 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_COMPLEX64 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 8 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_COMPLEX80 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 10 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_COMPLEX128 => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 16 as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            LF_VARSTRING => {
                WINE_FIXME!("Unsupported numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                length += 2 as ::core::ffi::c_int + *leaf as ::core::ffi::c_int;
                *value = 0 as ::core::ffi::c_int;
            }
            _ => {
                WINE_FIXME!("Unknown numeric leaf type %04x\n", type_0 as ::core::ffi::c_int);
                *value = 0 as ::core::ffi::c_int;
            }
        }
    }
    return length;
}

unsafe extern "C" fn terminate_string(p_name: *const p_string) -> *const ::core::ffi::c_char {
    static mut symname: [::core::ffi::c_char; 256] = [0; 256];

    memcpy(
        core::ptr::addr_of_mut!(symname) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        core::ptr::addr_of!((*p_name).name) as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*p_name).namelen as usize,
    );
    let sp: *mut ::core::ffi::c_char = core::ptr::addr_of_mut!(symname) as *mut ::core::ffi::c_char;
    *sp.add((*p_name).namelen as usize) = '\0' as i32 as ::core::ffi::c_char;

    return if *sp == 0
        || strcmp(
            sp,
            b"__unnamed\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0
    {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    } else {
        sp
    };
}

unsafe extern "C" fn codeview_get_type(typeno: ::core::ffi::c_uint, quiet: BOOL) -> *mut symt {
    let mut symt: *mut symt = ::core::ptr::null_mut::<symt>();
    if typeno < FIRST_DEFINABLE_TYPE as ::core::ffi::c_uint {
        if typeno < MAX_BUILTIN_TYPES as ::core::ffi::c_uint {
            symt = cv_basic_types[typeno as usize];
        }
    } else {
        let mod_index: ::core::ffi::c_uint = typeno >> 24 as ::core::ffi::c_int;
        let mod_typeno: ::core::ffi::c_uint =
            typeno & 0x00FFFFFF as ::core::ffi::c_uint;
        let mut mod_0: *mut cv_defined_module = ::core::ptr::null_mut::<cv_defined_module>();
        mod_0 = if mod_index == 0 as ::core::ffi::c_uint {
            cv_current_module
        } else {
            (core::ptr::addr_of_mut!(cv_zmodules) as *mut cv_defined_module)
                .offset(mod_index as isize) as *mut cv_defined_module
        };
        if mod_index >= CV_MAX_MODULES as ::core::ffi::c_uint || (*mod_0).allowed == 0 {
            FIXME!(
                "Module of index %d isn't loaded yet (%x)\n",
                mod_index,
                typeno
            );
        } else if mod_typeno.wrapping_sub(FIRST_DEFINABLE_TYPE as ::core::ffi::c_uint)
            < (*mod_0).num_defined_types
        {
            symt = *(*mod_0).defined_types.offset(
                mod_typeno.wrapping_sub(FIRST_DEFINABLE_TYPE as ::core::ffi::c_uint) as isize,
            );
        }
    }
    if quiet == 0 && symt.is_null() && typeno != 0 {
        FIXME!("Returning NULL symt for type-id %x\n", typeno);
    }
    return symt;
}

unsafe extern "C" fn codeview_jump_to_type(ctp: *const codeview_type_parse, mut idx: DWORD) -> *const ::core::ffi::c_void {
    if idx < FIRST_DEFINABLE_TYPE as DWORD {
        return ::core::ptr::null::<::core::ffi::c_void>();
    }
    idx = idx.wrapping_sub(FIRST_DEFINABLE_TYPE as DWORD);
    return (if idx >= (*ctp).num {
        ::core::ptr::null::<BYTE>()
    } else {
        (*ctp)
            .table
            .offset(*(*ctp).offset.offset(idx as isize) as isize)
    }) as *const ::core::ffi::c_void;
}

unsafe extern "C" fn codeview_add_type(typeno: u32, dt: *mut symt) -> i32 {
    if typeno < FIRST_DEFINABLE_TYPE {
        FIXME!("What the heck\n");
    }
    if cv_current_module.is_null() {
        return FALSE;
    }
    if (typeno >> 24) != 0 {
        FIXME!("No module index while inserting type-id assumption is wrong %x\n", typeno);
    }
    if typeno.wrapping_sub(FIRST_DEFINABLE_TYPE) >= (*cv_current_module).num_defined_types {
        if !(*cv_current_module).defined_types.is_null() {
            (*cv_current_module).num_defined_types = max!(
                (*cv_current_module).num_defined_types.wrapping_mul(2),
                typeno.wrapping_sub(FIRST_DEFINABLE_TYPE).wrapping_add(1),
            );
            (*cv_current_module).defined_types = HeapReAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY,
                (*cv_current_module).defined_types as PVOID,
                ((*cv_current_module).num_defined_types as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<*mut symt>() as SIZE_T),
            ) as *mut *mut symt;
        } else {
            (*cv_current_module).num_defined_types = max!(
                256,
                typeno.wrapping_sub(FIRST_DEFINABLE_TYPE).wrapping_add(1),
            );
            (*cv_current_module).defined_types = HeapAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY,
                ((*cv_current_module).num_defined_types as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<*mut symt>() as SIZE_T),
            ) as *mut *mut symt;
        }
        if (*cv_current_module).defined_types.is_null() {
            return FALSE;
        }
    }
    if !(*(*cv_current_module)
        .defined_types
        .offset(typeno.wrapping_sub(FIRST_DEFINABLE_TYPE) as isize))
    .is_null()
    {
        if *(*cv_current_module)
            .defined_types
            .offset(typeno.wrapping_sub(FIRST_DEFINABLE_TYPE) as isize)
            != dt
        {
            FIXME!("Overwriting at %x\n", typeno);
        }
    }
    *(*cv_current_module)
        .defined_types
        .offset(typeno.wrapping_sub(FIRST_DEFINABLE_TYPE) as isize) = dt;
    return TRUE;
}

unsafe extern "C" fn codeview_clear_type_table() {
    let mut i: ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < CV_MAX_MODULES as ::core::ffi::c_int {
        if cv_zmodules[i as usize].allowed != 0 {
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                cv_zmodules[i as usize].defined_types as PVOID,
            );
        }
        cv_zmodules[i as usize].allowed = FALSE as BOOL;
        cv_zmodules[i as usize].defined_types = ::core::ptr::null_mut::<*mut symt>();
        cv_zmodules[i as usize].num_defined_types = 0 as ::core::ffi::c_uint;
        i += 1;
    }
    cv_current_module = ::core::ptr::null_mut::<cv_defined_module>();
}

unsafe extern "C" fn codeview_cast_symt(
    mut symt: *mut symt,
    mut tag: SymTagEnum,
) -> *mut ::core::ffi::c_void {
    if (*symt).tag as ::core::ffi::c_uint != tag as ::core::ffi::c_uint {
        WINE_FIXME!("Bad tag. Expected %d, but got %d\n", tag as ::core::ffi::c_uint, (*symt).tag as ::core::ffi::c_uint);
        return core::ptr::null_mut();
    }
    return symt as *mut ::core::ffi::c_void;
}

unsafe extern "C" fn codeview_fetch_type(
    ctp: *mut codeview_type_parse,
    typeno: ::core::ffi::c_uint,
    details: BOOL,
) -> *mut symt {
    let mut symt: *mut symt = ::core::ptr::null_mut::<symt>();
    let mut p: *const codeview_type = ::core::ptr::null::<codeview_type>();

    if typeno == 0 {
        return ::core::ptr::null_mut::<symt>();
    }
    symt = codeview_get_type(typeno, TRUE);
    if !symt.is_null() {
        return symt;
    }

    /* forward declaration */
    p = codeview_jump_to_type(ctp, typeno as DWORD) as *const codeview_type;
    if p.is_null() {
        return ::core::ptr::null_mut::<symt>();
    }
    symt = codeview_parse_one_type(ctp, typeno, p, details);
    if symt.is_null() {
        FIXME!("Couldn't load forward type %x\n", typeno);
    }
    return symt;
}

unsafe extern "C" fn codeview_add_type_pointer(
    ctp: *mut codeview_type_parse,
    mut existing: *mut symt,
    pointee_type: ::core::ffi::c_uint,
) -> *mut symt {
    let mut pointee: *mut symt = ::core::ptr::null_mut::<symt>();
    if !existing.is_null() {
        existing = codeview_cast_symt(existing, SymTagPointerType) as *mut symt;
        return existing;
    }
    pointee = codeview_fetch_type(ctp, pointee_type, FALSE);
    return &raw mut (*(symt_new_pointer(
        (*ctp).module,
        pointee,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG_PTR,
    )))
    .symt;
}

unsafe extern "C" fn codeview_add_type_array(ctp: *mut codeview_type_parse, name: *const ::core::ffi::c_char, elemtype: ::core::ffi::c_uint, indextype: ::core::ffi::c_uint, arr_len: ::core::ffi::c_uint) -> *mut symt {
    let elem: *mut symt = codeview_fetch_type(ctp, elemtype, FALSE);
    let index: *mut symt = codeview_fetch_type(ctp, indextype, FALSE);

    return core::ptr::addr_of_mut!((*symt_new_array((*ctp).module, 0, arr_len.wrapping_neg() as ::core::ffi::c_int, elem, index)).symt);
}

unsafe extern "C" fn codeview_add_type_enum_field_list(
    mut module: *mut module,
    mut symt: *mut symt_enum,
    mut ref_type: *const codeview_reftype,
) -> BOOL {
    let mut ptr: *const u8 = &raw const (*ref_type).fieldlist.list as *const u8;
    let mut last: *const u8 = (ref_type as *const BYTE)
        .offset((*ref_type).generic.len as i32 as isize)
        .offset(2 as isize);
    let mut type_0: *const codeview_fieldtype = core::ptr::null::<codeview_fieldtype>();
    while ptr < last {
        if *ptr as i32 >= 0xf0 {
            ptr = ptr.offset((*ptr as i32 & 0x0f) as isize);
        } else {
            type_0 = ptr as *const codeview_fieldtype;
            match (*type_0).generic.id as u32 {
                LF_ENUMERATE_V1 => {
                    let mut value: i32 = 0;
                    let mut vlen: i32 = numeric_leaf(
                        &raw mut value,
                        &raw const (*type_0).enumerate_v1.value,
                    );
                    let p_name: *const p_string = (&raw const (*type_0).enumerate_v1.value
                        as *const u8)
                        .offset(vlen as isize)
                        as *const p_string;
                    symt_add_enum_element(
                        module,
                        symt,
                        terminate_string(p_name),
                        value,
                    );
                    ptr = ptr.offset(
                        (2
                            + 2
                            + vlen
                            + (1 + (*p_name).namelen as i32))
                            as isize,
                    );
                    // C `break` leaves the switch; a Rust `break` here left the WHOLE loop (only the first enumerator was added).
                }
                LF_ENUMERATE_V3 => {
                    let mut value_0: i32 = 0;
                    let mut vlen_0: i32 = numeric_leaf(
                        &raw mut value_0,
                        &raw const (*type_0).enumerate_v3.value,
                    );
                    let name: *const i8 = (&raw const (*type_0).enumerate_v3.value
                        as *const i8)
                        .offset(vlen_0 as isize);
                    symt_add_enum_element(module, symt, name, value_0);
                    ptr = ptr.offset(
                        ((2 + 2 + vlen_0) as usize)
                            .wrapping_add(
                                (1 as usize)
                                    .wrapping_add(strlen(name)),
                            ) as isize,
                    );
                    // C `break` leaves the switch; a Rust `break` here left the WHOLE loop (only the first enumerator was added).
                }
                _ => {
                    FIXME!(
                        "Unsupported type %04x in ENUM field list\n",
                        (*type_0).generic.id as i32
                    );
                    return FALSE;
                }
            }
        }
    }
    return TRUE;
}

unsafe extern "C" fn codeview_add_udt_element(
    mut ctp: *mut codeview_type_parse,
    mut symt: *mut symt_udt,
    mut name: *const ::core::ffi::c_char,
    mut value: ::core::ffi::c_int,
    mut type_0: ::core::ffi::c_uint,
) {
    let mut subtype: *mut symt = ::core::ptr::null_mut::<symt>();
    let mut cv_type: *const codeview_reftype = ::core::ptr::null::<codeview_reftype>();
    cv_type = codeview_jump_to_type(ctp, type_0 as DWORD) as *const codeview_reftype;
    if !cv_type.is_null() {
        match (*cv_type).generic.id as u32 {
            LF_BITFIELD_V1 => {
                symt_add_udt_element(
                    (*ctp).module,
                    symt,
                    name,
                    codeview_fetch_type(
                        ctp,
                        (*cv_type).bitfield_v1.type_ as ::core::ffi::c_uint,
                        FALSE,
                    ),
                    ((value << 3)
                        + (*cv_type).bitfield_v1.bitoff as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                    (*cv_type).bitfield_v1.nbits as ::core::ffi::c_uint,
                );
                return;
            }
            LF_BITFIELD_V2 => {
                symt_add_udt_element(
                    (*ctp).module,
                    symt,
                    name,
                    codeview_fetch_type(
                        ctp,
                        (*cv_type).bitfield_v2.type_,
                        FALSE,
                    ),
                    ((value << 3)
                        + (*cv_type).bitfield_v2.bitoff as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                    (*cv_type).bitfield_v2.nbits as ::core::ffi::c_uint,
                );
                return;
            }
            _ => {}
        }
    }
    subtype = codeview_fetch_type(ctp, type_0, FALSE);

    if !subtype.is_null() {
        let mut elem_size: DWORD64 = 0 as DWORD64;
        symt_get_info(
            (*ctp).module,
            subtype,
            TI_GET_LENGTH,
            core::ptr::addr_of_mut!(elem_size) as *mut ::core::ffi::c_void,
        );
        symt_add_udt_element(
            (*ctp).module,
            symt,
            name,
            subtype,
            (value << 3) as ::core::ffi::c_uint,
            ((elem_size as DWORD) << 3) as ::core::ffi::c_uint,
        );
    }
}

unsafe extern "C" fn codeview_add_type_struct_field_list(
    ctp: *mut codeview_type_parse,
    symt: *mut symt_udt,
    fieldlistno: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut last: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut value: ::core::ffi::c_int = 0;
    let mut leaf_len: ::core::ffi::c_int = 0;
    let mut p_name: *const p_string = ::core::ptr::null::<p_string>();
    let mut c_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut type_ref: *const codeview_reftype = ::core::ptr::null::<codeview_reftype>();
    let mut type_0: *const codeview_fieldtype = ::core::ptr::null::<codeview_fieldtype>();

    if fieldlistno == 0 {
        return TRUE;
    }
    type_ref = codeview_jump_to_type(ctp, fieldlistno) as *const codeview_reftype;
    ptr = core::ptr::addr_of!((*type_ref).fieldlist.list) as *const ::core::ffi::c_uchar;
    last = (type_ref as *const ::core::ffi::c_uchar)
        .offset((*type_ref).generic.len as ::core::ffi::c_int as isize)
        .offset(2 as isize) as *const ::core::ffi::c_uchar;

    while ptr < last {
        if *ptr as ::core::ffi::c_int >= 0xf0 {
            /* LF_PAD... */
            ptr = ptr.offset((*ptr as ::core::ffi::c_int & 0x0f) as isize);
            continue;
        }

        type_0 = ptr as *const codeview_fieldtype;

        match (*type_0).generic.id as u32 {
            LF_BCLASS_V1 => {
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).bclass_v1.offset),
                );

                /* FIXME: ignored for now */

                ptr = ptr.offset(
                    (2 + 2 + 2 + leaf_len)
                        as isize,
                );
            }

            LF_BCLASS_V2 => {
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).bclass_v2.offset),
                );

                /* FIXME: ignored for now */

                ptr = ptr.offset(
                    (2 + 2 + 4 + leaf_len)
                        as isize,
                );
            }

            LF_VBCLASS_V1 | LF_IVBCLASS_V1 => {
                let mut p_vboff: *const ::core::ffi::c_ushort =
                    ::core::ptr::null::<::core::ffi::c_ushort>();
                let mut vpoff: ::core::ffi::c_int = 0;
                let mut vplen: ::core::ffi::c_int = 0;
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).vbclass_v1.vbpoff),
                );
                p_vboff = (core::ptr::addr_of!((*type_0).vbclass_v1.vbpoff)
                    as *const ::core::ffi::c_char)
                    .offset(leaf_len as isize) as *const ::core::ffi::c_ushort;
                vplen = numeric_leaf(core::ptr::addr_of_mut!(vpoff), p_vboff);

                /* FIXME: ignored for now */

                ptr = ptr.offset(
                    (2
                        + 2
                        + 2
                        + 2
                        + leaf_len
                        + vplen) as isize,
                );
            }

            LF_VBCLASS_V2 | LF_IVBCLASS_V2 => {
                let mut p_vboff_0: *const ::core::ffi::c_ushort =
                    ::core::ptr::null::<::core::ffi::c_ushort>();
                let mut vpoff_0: ::core::ffi::c_int = 0;
                let mut vplen_0: ::core::ffi::c_int = 0;
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).vbclass_v2.vbpoff),
                );
                p_vboff_0 = (core::ptr::addr_of!((*type_0).vbclass_v2.vbpoff)
                    as *const ::core::ffi::c_char)
                    .offset(leaf_len as isize) as *const ::core::ffi::c_ushort;
                vplen_0 = numeric_leaf(core::ptr::addr_of_mut!(vpoff_0), p_vboff_0);

                /* FIXME: ignored for now */

                ptr = ptr.offset(
                    (2
                        + 2
                        + 4
                        + 4
                        + leaf_len
                        + vplen_0) as isize,
                );
            }

            LF_MEMBER_V1 => {
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).member_v1.offset),
                );
                p_name = (core::ptr::addr_of!((*type_0).member_v1.offset)
                    as *const ::core::ffi::c_char)
                    .offset(leaf_len as isize) as *const p_string;

                codeview_add_udt_element(
                    ctp,
                    symt,
                    terminate_string(p_name),
                    value,
                    (*type_0).member_v1.type_ as ::core::ffi::c_uint,
                );

                ptr = ptr.offset(
                    (2
                        + 2
                        + 2
                        + leaf_len
                        + (1 + (*p_name).namelen as ::core::ffi::c_int))
                        as isize,
                );
            }

            LF_MEMBER_V2 => {
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).member_v2.offset),
                );
                p_name = (core::ptr::addr_of!((*type_0).member_v2.offset)
                    as *const ::core::ffi::c_uchar)
                    .offset(leaf_len as isize) as *const p_string;

                codeview_add_udt_element(
                    ctp,
                    symt,
                    terminate_string(p_name),
                    value,
                    (*type_0).member_v2.type_,
                );

                ptr = ptr.offset(
                    (2
                        + 2
                        + 4
                        + leaf_len
                        + (1 + (*p_name).namelen as ::core::ffi::c_int))
                        as isize,
                );
            }

            LF_MEMBER_V3 => {
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).member_v3.offset),
                );
                c_name = (core::ptr::addr_of!((*type_0).member_v3.offset)
                    as *const ::core::ffi::c_char)
                    .offset(leaf_len as isize);

                codeview_add_udt_element(ctp, symt, c_name, value, (*type_0).member_v3.type_);

                ptr = ptr.offset(
                    (2
                        + 2
                        + 4
                        + leaf_len
                        + (strlen(c_name) as ::core::ffi::c_int + 1))
                        as isize,
                );
            }

            LF_STMEMBER_V1 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 2
                        + 2
                        + (1 + (*type_0).stmember_v1.p_name.namelen as ::core::ffi::c_int))
                        as isize,
                );
            }

            LF_STMEMBER_V2 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 4
                        + 2
                        + (1 + (*type_0).stmember_v2.p_name.namelen as ::core::ffi::c_int))
                        as isize,
                );
            }

            LF_STMEMBER_V3 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 4
                        + 2
                        + (strlen(
                            core::ptr::addr_of!((*type_0).stmember_v3.name) as *const ::core::ffi::c_char,
                        ) as ::core::ffi::c_int
                            + 1))
                        as isize,
                );
            }

            LF_METHOD_V1 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 2
                        + 2
                        + (1 + (*type_0).method_v1.p_name.namelen as ::core::ffi::c_int))
                        as isize,
                );
            }

            LF_METHOD_V2 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 2
                        + 4
                        + (1 + (*type_0).method_v2.p_name.namelen as ::core::ffi::c_int))
                        as isize,
                );
            }

            LF_METHOD_V3 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 2
                        + 4
                        + (strlen(
                            core::ptr::addr_of!((*type_0).method_v3.name) as *const ::core::ffi::c_char,
                        ) as ::core::ffi::c_int
                            + 1))
                        as isize,
                );
            }

            LF_NESTTYPE_V1 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 2
                        + (1 + (*type_0).nesttype_v1.p_name.namelen as ::core::ffi::c_int))
                        as isize,
                );
            }

            LF_NESTTYPE_V2 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 2
                        + 4
                        + (1 + (*type_0).nesttype_v2.p_name.namelen as ::core::ffi::c_int))
                        as isize,
                );
            }

            LF_NESTTYPE_V3 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2
                        + 2
                        + 4
                        + (strlen(
                            core::ptr::addr_of!((*type_0).nesttype_v3.name) as *const ::core::ffi::c_char,
                        ) as ::core::ffi::c_int
                            + 1))
                        as isize,
                );
            }

            LF_VFUNCTAB_V1 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset((2 + 2) as isize);
            }

            LF_VFUNCTAB_V2 => {
                /* FIXME: ignored for now */
                ptr = ptr.offset(
                    (2 + 2 + 4) as isize,
                );
            }

            LF_ONEMETHOD_V1 => {
                /* FIXME: ignored for now */
                match (((*type_0).onemethod_v1.attribute as ::core::ffi::c_int)
                    >> 2)
                    & 7
                {
                    4 | 6 => {
                        /* (pure) introducing virtual method */
                        ptr = ptr.offset(
                            (2
                                + 2
                                + 2
                                + 4
                                + (1
                                    + (*type_0).onemethod_virt_v1.p_name.namelen as ::core::ffi::c_int))
                                as isize,
                        );
                    }
                    _ => {
                        ptr = ptr.offset(
                            (2
                                + 2
                                + 2
                                + (1
                                    + (*type_0).onemethod_v1.p_name.namelen as ::core::ffi::c_int))
                                as isize,
                        );
                    }
                }
            }

            LF_ONEMETHOD_V2 => {
                /* FIXME: ignored for now */
                match (((*type_0).onemethod_v2.attribute as ::core::ffi::c_int)
                    >> 2)
                    & 7
                {
                    4 | 6 => {
                        /* (pure) introducing virtual method */
                        ptr = ptr.offset(
                            (2
                                + 2
                                + 4
                                + 4
                                + (1
                                    + (*type_0).onemethod_virt_v2.p_name.namelen as ::core::ffi::c_int))
                                as isize,
                        );
                    }
                    _ => {
                        ptr = ptr.offset(
                            (2
                                + 2
                                + 4
                                + (1
                                    + (*type_0).onemethod_v2.p_name.namelen as ::core::ffi::c_int))
                                as isize,
                        );
                    }
                }
            }

            LF_ONEMETHOD_V3 => {
                /* FIXME: ignored for now */
                match (((*type_0).onemethod_v3.attribute as ::core::ffi::c_int)
                    >> 2)
                    & 7
                {
                    4 | 6 => {
                        /* (pure) introducing virtual method */
                        ptr = ptr.offset(
                            (2
                                + 2
                                + 4
                                + 4
                                + (strlen(
                                    core::ptr::addr_of!((*type_0).onemethod_virt_v3.name)
                                        as *const ::core::ffi::c_char,
                                ) as ::core::ffi::c_int
                                    + 1))
                                as isize,
                        );
                    }
                    _ => {
                        ptr = ptr.offset(
                            (2
                                + 2
                                + 4
                                + (strlen(
                                    core::ptr::addr_of!((*type_0).onemethod_v3.name)
                                        as *const ::core::ffi::c_char,
                                ) as ::core::ffi::c_int
                                    + 1))
                                as isize,
                        );
                    }
                }
            }

            LF_INDEX_V1 => {
                if codeview_add_type_struct_field_list(ctp, symt, (*type_0).index_v1.ref_ as ::core::ffi::c_uint)
                    == 0
                {
                    return FALSE;
                }
                ptr = ptr.offset((2 + 2) as isize);
            }

            LF_INDEX_V2 => {
                if codeview_add_type_struct_field_list(ctp, symt, (*type_0).index_v2.ref_) == 0 {
                    return FALSE;
                }
                ptr = ptr.offset(
                    (2 + 2 + 4) as isize,
                );
            }

            _ => {
                FIXME!(
                    "Unsupported type %04x in STRUCT field list\n",
                    (*type_0).generic.id as ::core::ffi::c_int
                );
                return FALSE;
            }
        }
    }

    return TRUE;
}

unsafe extern "C" fn codeview_add_type_enum(
    mut ctp: *mut codeview_type_parse,
    mut existing: *mut symt,
    mut name: *const ::core::ffi::c_char,
    mut fieldlistno: ::core::ffi::c_uint,
    mut basetype: ::core::ffi::c_uint,
) -> *mut symt {
    let mut symt: *mut symt_enum = ::core::ptr::null_mut::<symt_enum>();
    if !existing.is_null() {
        symt = codeview_cast_symt(existing, SymTagEnum) as *mut symt_enum;
        if symt.is_null() {
            return ::core::ptr::null_mut::<symt>();
        }
    } else {
        symt = symt_new_enum(
            (*ctp).module,
            name,
            codeview_fetch_type(ctp, basetype, FALSE),
        );
        if fieldlistno != 0 {
            let mut fieldlist: *const codeview_reftype = ::core::ptr::null::<codeview_reftype>();
            fieldlist = codeview_jump_to_type(ctp, fieldlistno as DWORD) as *const codeview_reftype;
            codeview_add_type_enum_field_list((*ctp).module, symt, fieldlist);
        }
    }
    return core::ptr::addr_of_mut!((*symt).symt);
}

unsafe extern "C" fn codeview_add_type_struct(
    mut ctp: *mut codeview_type_parse,
    mut existing: *mut symt,
    mut name: *const ::core::ffi::c_char,
    mut structlen: ::core::ffi::c_int,
    mut kind: UdtKind,
    mut property: ::core::ffi::c_uint,
) -> *mut symt {
    let mut symt: *mut symt_udt = ::core::ptr::null_mut::<symt_udt>();
    if existing.is_null() {
        let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut type_0: *mut symt_ht = ::core::ptr::null_mut::<symt_ht>();
        let mut hti: hash_table_iter = ::core::mem::zeroed::<hash_table_iter>();
        hash_table_iter_init(
            core::ptr::addr_of_mut!((*(*ctp).module).ht_types),
            core::ptr::addr_of_mut!(hti),
            name,
        );
        loop {
            ptr = hash_table_iter_up(core::ptr::addr_of_mut!(hti));
            if ptr.is_null() {
                break;
            }
            type_0 = (ptr as ULONG_PTR)
                .wrapping_sub(core::mem::offset_of!(symt_ht, hash_elt) as ULONG_PTR)
                as *mut symt_ht;
            if (*type_0).symt.tag as ::core::ffi::c_uint
                == SymTagUDT as ::core::ffi::c_int as ::core::ffi::c_uint
                && !(*type_0).hash_elt.name.is_null()
                && strcmp((*type_0).hash_elt.name, name) == 0
            {
                existing = core::ptr::addr_of_mut!((*type_0).symt);
                break;
            }
        }
    }
    if !existing.is_null() {
        symt = codeview_cast_symt(existing, SymTagUDT) as *mut symt_udt;
        if symt.is_null() {
            return ::core::ptr::null_mut::<symt>();
        }
        if property & 0x80 == 0 {
            if (*symt).size == 0 {
                symt_set_udt_size((*ctp).module, symt, structlen as ::core::ffi::c_uint);
            } else {
                existing = ::core::ptr::null_mut::<symt>();
            }
        }
    }
    if existing.is_null() {
        symt = symt_new_udt(
            (*ctp).module,
            name,
            structlen as ::core::ffi::c_uint,
            kind,
        );
    }
    return core::ptr::addr_of_mut!((*symt).symt);
}

unsafe extern "C" fn codeview_new_func_signature(
    mut ctp: *mut codeview_type_parse,
    mut existing: *mut symt,
    mut call_conv: CV_call_e,
) -> *mut symt {
    let mut sym: *mut symt_function_signature = core::ptr::null_mut::<symt_function_signature>();
    if !existing.is_null() {
        sym = codeview_cast_symt(existing, SymTagFunctionType) as *mut symt_function_signature;
        if sym.is_null() {
            return core::ptr::null_mut::<symt>();
        }
    } else {
        sym = symt_new_function_signature((*ctp).module, core::ptr::null_mut::<symt>(), call_conv);
    }
    return core::ptr::addr_of_mut!((*sym).symt);
}

unsafe extern "C" fn codeview_add_func_signature_args(
    mut ctp: *mut codeview_type_parse,
    mut sym: *mut symt_function_signature,
    mut ret_type: ::core::ffi::c_uint,
    mut args_list: ::core::ffi::c_uint,
) {
    let mut reftype: *const codeview_reftype = core::ptr::null::<codeview_reftype>();

    (*sym).rettype = codeview_fetch_type(ctp, ret_type, FALSE);
    if args_list != 0 && {
        reftype = codeview_jump_to_type(ctp, args_list) as *const codeview_reftype;
        !reftype.is_null()
    } {
        let mut i: ::core::ffi::c_uint = 0;
        match (*reftype).generic.id as u32 {
            LF_ARGLIST_V1 => {
                i = 0 as ::core::ffi::c_uint;
                while i < (*reftype).arglist_v1.num as ::core::ffi::c_uint {
                    symt_add_function_signature_parameter(
                        (*ctp).module,
                        sym,
                        codeview_fetch_type(
                            ctp,
                            *(core::ptr::addr_of!((*reftype).arglist_v1.args) as *const ::core::ffi::c_ushort)
                                .offset(i as isize) as ::core::ffi::c_uint,
                            FALSE,
                        ),
                    );
                    i = i.wrapping_add(1);
                }
            }
            LF_ARGLIST_V2 => {
                i = 0 as ::core::ffi::c_uint;
                while i < (*reftype).arglist_v2.num as ::core::ffi::c_uint {
                    symt_add_function_signature_parameter(
                        (*ctp).module,
                        sym,
                        codeview_fetch_type(
                            ctp,
                            *(core::ptr::addr_of!((*reftype).arglist_v2.args) as *const ::core::ffi::c_uint)
                                .offset(i as isize),
                            FALSE,
                        ),
                    );
                    i = i.wrapping_add(1);
                }
            }
            _ => {
                FIXME!(
                    "Unexpected leaf %x for signature's pmt\n",
                    (*reftype).generic.id as ::core::ffi::c_int
                );
            }
        }
    }
}

unsafe extern "C" fn codeview_parse_one_type(
    mut ctp: *mut codeview_type_parse,
    mut curr_type: ::core::ffi::c_uint,
    mut type_0: *const codeview_type,
    mut details: BOOL,
) -> *mut symt {
    let mut symt: *mut symt = ::core::ptr::null_mut::<symt>();
    let mut value: ::core::ffi::c_int = 0;
    let mut leaf_len: ::core::ffi::c_int = 0;
    let mut p_name: *const p_string = ::core::ptr::null::<p_string>();
    let mut c_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut existing: *mut symt = ::core::ptr::null_mut::<symt>();

    existing = codeview_get_type(curr_type, TRUE);

    match (*type_0).generic.id as u32 {
        LF_MODIFIER_V1 => {
            /* FIXME: we don't handle modifiers,
             * but read previous type on the curr_type
             */
            WARN!(
                "Modifier on %x: %s%s%s%s\n",
                (*type_0).modifier_v1.type_ as ::core::ffi::c_int,
                if ((*type_0).modifier_v1.attribute as ::core::ffi::c_int & 0x01) != 0 {
                    b"const \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
                if ((*type_0).modifier_v1.attribute as ::core::ffi::c_int & 0x02) != 0 {
                    b"volatile \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
                if ((*type_0).modifier_v1.attribute as ::core::ffi::c_int & 0x04) != 0 {
                    b"unaligned \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
                if ((*type_0).modifier_v1.attribute as ::core::ffi::c_int & !(0x07)) != 0 {
                    b"unknown \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
            );
            symt = codeview_fetch_type(ctp, (*type_0).modifier_v1.type_ as ::core::ffi::c_uint, details);
        }
        LF_MODIFIER_V2 => {
            /* FIXME: we don't handle modifiers, but readd previous type on the curr_type */
            WARN!(
                "Modifier on %x: %s%s%s%s\n",
                (*type_0).modifier_v2.type_ as ::core::ffi::c_int,
                if ((*type_0).modifier_v2.attribute as ::core::ffi::c_int & 0x01) != 0 {
                    b"const \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
                if ((*type_0).modifier_v2.attribute as ::core::ffi::c_int & 0x02) != 0 {
                    b"volatile \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
                if ((*type_0).modifier_v2.attribute as ::core::ffi::c_int & 0x04) != 0 {
                    b"unaligned \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
                if ((*type_0).modifier_v2.attribute as ::core::ffi::c_int & !(0x07)) != 0 {
                    b"unknown \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
            );
            symt = codeview_fetch_type(ctp, (*type_0).modifier_v2.type_ as ::core::ffi::c_uint, details);
        }

        LF_POINTER_V1 => {
            symt = codeview_add_type_pointer(ctp, existing, (*type_0).pointer_v1.datatype as ::core::ffi::c_uint);
        }
        LF_POINTER_V2 => {
            symt = codeview_add_type_pointer(ctp, existing, (*type_0).pointer_v2.datatype);
        }

        LF_ARRAY_V1 => {
            if !existing.is_null() {
                symt = codeview_cast_symt(existing, SymTagArrayType) as *mut symt;
            } else {
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).array_v1.arrlen),
                );
                p_name = (core::ptr::addr_of!((*type_0).array_v1.arrlen) as *const ::core::ffi::c_uchar)
                    .offset(leaf_len as isize) as *const p_string;
                symt = codeview_add_type_array(
                    ctp,
                    terminate_string(p_name),
                    (*type_0).array_v1.elemtype as ::core::ffi::c_uint,
                    (*type_0).array_v1.idxtype as ::core::ffi::c_uint,
                    value as ::core::ffi::c_uint,
                );
            }
        }
        LF_ARRAY_V2 => {
            if !existing.is_null() {
                symt = codeview_cast_symt(existing, SymTagArrayType) as *mut symt;
            } else {
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).array_v2.arrlen),
                );
                p_name = (core::ptr::addr_of!((*type_0).array_v2.arrlen) as *const ::core::ffi::c_uchar)
                    .offset(leaf_len as isize) as *const p_string;

                symt = codeview_add_type_array(
                    ctp,
                    terminate_string(p_name),
                    (*type_0).array_v2.elemtype,
                    (*type_0).array_v2.idxtype,
                    value as ::core::ffi::c_uint,
                );
            }
        }
        LF_ARRAY_V3 => {
            if !existing.is_null() {
                symt = codeview_cast_symt(existing, SymTagArrayType) as *mut symt;
            } else {
                leaf_len = numeric_leaf(
                    core::ptr::addr_of_mut!(value),
                    core::ptr::addr_of!((*type_0).array_v3.arrlen),
                );
                c_name = (core::ptr::addr_of!((*type_0).array_v3.arrlen) as *const ::core::ffi::c_char)
                    .offset(leaf_len as isize);

                symt = codeview_add_type_array(
                    ctp,
                    c_name,
                    (*type_0).array_v3.elemtype,
                    (*type_0).array_v3.idxtype,
                    value as ::core::ffi::c_uint,
                );
            }
        }

        LF_STRUCTURE_V1 | LF_CLASS_V1 => {
            leaf_len = numeric_leaf(
                core::ptr::addr_of_mut!(value),
                core::ptr::addr_of!((*type_0).struct_v1.structlen),
            );
            p_name = (core::ptr::addr_of!((*type_0).struct_v1.structlen) as *const ::core::ffi::c_uchar)
                .offset(leaf_len as isize) as *const p_string;
            symt = codeview_add_type_struct(
                ctp,
                existing,
                terminate_string(p_name),
                value,
                if (*type_0).generic.id as u32 == LF_CLASS_V1 {
                    UdtClass
                } else {
                    UdtStruct
                },
                (*type_0).struct_v1.property as ::core::ffi::c_uint,
            );
            if details != 0 {
                codeview_add_type(curr_type, symt);
                if ((*type_0).struct_v1.property as ::core::ffi::c_int & 0x80) == 0 {
                    /* 0x80 = forward declaration */
                    codeview_add_type_struct_field_list(
                        ctp,
                        symt as *mut symt_udt,
                        (*type_0).struct_v1.fieldlist as ::core::ffi::c_uint,
                    );
                }
            }
        }

        LF_STRUCTURE_V2 | LF_CLASS_V2 => {
            leaf_len = numeric_leaf(
                core::ptr::addr_of_mut!(value),
                core::ptr::addr_of!((*type_0).struct_v2.structlen),
            );
            p_name = (core::ptr::addr_of!((*type_0).struct_v2.structlen) as *const ::core::ffi::c_uchar)
                .offset(leaf_len as isize) as *const p_string;
            symt = codeview_add_type_struct(
                ctp,
                existing,
                terminate_string(p_name),
                value,
                if (*type_0).generic.id as u32 == LF_CLASS_V2 {
                    UdtClass
                } else {
                    UdtStruct
                },
                (*type_0).struct_v2.property as ::core::ffi::c_uint,
            );
            if details != 0 {
                codeview_add_type(curr_type, symt);
                if ((*type_0).struct_v2.property as ::core::ffi::c_int & 0x80) == 0 {
                    /* 0x80 = forward declaration */
                    codeview_add_type_struct_field_list(
                        ctp,
                        symt as *mut symt_udt,
                        (*type_0).struct_v2.fieldlist,
                    );
                }
            }
        }

        LF_STRUCTURE_V3 | LF_CLASS_V3 => {
            leaf_len = numeric_leaf(
                core::ptr::addr_of_mut!(value),
                core::ptr::addr_of!((*type_0).struct_v3.structlen),
            );
            c_name = (core::ptr::addr_of!((*type_0).struct_v3.structlen) as *const ::core::ffi::c_char)
                .offset(leaf_len as isize);
            symt = codeview_add_type_struct(
                ctp,
                existing,
                c_name,
                value,
                if (*type_0).generic.id as u32 == LF_CLASS_V3 {
                    UdtClass
                } else {
                    UdtStruct
                },
                (*type_0).struct_v3.property as ::core::ffi::c_uint,
            );
            if details != 0 {
                codeview_add_type(curr_type, symt);
                if ((*type_0).struct_v3.property as ::core::ffi::c_int & 0x80) == 0 {
                    /* 0x80 = forward declaration */
                    codeview_add_type_struct_field_list(
                        ctp,
                        symt as *mut symt_udt,
                        (*type_0).struct_v3.fieldlist,
                    );
                }
            }
        }

        LF_UNION_V1 => {
            leaf_len = numeric_leaf(
                core::ptr::addr_of_mut!(value),
                core::ptr::addr_of!((*type_0).union_v1.un_len),
            );
            p_name = (core::ptr::addr_of!((*type_0).union_v1.un_len) as *const ::core::ffi::c_uchar)
                .offset(leaf_len as isize) as *const p_string;
            symt = codeview_add_type_struct(
                ctp,
                existing,
                terminate_string(p_name),
                value,
                UdtUnion,
                (*type_0).union_v1.property as ::core::ffi::c_uint,
            );
            if details != 0 {
                codeview_add_type(curr_type, symt);
                codeview_add_type_struct_field_list(
                    ctp,
                    symt as *mut symt_udt,
                    (*type_0).union_v1.fieldlist as ::core::ffi::c_uint,
                );
            }
        }

        LF_UNION_V2 => {
            leaf_len = numeric_leaf(
                core::ptr::addr_of_mut!(value),
                core::ptr::addr_of!((*type_0).union_v2.un_len),
            );
            p_name = (core::ptr::addr_of!((*type_0).union_v2.un_len) as *const ::core::ffi::c_uchar)
                .offset(leaf_len as isize) as *const p_string;
            symt = codeview_add_type_struct(
                ctp,
                existing,
                terminate_string(p_name),
                value,
                UdtUnion,
                (*type_0).union_v2.property as ::core::ffi::c_uint,
            );
            if details != 0 {
                codeview_add_type(curr_type, symt);
                codeview_add_type_struct_field_list(
                    ctp,
                    symt as *mut symt_udt,
                    (*type_0).union_v2.fieldlist,
                );
            }
        }

        LF_UNION_V3 => {
            leaf_len = numeric_leaf(
                core::ptr::addr_of_mut!(value),
                core::ptr::addr_of!((*type_0).union_v3.un_len),
            );
            c_name = (core::ptr::addr_of!((*type_0).union_v3.un_len) as *const ::core::ffi::c_char)
                .offset(leaf_len as isize);
            symt = codeview_add_type_struct(
                ctp,
                existing,
                c_name,
                value,
                UdtUnion,
                (*type_0).union_v3.property as ::core::ffi::c_uint,
            );
            if details != 0 {
                codeview_add_type(curr_type, symt);
                codeview_add_type_struct_field_list(
                    ctp,
                    symt as *mut symt_udt,
                    (*type_0).union_v3.fieldlist,
                );
            }
        }

        LF_ENUM_V1 => {
            symt = codeview_add_type_enum(
                ctp,
                existing,
                terminate_string(core::ptr::addr_of!((*type_0).enumeration_v1.p_name)),
                (*type_0).enumeration_v1.fieldlist as ::core::ffi::c_uint,
                (*type_0).enumeration_v1.type_ as ::core::ffi::c_uint,
            );
        }

        LF_ENUM_V2 => {
            symt = codeview_add_type_enum(
                ctp,
                existing,
                terminate_string(core::ptr::addr_of!((*type_0).enumeration_v2.p_name)),
                (*type_0).enumeration_v2.fieldlist,
                (*type_0).enumeration_v2.type_,
            );
        }

        LF_ENUM_V3 => {
            symt = codeview_add_type_enum(
                ctp,
                existing,
                core::ptr::addr_of!((*type_0).enumeration_v3.name) as *const ::core::ffi::c_char,
                (*type_0).enumeration_v3.fieldlist,
                (*type_0).enumeration_v3.type_,
            );
        }

        LF_PROCEDURE_V1 => {
            symt = codeview_new_func_signature(ctp, existing, (*type_0).procedure_v1.call as CV_call_e);
            if details != 0 {
                codeview_add_type(curr_type, symt);
                codeview_add_func_signature_args(
                    ctp,
                    symt as *mut symt_function_signature,
                    (*type_0).procedure_v1.rvtype as ::core::ffi::c_uint,
                    (*type_0).procedure_v1.arglist as ::core::ffi::c_uint,
                );
            }
        }
        LF_PROCEDURE_V2 => {
            symt = codeview_new_func_signature(ctp, existing, (*type_0).procedure_v2.call as CV_call_e);
            if details != 0 {
                codeview_add_type(curr_type, symt);
                codeview_add_func_signature_args(
                    ctp,
                    symt as *mut symt_function_signature,
                    (*type_0).procedure_v2.rvtype,
                    (*type_0).procedure_v2.arglist,
                );
            }
        }

        LF_MFUNCTION_V1 => {
            /* FIXME: for C++, this is plain wrong, but as we don't use arg types
             * nor class information, this would just do for now
             */
            symt = codeview_new_func_signature(ctp, existing, (*type_0).mfunction_v1.call as CV_call_e);
            if details != 0 {
                codeview_add_type(curr_type, symt);
                codeview_add_func_signature_args(
                    ctp,
                    symt as *mut symt_function_signature,
                    (*type_0).mfunction_v1.rvtype as ::core::ffi::c_uint,
                    (*type_0).mfunction_v1.arglist as ::core::ffi::c_uint,
                );
            }
        }
        LF_MFUNCTION_V2 => {
            /* FIXME: for C++, this is plain wrong, but as we don't use arg types
             * nor class information, this would just do for now
             */
            symt = codeview_new_func_signature(ctp, existing, (*type_0).mfunction_v2.call as CV_call_e);
            if details != 0 {
                codeview_add_type(curr_type, symt);
                codeview_add_func_signature_args(
                    ctp,
                    symt as *mut symt_function_signature,
                    (*type_0).mfunction_v2.rvtype,
                    (*type_0).mfunction_v2.arglist,
                );
            }
        }

        LF_VTSHAPE_V1 => {
            /* this is an ugly hack... FIXME when we have C++ support */
            symt = existing;
            if symt.is_null() {
                let mut buf: [::core::ffi::c_char; 128] = [0; 128];
                snprintf(
                    buf.as_mut_ptr(),
                    core::mem::size_of::<[::core::ffi::c_char; 128]>(),
                    b"__internal_vt_shape_%x\n\0".as_ptr() as *const ::core::ffi::c_char,
                    curr_type,
                );
                symt = core::ptr::addr_of_mut!(
                    (*symt_new_udt(
                        (*ctp).module,
                        buf.as_mut_ptr(),
                        0,
                        UdtStruct,
                    ))
                    .symt
                );
            }
        }
        _ => {
            FIXME!(
                "Unsupported type-id leaf %x\n",
                (*type_0).generic.id as ::core::ffi::c_int,
            );
            dump(
                type_0 as *const ::core::ffi::c_void,
                (2 + (*type_0).generic.len as ::core::ffi::c_int) as ::core::ffi::c_uint,
            );
            return ::core::ptr::null_mut::<symt>();
        }
    }
    return if codeview_add_type(curr_type, symt) != 0 {
        symt
    } else {
        ::core::ptr::null_mut::<symt>()
    };
}

unsafe extern "C" fn codeview_parse_type_table(ctp: *mut codeview_type_parse) -> BOOL {
    let mut curr_type: DWORD = FIRST_DEFINABLE_TYPE;
    let mut type_: *const codeview_type = core::ptr::null::<codeview_type>();

    curr_type = FIRST_DEFINABLE_TYPE;
    while curr_type < (FIRST_DEFINABLE_TYPE as DWORD).wrapping_add((*ctp).num) {
        type_ = codeview_jump_to_type(ctp, curr_type) as *const codeview_type;

        /* type records we're interested in are the ones referenced by symbols
         * The known ranges are (X mark the ones we want):
         *   X  0000-0016       for V1 types
         *      0200-020c       for V1 types referenced by other types
         *      0400-040f       for V1 types (complex lists & sets)
         *   X  1000-100f       for V2 types
         *      1200-120c       for V2 types referenced by other types
         *      1400-140f       for V1 types (complex lists & sets)
         *   X  1500-150d       for V3 types
         *      8000-8010       for numeric leafes
         */
        // `id` is a C `short`: the C's `&` works on it promoted to int.
        if !((((*type_).generic.id as ::core::ffi::c_int) & 0x8600) != 0) || ((*type_).generic.id as ::core::ffi::c_int & 0x0100) != 0 {
            codeview_parse_one_type(ctp, curr_type, type_, TRUE);
        }
        curr_type = curr_type.wrapping_add(1);
    }

    return TRUE;
}

unsafe extern "C" fn codeview_snarf_linetab(
    msc_dbg: *const msc_debug_info,
    linetab: *const BYTE,
    size: ::core::ffi::c_int,
    pascal_str: BOOL,
) {
    let mut ptr: *const BYTE = linetab;
    let mut nfile: ::core::ffi::c_int = 0;
    let mut nseg: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_uint = 0;
    let mut filetab: *const ::core::ffi::c_uint = ::core::ptr::null::<::core::ffi::c_uint>();
    let mut lt_ptr: *const ::core::ffi::c_uint = ::core::ptr::null::<::core::ffi::c_uint>();
    let mut linenos: *const ::core::ffi::c_ushort = ::core::ptr::null::<::core::ffi::c_ushort>();
    let mut start: *const startend = ::core::ptr::null::<startend>();
    let mut source: ::core::ffi::c_uint = 0;
    let mut addr: ULONG_PTR = 0;
    let mut func_addr0: ULONG_PTR = 0;
    let mut func: *mut symt_function = ::core::ptr::null_mut::<symt_function>();
    let mut ltb: *const codeview_linetab_block = ::core::ptr::null::<codeview_linetab_block>();

    nfile = *(linetab as *const ::core::ffi::c_short) as ::core::ffi::c_int;
    filetab = linetab.offset(
        (2 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_short>() as usize) as isize,
    ) as *const ::core::ffi::c_uint;

    i = 0 as ::core::ffi::c_int;
    while i < nfile {
        ptr = linetab.offset(*filetab.offset(i as isize) as isize);
        nseg = *(ptr as *const ::core::ffi::c_short) as ::core::ffi::c_int;
        lt_ptr = ptr.offset(
            (2 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_short>() as usize) as isize,
        ) as *const ::core::ffi::c_uint;
        start = lt_ptr.offset(nseg as isize) as *const startend;

        /*
         * Now snarf the filename for all of the segments for this file.
         */
        if pascal_str != 0 {
            source = source_new(
                (*msc_dbg).module,
                ::core::ptr::null::<::core::ffi::c_char>(),
                terminate_string(start.offset(nseg as isize) as *const p_string),
            );
        } else {
            source = source_new(
                (*msc_dbg).module,
                ::core::ptr::null::<::core::ffi::c_char>(),
                start.offset(nseg as isize) as *const ::core::ffi::c_char,
            );
        }

        j = 0 as ::core::ffi::c_int;
        while j < nseg {
            let fresh15 = lt_ptr;
            lt_ptr = lt_ptr.offset(1);
            ltb = linetab.offset(*fresh15 as isize) as *const codeview_linetab_block;
            linenos = (&raw const (*ltb).offsets as *const ::core::ffi::c_uint)
                .offset((*ltb).num_lines as isize)
                as *const ::core::ffi::c_uint as *const ::core::ffi::c_ushort;
            func_addr0 = codeview_get_address(
                msc_dbg,
                (*ltb).seg as ::core::ffi::c_uint,
                (*start.offset(j as isize)).start,
            );
            if !(func_addr0 == 0) {
                func = ::core::ptr::null_mut::<symt_function>();
                k = 0 as ::core::ffi::c_uint;
                while k < (*ltb).num_lines as ::core::ffi::c_uint {
                    /* now locate function (if any) */
                    addr = func_addr0
                        .wrapping_add(*(&raw const (*ltb).offsets as *const ::core::ffi::c_uint).offset(k as isize) as ULONG_PTR)
                        .wrapping_sub((*start.offset(j as isize)).start as ULONG_PTR);
                    /* unfortunately, we can have several functions in the same block, if there's no
                     * gap between them... find the new function if needed
                     */
                    if func.is_null() || addr >= (*func).address.wrapping_add((*func).size) {
                        func = symt_find_nearest((*msc_dbg).module, addr as DWORD_PTR) as *mut symt_function;
                        /* FIXME: at least labels support line numbers */
                        if func.is_null() || (*func).symt.tag as ::core::ffi::c_uint != SymTagFunction as ::core::ffi::c_int as ::core::ffi::c_uint {
                            WARN!(
                                "--not a func at %04x:%08x %lx tag=%d\n",
                                (*ltb).seg as ::core::ffi::c_int,
                                *(&raw const (*ltb).offsets as *const ::core::ffi::c_uint).offset(k as isize),
                                addr,
                                if !func.is_null() {
                                    (*func).symt.tag as ::core::ffi::c_int
                                } else {
                                    -(1 as ::core::ffi::c_int)
                                },
                            );
                            func = ::core::ptr::null_mut::<symt_function>();
                            break;
                        }
                    }
                    symt_add_func_line(
                        (*msc_dbg).module,
                        func,
                        source,
                        *linenos.offset(k as isize) as ::core::ffi::c_int,
                        addr.wrapping_sub((*func).address),
                    );
                    k = k.wrapping_add(1);
                }
            }
            j += 1;
        }
        i += 1;
    }
}

unsafe extern "C" fn codeview_snarf_linetab2(msc_dbg: *const msc_debug_info, linetab: *const BYTE, size: DWORD, strimage: *const ::core::ffi::c_char, strsize: DWORD) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut addr: DWORD_PTR = 0;
    let mut lt2: *const codeview_linetab2 = ::core::ptr::null();
    let mut lt2_files: *const codeview_linetab2 = ::core::ptr::null();
    let mut lines_blk: *const codeview_lt2blk_lines = ::core::ptr::null();
    let mut fd: *const codeview_linetab2_file = ::core::ptr::null();
    let mut source: ::core::ffi::c_uint = 0;
    let mut func: *mut symt_function = ::core::ptr::null_mut();

    /* locate LT2_FILES_BLOCK (if any) */
    lt2 = linetab as *const codeview_linetab2;
    while ((lt2.add(1 as usize)) as *const BYTE) < linetab.add(size as usize)
    {
        if (*lt2).header == LT2_FILES_BLOCK as DWORD {
            lt2_files = lt2;
            break;
        }
        lt2 = codeview_linetab2_next_block(lt2);
    }
    if lt2_files.is_null() {
        TRACE!("No LT2_FILES_BLOCK found\n");
        return;
    }

    lt2 = linetab as *const codeview_linetab2;
    'lt2: while ((lt2.add(1 as usize)) as *const BYTE) < linetab.add(size as usize)
    {
        /* FIXME: should also check that whole lines_blk fits in linetab + size */
        'sw: {
            match (*lt2).header {
                LT2_LINES_BLOCK => {
                    /* Skip blocks that are too small - Intel C Compiler generates these. */
                    if ((*lt2).size_of_block as usize)
                        < ::core::mem::size_of::<codeview_lt2blk_lines>()
                    {
                        break 'sw;
                    }
                    lines_blk = lt2 as *const codeview_lt2blk_lines;
                    /* FIXME: should check that file_offset is within the LT2_FILES_BLOCK we've seen */
                    addr = codeview_get_address(
                        msc_dbg,
                        (*lines_blk).seg as ::core::ffi::c_uint,
                        (*lines_blk).start as ::core::ffi::c_uint,
                    ) as DWORD_PTR;
                    TRACE!(
                        "block from %04x:%08x #%x (%x lines)\n",
                        (*lines_blk).seg,
                        (*lines_blk).start,
                        (*lines_blk).size,
                        (*lines_blk).nlines
                    );
                    fd = (lt2_files as *const ::core::ffi::c_char)
                        .add(8 as usize)
                        .add((*lines_blk).file_offset as usize)
                        as *const codeview_linetab2_file;
                    /* FIXME: should check that string is within strimage + strsize */
                    source = source_new(
                        (*msc_dbg).module,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        strimage.add((*fd).offset as usize),
                    );
                    func = symt_find_nearest((*msc_dbg).module, addr) as *mut symt_function;
                    /* FIXME: at least labels support line numbers */
                    if func.is_null()
                        || (*func).symt.tag as ::core::ffi::c_uint
                            != SymTagFunction as ::core::ffi::c_uint
                    {
                        WARN!(
                            "--not a func at %04x:%08x %lx tag=%d\n",
                            (*lines_blk).seg,
                            (*lines_blk).start,
                            addr,
                            if !func.is_null() {
                                (*func).symt.tag as ::core::ffi::c_uint
                            } else {
                                -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint
                            }
                        );
                        break 'sw;
                    }
                    i = 0 as ::core::ffi::c_uint;
                    while (i as DWORD) < (*lines_blk).nlines {
                        symt_add_func_line(
                            (*msc_dbg).module,
                            func,
                            source,
                            ((*(&raw const (*lines_blk).l as *const codeview_lt2blk_lines__bindgen_ty_1)
                                .offset(i as isize))
                            .lineno
                                ^ 0x80000000 as DWORD)
                                as ::core::ffi::c_int,
                            (*(&raw const (*lines_blk).l as *const codeview_lt2blk_lines__bindgen_ty_1)
                                .offset(i as isize))
                            .offset as ULONG_PTR,
                        );
                        i = i.wrapping_add(1);
                    }
                }
                LT2_FILES_BLOCK => { /* skip */ }
                _ => {
                    TRACE!("Block end %x\n", (*lt2).header);
                    lt2 = (linetab as *const ::core::ffi::c_char).add(size as usize)
                        as *const codeview_linetab2;
                    continue 'lt2;
                }
            }
        }
        lt2 = codeview_linetab2_next_block(lt2);
    }
}

unsafe extern "C" fn codeview_map_offset(
    msc_dbg: *const msc_debug_info,
    offset: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let nomap: ::core::ffi::c_int = (*msc_dbg).nomap;
    let omapp: *const OMAP_DATA = (*msc_dbg).omapp;
    let mut i: ::core::ffi::c_int;

    if nomap == 0 || omapp.is_null() {
        return offset;
    }

    /* FIXME: use binary search */
    i = 0 as ::core::ffi::c_int;
    while i < nomap - 1 as ::core::ffi::c_int {
        if (*omapp.offset(i as isize)).from <= offset as DWORD
            && (*omapp.offset((i + 1 as ::core::ffi::c_int) as isize)).from > offset as DWORD
        {
            return (if (*omapp.offset(i as isize)).to == 0 {
                0 as DWORD
            } else {
                (*omapp.offset(i as isize))
                    .to
                    .wrapping_add((offset as DWORD).wrapping_sub((*omapp.offset(i as isize)).from))
            }) as ::core::ffi::c_uint;
        }
        i += 1;
    }

    return 0 as ::core::ffi::c_uint;
}

unsafe extern "C" fn codeview_get_address(msc_dbg: *const msc_debug_info, seg: ::core::ffi::c_uint, offset: ::core::ffi::c_uint) -> ULONG_PTR {
    let nsect: ::core::ffi::c_int = (*msc_dbg).nsect;
    let sectp: *const IMAGE_SECTION_HEADER = (*msc_dbg).sectp;
    if seg == 0 || seg > nsect as ::core::ffi::c_uint {
        return 0;
    }
    return ((*(*msc_dbg).module).module.BaseOfImage as ULONG_PTR).wrapping_add(
        codeview_map_offset(
            msc_dbg,
            (*sectp.offset(seg.wrapping_sub(1) as isize))
                .VirtualAddress
                .wrapping_add(offset as DWORD) as ::core::ffi::c_uint,
        ) as ULONG_PTR,
    );
}

unsafe extern "C" fn codeview_add_variable(
    msc_dbg: *const msc_debug_info,
    compiland: *mut symt_compiland,
    name: *const ::core::ffi::c_char,
    segment: ::core::ffi::c_uint,
    offset: ::core::ffi::c_uint,
    symtype: ::core::ffi::c_uint,
    is_local: BOOL,
    in_tls: BOOL,
    force: BOOL,
) {
    if !name.is_null() && *name as ::core::ffi::c_int != 0 {
        // dbghelp_private.h:151 `struct location` is the island's full definition (bitfield accessors kind()/set_kind()).
        let mut loc: location = core::mem::zeroed();
        loc.set_kind(
            (if in_tls != 0 {
                loc_tlsrel as ::core::ffi::c_int
            } else {
                loc_absolute as ::core::ffi::c_int
            }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
        );
        loc.reg = 0 as ::core::ffi::c_uint;
        loc.offset = if in_tls != 0 {
            offset as ULONG_PTR
        } else {
            codeview_get_address(msc_dbg, segment, offset)
        };
        if force != 0
            || in_tls != 0
            || symt_find_nearest((*msc_dbg).module, loc.offset as DWORD_PTR).is_null()
        {
            symt_new_global_variable(
                (*msc_dbg).module,
                compiland,
                name,
                is_local as ::core::ffi::c_uint,
                loc,
                0 as ULONG_PTR,
                codeview_get_type(symtype, FALSE as BOOL),
            );
        }
    }
}

unsafe extern "C" fn codeview_snarf(
    msc_dbg: *const msc_debug_info,
    root: *const BYTE,
    offset: ::core::ffi::c_int,
    size: ::core::ffi::c_int,
    do_globals: BOOL,
) -> BOOL {
    let mut curr_func: *mut symt_function = ::core::ptr::null_mut::<symt_function>();
    let mut i: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut block: *mut symt_block = ::core::ptr::null_mut::<symt_block>();
    let mut symt: *mut symt = ::core::ptr::null_mut::<symt>();
    let mut compiland: *mut symt_compiland = ::core::ptr::null_mut::<symt_compiland>();
    let mut loc: location = ::core::mem::zeroed();

    i = offset;
    while i < size {
        let sym: *const codeview_symbol = root.offset(i as isize) as *const codeview_symbol;
        length = (*sym).generic.len as ::core::ffi::c_int + 2;
        if i + length > size {
            break;
        }
        if (*sym).generic.id == 0 || length < 4 {
            break;
        }
        if (length & 3) != 0 {
            FIXME!("unpadded len %u\n", length);
        }

        match (*sym).generic.id as u32 {
            S_GDATA_V1 | S_LDATA_V1 => {
                if do_globals != 0 {
                    codeview_add_variable(
                        msc_dbg,
                        compiland,
                        terminate_string(::core::ptr::addr_of!((*sym).data_v1.p_name)),
                        (*sym).data_v1.segment as ::core::ffi::c_uint,
                        (*sym).data_v1.offset,
                        (*sym).data_v1.symtype as ::core::ffi::c_uint,
                        (((*sym).generic.id as u32 == S_LDATA_V1)
                            as ::core::ffi::c_int),
                        FALSE,
                        TRUE,
                    );
                }
            }
            S_GDATA_V2 | S_LDATA_V2 => {
                if do_globals != 0 {
                    codeview_add_variable(
                        msc_dbg,
                        compiland,
                        terminate_string(::core::ptr::addr_of!((*sym).data_v2.p_name)),
                        (*sym).data_v2.segment as ::core::ffi::c_uint,
                        (*sym).data_v2.offset,
                        (*sym).data_v2.symtype,
                        (((*sym).generic.id as u32 == S_LDATA_V2)
                            as ::core::ffi::c_int),
                        FALSE,
                        TRUE,
                    );
                }
            }
            S_GDATA_V3 | S_LDATA_V3 => {
                if do_globals != 0 {
                    codeview_add_variable(
                        msc_dbg,
                        compiland,
                        ::core::ptr::addr_of!((*sym).data_v3.name) as *const ::core::ffi::c_char,
                        (*sym).data_v3.segment as ::core::ffi::c_uint,
                        (*sym).data_v3.offset,
                        (*sym).data_v3.symtype,
                        (((*sym).generic.id as u32 == S_LDATA_V3)
                            as ::core::ffi::c_int),
                        FALSE,
                        TRUE,
                    );
                }
            }

            S_GTHREAD_V1 | S_LTHREAD_V1 => {
                if do_globals != 0 {
                    codeview_add_variable(
                        msc_dbg,
                        compiland,
                        terminate_string(::core::ptr::addr_of!((*sym).thread_v1.p_name)),
                        (*sym).thread_v1.segment as ::core::ffi::c_uint,
                        (*sym).thread_v1.offset,
                        (*sym).thread_v1.symtype as ::core::ffi::c_uint,
                        (((*sym).generic.id as u32 == S_LTHREAD_V1)
                            as ::core::ffi::c_int),
                        TRUE,
                        TRUE,
                    );
                }
            }
            S_GTHREAD_V2 | S_LTHREAD_V2 => {
                if do_globals != 0 {
                    codeview_add_variable(
                        msc_dbg,
                        compiland,
                        terminate_string(::core::ptr::addr_of!((*sym).thread_v2.p_name)),
                        (*sym).thread_v2.segment as ::core::ffi::c_uint,
                        (*sym).thread_v2.offset,
                        (*sym).thread_v2.symtype,
                        (((*sym).generic.id as u32 == S_LTHREAD_V2)
                            as ::core::ffi::c_int),
                        TRUE,
                        TRUE,
                    );
                }
            }
            S_GTHREAD_V3 | S_LTHREAD_V3 => {
                if do_globals != 0 {
                    codeview_add_variable(
                        msc_dbg,
                        compiland,
                        ::core::ptr::addr_of!((*sym).thread_v3.name) as *const ::core::ffi::c_char,
                        (*sym).thread_v3.segment as ::core::ffi::c_uint,
                        (*sym).thread_v3.offset,
                        (*sym).thread_v3.symtype,
                        (((*sym).generic.id as u32 == S_LTHREAD_V3)
                            as ::core::ffi::c_int),
                        TRUE,
                        TRUE,
                    );
                }
            }

            S_PUB_V1
            | S_PUB_V2
            | S_PUB_V3
            | S_PUB_FUNC1_V3
            | S_PUB_FUNC2_V3 => {
                /* will be handled later on in codeview_snarf_public */
            }

            S_THUNK_V1 => {
                symt_new_thunk(
                    (*msc_dbg).module,
                    compiland,
                    terminate_string(::core::ptr::addr_of!((*sym).thunk_v1.p_name)),
                    (*sym).thunk_v1.thtype as THUNK_ORDINAL,
                    codeview_get_address(
                        msc_dbg,
                        (*sym).thunk_v1.segment as ::core::ffi::c_uint,
                        (*sym).thunk_v1.offset,
                    ),
                    (*sym).thunk_v1.thunk_len as ULONG_PTR,
                );
            }
            S_THUNK_V3 => {
                symt_new_thunk(
                    (*msc_dbg).module,
                    compiland,
                    ::core::ptr::addr_of!((*sym).thunk_v3.name) as *const ::core::ffi::c_char,
                    (*sym).thunk_v3.thtype as THUNK_ORDINAL,
                    codeview_get_address(
                        msc_dbg,
                        (*sym).thunk_v3.segment as ::core::ffi::c_uint,
                        (*sym).thunk_v3.offset,
                    ),
                    (*sym).thunk_v3.thunk_len as ULONG_PTR,
                );
            }

            S_GPROC_V1 | S_LPROC_V1 => {
                if !curr_func.is_null() {
                    FIXME!("nested function\n");
                }
                curr_func = symt_new_function(
                    (*msc_dbg).module,
                    compiland,
                    terminate_string(::core::ptr::addr_of!((*sym).proc_v1.p_name)),
                    codeview_get_address(
                        msc_dbg,
                        (*sym).proc_v1.segment as ::core::ffi::c_uint,
                        (*sym).proc_v1.offset,
                    ),
                    (*sym).proc_v1.proc_len as ULONG_PTR,
                    codeview_get_type(
                        (*sym).proc_v1.proctype as ::core::ffi::c_uint,
                        FALSE,
                    ),
                );
                loc.set_kind(loc_absolute as ::core::ffi::c_uint);
                loc.offset = (*sym).proc_v1.debug_start as ULONG_PTR;
                symt_add_function_point(
                    (*msc_dbg).module,
                    curr_func,
                    SymTagFuncDebugStart,
                    ::core::ptr::addr_of_mut!(loc),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                loc.offset = (*sym).proc_v1.debug_end as ULONG_PTR;
                symt_add_function_point(
                    (*msc_dbg).module,
                    curr_func,
                    SymTagFuncDebugEnd,
                    ::core::ptr::addr_of_mut!(loc),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
            }
            S_GPROC_V2 | S_LPROC_V2 => {
                if !curr_func.is_null() {
                    FIXME!("nested function\n");
                }
                curr_func = symt_new_function(
                    (*msc_dbg).module,
                    compiland,
                    terminate_string(::core::ptr::addr_of!((*sym).proc_v2.p_name)),
                    codeview_get_address(
                        msc_dbg,
                        (*sym).proc_v2.segment as ::core::ffi::c_uint,
                        (*sym).proc_v2.offset,
                    ),
                    (*sym).proc_v2.proc_len as ULONG_PTR,
                    codeview_get_type(
                        (*sym).proc_v2.proctype,
                        FALSE,
                    ),
                );
                loc.set_kind(loc_absolute as ::core::ffi::c_uint);
                loc.offset = (*sym).proc_v2.debug_start as ULONG_PTR;
                symt_add_function_point(
                    (*msc_dbg).module,
                    curr_func,
                    SymTagFuncDebugStart,
                    ::core::ptr::addr_of_mut!(loc),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                loc.offset = (*sym).proc_v2.debug_end as ULONG_PTR;
                symt_add_function_point(
                    (*msc_dbg).module,
                    curr_func,
                    SymTagFuncDebugEnd,
                    ::core::ptr::addr_of_mut!(loc),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
            }
            S_GPROC_V3 | S_LPROC_V3 => {
                if !curr_func.is_null() {
                    FIXME!("nested function\n");
                }
                curr_func = symt_new_function(
                    (*msc_dbg).module,
                    compiland,
                    ::core::ptr::addr_of!((*sym).proc_v3.name) as *const ::core::ffi::c_char,
                    codeview_get_address(
                        msc_dbg,
                        (*sym).proc_v3.segment as ::core::ffi::c_uint,
                        (*sym).proc_v3.offset,
                    ),
                    (*sym).proc_v3.proc_len as ULONG_PTR,
                    codeview_get_type(
                        (*sym).proc_v3.proctype,
                        FALSE,
                    ),
                );
                loc.set_kind(loc_absolute as ::core::ffi::c_uint);
                loc.offset = (*sym).proc_v3.debug_start as ULONG_PTR;
                symt_add_function_point(
                    (*msc_dbg).module,
                    curr_func,
                    SymTagFuncDebugStart,
                    ::core::ptr::addr_of_mut!(loc),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                loc.offset = (*sym).proc_v3.debug_end as ULONG_PTR;
                symt_add_function_point(
                    (*msc_dbg).module,
                    curr_func,
                    SymTagFuncDebugEnd,
                    ::core::ptr::addr_of_mut!(loc),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
            }

            S_BPREL_V1 => {
                loc.set_kind(loc_regrel as ::core::ffi::c_uint);
                /* Yes, it's i386 dependent, but that's the symbol purpose. S_REGREL is used on other CPUs */
                loc.reg = CV_REG_EBP as ::core::ffi::c_uint;
                loc.offset = (*sym).stack_v1.offset as ULONG_PTR;
                symt_add_func_local(
                    (*msc_dbg).module,
                    curr_func,
                    (if (*sym).stack_v1.offset > 0 {
                        DataIsParam as ::core::ffi::c_int
                    } else {
                        DataIsLocal as ::core::ffi::c_int
                    }) as DataKind,
                    ::core::ptr::addr_of_mut!(loc),
                    block,
                    codeview_get_type((*sym).stack_v1.symtype as u32, FALSE),
                    terminate_string(::core::ptr::addr_of!((*sym).stack_v1.p_name)),
                );
            }
            S_BPREL_V2 => {
                loc.set_kind(loc_regrel as ::core::ffi::c_uint);
                /* Yes, it's i386 dependent, but that's the symbol purpose. S_REGREL is used on other CPUs */
                loc.reg = CV_REG_EBP as ::core::ffi::c_uint;
                loc.offset = (*sym).stack_v2.offset as ULONG_PTR;
                symt_add_func_local(
                    (*msc_dbg).module,
                    curr_func,
                    (if (*sym).stack_v2.offset > 0 {
                        DataIsParam as ::core::ffi::c_int
                    } else {
                        DataIsLocal as ::core::ffi::c_int
                    }) as DataKind,
                    ::core::ptr::addr_of_mut!(loc),
                    block,
                    codeview_get_type((*sym).stack_v2.symtype, FALSE),
                    terminate_string(::core::ptr::addr_of!((*sym).stack_v2.p_name)),
                );
            }
            S_BPREL_V3 => {
                loc.set_kind(loc_regrel as ::core::ffi::c_uint);
                /* Yes, it's i386 dependent, but that's the symbol purpose. S_REGREL is used on other CPUs */
                loc.reg = CV_REG_EBP as ::core::ffi::c_uint;
                loc.offset = (*sym).stack_v3.offset as ULONG_PTR;
                symt_add_func_local(
                    (*msc_dbg).module,
                    curr_func,
                    (if (*sym).stack_v3.offset > 0 {
                        DataIsParam as ::core::ffi::c_int
                    } else {
                        DataIsLocal as ::core::ffi::c_int
                    }) as DataKind,
                    ::core::ptr::addr_of_mut!(loc),
                    block,
                    codeview_get_type((*sym).stack_v3.symtype, FALSE),
                    ::core::ptr::addr_of!((*sym).stack_v3.name) as *const ::core::ffi::c_char,
                );
            }
            S_REGREL_V3 => {
                loc.set_kind(loc_regrel as ::core::ffi::c_uint);
                loc.reg = (*sym).regrel_v3.reg as ::core::ffi::c_uint;
                loc.offset = (*sym).regrel_v3.offset as ULONG_PTR;
                symt_add_func_local(
                    (*msc_dbg).module,
                    curr_func,
                    /* FIXME this is wrong !!! */
                    (if (*sym).regrel_v3.offset > 0 {
                        DataIsParam as ::core::ffi::c_int
                    } else {
                        DataIsLocal as ::core::ffi::c_int
                    }) as DataKind,
                    ::core::ptr::addr_of_mut!(loc),
                    block,
                    codeview_get_type((*sym).regrel_v3.symtype, FALSE),
                    ::core::ptr::addr_of!((*sym).regrel_v3.name) as *const ::core::ffi::c_char,
                );
            }

            S_REGISTER_V1 => {
                loc.set_kind(loc_register as ::core::ffi::c_uint);
                loc.reg = (*sym).register_v1.reg as ::core::ffi::c_uint;
                loc.offset = 0 as ULONG_PTR;
                symt_add_func_local(
                    (*msc_dbg).module,
                    curr_func,
                    DataIsLocal as DataKind,
                    ::core::ptr::addr_of_mut!(loc),
                    block,
                    codeview_get_type((*sym).register_v1.type_ as ::core::ffi::c_uint, FALSE),
                    terminate_string(::core::ptr::addr_of!((*sym).register_v1.p_name)),
                );
            }
            S_REGISTER_V2 => {
                loc.set_kind(loc_register as ::core::ffi::c_uint);
                loc.reg = (*sym).register_v2.reg as ::core::ffi::c_uint;
                loc.offset = 0 as ULONG_PTR;
                symt_add_func_local(
                    (*msc_dbg).module,
                    curr_func,
                    DataIsLocal as DataKind,
                    ::core::ptr::addr_of_mut!(loc),
                    block,
                    codeview_get_type((*sym).register_v2.type_, FALSE),
                    terminate_string(::core::ptr::addr_of!((*sym).register_v2.p_name)),
                );
            }
            S_REGISTER_V3 => {
                loc.set_kind(loc_register as ::core::ffi::c_uint);
                loc.reg = (*sym).register_v3.reg as ::core::ffi::c_uint;
                loc.offset = 0 as ULONG_PTR;
                symt_add_func_local(
                    (*msc_dbg).module,
                    curr_func,
                    DataIsLocal as DataKind,
                    ::core::ptr::addr_of_mut!(loc),
                    block,
                    codeview_get_type((*sym).register_v3.type_, FALSE),
                    ::core::ptr::addr_of!((*sym).register_v3.name) as *const ::core::ffi::c_char,
                );
            }

            S_BLOCK_V1 => {
                block = symt_open_func_block(
                    (*msc_dbg).module,
                    curr_func,
                    block,
                    codeview_get_address(
                        msc_dbg,
                        (*sym).block_v1.segment as ::core::ffi::c_uint,
                        (*sym).block_v1.offset as ::core::ffi::c_uint,
                    ) as ::core::ffi::c_uint,
                    (*sym).block_v1.length,
                );
            }
            S_BLOCK_V3 => {
                block = symt_open_func_block(
                    (*msc_dbg).module,
                    curr_func,
                    block,
                    codeview_get_address(
                        msc_dbg,
                        (*sym).block_v3.segment as ::core::ffi::c_uint,
                        (*sym).block_v3.offset as ::core::ffi::c_uint,
                    ) as ::core::ffi::c_uint,
                    (*sym).block_v3.length,
                );
            }

            S_END_V1 => {
                if !block.is_null() {
                    block = symt_close_func_block(
                        (*msc_dbg).module,
                        curr_func,
                        block,
                        0 as ::core::ffi::c_uint,
                    );
                } else if !curr_func.is_null() {
                    symt_normalize_function((*msc_dbg).module, curr_func);
                    curr_func = ::core::ptr::null_mut::<symt_function>();
                }
            }

            S_COMPILAND_V1 => {
                TRACE!(
                    "S-Compiland-V1 %x %s\n",
                    (*sym).compiland_v1.unknown,
                    terminate_string(::core::ptr::addr_of!((*sym).compiland_v1.p_name))
                );
            }

            S_COMPILAND_V2 => {
                TRACE!(
                    "S-Compiland-V2 %s\n",
                    terminate_string(::core::ptr::addr_of!((*sym).compiland_v2.p_name))
                );
                if TRACE_ON!(__wine_dbch_dbghelp_msc) != 0 {
                    let mut ptr1: *const ::core::ffi::c_char =
                        (::core::ptr::addr_of!((*sym).compiland_v2.p_name.name)
                            as *const ::core::ffi::c_char)
                            .offset((*sym).compiland_v2.p_name.namelen as ::core::ffi::c_int as isize);
                    let mut ptr2: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    while *ptr1 != 0 {
                        ptr2 = ptr1
                            .offset(strlen(ptr1) as isize)
                            .offset(1 as isize);
                        TRACE!(
                            "\t%s => %s\n",
                            ptr1,
                            debugstr_a(ptr2)
                        );
                        ptr1 = ptr2
                            .offset(strlen(ptr2) as isize)
                            .offset(1 as isize);
                    }
                }
            }
            S_COMPILAND_V3 => {
                TRACE!(
                    "S-Compiland-V3 %s\n",
                    ::core::ptr::addr_of!((*sym).compiland_v3.name) as *const ::core::ffi::c_char
                );
                if TRACE_ON!(__wine_dbch_dbghelp_msc) != 0 {
                    let mut ptr1: *const ::core::ffi::c_char =
                        (::core::ptr::addr_of!((*sym).compiland_v3.name)
                            as *const ::core::ffi::c_char)
                            .offset(strlen(
                                ::core::ptr::addr_of!((*sym).compiland_v3.name)
                                    as *const ::core::ffi::c_char,
                            ) as isize);
                    let mut ptr2: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    while *ptr1 != 0 {
                        ptr2 = ptr1
                            .offset(strlen(ptr1) as isize)
                            .offset(1 as isize);
                        TRACE!(
                            "\t%s => %s\n",
                            ptr1,
                            debugstr_a(ptr2)
                        );
                        ptr1 = ptr2
                            .offset(strlen(ptr2) as isize)
                            .offset(1 as isize);
                    }
                }
            }

            S_OBJNAME_V1 => {
                TRACE!(
                    "S-ObjName %s\n",
                    terminate_string(::core::ptr::addr_of!((*sym).objname_v1.p_name))
                );
                compiland = symt_new_compiland(
                    (*msc_dbg).module,
                    0, /* FIXME */
                    source_new(
                        (*msc_dbg).module,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        terminate_string(::core::ptr::addr_of!((*sym).objname_v1.p_name)),
                    ),
                );
            }

            S_LABEL_V1 => {
                if !curr_func.is_null() {
                    loc.set_kind(loc_absolute as ::core::ffi::c_uint);
                    loc.offset = codeview_get_address(
                        msc_dbg,
                        (*sym).label_v1.segment as ::core::ffi::c_uint,
                        (*sym).label_v1.offset,
                    )
                    .wrapping_sub((*curr_func).address);
                    symt_add_function_point(
                        (*msc_dbg).module,
                        curr_func,
                        SymTagLabel,
                        ::core::ptr::addr_of_mut!(loc),
                        terminate_string(::core::ptr::addr_of!((*sym).label_v1.p_name)),
                    );
                } else {
                    symt_new_label(
                        (*msc_dbg).module,
                        compiland,
                        terminate_string(::core::ptr::addr_of!((*sym).label_v1.p_name)),
                        codeview_get_address(
                            msc_dbg,
                            (*sym).label_v1.segment as ::core::ffi::c_uint,
                            (*sym).label_v1.offset,
                        ),
                    );
                }
            }
            S_LABEL_V3 => {
                if !curr_func.is_null() {
                    loc.set_kind(loc_absolute as ::core::ffi::c_uint);
                    loc.offset = codeview_get_address(
                        msc_dbg,
                        (*sym).label_v3.segment as ::core::ffi::c_uint,
                        (*sym).label_v3.offset,
                    )
                    .wrapping_sub((*curr_func).address);
                    symt_add_function_point(
                        (*msc_dbg).module,
                        curr_func,
                        SymTagLabel,
                        ::core::ptr::addr_of_mut!(loc),
                        ::core::ptr::addr_of!((*sym).label_v3.name) as *const ::core::ffi::c_char,
                    );
                } else {
                    symt_new_label(
                        (*msc_dbg).module,
                        compiland,
                        ::core::ptr::addr_of!((*sym).label_v3.name) as *const ::core::ffi::c_char,
                        codeview_get_address(
                            msc_dbg,
                            (*sym).label_v3.segment as ::core::ffi::c_uint,
                            (*sym).label_v3.offset,
                        ),
                    );
                }
            }

            S_CONSTANT_V1 => {
                let mut vlen: ::core::ffi::c_int = 0;
                let mut name: *const p_string = ::core::ptr::null::<p_string>();
                let mut se: *mut symt = ::core::ptr::null_mut::<symt>();
                let mut v: VARIANT = ::core::mem::zeroed();

                vlen = leaf_as_variant(
                    ::core::ptr::addr_of_mut!(v),
                    ::core::ptr::addr_of!((*sym).constant_v1.cvalue),
                );
                name = (::core::ptr::addr_of!((*sym).constant_v1.cvalue)
                    as *const ::core::ffi::c_char)
                    .offset(vlen as isize) as *const p_string;
                se = codeview_get_type(
                    (*sym).constant_v1.type_ as ::core::ffi::c_uint,
                    FALSE,
                );
                TRACE!(
                    "S-Constant-V1 %u %s %x\n",
                    v.n1.n2.n3.intVal,
                    terminate_string(name),
                    (*sym).constant_v1.type_ as ::core::ffi::c_int
                );
                symt_new_constant(
                    (*msc_dbg).module,
                    compiland,
                    terminate_string(name),
                    se,
                    ::core::ptr::addr_of_mut!(v),
                );
            }
            S_CONSTANT_V2 => {
                let mut vlen_0: ::core::ffi::c_int = 0;
                let mut name_0: *const p_string = ::core::ptr::null::<p_string>();
                let mut se_0: *mut symt = ::core::ptr::null_mut::<symt>();
                let mut v_0: VARIANT = ::core::mem::zeroed();

                vlen_0 = leaf_as_variant(
                    ::core::ptr::addr_of_mut!(v_0),
                    ::core::ptr::addr_of!((*sym).constant_v2.cvalue),
                );
                name_0 = (::core::ptr::addr_of!((*sym).constant_v2.cvalue)
                    as *const ::core::ffi::c_char)
                    .offset(vlen_0 as isize) as *const p_string;
                se_0 = codeview_get_type(
                    (*sym).constant_v2.type_,
                    FALSE,
                );
                TRACE!(
                    "S-Constant-V2 %u %s %x\n",
                    v_0.n1.n2.n3.intVal,
                    terminate_string(name_0),
                    (*sym).constant_v2.type_
                );
                symt_new_constant(
                    (*msc_dbg).module,
                    compiland,
                    terminate_string(name_0),
                    se_0,
                    ::core::ptr::addr_of_mut!(v_0),
                );
            }
            S_CONSTANT_V3 => {
                let mut vlen_1: ::core::ffi::c_int = 0;
                let mut name_1: *const ::core::ffi::c_char =
                    ::core::ptr::null::<::core::ffi::c_char>();
                let mut se_1: *mut symt = ::core::ptr::null_mut::<symt>();
                let mut v_1: VARIANT = ::core::mem::zeroed();

                vlen_1 = leaf_as_variant(
                    ::core::ptr::addr_of_mut!(v_1),
                    ::core::ptr::addr_of!((*sym).constant_v3.cvalue),
                );
                name_1 = (::core::ptr::addr_of!((*sym).constant_v3.cvalue)
                    as *const ::core::ffi::c_char)
                    .offset(vlen_1 as isize);
                se_1 = codeview_get_type(
                    (*sym).constant_v3.type_,
                    FALSE,
                );
                TRACE!(
                    "S-Constant-V3 %u %s %x\n",
                    v_1.n1.n2.n3.intVal,
                    name_1,
                    (*sym).constant_v3.type_
                );
                /* FIXME: we should add this as a constant value */
                symt_new_constant(
                    (*msc_dbg).module,
                    compiland,
                    name_1,
                    se_1,
                    ::core::ptr::addr_of_mut!(v_1),
                );
            }

            S_UDT_V1 => {
                if (*sym).udt_v1.type_ != 0 {
                    symt = codeview_get_type((*sym).udt_v1.type_ as ::core::ffi::c_uint, FALSE);
                    if !symt.is_null() {
                        symt_new_typedef(
                            (*msc_dbg).module,
                            symt,
                            terminate_string(::core::ptr::addr_of!((*sym).udt_v1.p_name)),
                        );
                    } else {
                        FIXME!(
                            "S-Udt %s: couldn't find type 0x%x\n",
                            terminate_string(::core::ptr::addr_of!((*sym).udt_v1.p_name)),
                            (*sym).udt_v1.type_ as ::core::ffi::c_int
                        );
                    }
                }
            }
            S_UDT_V2 => {
                if (*sym).udt_v2.type_ != 0 {
                    symt = codeview_get_type((*sym).udt_v2.type_, FALSE);
                    if !symt.is_null() {
                        symt_new_typedef(
                            (*msc_dbg).module,
                            symt,
                            terminate_string(::core::ptr::addr_of!((*sym).udt_v2.p_name)),
                        );
                    } else {
                        FIXME!(
                            "S-Udt %s: couldn't find type 0x%x\n",
                            terminate_string(::core::ptr::addr_of!((*sym).udt_v2.p_name)),
                            (*sym).udt_v2.type_
                        );
                    }
                }
            }
            S_UDT_V3 => {
                if (*sym).udt_v3.type_ != 0 {
                    symt = codeview_get_type((*sym).udt_v3.type_, FALSE);
                    if !symt.is_null() {
                        symt_new_typedef(
                            (*msc_dbg).module,
                            symt,
                            ::core::ptr::addr_of!((*sym).udt_v3.name) as *const ::core::ffi::c_char,
                        );
                    } else {
                        FIXME!(
                            "S-Udt %s: couldn't find type 0x%x\n",
                            ::core::ptr::addr_of!((*sym).udt_v3.name) as *const ::core::ffi::c_char,
                            (*sym).udt_v3.type_
                        );
                    }
                }
            }

            /*
             * These are special, in that they are always followed by an
             * additional length-prefixed string which is *not* included
             * into the symbol length count.  We need to skip it.
             */
            S_PROCREF_V1 | S_DATAREF_V1 | S_LPROCREF_V1 => {
                let mut name: *const ::core::ffi::c_char =
                    ::core::ptr::null::<::core::ffi::c_char>();

                name = (sym as *const ::core::ffi::c_char).offset(length as isize);
                length += (*name as ::core::ffi::c_int + 1 + 3)
                    & !3;
            }

            S_MSTOOL_V3 | S_MSTOOLINFO_V3 | S_MSTOOLENV_V3 => {
                /* just to silence a few warnings */
            }

            S_SSEARCH_V1 => {
                TRACE!(
                    "Start search: seg=0x%x at offset 0x%08x\n",
                    (*sym).ssearch_v1.segment as ::core::ffi::c_int,
                    (*sym).ssearch_v1.offset
                );
            }

            S_ALIGN_V1 => {
                TRACE!("S-Align V1\n");
            }
            S_HEAPALLOCSITE => {
                TRACE!(
                    "heap site: offset=0x%08x at sect_idx 0x%04x, inst_len 0x%08x, index 0x%08x\n",
                    (*sym).heap_alloc_site.offset,
                    (*sym).heap_alloc_site.sect_idx as ::core::ffi::c_int,
                    (*sym).heap_alloc_site.inst_len as ::core::ffi::c_int,
                    (*sym).heap_alloc_site.index
                );
            }

            /* the symbols we can safely ignore for now */
            S_TRAMPOLINE
            | S_FRAMEINFO_V2
            | S_SECUCOOKIE_V3
            | S_SECTINFO_V3
            | S_SUBSECTINFO_V3
            | S_ENTRYPOINT_V3
            | S_LOCAL_VS2013
            | S_CALLSITEINFO
            | S_DEFRANGE_REGISTER
            | S_DEFRANGE_FRAMEPOINTER_REL
            | S_DEFRANGE_SUBFIELD_REGISTER
            | S_FPOFF_VS2013
            | S_DEFRANGE_REGISTER_REL
            | S_BUILDINFO
            | S_INLINESITE
            | S_INLINESITE_END
            | S_FILESTATIC
            | S_CALLEES => {
                TRACE!(
                    "Unsupported symbol id %x\n",
                    (*sym).generic.id as ::core::ffi::c_int
                );
            }

            _ => {
                FIXME!(
                    "Unsupported symbol id %x\n",
                    (*sym).generic.id as ::core::ffi::c_int
                );
                dump(
                    sym as *const ::core::ffi::c_void,
                    (2 + (*sym).generic.len as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                );
            }
        }
        i += length;
    }

    if !curr_func.is_null() {
        symt_normalize_function((*msc_dbg).module, curr_func);
    }

    return TRUE;
}

unsafe extern "C" fn codeview_snarf_public(
    msc_dbg: *const msc_debug_info,
    root: *const BYTE,
    offset: ::core::ffi::c_int,
    size: ::core::ffi::c_int,
) -> BOOL {
    let mut i: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut compiland: *mut symt_compiland = core::ptr::null_mut();
    i = offset;
    while i < size {
        let sym: *const codeview_symbol = root.offset(i as isize) as *const codeview_symbol;
        length = (*sym).generic.len as ::core::ffi::c_int + 2;
        if i + length > size {
            break;
        }
        if (*sym).generic.id == 0 || length < 4 {
            break;
        }
        if length & 3 != 0 {
            FIXME!("unpadded len %u\n", length);
        }

        match (*sym).generic.id as u32 {
            S_PUB_V1 => {
                if dbghelp_options & SYMOPT_NO_PUBLICS as ::core::ffi::c_uint == 0 {
                    symt_new_public(
                        (*msc_dbg).module,
                        compiland,
                        terminate_string(core::ptr::addr_of!((*sym).public_v1.p_name)),
                        ((*sym).public_v1.symtype as u32 == SYMTYPE_FUNCTION)
                            as ::core::ffi::c_int,
                        codeview_get_address(
                            msc_dbg,
                            (*sym).public_v1.segment as ::core::ffi::c_uint,
                            (*sym).public_v1.offset,
                        ),
                        1 as ::core::ffi::c_uint,
                    );
                }
            }
            S_PUB_V2 => {
                if dbghelp_options & SYMOPT_NO_PUBLICS as ::core::ffi::c_uint == 0 {
                    symt_new_public(
                        (*msc_dbg).module,
                        compiland,
                        terminate_string(core::ptr::addr_of!((*sym).public_v2.p_name)),
                        ((*sym).public_v2.symtype == SYMTYPE_FUNCTION as ::core::ffi::c_uint)
                            as ::core::ffi::c_int,
                        codeview_get_address(
                            msc_dbg,
                            (*sym).public_v2.segment as ::core::ffi::c_uint,
                            (*sym).public_v2.offset,
                        ),
                        1 as ::core::ffi::c_uint,
                    );
                }
            }
            S_PUB_V3 => {
                if dbghelp_options & SYMOPT_NO_PUBLICS as ::core::ffi::c_uint == 0 {
                    symt_new_public(
                        (*msc_dbg).module,
                        compiland,
                        core::ptr::addr_of!((*sym).public_v3.name) as *const ::core::ffi::c_char,
                        ((*sym).public_v3.symtype == SYMTYPE_FUNCTION as ::core::ffi::c_uint)
                            as ::core::ffi::c_int,
                        codeview_get_address(
                            msc_dbg,
                            (*sym).public_v3.segment as ::core::ffi::c_uint,
                            (*sym).public_v3.offset,
                        ),
                        1 as ::core::ffi::c_uint,
                    );
                }
            }
            S_PUB_FUNC1_V3 | S_PUB_FUNC2_V3 => {
                /* using a data_v3 isn't what we'd expect */
            }
            /*
             * Global and local data symbols.  We don't associate these
             * with any given source file.
             */
            S_GDATA_V1 | S_LDATA_V1 => {
                codeview_add_variable(
                    msc_dbg,
                    compiland,
                    terminate_string(core::ptr::addr_of!((*sym).data_v1.p_name)),
                    (*sym).data_v1.segment as ::core::ffi::c_uint,
                    (*sym).data_v1.offset,
                    (*sym).data_v1.symtype as ::core::ffi::c_uint,
                    ((*sym).generic.id as u32 == S_LDATA_V1) as ::core::ffi::c_int,
                    FALSE,
                    FALSE,
                );
            }
            S_GDATA_V2 | S_LDATA_V2 => {
                codeview_add_variable(
                    msc_dbg,
                    compiland,
                    terminate_string(core::ptr::addr_of!((*sym).data_v2.p_name)),
                    (*sym).data_v2.segment as ::core::ffi::c_uint,
                    (*sym).data_v2.offset,
                    (*sym).data_v2.symtype,
                    ((*sym).generic.id as u32 == S_LDATA_V2) as ::core::ffi::c_int,
                    FALSE,
                    FALSE,
                );
            }
            S_GDATA_V3 | S_LDATA_V3 => {
                codeview_add_variable(
                    msc_dbg,
                    compiland,
                    core::ptr::addr_of!((*sym).data_v3.name) as *const ::core::ffi::c_char,
                    (*sym).data_v3.segment as ::core::ffi::c_uint,
                    (*sym).data_v3.offset,
                    (*sym).data_v3.symtype,
                    ((*sym).generic.id as u32 == S_LDATA_V3) as ::core::ffi::c_int,
                    FALSE,
                    FALSE,
                );
            }

            /* variables with thread storage */
            S_GTHREAD_V1 | S_LTHREAD_V1 => {
                codeview_add_variable(
                    msc_dbg,
                    compiland,
                    terminate_string(core::ptr::addr_of!((*sym).thread_v1.p_name)),
                    (*sym).thread_v1.segment as ::core::ffi::c_uint,
                    (*sym).thread_v1.offset,
                    (*sym).thread_v1.symtype as ::core::ffi::c_uint,
                    ((*sym).generic.id as u32 == S_LTHREAD_V1) as ::core::ffi::c_int,
                    TRUE,
                    FALSE,
                );
            }
            S_GTHREAD_V2 | S_LTHREAD_V2 => {
                codeview_add_variable(
                    msc_dbg,
                    compiland,
                    terminate_string(core::ptr::addr_of!((*sym).thread_v2.p_name)),
                    (*sym).thread_v2.segment as ::core::ffi::c_uint,
                    (*sym).thread_v2.offset,
                    (*sym).thread_v2.symtype,
                    ((*sym).generic.id as u32 == S_LTHREAD_V2) as ::core::ffi::c_int,
                    TRUE,
                    FALSE,
                );
            }
            S_GTHREAD_V3 | S_LTHREAD_V3 => {
                codeview_add_variable(
                    msc_dbg,
                    compiland,
                    core::ptr::addr_of!((*sym).thread_v3.name) as *const ::core::ffi::c_char,
                    (*sym).thread_v3.segment as ::core::ffi::c_uint,
                    (*sym).thread_v3.offset,
                    (*sym).thread_v3.symtype,
                    ((*sym).generic.id as u32 == S_LTHREAD_V3) as ::core::ffi::c_int,
                    TRUE,
                    FALSE,
                );
            }

            /*
             * These are special, in that they are always followed by an
             * additional length-prefixed string which is *not* included
             * into the symbol length count.  We need to skip it.
             */
            S_PROCREF_V1 | S_DATAREF_V1 | S_LPROCREF_V1 => {
                length += (((*(sym as *const ::core::ffi::c_char).offset(length as isize))
                    as ::core::ffi::c_int
                    + 1
                    + 3)
                    & !3);
            }
            _ => {}
        }
        (*(*msc_dbg).module).sortlist_valid = TRUE;
        i += length;
    }
    (*(*msc_dbg).module).sortlist_valid = FALSE;
    return TRUE;
}

unsafe extern "C" fn pdb_jg_read(
    mut pdb: *const PDB_JG_HEADER,
    mut block_list: *const WORD,
    mut size: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    let mut i: ::core::ffi::c_int = 0;
    let mut num_blocks: ::core::ffi::c_int = 0;
    let mut buffer: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    if size == 0 {
        return NULL;
    }
    num_blocks = (size as DWORD)
        .wrapping_add((*pdb).block_size)
        .wrapping_sub(1 as DWORD)
        .wrapping_div((*pdb).block_size) as ::core::ffi::c_int;
    buffer = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (num_blocks as DWORD).wrapping_mul((*pdb).block_size) as SIZE_T,
    ) as *mut BYTE;
    i = 0 as ::core::ffi::c_int;
    while i < num_blocks {
        memcpy(
            buffer.offset((i as DWORD).wrapping_mul((*pdb).block_size) as isize)
                as *mut ::core::ffi::c_void,
            (pdb as *const ::core::ffi::c_char).offset(
                (*block_list.offset(i as isize) as DWORD).wrapping_mul((*pdb).block_size) as isize,
            ) as *const ::core::ffi::c_void,
            (*pdb).block_size as size_t,
        );
        i += 1;
    }
    return buffer as *mut ::core::ffi::c_void;
}

unsafe extern "C" fn pdb_ds_read(
    pdb: *const PDB_DS_HEADER,
    block_list: *const DWORD,
    size: i32,
) -> *mut core::ffi::c_void {
    let mut i: i32;
    let mut num_blocks: i32;
    let mut buffer: *mut BYTE;

    if size == 0 {
        return core::ptr::null_mut();
    }

    num_blocks = (size as DWORD)
        .wrapping_add((*pdb).block_size)
        .wrapping_sub(1)
        .wrapping_div((*pdb).block_size) as i32;
    buffer = HeapAlloc(
        GetProcessHeap(),
        0,
        (num_blocks as DWORD).wrapping_mul((*pdb).block_size) as SIZE_T,
    ) as *mut BYTE;

    i = 0;
    while i < num_blocks {
        memcpy(
            buffer.offset((i as DWORD).wrapping_mul((*pdb).block_size) as isize)
                as *mut core::ffi::c_void,
            (pdb as *const core::ffi::c_char)
                .offset((*block_list.offset(i as isize)).wrapping_mul((*pdb).block_size) as isize)
                as *const core::ffi::c_void,
            (*pdb).block_size as size_t,
        );
        i += 1;
    }

    return buffer as *mut core::ffi::c_void;
}

unsafe extern "C" fn pdb_read_jg_file(
    mut pdb: *const PDB_JG_HEADER,
    mut toc: *const PDB_JG_TOC,
    mut file_nr: DWORD,
) -> *mut ::core::ffi::c_void {
    let mut block_list: *const WORD = core::ptr::null();
    let mut i: DWORD = 0;
    if toc.is_null() || file_nr >= (*toc).num_files {
        return core::ptr::null_mut();
    }
    block_list = (&raw const (*toc).file as *const PDB_FILE).offset((*toc).num_files as isize)
        as *const WORD;
    i = 0;
    while i < file_nr {
        block_list = block_list.offset(
            (*(&raw const (*toc).file as *const PDB_FILE).offset(i as isize))
                .size
                .wrapping_add((*pdb).block_size)
                .wrapping_sub(1)
                .wrapping_div((*pdb).block_size) as isize,
        );
        i = i.wrapping_add(1);
    }
    return pdb_jg_read(
        pdb,
        block_list,
        (*(&raw const (*toc).file as *const PDB_FILE).offset(file_nr as isize)).size
            as ::core::ffi::c_int,
    );
}

unsafe extern "C" fn pdb_read_ds_file(
    pdb: *const PDB_DS_HEADER,
    toc: *const PDB_DS_TOC,
    file_nr: DWORD,
) -> *mut core::ffi::c_void {
    let mut block_list: *const DWORD;
    let mut i: DWORD;

    if toc.is_null() || file_nr >= (*toc).num_files {
        return core::ptr::null_mut();
    }
    if *(&raw const (*toc).file_size as *const DWORD).offset(file_nr as isize) == 0
        || *(&raw const (*toc).file_size as *const DWORD).offset(file_nr as isize) == 0xFFFFFFFF
    {
        return core::ptr::null_mut();
    }

    block_list = (&raw const (*toc).file_size as *const DWORD).offset((*toc).num_files as isize)
        as *const DWORD;
    i = 0;
    while i < file_nr {
        block_list = block_list.offset(
            (*(&raw const (*toc).file_size as *const DWORD).offset(i as isize))
                .wrapping_add((*pdb).block_size)
                .wrapping_sub(1)
                .wrapping_div((*pdb).block_size) as isize,
        );
        i = i.wrapping_add(1);
    }

    return pdb_ds_read(
        pdb,
        block_list,
        *(&raw const (*toc).file_size as *const DWORD).offset(file_nr as isize)
            as ::core::ffi::c_int,
    );
}

unsafe extern "C" fn pdb_read_file(
    pdb_file: *const pdb_file_info,
    file_nr: DWORD,
) -> *mut core::ffi::c_void {
    match (*pdb_file).kind {
        PDB_JG => {
            return pdb_read_jg_file(
                (*pdb_file).image as *const PDB_JG_HEADER,
                (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.jg as *mut pdb_file_info_u_jg)).toc,
                file_nr,
            ) as *mut core::ffi::c_void;
        }
        PDB_DS => {
            return pdb_read_ds_file(
                (*pdb_file).image as *const PDB_DS_HEADER,
                (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.ds as *mut pdb_file_info_u_ds)).toc,
                file_nr,
            ) as *mut core::ffi::c_void;
        }
        _ => {}
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn pdb_get_file_size(pdb_file: *const pdb_file_info, file_nr: DWORD) -> ::core::ffi::c_uint {
    match (*pdb_file).kind as ::core::ffi::c_uint {
        PDB_JG => {
            // PDB_JG_TOC.file is the C's `PDB_FILE file[1]` flexible array: index it through a raw
            // pointer, as the DS arm below does; `file[file_nr]` bounds-checked and panicked at 1.
            let toc = (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.jg as *mut pdb_file_info_u_jg)).toc;
            return (*(&raw const (*toc).file as *const PDB_FILE).add(file_nr as usize)).size as ::core::ffi::c_uint;
        }
        PDB_DS => {
            return (*core::ptr::addr_of!((*(*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.ds as *mut pdb_file_info_u_ds)).toc).file_size[0]).add(file_nr as usize)) as ::core::ffi::c_uint;
        }
        _ => {}
    }
    return 0;
}

unsafe extern "C" fn pdb_free(buffer: *mut ::core::ffi::c_void) {
    HeapFree(GetProcessHeap(), 0 as DWORD, buffer as PVOID);
}

unsafe extern "C" fn pdb_free_file(pdb_file: *mut pdb_file_info) {
    match (*pdb_file).kind as ::core::ffi::c_uint {
        PDB_JG => {
            pdb_free((*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.jg as *mut pdb_file_info_u_jg)).toc as *mut ::core::ffi::c_void);
            (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.jg as *mut pdb_file_info_u_jg)).toc = ::core::ptr::null_mut::<PDB_JG_TOC>();
        }
        PDB_DS => {
            pdb_free((*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.ds as *mut pdb_file_info_u_ds)).toc as *mut ::core::ffi::c_void);
            (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.ds as *mut pdb_file_info_u_ds)).toc = ::core::ptr::null_mut::<PDB_DS_TOC>();
        }
        _ => {}
    }
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        (*pdb_file).stream_dict as PVOID,
    );
}

unsafe extern "C" fn pdb_load_stream_name_table(pdb_file: *mut pdb_file_info, str: *const ::core::ffi::c_char, cb: ::core::ffi::c_uint) {
    let mut pdw: *mut DWORD;
    let mut ok_bits: *mut DWORD;
    let mut count: DWORD;
    let mut numok: DWORD;
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    let mut cpstr: *mut ::core::ffi::c_char;

    pdw = str.offset(cb as isize) as *mut DWORD;
    let fresh20 = pdw;
    pdw = pdw.offset(1);
    numok = *fresh20;
    let fresh21 = pdw;
    pdw = pdw.offset(1);
    count = *fresh21;

    let alloc_size: SIZE_T = (numok.wrapping_add(1) as SIZE_T)
        .wrapping_mul(::core::mem::size_of::<pdb_stream_name>() as SIZE_T)
        .wrapping_add(cb as SIZE_T);
    (*pdb_file).stream_dict = HeapAlloc(
        GetProcessHeap(),
        0,
        alloc_size,
    ) as *mut pdb_stream_name;
    if (*pdb_file).stream_dict.is_null() {
        return;
    }
    cpstr = (*pdb_file)
        .stream_dict
        .offset(numok as isize)
        .offset(1 as isize) as *mut ::core::ffi::c_char;
    memcpy(
        cpstr as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        cb as usize,
    );

    /* bitfield: first dword is len (in dword), then data */
    ok_bits = pdw;
    let fresh22 = ok_bits;
    ok_bits = ok_bits.offset(1);
    pdw = pdw.offset((*fresh22).wrapping_add(1) as isize);
    let fresh23 = pdw;
    pdw = pdw.offset(1);
    if *fresh23 != 0 {
        return;
    }

    j = 0;
    i = j;
    while (i as DWORD) < count {
        if *ok_bits.offset((i / 32) as isize)
            & ((1 as ::core::ffi::c_int) << (i % 32)) as DWORD
            != 0
        {
            if j as DWORD >= numok {
                break;
            }
            let fresh24 = pdw;
            pdw = pdw.offset(1);
            (*(*pdb_file).stream_dict.offset(j as isize)).name =
                cpstr.offset(*fresh24 as isize) as *mut ::core::ffi::c_char;
            let fresh26 = pdw;
            pdw = pdw.offset(1);
            (*(*pdb_file).stream_dict.offset(j as isize)).index = *fresh26 as ::core::ffi::c_uint;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    /* add sentinel */
    (*(*pdb_file).stream_dict.offset(numok as isize)).name =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*pdb_file).fpoext_stream = (-(1 as ::core::ffi::c_int)) as ::core::ffi::c_uint;
}

unsafe extern "C" fn pdb_get_stream_by_name(pdb_file: *const pdb_file_info, name: *const i8) -> u32 {
    let mut psn: *mut pdb_stream_name;
    psn = (*pdb_file).stream_dict;
    while !psn.is_null() && !(*psn).name.is_null() {
        if strcmp((*psn).name, name) == 0 {
            return (*psn).index;
        }
        psn = psn.add(1);
    }
    return (1 as u32).wrapping_neg();
}

unsafe extern "C" fn pdb_read_strings(pdb_file: *const pdb_file_info) -> *mut c_void {
    let mut idx: c_uint;
    let mut ret: *mut c_void;
    idx = pdb_get_stream_by_name(pdb_file, b"/names\0".as_ptr() as *const i8);
    if idx != (-(1 as c_int)) as c_uint {
        ret = pdb_read_file(pdb_file, idx);
        if !ret.is_null() && *(ret as *const DWORD) == (0xeffeeffe as DWORD) {
            return ret;
        }
        pdb_free(ret);
    }
    WARN!("string table not found\n");
    return core::ptr::null_mut();
}

unsafe extern "C" fn pdb_module_remove(pcsn: *mut process, modfmt: *mut module_format) {
    let mut i: c_uint = 0;
    while i < (*(*modfmt).u.pdb_info).used_subfiles {
        pdb_free_file(core::ptr::addr_of_mut!((*(*modfmt).u.pdb_info).pdb_files[i as usize]));
        if !(*(*modfmt).u.pdb_info).pdb_files[i as usize].image.is_null() {
            UnmapViewOfFile((*(*modfmt).u.pdb_info).pdb_files[i as usize].image as LPCVOID);
        }
        if !(*(*modfmt).u.pdb_info).pdb_files[i as usize].hMap.is_null() {
            CloseHandle((*(*modfmt).u.pdb_info).pdb_files[i as usize].hMap);
        }
        i = i.wrapping_add(1);
    }
    HeapFree(GetProcessHeap(), 0, modfmt as PVOID);
}

unsafe extern "C" fn pdb_convert_types_header(mut types: *mut PDB_TYPES, mut image: *const BYTE) {
    memset(
        types as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PDB_TYPES>() as size_t,
    );
    if image.is_null() {
        return;
    }
    if *(image as *const DWORD) < 19960000 as DWORD {
        let mut old: *const PDB_TYPES_OLD = image as *const PDB_TYPES_OLD;
        (*types).version = (*old).version;
        (*types).type_offset = ::core::mem::size_of::<PDB_TYPES_OLD>() as DWORD;
        (*types).type_size = (*old).type_size;
        (*types).first_index = (*old).first_index as DWORD;
        (*types).last_index = (*old).last_index as DWORD;
        (*types).file = (*old).file;
    } else {
        *types = *(image as *const PDB_TYPES);
    };
}

unsafe extern "C" fn pdb_convert_symbols_header(
    symbols: *mut PDB_SYMBOLS,
    header_size: *mut core::ffi::c_int,
    image: *const BYTE,
) {
    memset(symbols as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<PDB_SYMBOLS>());
    if image.is_null() {
        return;
    }

    if *(image as *const DWORD) != 0xffffffff {
        /* Old version of the symbols record header */
        let old: *const PDB_SYMBOLS_OLD = image as *const PDB_SYMBOLS_OLD;
        (*symbols).version = 0 as DWORD;
        (*symbols).module_size = (*old).module_size;
        (*symbols).offset_size = (*old).offset_size;
        (*symbols).hash_size = (*old).hash_size;
        (*symbols).srcmodule_size = (*old).srcmodule_size;
        (*symbols).pdbimport_size = 0 as DWORD;
        (*symbols).hash1_file = (*old).hash1_file as u32;
        (*symbols).hash2_file = (*old).hash2_file as u32;
        (*symbols).gsym_file = (*old).gsym_file;

        *header_size = core::mem::size_of::<PDB_SYMBOLS_OLD>() as core::ffi::c_int;
    } else {
        /* New version of the symbols record header */
        *symbols = *(image as *const PDB_SYMBOLS);
        *header_size = core::mem::size_of::<PDB_SYMBOLS>() as core::ffi::c_int;
    }
}

unsafe extern "C" fn pdb_convert_symbol_file(
    symbols: *const PDB_SYMBOLS,
    sfile: *mut PDB_SYMBOL_FILE_EX,
    size: *mut ::core::ffi::c_uint,
    image: *const ::core::ffi::c_void,
) {
    if (*symbols).version < 19970000 as DWORD {
        let sym_file: *const PDB_SYMBOL_FILE = image as *const PDB_SYMBOL_FILE;
        memset(
            sfile as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<PDB_SYMBOL_FILE_EX>() as usize,
        );
        (*sfile).file = (*sym_file).file;
        (*sfile).range.index = (*sym_file).range.index;
        (*sfile).symbol_size = (*sym_file).symbol_size;
        (*sfile).lineno_size = (*sym_file).lineno_size;
        *size = (::core::mem::size_of::<PDB_SYMBOL_FILE>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_uint;
    } else {
        memcpy(
            sfile as *mut ::core::ffi::c_void,
            image,
            ::core::mem::size_of::<PDB_SYMBOL_FILE_EX>() as usize,
        );
        *size = (::core::mem::size_of::<PDB_SYMBOL_FILE_EX>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_uint;
    }
}

unsafe extern "C" fn map_pdb_file(
    pcs: *const process,
    lookup: *const pdb_lookup,
    module: *mut module,
) -> HANDLE {
    let mut hFile: HANDLE = core::ptr::null_mut();
    let mut hMap: HANDLE = core::ptr::null_mut();
    let mut dbg_file_path: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut ret: BOOL = FALSE;

    match (*lookup).kind as u32 {
        PDB_JG => {
            ret = path_find_symbol_file(
                pcs,
                module,
                (*lookup).filename as PCSTR,
                DMT_PDB,
                core::ptr::null::<GUID>(),
                (*lookup).timestamp,
                (*lookup).age,
                core::ptr::addr_of_mut!(dbg_file_path) as *mut WCHAR,
                core::ptr::addr_of_mut!((*module).module.PdbUnmatched),
            );
        }
        PDB_DS => {
            ret = path_find_symbol_file(
                pcs,
                module,
                (*lookup).filename as PCSTR,
                DMT_PDB,
                core::ptr::addr_of!((*lookup).guid),
                0,
                (*lookup).age,
                core::ptr::addr_of_mut!(dbg_file_path) as *mut WCHAR,
                core::ptr::addr_of_mut!((*module).module.PdbUnmatched),
            );
        }
        _ => {}
    }

    if ret == 0 {
        WARN!("\tCouldn't find %s\n", (*lookup).filename);
        return core::ptr::null_mut();
    }

    hFile = CreateFileW(
        core::ptr::addr_of_mut!(dbg_file_path) as *mut WCHAR as LPCWSTR,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        core::ptr::null_mut(),
    );
    if hFile != INVALID_HANDLE_VALUE {
        hMap = CreateFileMappingW(
            hFile,
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            PAGE_READONLY,
            0,
            0,
            core::ptr::null::<WCHAR>(),
        );
        CloseHandle(hFile);
    }
    return hMap;
}

unsafe extern "C" fn pdb_process_types(
    msc_dbg: *const msc_debug_info,
    pdb_file: *const pdb_file_info,
) {
    let mut types_image: *mut BYTE = core::ptr::null_mut();

    types_image = pdb_read_file(pdb_file, 2) as *mut BYTE;
    if !types_image.is_null() {
        let mut types: PDB_TYPES = core::mem::zeroed();
        let mut ctp: codeview_type_parse = core::mem::zeroed();
        let mut total: DWORD;
        let mut ptr: *const BYTE;
        let mut offset: *mut DWORD;

        pdb_convert_types_header(core::ptr::addr_of_mut!(types), types_image);

        /* Check for unknown versions */
        match types.version {
            19950410
            | 19951122
            | 19961031
            | 19990903
            | 20040203 => {}
            _ => {
                ERR!("-Unknown type info version %d\n", types.version);
            }
        }

        ctp.module = (*msc_dbg).module;
        /* reconstruct the types offset...
         * FIXME: maybe it's present in the newest PDB_TYPES structures
         */
        total = types
            .last_index
            .wrapping_sub(types.first_index)
            .wrapping_add(1);
        offset = HeapAlloc(
            GetProcessHeap(),
            0,
            (core::mem::size_of::<DWORD>() as SIZE_T).wrapping_mul(total as SIZE_T),
        ) as *mut DWORD;
        ptr = types_image.offset(types.type_offset as isize);
        ctp.table = ptr;
        ctp.num = 0;
        while ptr < ctp.table.offset(types.type_size as isize) && ctp.num < total {
            let fresh = ctp.num;
            ctp.num = ctp.num.wrapping_add(1);
            *offset.offset(fresh as isize) = ptr.offset_from(ctp.table) as DWORD;
            ptr = ptr.offset(
                ((*(ptr as *const codeview_type)).generic.len as core::ffi::c_int
                    + 2) as isize,
            );
        }
        ctp.offset = offset;

        /* Read type table */
        codeview_parse_type_table(core::ptr::addr_of_mut!(ctp));
        HeapFree(GetProcessHeap(), 0, offset as PVOID);
        pdb_free(types_image as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn pdb_init(
    pdb_lookup: *const pdb_lookup,
    pdb_file: *mut pdb_file_info,
    image: *const ::core::ffi::c_char,
    matched: *mut ::core::ffi::c_uint,
) -> BOOL {
    let mut ret: BOOL = TRUE;

    /* check the file header, and if ok, load the TOC */

    TRACE!("PDB(%s): %.40s\n", (*pdb_lookup).filename, debugstr_an(image, 40));
    *matched = 0;
    if memcmp(
        image as *const ::core::ffi::c_void,
        core::ptr::addr_of!(PDB_JG_IDENT) as *const ::core::ffi::c_void,
        core::mem::size_of_val(&PDB_JG_IDENT) as usize,
    ) == 0
    {
        let pdb: *const PDB_JG_HEADER = image as *const PDB_JG_HEADER;
        let mut root: *mut PDB_JG_ROOT = core::ptr::null_mut();

        (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.jg as *mut pdb_file_info_u_jg)).toc = pdb_jg_read(
            pdb,
            &raw const (*pdb).toc_block as *const WORD,
            (*pdb).toc.size as ::core::ffi::c_int,
        ) as *mut PDB_JG_TOC;
        root = pdb_read_jg_file(pdb, (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.jg as *mut pdb_file_info_u_jg)).toc, 1)
            as *mut PDB_JG_ROOT;
        if root.is_null() {
            ERR!("-Unable to get root from .PDB in %s\n", (*pdb_lookup).filename);
            return FALSE;
        }
        match (*root).Version {
            19950623 | 19950814 | 19960307
            | 19970604 => {}
            _ => {
                ERR!("-Unknown root block version %d\n", (*root).Version);
            }
        }
        if ((*pdb_lookup).kind as ::core::ffi::c_uint) != (PDB_JG as ::core::ffi::c_uint) {
            WARN!("Found %s, but wrong PDB kind\n", (*pdb_lookup).filename);
            pdb_free(root as *mut ::core::ffi::c_void);
            return FALSE;
        }
        (*pdb_file).kind = PDB_JG;
        (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.jg as *mut pdb_file_info_u_jg)).timestamp = (*root).TimeDateStamp;
        (*pdb_file).age = (*root).Age;
        if (*root).TimeDateStamp == (*pdb_lookup).timestamp {
            *matched = (*matched).wrapping_add(1);
        } else {
            WARN!(
                "Found %s, but wrong signature: %08x %08x\n",
                (*pdb_lookup).filename,
                (*root).TimeDateStamp,
                (*pdb_lookup).timestamp,
            );
        }
        if (*root).Age == (*pdb_lookup).age {
            *matched = (*matched).wrapping_add(1);
        } else {
            WARN!(
                "Found %s, but wrong age: %08x %08x\n",
                (*pdb_lookup).filename,
                (*root).Age,
                (*pdb_lookup).age,
            );
        }
        TRACE!(
            "found JG for %s: age=%x timestamp=%x\n",
            (*pdb_lookup).filename,
            (*root).Age,
            (*root).TimeDateStamp,
        );

        pdb_load_stream_name_table(
            pdb_file,
            (&raw mut (*root).names as *mut CHAR).offset(0 as isize) as *mut CHAR,
            (*root).cbNames as ::core::ffi::c_uint,
        );

        pdb_free(root as *mut ::core::ffi::c_void);
    } else if memcmp(
        image as *const ::core::ffi::c_void,
        core::ptr::addr_of!(PDB_DS_IDENT) as *const ::core::ffi::c_void,
        core::mem::size_of_val(&PDB_DS_IDENT) as usize,
    ) == 0
    {
        let pdb: *const PDB_DS_HEADER = image as *const PDB_DS_HEADER;
        let mut root: *mut PDB_DS_ROOT = core::ptr::null_mut();

        (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.ds as *mut pdb_file_info_u_ds)).toc = pdb_ds_read(
            pdb,
            (pdb as *const ::core::ffi::c_char)
                .offset((*pdb).toc_page.wrapping_mul((*pdb).block_size) as isize)
                as *const DWORD,
            (*pdb).toc_size as ::core::ffi::c_int,
        ) as *mut PDB_DS_TOC;
        root = pdb_read_ds_file(pdb, (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.ds as *mut pdb_file_info_u_ds)).toc, 1)
            as *mut PDB_DS_ROOT;
        if root.is_null() {
            ERR!("-Unable to get root from .PDB in %s\n", (*pdb_lookup).filename);
            return FALSE;
        }
        match (*root).Version {
            20000404 => {}
            _ => {
                ERR!("-Unknown root block version %d\n", (*root).Version);
            }
        }
        (*pdb_file).kind = PDB_DS;
        (*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.ds as *mut pdb_file_info_u_ds)).guid = (*root).guid;
        (*pdb_file).age = (*root).Age;
        if memcmp(
            &raw const (*root).guid as *const ::core::ffi::c_void,
            &raw const (*pdb_lookup).guid as *const ::core::ffi::c_void,
            core::mem::size_of::<GUID>() as usize,
        ) == 0
        {
            *matched = (*matched).wrapping_add(1);
        } else {
            WARN!(
                "Found %s, but wrong GUID: %s %s\n",
                (*pdb_lookup).filename,
                debugstr_guid(&raw const (*root).guid),
                debugstr_guid(&raw const (*pdb_lookup).guid),
            );
        }
        if (*root).Age == (*pdb_lookup).age {
            *matched = (*matched).wrapping_add(1);
        } else {
            WARN!(
                "Found %s, but wrong age: %08x %08x\n",
                (*pdb_lookup).filename,
                (*root).Age,
                (*pdb_lookup).age,
            );
        }
        TRACE!(
            "found DS for %s: age=%x guid=%s\n",
            (*pdb_lookup).filename,
            (*root).Age,
            debugstr_guid(&raw const (*root).guid),
        );

        pdb_load_stream_name_table(
            pdb_file,
            (&raw mut (*root).names as *mut CHAR).offset(0 as isize) as *mut CHAR,
            (*root).cbNames as ::core::ffi::c_uint,
        );

        pdb_free(root as *mut ::core::ffi::c_void);
    }

    if 0 != 0 {
        /* some tool to dump the internal files from a PDB file */
        let mut i: ::core::ffi::c_int = 0;
        let mut num_files: ::core::ffi::c_int = 0;

        match (*pdb_file).kind as ::core::ffi::c_uint {
            PDB_JG => {
                num_files = (*(*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.jg as *mut pdb_file_info_u_jg)).toc).num_files as ::core::ffi::c_int;
            }
            PDB_DS => {
                num_files = (*(*(&raw mut (*(pdb_file as *mut pdb_file_info)).u.ds as *mut pdb_file_info_u_ds)).toc).num_files as ::core::ffi::c_int;
            }
            _ => {}
        }

        i = 1;
        while i < num_files {
            let x: *mut ::core::ffi::c_uchar =
                pdb_read_file(pdb_file, i as DWORD) as *mut ::core::ffi::c_uchar;

            dump(
                x as *const ::core::ffi::c_void,
                pdb_get_file_size(pdb_file, i as DWORD) as ::core::ffi::c_uint,
            );
            pdb_free(x as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    return ret;
}

unsafe extern "C" fn pdb_process_symbol_imports(
    pcs: *const process,
    msc_dbg: *const msc_debug_info,
    symbols: *const PDB_SYMBOLS,
    symbols_image: *const ::core::ffi::c_void,
    image: *const ::core::ffi::c_char,
    pdb_lookup: *const pdb_lookup,
    pdb_module_info: *mut pdb_module_info,
    mut module_index: ::core::ffi::c_uint,
) {
    if module_index == (0 as ::core::ffi::c_uint).wrapping_sub(1 as ::core::ffi::c_uint)
        && !symbols.is_null()
        && (*symbols).pdbimport_size != 0
    {
        let mut imp: *const PDB_SYMBOL_IMPORT = ::core::ptr::null::<PDB_SYMBOL_IMPORT>();
        let mut first: *const ::core::ffi::c_void = ::core::ptr::null::<::core::ffi::c_void>();
        let mut last: *const ::core::ffi::c_void = ::core::ptr::null::<::core::ffi::c_void>();
        let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut sf0: pdb_file_info =
            (*pdb_module_info).pdb_files[0 as usize];
        imp = (symbols_image as *const ::core::ffi::c_char)
            .offset(::core::mem::size_of::<PDB_SYMBOLS>() as usize as isize)
            .offset((*symbols).module_size as isize)
            .offset((*symbols).offset_size as isize)
            .offset((*symbols).hash_size as isize)
            .offset((*symbols).srcmodule_size as isize) as *const PDB_SYMBOL_IMPORT;
        first = imp as *const ::core::ffi::c_void;
        last = (imp as *const ::core::ffi::c_char).offset((*symbols).pdbimport_size as isize)
            as *const ::core::ffi::c_void;
        while imp < last as *const PDB_SYMBOL_IMPORT {
            ptr = (imp as *const ::core::ffi::c_char)
                .offset(::core::mem::size_of::<PDB_SYMBOL_IMPORT>() as usize as isize)
                .offset(strlen(&raw const (*imp).filename as *const ::core::ffi::c_char) as isize);
            if i >= CV_MAX_MODULES as ::core::ffi::c_int {
                FIXME!("Out of bounds!!!\n");
            }
            if stricmp((*pdb_lookup).filename, &raw const (*imp).filename as *const ::core::ffi::c_char) == 0
            {
                if module_index != (0 as ::core::ffi::c_uint).wrapping_sub(1 as ::core::ffi::c_uint) {
                    FIXME!("Twice the entry\n");
                } else {
                    module_index = i as ::core::ffi::c_uint;
                }
                (*pdb_module_info).pdb_files[i as usize] = sf0;
            } else {
                let mut imp_pdb_lookup: pdb_lookup = pdb_lookup {
                    filename: ::core::ptr::null::<::core::ffi::c_char>(),
                    kind: PDB_JG,
                    age: 0,
                    timestamp: 0,
                    guid: GUID {
                        Data1: 0,
                        Data2: 0,
                        Data3: 0,
                        Data4: [0; 8],
                    },
                };
                imp_pdb_lookup.filename =
                    &raw const (*imp).filename as *const ::core::ffi::c_char;
                imp_pdb_lookup.kind = PDB_JG;
                imp_pdb_lookup.timestamp = (*imp).TimeDateStamp;
                imp_pdb_lookup.age = (*imp).Age;
                TRACE!(
                    "got for %s: age=%u ts=%x\n",
                    &raw const (*imp).filename as *const ::core::ffi::c_char,
                    (*imp).Age,
                    (*imp).TimeDateStamp,
                );
                pdb_process_internal(
                    pcs,
                    msc_dbg,
                    &raw mut imp_pdb_lookup,
                    pdb_module_info,
                    i as ::core::ffi::c_uint,
                );
            }
            i += 1;
            imp = (first as *const ::core::ffi::c_char).offset(
                ((ptr.offset_from(first as *const ::core::ffi::c_char) as ::core::ffi::c_longlong
                    as usize)
                    .wrapping_add(strlen(ptr))
                    .wrapping_add(1 as usize)
                    .wrapping_add(3 as usize)
                    & !(3 as usize)) as isize,
            ) as *const PDB_SYMBOL_IMPORT;
        }
        (*pdb_module_info).used_subfiles = i as ::core::ffi::c_uint;
    }
    if module_index == (0 as ::core::ffi::c_uint).wrapping_sub(1 as ::core::ffi::c_uint) {
        module_index = 0 as ::core::ffi::c_uint;
        (*pdb_module_info).used_subfiles = 1 as ::core::ffi::c_uint;
    }
    cv_current_module = (::core::ptr::addr_of_mut!(cv_zmodules) as *mut cv_defined_module)
        .offset(module_index as isize) as *mut cv_defined_module;
    if (*cv_current_module).allowed != 0 {
        FIXME!("Already allowed??\n");
    }
    (*cv_current_module).allowed = TRUE as BOOL;
}

unsafe extern "C" fn pdb_process_internal(
    pcs: *const process,
    msc_dbg: *const msc_debug_info,
    pdb_lookup: *const pdb_lookup,
    pdb_module_info: *mut pdb_module_info,
    module_index: ::core::ffi::c_uint,
) -> BOOL {
    let mut hMap: HANDLE = core::ptr::null_mut();
    let mut image: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut symbols_image: *mut BYTE = core::ptr::null_mut();
    let mut files_image: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut files_size: DWORD = 0 as DWORD;
    let mut matched: ::core::ffi::c_uint = 0;
    let mut pdb_file: *mut pdb_file_info = core::ptr::null_mut();

    pdb_file = (core::ptr::addr_of_mut!((*pdb_module_info).pdb_files) as *mut pdb_file_info).offset(
        (if module_index == (-(1 as i32)) as ::core::ffi::c_uint {
            0 as ::core::ffi::c_uint
        } else {
            module_index
        }) as isize,
    ) as *mut pdb_file_info;

    /* Open and map() .PDB file */
    hMap = map_pdb_file(pcs, pdb_lookup, (*msc_dbg).module);
    let mut open_failed: bool = hMap.is_null();
    if !open_failed {
        image = MapViewOfFile(
            hMap,
            FILE_MAP_READ as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as SIZE_T,
        ) as *mut ::core::ffi::c_char;
        open_failed = image.is_null();
    }
    if open_failed {
        WARN!("Unable to open .PDB file: %s\n", (*pdb_lookup).filename);
        CloseHandle(hMap);
        return FALSE;
    }
    if pdb_init(pdb_lookup, pdb_file, image, core::ptr::addr_of_mut!(matched)) == 0
        || matched != 2 as ::core::ffi::c_uint
    {
        CloseHandle(hMap);
        UnmapViewOfFile(image as *const c_void);
        return FALSE;
    }

    (*pdb_file).hMap = hMap;
    (*pdb_file).image = image;
    symbols_image = pdb_read_file(pdb_file, 3 as DWORD) as *mut BYTE;
    if !symbols_image.is_null() {
        let mut symbols: PDB_SYMBOLS = core::mem::zeroed();
        let mut globalimage: *mut BYTE = core::ptr::null_mut();
        let mut modimage: *mut BYTE = core::ptr::null_mut();
        let mut file: *mut BYTE = core::ptr::null_mut();
        let mut header_size: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut psi: *mut PDB_STREAM_INDEXES = core::ptr::null_mut();

        pdb_convert_symbols_header(
            core::ptr::addr_of_mut!(symbols),
            core::ptr::addr_of_mut!(header_size),
            symbols_image,
        );
        match symbols.version {
            0 | 19960307 | 19970606 | 19990903 => {}
            _ => {
                ERR!(
                    "-Unknown symbol info version %d %08x\n",
                    symbols.version,
                    symbols.version
                );
            }
        }

        match symbols.stream_index_size {
            0 | 12 => {
                /* no fpo ext stream in this case */
            }
            22 => {
                psi = (symbols_image as *const ::core::ffi::c_char)
                    .offset(core::mem::size_of::<PDB_SYMBOLS>() as usize as isize)
                    .offset(symbols.module_size as isize)
                    .offset(symbols.offset_size as isize)
                    .offset(symbols.hash_size as isize)
                    .offset(symbols.srcmodule_size as isize)
                    .offset(symbols.pdbimport_size as isize)
                    .offset(symbols.unknown2_size as isize)
                    as *mut PDB_STREAM_INDEXES;
                (*pdb_file).fpoext_stream = (*psi).FPO_EXT as ::core::ffi::c_uint;
            }
            _ => {
                FIXME!("Unknown PDB_STREAM_INDEXES size (%d)\n", symbols.stream_index_size);
            }
        }
        files_image = pdb_read_strings(pdb_file) as *mut ::core::ffi::c_char;
        if !files_image.is_null() {
            files_size = *(files_image.offset(8 as isize) as *const DWORD);
        }

        pdb_process_symbol_imports(
            pcs,
            msc_dbg,
            core::ptr::addr_of_mut!(symbols),
            symbols_image as *const ::core::ffi::c_void,
            image,
            pdb_lookup,
            pdb_module_info,
            module_index,
        );
        pdb_process_types(msc_dbg, pdb_file);

        /* Read global symbol table */
        globalimage = pdb_read_file(pdb_file, symbols.gsym_file as DWORD) as *mut BYTE;
        if !globalimage.is_null() {
            codeview_snarf(
                msc_dbg,
                globalimage,
                0 as ::core::ffi::c_int,
                pdb_get_file_size(pdb_file, symbols.gsym_file as DWORD) as ::core::ffi::c_int,
                FALSE as ::core::ffi::c_int,
            );
        }

        /* Read per-module symbols' tables */
        file = symbols_image.offset(header_size as isize);
        while (file.offset_from(symbols_image) as ::core::ffi::c_longlong)
            < (header_size as DWORD).wrapping_add(symbols.module_size) as ::core::ffi::c_longlong
        {
            let mut sfile: PDB_SYMBOL_FILE_EX = core::mem::zeroed();
            let mut file_name: *const ::core::ffi::c_char = core::ptr::null();
            let mut size: ::core::ffi::c_uint = 0;

            HeapValidate(
                GetProcessHeap(),
                0 as DWORD,
                core::ptr::null(),
            );
            pdb_convert_symbol_file(
                core::ptr::addr_of_mut!(symbols),
                core::ptr::addr_of_mut!(sfile),
                core::ptr::addr_of_mut!(size),
                file as *const ::core::ffi::c_void,
            );

            modimage = pdb_read_file(pdb_file, sfile.file as DWORD) as *mut BYTE;
            if !modimage.is_null() {
                if sfile.symbol_size != 0 {
                    codeview_snarf(
                        msc_dbg,
                        modimage,
                        core::mem::size_of::<DWORD>() as ::core::ffi::c_int,
                        sfile.symbol_size as ::core::ffi::c_int,
                        TRUE as ::core::ffi::c_int,
                    );
                }
                if sfile.lineno_size != 0 {
                    codeview_snarf_linetab(
                        msc_dbg,
                        modimage.offset(sfile.symbol_size as isize),
                        sfile.lineno_size as ::core::ffi::c_int,
                        ((*pdb_file).kind as ::core::ffi::c_uint
                            == PDB_JG as ::core::ffi::c_uint)
                            as ::core::ffi::c_int,
                    );
                }
                if !files_image.is_null() {
                    codeview_snarf_linetab2(
                        msc_dbg,
                        modimage
                            .offset(sfile.symbol_size as isize)
                            .offset(sfile.lineno_size as isize),
                        (pdb_get_file_size(pdb_file, sfile.file as DWORD) as DWORD)
                            .wrapping_sub(sfile.symbol_size)
                            .wrapping_sub(sfile.lineno_size),
                        files_image.offset(12 as isize) as *const ::core::ffi::c_char,
                        files_size,
                    );
                }
                pdb_free(modimage as *mut ::core::ffi::c_void);
            }
            file_name = (file as *const ::core::ffi::c_char).offset(size as isize);
            file_name = file_name
                .offset((strlen(file_name) + 1) as isize);
            file = ((file_name.offset(
                strlen(file_name) as isize
                    + 1 as isize
                    + 3 as isize,
            ) as DWORD_PTR)
                & !(3 as DWORD_PTR)) as *mut BYTE;
        }
        /* finish the remaining public and global information */
        if !globalimage.is_null() {
            codeview_snarf_public(
                msc_dbg,
                globalimage,
                0 as ::core::ffi::c_int,
                pdb_get_file_size(pdb_file, symbols.gsym_file as DWORD) as ::core::ffi::c_int,
            );
            pdb_free(globalimage as *mut ::core::ffi::c_void);
        }
    } else {
        pdb_process_symbol_imports(
            pcs,
            msc_dbg,
            core::ptr::null(),
            core::ptr::null(),
            image,
            pdb_lookup,
            pdb_module_info,
            module_index,
        );
    }

    pdb_free(symbols_image as *mut ::core::ffi::c_void);
    pdb_free(files_image as *mut ::core::ffi::c_void);

    return TRUE;
}

unsafe extern "C" fn pdb_process_file(
    mut pcs: *const process,
    mut msc_dbg: *const msc_debug_info,
    mut pdb_lookup: *mut pdb_lookup,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut modfmt: *mut module_format = ::core::ptr::null_mut::<module_format>();
    let mut pdb_module_info: *mut pdb_module_info = ::core::ptr::null_mut::<pdb_module_info>();
    modfmt = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (::core::mem::size_of::<module_format>() as SIZE_T)
            .wrapping_add(::core::mem::size_of::<pdb_module_info>() as SIZE_T),
    ) as *mut module_format;
    if modfmt.is_null() {
        return FALSE as BOOL;
    }
    pdb_module_info = modfmt.offset(1 as isize) as *mut ::core::ffi::c_void
        as *mut pdb_module_info;
    (*(*msc_dbg).module).format_info[DFI_PDB as usize] = modfmt;
    (*modfmt).module = (*msc_dbg).module;
    (*modfmt).remove =
        Some(pdb_module_remove as unsafe extern "C" fn(*mut process, *mut module_format) -> ())
            as Option<unsafe extern "C" fn(*mut process, *mut module_format) -> ()>;
    (*modfmt).loc_compute = None;
    (*modfmt).u.pdb_info = pdb_module_info as *mut pdb_module_info;
    memset(
        core::ptr::addr_of_mut!(cv_zmodules) as *mut cv_defined_module as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[cv_defined_module; 32]>() as size_t,
    );
    codeview_init_basic_types((*msc_dbg).module);
    ret = pdb_process_internal(
        pcs,
        msc_dbg,
        pdb_lookup,
        (*(*(*msc_dbg).module).format_info[DFI_PDB as usize])
            .u
            .pdb_info as *mut pdb_module_info,
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
    );
    codeview_clear_type_table();
    if ret != 0 {
        let mut pdb_info: *mut pdb_module_info = (*(*(*msc_dbg).module).format_info
            [DFI_PDB as usize])
            .u
            .pdb_info as *mut pdb_module_info;
        (*(*msc_dbg).module).module.SymType = SymPdb as _;
        // pdb_files[0] through a raw place, not an implicit `&` of the array.
        let pf0: *mut pdb_file_info = (&raw mut (*pdb_info).pdb_files).cast::<pdb_file_info>();
        if (*pf0).kind as ::core::ffi::c_uint
            == PDB_JG as ::core::ffi::c_uint
        {
            (*(*msc_dbg).module).module.PdbSig = (*(&raw const (*pf0).u.jg).cast::<pdb_file_info_u_jg>()).timestamp;
        } else {
            (*(*msc_dbg).module).module.PdbSig70 = (*(&raw const (*pf0).u.ds).cast::<pdb_file_info_u_ds>()).guid;
        }
        (*(*msc_dbg).module).module.PdbAge =
            (*pdb_info).pdb_files[0 as usize].age;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*pdb_lookup).filename as LPCSTR,
            -(1 as ::core::ffi::c_int),
            &raw mut (*(*msc_dbg).module).module.LoadedPdbName as LPWSTR,
            ARRAY_SIZE!((*(*msc_dbg).module).module.LoadedPdbName) as ::core::ffi::c_int,
        );
        /* FIXME: we could have a finer grain here */
        (*(*msc_dbg).module).module.LineNumbers = TRUE as BOOL;
        (*(*msc_dbg).module).module.GlobalSymbols = TRUE as BOOL;
        (*(*msc_dbg).module).module.TypeInfo = TRUE as BOOL;
        (*(*msc_dbg).module).module.SourceIndexed = TRUE as BOOL;
        (*(*msc_dbg).module).module.Publics = TRUE as BOOL;
    } else {
        (*(*msc_dbg).module).format_info[DFI_PDB as usize] =
            ::core::ptr::null_mut::<module_format>();
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            modfmt as PVOID,
        );
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn pdb_fetch_file_info(pdb_lookup: *const pdb_lookup, matched: *mut ::core::ffi::c_uint) -> BOOL {
    let mut hFile: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut hMap: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut image: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    let mut ret: BOOL = 0;
    let mut pdb_file: pdb_file_info = core::mem::zeroed();

    hFile = CreateFileA(
        (*pdb_lookup).filename as LPCSTR,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        core::ptr::null_mut::<core::ffi::c_void>(),
    );
    if hFile == INVALID_HANDLE_VALUE
        || {
            hMap = CreateFileMappingW(
                hFile,
                core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
                PAGE_READONLY,
                0,
                0,
                core::ptr::null::<WCHAR>(),
            );
            hMap.is_null()
        }
        || {
            image = MapViewOfFile(
                hMap,
                FILE_MAP_READ,
                0,
                0,
                0,
            ) as *mut core::ffi::c_char;
            image.is_null()
        }
    {
        WARN!("Unable to open .PDB file: %s\n", (*pdb_lookup).filename);
        ret = FALSE;
    } else {
        ret = pdb_init(pdb_lookup, &raw mut pdb_file, image, matched);
        pdb_free_file(&raw mut pdb_file);
    }

    if !image.is_null() {
        UnmapViewOfFile(image as LPCVOID);
    }
    if !hMap.is_null() {
        CloseHandle(hMap);
    }
    if hFile != INVALID_HANDLE_VALUE {
        CloseHandle(hFile);
    }

    return ret;
}

unsafe extern "C" fn pev_get_val(
    mut pev: *mut pevaluator,
    mut str: *const ::core::ffi::c_char,
    mut val: *mut DWORD_PTR,
) -> BOOL {
    let mut n: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hti: hash_table_iter = hash_table_iter {
        ht: ::core::ptr::null::<hash_table>(),
        element: ::core::ptr::null_mut::<hash_table_elt>(),
        index: 0,
        last: 0,
    };
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    match *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
        36 | 46 => {
            hash_table_iter_init(&raw mut (*pev).values, &raw mut hti, str);
            loop {
                ptr = hash_table_iter_up(&raw mut hti);
                if ptr.is_null() {
                    break;
                }
                if strcmp(
                    (*((ptr as ULONG_PTR).wrapping_sub(
                        core::mem::offset_of!(zvalue, elt) as ULONG_PTR,
                    ) as *mut zvalue))
                        .elt
                        .name,
                    str,
                ) == 0
                {
                    *val = (*((ptr as ULONG_PTR).wrapping_sub(
                        core::mem::offset_of!(zvalue, elt) as ULONG_PTR,
                    ) as *mut zvalue))
                        .value;
                    return TRUE;
                }
            }
            return PEV_ERROR1!(pev, c"get_zvalue: no value found (%s)".as_ptr(), str);
        }
        _ => {
            *val = strtol(str, &raw mut n, 10 as ::core::ffi::c_int)
                as DWORD_PTR;
            if n == str as *mut ::core::ffi::c_char || *n as ::core::ffi::c_int != '\0' as i32 {
                return PEV_ERROR1!(pev, c"get_val: not a literal (%s)".as_ptr(), str);
            }
            return TRUE;
        }
    };
}

unsafe extern "C" fn pev_push(pev: *mut pevaluator, elt: *const ::core::ffi::c_char) -> BOOL {
    let mut at: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    if (*pev).stk_index < vector_length(core::ptr::addr_of_mut!((*pev).stack)) {
        at = vector_at(core::ptr::addr_of_mut!((*pev).stack), (*pev).stk_index) as *mut *mut ::core::ffi::c_char;
    } else {
        at = vector_add(core::ptr::addr_of_mut!((*pev).stack), core::ptr::addr_of_mut!((*pev).pool)) as *mut *mut ::core::ffi::c_char;
    }
    if at.is_null() {
        return PEV_ERROR!(pev, b"push: out of memory\0".as_ptr() as *const ::core::ffi::c_char);
    }
    *at = pool_strdup(core::ptr::addr_of_mut!((*pev).pool), elt);
    (*pev).stk_index = (*pev).stk_index.wrapping_add(1);
    return TRUE;
}

unsafe extern "C" fn pev_pop(pev: *mut pevaluator, elt: *mut ::core::ffi::c_char) -> BOOL {
    (*pev).stk_index = (*pev).stk_index.wrapping_sub(1);
    let at: *mut *mut ::core::ffi::c_char =
        vector_at(&raw mut (*pev).stack, (*pev).stk_index) as *mut *mut ::core::ffi::c_char;
    if at.is_null() {
        return PEV_ERROR!(pev, b"pop: stack empty\0".as_ptr() as *const ::core::ffi::c_char) as BOOL;
    }
    strcpy(elt, *at);
    return TRUE;
}

unsafe extern "C" fn pev_pop_val(pev: *mut pevaluator, val: *mut DWORD_PTR) -> BOOL {
    let mut p: [::core::ffi::c_char; PEV_MAX_LEN as usize] = [0; PEV_MAX_LEN as usize];
    return (pev_pop(pev, core::ptr::addr_of_mut!(p) as *mut ::core::ffi::c_char) != 0
        && pev_get_val(pev, core::ptr::addr_of_mut!(p) as *mut ::core::ffi::c_char, val) != 0)
        as BOOL;
}

unsafe extern "C" fn pev_set_value(pev: *mut pevaluator, name: *const i8, val: DWORD_PTR) -> BOOL {
    let mut hti: hash_table_iter = hash_table_iter {
        ht: core::ptr::null::<hash_table>(),
        element: core::ptr::null_mut::<hash_table_elt>(),
        index: 0,
        last: 0,
    };
    let mut ptr: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();
    hash_table_iter_init(core::ptr::addr_of_mut!((*pev).values), core::ptr::addr_of_mut!(hti), name);
    loop {
        ptr = hash_table_iter_up(core::ptr::addr_of_mut!(hti));
        if ptr.is_null() {
            break;
        }
        if strcmp(
            (*((ptr as ULONG_PTR)
                .wrapping_sub((core::mem::offset_of!(zvalue, elt)) as ULONG_PTR) as *mut zvalue))
                .elt
                .name,
            name,
        ) == 0
        {
            (*((ptr as ULONG_PTR)
                .wrapping_sub((core::mem::offset_of!(zvalue, elt)) as ULONG_PTR) as *mut zvalue))
                .value = val;
            break;
        }
    }
    if ptr.is_null() {
        let zv: *mut zvalue = pool_alloc(
            core::ptr::addr_of_mut!((*pev).pool),
            core::mem::size_of::<zvalue>() as size_t,
        ) as *mut zvalue;
        if zv.is_null() {
            return PEV_ERROR!(pev, b"set_value: out of memory\0".as_ptr() as *const i8);
        }
        (*zv).value = val;

        (*zv).elt.name = pool_strdup(core::ptr::addr_of_mut!((*pev).pool), name);
        hash_table_add(core::ptr::addr_of_mut!((*pev).values), core::ptr::addr_of_mut!((*zv).elt));
    }
    return TRUE;
}

unsafe extern "C" fn pev_binop(pev: *mut pevaluator, op: i8) -> BOOL {
    let mut res: [i8; PEV_MAX_LEN as usize] = [0i8; PEV_MAX_LEN as usize];
    let mut v1: DWORD_PTR = 0;
    let mut v2: DWORD_PTR = 0;
    let mut c: DWORD_PTR = 0;

    if pev_pop_val(pev, core::ptr::addr_of_mut!(v1)) == 0 || pev_pop_val(pev, core::ptr::addr_of_mut!(v2)) == 0 {
        return FALSE;
    }
    match op as i32 {
        43 => {
            c = v1.wrapping_add(v2);
        }
        45 => {
            c = v1.wrapping_sub(v2);
        }
        42 => {
            c = v1.wrapping_mul(v2);
        }
        47 => {
            c = v1 / v2;
        }
        37 => {
            c = v1 % v2;
        }
        _ => {
            return PEV_ERROR1!(pev, b"binop: unknown op (%c)\0".as_ptr() as *const i8, op as i32) as BOOL;
        }
    }
    snprintf(
        core::ptr::addr_of_mut!(res) as *mut i8,
        PEV_MAX_LEN as usize,
        b"%ld\0".as_ptr() as *const i8,
        c,
    );
    pev_push(pev, core::ptr::addr_of_mut!(res) as *mut i8);
    return TRUE;
}

unsafe extern "C" fn pev_deref(pev: *mut pevaluator) -> BOOL {
    let mut res: [::core::ffi::c_char; PEV_MAX_LEN as usize] = [0; PEV_MAX_LEN as usize];
    let mut v1: DWORD_PTR = 0;
    let mut v2: DWORD_PTR = 0;
    if pev_pop_val(pev, core::ptr::addr_of_mut!(v1)) == 0 {
        return FALSE;
    }
    if sw_read_mem(
        (*pev).csw,
        v1 as DWORD64,
        core::ptr::addr_of_mut!(v2) as *mut ::core::ffi::c_void,
        (*(*(*pev).csw).cpu).word_size,
    ) == 0
    {
        return _snprintf(
            core::ptr::addr_of_mut!((*pev).error) as *mut ::core::ffi::c_char,
            core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
            b"deref: cannot read mem at %lx\n\0" as *const u8 as *const ::core::ffi::c_char,
            v1,
        ) as BOOL;
    }
    snprintf(
        core::ptr::addr_of_mut!(res) as *mut ::core::ffi::c_char,
        core::mem::size_of::<[::core::ffi::c_char; PEV_MAX_LEN as usize]>() as size_t,
        b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
        v2,
    );
    pev_push(
        pev,
        core::ptr::addr_of_mut!(res) as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
    );
    return TRUE;
}

unsafe extern "C" fn pev_assign(pev: *mut pevaluator) -> BOOL {
    let mut p2: [core::ffi::c_char; PEV_MAX_LEN as usize] = [0; PEV_MAX_LEN as usize];
    let mut v1: DWORD_PTR = 0;

    if pev_pop_val(pev, core::ptr::addr_of_mut!(v1)) == 0
        || pev_pop(pev, p2.as_mut_ptr()) == 0
    {
        return FALSE;
    }
    if p2[0] as i32 != '$' as i32 {
        return PEV_ERROR1!(
            pev,
            b"assign: %s isn't a variable\0".as_ptr() as *const core::ffi::c_char,
            p2.as_mut_ptr(),
        ) as BOOL;
    }
    pev_set_value(pev, p2.as_mut_ptr(), v1);

    return TRUE;
}

unsafe extern "C" fn pev_init(
    pev: *mut pevaluator,
    csw: *mut cpu_stack_walk,
    fpoext: *mut PDB_FPO_DATA,
    mut cpair: *mut pdb_cmd_pair,
) {
    (*pev).csw = csw;
    pool_init(core::ptr::addr_of_mut!((*pev).pool), 512);
    vector_init(
        core::ptr::addr_of_mut!((*pev).stack),
        core::mem::size_of::<*mut i8>() as u32,
        8,
    );
    (*pev).stk_index = 0;
    hash_table_init(
        core::ptr::addr_of_mut!((*pev).pool),
        core::ptr::addr_of_mut!((*pev).values),
        8,
    );
    (*pev).error[0] = 0 as i8;
    while !(*cpair).name.is_null() {
        pev_set_value(pev, (*cpair).name, *(*cpair).pvalue as DWORD_PTR);
        cpair = cpair.add(1);
    }
    pev_set_value(
        pev,
        b".raSearchStart\0".as_ptr() as *const i8,
        (*fpoext).start as DWORD_PTR,
    );
    pev_set_value(
        pev,
        b".cbLocals\0".as_ptr() as *const i8,
        (*fpoext).locals_size as DWORD_PTR,
    );
    pev_set_value(
        pev,
        b".cbParams\0".as_ptr() as *const i8,
        (*fpoext).params_size as DWORD_PTR,
    );
    pev_set_value(
        pev,
        b".cbSavedRegs\0".as_ptr() as *const i8,
        (*fpoext).savedregs_size as DWORD_PTR,
    );
}

unsafe extern "C" fn pev_free(mut pev: *mut pevaluator, mut cpair: *mut pdb_cmd_pair) -> BOOL {
    let mut val: DWORD_PTR = 0;
    if !cpair.is_null() {
        while !(*cpair).name.is_null() {
            if pev_get_val(pev, (*cpair).name, &raw mut val) != 0 {
                *(*cpair).pvalue = val as DWORD;
            }
            cpair = cpair.offset(1);
        }
    }
    pool_destroy(core::ptr::addr_of_mut!((*pev).pool));
    return TRUE;
}

unsafe extern "C" fn pdb_parse_cmd_string(csw: *mut cpu_stack_walk, fpoext: *mut PDB_FPO_DATA, cmd: *const ::core::ffi::c_char, cpair: *mut pdb_cmd_pair) -> BOOL {
    let mut token: [::core::ffi::c_char; PEV_MAX_LEN as usize] = [0; PEV_MAX_LEN as usize];
    let tp: *mut ::core::ffi::c_char = core::ptr::addr_of_mut!(token) as *mut ::core::ffi::c_char;
    let mut ptok: *mut ::core::ffi::c_char = tp;
    let mut ptr: *const ::core::ffi::c_char = core::ptr::null();
    let mut over: BOOL = FALSE;
    let mut pev: pevaluator = core::mem::zeroed();

    pev_init(core::ptr::addr_of_mut!(pev), csw, fpoext, cpair);
    ptr = cmd;
    'done: {
        while over == 0 {
            if *ptr == b' ' as ::core::ffi::c_char || {
                over = (*ptr == '\0' as ::core::ffi::c_char) as BOOL;
                over != 0
            } {
                *ptok = '\0' as ::core::ffi::c_char;
                if strcmp(tp, b"+\0".as_ptr() as *const ::core::ffi::c_char) == 0
                    || strcmp(tp, b"-\0".as_ptr() as *const ::core::ffi::c_char) == 0
                    || strcmp(tp, b"*\0".as_ptr() as *const ::core::ffi::c_char) == 0
                    || strcmp(tp, b"/\0".as_ptr() as *const ::core::ffi::c_char) == 0
                    || strcmp(tp, b"%\0".as_ptr() as *const ::core::ffi::c_char) == 0
                {
                    if pev_binop(core::ptr::addr_of_mut!(pev), token[0 as usize]) == 0 {
                        break 'done;
                    }
                } else if strcmp(tp, b"^\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                    if pev_deref(core::ptr::addr_of_mut!(pev)) == 0 {
                        break 'done;
                    }
                } else if strcmp(tp, b"=\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                    if pev_assign(core::ptr::addr_of_mut!(pev)) == 0 {
                        break 'done;
                    }
                } else {
                    if pev_push(core::ptr::addr_of_mut!(pev), tp) == 0 {
                        break 'done;
                    }
                }
                ptok = tp;
            } else {
                if ptok.offset_from(tp) as ::core::ffi::c_longlong
                    >= (PEV_MAX_LEN - 1) as ::core::ffi::c_longlong
                {
                    PEV_ERROR1!(
                        core::ptr::addr_of_mut!(pev),
                        b"parse: token too long (%s)\0".as_ptr() as *const ::core::ffi::c_char,
                        ptr.offset(-(ptok.offset_from(tp))),
                    );
                    break 'done;
                }
                let fresh28 = ptok;
                ptok = ptok.offset(1);
                *fresh28 = *ptr;
            }
            ptr = ptr.offset(1);
        }
        pev_free(core::ptr::addr_of_mut!(pev), cpair);
        return TRUE;
    }
    WINE_FIXME!("Couldn't evaluate %s => %s\n", wine_dbgstr_a(cmd), core::ptr::addr_of_mut!(pev.error) as *mut ::core::ffi::c_char);
    pev_free(core::ptr::addr_of_mut!(pev), core::ptr::null_mut());
    return FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn pdb_virtual_unwind(
    csw: *mut cpu_stack_walk,
    mut ip: DWORD_PTR,
    context: *mut ctx,
    cpair: *mut pdb_cmd_pair,
) -> BOOL {
    let mut pair: module_pair = module_pair {
        pcs: ::core::ptr::null_mut::<process>(),
        requested: ::core::ptr::null_mut::<module>(),
        effective: ::core::ptr::null_mut::<module>(),
    };
    let mut pdb_info: *mut pdb_module_info = ::core::ptr::null_mut::<pdb_module_info>();
    let mut fpoext: *mut PDB_FPO_DATA = ::core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;
    let mut size: ::core::ffi::c_uint = 0;
    let mut strsize: ::core::ffi::c_uint = 0;
    let mut strbase: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ret: BOOL = TRUE;

    pair.pcs = process_find_by_handle((*csw).hProcess);
    if pair.pcs.is_null()
        || {
            pair.requested = module_find_by_addr(pair.pcs, ip as DWORD64, DMT_UNKNOWN);
            pair.requested.is_null()
        }
        || module_get_debug(&raw mut pair) == 0
    {
        return FALSE;
    }
    if (*pair.effective).format_info[DFI_PDB as usize].is_null() {
        return FALSE;
    }
    pdb_info = (*(*pair.effective).format_info[DFI_PDB as usize])
        .u
        .pdb_info as *mut pdb_module_info;
    WINE_TRACE!("searching %lx => %lx\n", ip, ip.wrapping_sub((*pair.effective).module.BaseOfImage as ULONG_PTR));
    ip = ip.wrapping_sub((*pair.effective).module.BaseOfImage as ULONG_PTR);

    strbase = pdb_read_strings(
        (&raw mut (*pdb_info).pdb_files[0 as usize]) as *mut pdb_file_info,
    ) as *mut ::core::ffi::c_char;
    if strbase.is_null() {
        return FALSE;
    }
    strsize = *(strbase.offset(8 as isize) as *const DWORD)
        as ::core::ffi::c_uint;
    fpoext = pdb_read_file(
        (&raw mut (*pdb_info).pdb_files[0 as usize]) as *mut pdb_file_info,
        (*pdb_info).pdb_files[0 as usize].fpoext_stream as DWORD,
    ) as *mut PDB_FPO_DATA;
    size = pdb_get_file_size(
        (&raw mut (*pdb_info).pdb_files[0 as usize]) as *mut pdb_file_info,
        (*pdb_info).pdb_files[0 as usize].fpoext_stream as DWORD,
    );
    if !fpoext.is_null()
        && (size as usize).wrapping_rem(::core::mem::size_of::<PDB_FPO_DATA>())
            == 0 as usize
    {
        size = (size as ::core::ffi::c_ulonglong).wrapping_div(
            ::core::mem::size_of::<PDB_FPO_DATA>() as ::core::ffi::c_ulonglong,
        ) as ::core::ffi::c_uint;
        i = 0 as ::core::ffi::c_uint;
        while i < size {
            if (*fpoext.offset(i as isize)).start as DWORD_PTR <= ip
                && ip
                    < (*fpoext.offset(i as isize))
                        .start
                        .wrapping_add((*fpoext.offset(i as isize)).func_size)
                        as DWORD_PTR
            {
                WINE_TRACE!("\t%08x %08x %8x %8x %4x %4x %4x %08x %s\n", (*fpoext.offset(i as isize)).start, (*fpoext.offset(i as isize)).func_size, (*fpoext.offset(i as isize)).locals_size, (*fpoext.offset(i as isize)).params_size, (*fpoext.offset(i as isize)).maxstack_size, (*fpoext.offset(i as isize)).prolog_size as ::core::ffi::c_int, (*fpoext.offset(i as isize)).savedregs_size as ::core::ffi::c_int, (*fpoext.offset(i as isize)).flags, if (*fpoext.offset(i as isize)).str_offset < strsize as DWORD { wine_dbgstr_a( strbase .offset(12 as isize) .offset((*fpoext.offset(i as isize)).str_offset as isize), ) } else { b"<out of bounds>\0" as *const u8 as *const ::core::ffi::c_char });
                if (*fpoext.offset(i as isize)).str_offset < strsize as DWORD {
                    ret = pdb_parse_cmd_string(
                        csw,
                        fpoext.offset(i as isize) as *mut PDB_FPO_DATA,
                        strbase
                            .offset(12 as isize)
                            .offset((*fpoext.offset(i as isize)).str_offset as isize),
                        cpair,
                    );
                } else {
                    ret = FALSE;
                }
                break;
            } else {
                i = i.wrapping_add(1);
            }
        }
    } else {
        ret = FALSE;
    }
    pdb_free(fpoext as *mut ::core::ffi::c_void);
    pdb_free(strbase as *mut ::core::ffi::c_void);

    return ret;
}

unsafe extern "C" fn codeview_process_info(
    pcs: *const process,
    msc_dbg: *const msc_debug_info,
) -> BOOL {
    let signature: *const DWORD = (*msc_dbg).root as *const DWORD;
    let mut ret: BOOL = FALSE;
    let mut pdb_lookup: pdb_lookup = pdb_lookup {
        filename: core::ptr::null(),
        kind: PDB_JG,
        age: 0,
        timestamp: 0,
        guid: _GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        },
    };

    TRACE!("Processing signature %.4s\n", *signature);

    match *signature {
        CODEVIEW_NB09_SIG | CODEVIEW_NB11_SIG => {
            let cv: *const OMFSignature = (*msc_dbg).root as *const OMFSignature;
            let hdr: *const OMFDirHeader =
                (*msc_dbg).root.offset((*cv).filepos as isize) as *const OMFDirHeader;
            let mut ent: *const OMFDirEntry = core::ptr::null::<OMFDirEntry>();
            let mut prev: *const OMFDirEntry = core::ptr::null::<OMFDirEntry>();
            let mut next: *const OMFDirEntry = core::ptr::null::<OMFDirEntry>();
            let mut i: u32 = 0;

            codeview_init_basic_types((*msc_dbg).module);

            i = 0;
            while (i as DWORD) < (*hdr).cDir {
                ent = (hdr as *const BYTE)
                    .offset((*hdr).cbDirHeader as isize)
                    .offset(i.wrapping_mul((*hdr).cbDirEntry as u32) as isize)
                    as *const OMFDirEntry;
                if (*ent).SubSection as i32 == sstGlobalTypes as i32 {
                    let mut types: *const OMFGlobalTypes = core::ptr::null::<OMFGlobalTypes>();
                    let mut ctp: codeview_type_parse = codeview_type_parse {
                        module: core::ptr::null_mut::<module>(),
                        table: core::ptr::null::<BYTE>(),
                        offset: core::ptr::null::<DWORD>(),
                        num: 0,
                    };

                    types = (*msc_dbg).root.offset((*ent).lfo as isize) as *const OMFGlobalTypes;
                    ctp.module = (*msc_dbg).module;
                    ctp.offset = types.offset(1 as isize) as *const DWORD;
                    ctp.num = (*types).cTypes;
                    ctp.table = ctp.offset.offset((*types).cTypes as isize) as *const BYTE;

                    cv_current_module = (core::ptr::addr_of_mut!(cv_zmodules)
                        as *mut cv_defined_module)
                        .offset(0 as isize)
                        as *mut cv_defined_module;
                    if (*cv_current_module).allowed != 0 {
                        FIXME!("Already allowed??\n");
                    }
                    (*cv_current_module).allowed = TRUE;

                    codeview_parse_type_table(core::ptr::addr_of_mut!(ctp));
                    break;
                } else {
                    i = i.wrapping_add(1);
                }
            }

            ent = (hdr as *const BYTE).offset((*hdr).cbDirHeader as isize) as *const OMFDirEntry;
            i = 0;
            while (i as DWORD) < (*hdr).cDir {
                next = if i as DWORD == (*hdr).cDir.wrapping_sub(1) {
                    core::ptr::null::<OMFDirEntry>()
                } else {
                    (ent as *const BYTE).offset((*hdr).cbDirEntry as isize) as *const OMFDirEntry
                };
                prev = if i == 0 {
                    core::ptr::null::<OMFDirEntry>()
                } else {
                    (ent as *const BYTE).offset(-((*hdr).cbDirEntry as isize)) as *const OMFDirEntry
                };

                if (*ent).SubSection as i32 == sstAlignSym as i32 {
                    codeview_snarf(
                        msc_dbg,
                        (*msc_dbg).root.offset((*ent).lfo as isize),
                        core::mem::size_of::<DWORD>() as i32,
                        (*ent).cb as i32,
                        TRUE,
                    );

                    /*
                     * Check the next and previous entry.  If either is a
                     * sstSrcModule, it contains the line number info for
                     * this file.
                     *
                     * FIXME: This is not a general solution!
                     */
                    if !next.is_null()
                        && (*next).iMod as i32 == (*ent).iMod as i32
                        && (*next).SubSection as i32 == sstSrcModule as i32
                    {
                        codeview_snarf_linetab(
                            msc_dbg,
                            (*msc_dbg).root.offset((*next).lfo as isize),
                            (*next).cb as i32,
                            TRUE,
                        );
                    }

                    if !prev.is_null()
                        && (*prev).iMod as i32 == (*ent).iMod as i32
                        && (*prev).SubSection as i32 == sstSrcModule as i32
                    {
                        codeview_snarf_linetab(
                            msc_dbg,
                            (*msc_dbg).root.offset((*prev).lfo as isize),
                            (*prev).cb as i32,
                            TRUE,
                        );
                    }
                }
                i = i.wrapping_add(1);
                ent = next;
            }

            (*(*msc_dbg).module).module.SymType = SymCv;
            /* FIXME: we could have a finer grain here */
            (*(*msc_dbg).module).module.LineNumbers = TRUE;
            (*(*msc_dbg).module).module.GlobalSymbols = TRUE;
            (*(*msc_dbg).module).module.TypeInfo = TRUE;
            (*(*msc_dbg).module).module.SourceIndexed = TRUE;
            (*(*msc_dbg).module).module.Publics = TRUE;
            codeview_clear_type_table();
            ret = TRUE;
        }

        CODEVIEW_NB10_SIG => {
            let pdb: *const CODEVIEW_PDB_DATA =
                (*msc_dbg).root as *const CODEVIEW_PDB_DATA;
            pdb_lookup.filename =
                core::ptr::addr_of!((*pdb).name) as *const core::ffi::c_char;
            pdb_lookup.kind = PDB_JG;
            pdb_lookup.timestamp = (*pdb).timestamp;
            pdb_lookup.age = (*pdb).age;
            ret = pdb_process_file(pcs, msc_dbg, core::ptr::addr_of_mut!(pdb_lookup));
        }

        CODEVIEW_RSDS_SIG => {
            let rsds: *const OMFSignatureRSDS = (*msc_dbg).root as *const OMFSignatureRSDS;

            TRACE!(
                "Got RSDS type of PDB file: guid=%s age=%08x name=%s\n",
                wine_dbgstr_guid(core::ptr::addr_of!((*rsds).guid)),
                (*rsds).age,
                core::ptr::addr_of!((*rsds).name) as *const CHAR
            );

            pdb_lookup.filename =
                core::ptr::addr_of!((*rsds).name) as *const CHAR as *const core::ffi::c_char;
            pdb_lookup.kind = PDB_DS;
            pdb_lookup.guid = (*rsds).guid;
            pdb_lookup.age = (*rsds).age;
            ret = pdb_process_file(pcs, msc_dbg, core::ptr::addr_of_mut!(pdb_lookup));
        }

        _ => {
            ERR!(
                "Unknown CODEVIEW signature %08x in module %s\n",
                *signature,
                debugstr_w(
                    core::ptr::addr_of_mut!((*(*msc_dbg).module).module.ModuleName) as *mut WCHAR
                )
            );
        }
    }

    if ret != 0 {
        (*(*msc_dbg).module).module.CVSig = *signature;
        memcpy(
            core::ptr::addr_of_mut!((*(*msc_dbg).module).module.CVData) as *mut WCHAR
                as *mut core::ffi::c_void,
            (*msc_dbg).root as *const core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 780]>() as size_t,
        );
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn pe_load_debug_directory(pcs: *const process, module: *mut module, mapping: *const BYTE, sectp: *const IMAGE_SECTION_HEADER, nsect: DWORD, dbg: *const IMAGE_DEBUG_DIRECTORY, nDbg: ::core::ffi::c_int) -> BOOL {
    let mut ret: BOOL = FALSE;
    let mut i: ::core::ffi::c_int = 0;
    let mut msc_dbg: msc_debug_info = msc_debug_info {
        module: core::ptr::null_mut::<module>(),
        nsect: 0,
        sectp: core::ptr::null::<IMAGE_SECTION_HEADER>(),
        nomap: 0,
        omapp: core::ptr::null::<OMAP_DATA>(),
        root: core::ptr::null::<BYTE>(),
    };

    msc_dbg.module = module;
    msc_dbg.nsect = nsect as i32;
    msc_dbg.sectp = sectp;
    msc_dbg.nomap = 0;
    msc_dbg.omapp = core::ptr::null::<OMAP_DATA>();

    // msc.c:3406-3476: the whole parse runs under `__TRY ... __EXCEPT_PAGE_FAULT`, so a
    // debug directory whose PointerToRawData lies outside the mapping answers FALSE
    // (with the ERR) instead of faulting the process that called dbghelp.
    let guarded = ntdll_sys::seh::page_fault_try(|| {
        ret = FALSE;

        /* First, watch out for OMAP data */
        i = 0;
        while i < nDbg {
            if (*dbg.offset(i as isize)).Type == IMAGE_DEBUG_TYPE_OMAP_FROM_SRC {
                msc_dbg.nomap = ((*dbg.offset(i as isize)).SizeOfData as usize)
                    .wrapping_div(core::mem::size_of::<OMAP_DATA>() as usize)
                    as ::core::ffi::c_int as _;
                msc_dbg.omapp = mapping.offset((*dbg.offset(i as isize)).PointerToRawData as isize)
                    as *const OMAP_DATA;
                break;
            }
            i += 1;
        }

        'done: {
            /* Now, try to parse CodeView debug info */
            i = 0;
            while i < nDbg {
                if (*dbg.offset(i as isize)).Type == IMAGE_DEBUG_TYPE_CODEVIEW {
                    msc_dbg.root = mapping.offset((*dbg.offset(i as isize)).PointerToRawData as isize);
                    ret = codeview_process_info(pcs, &raw mut msc_dbg);
                    if ret != 0 {
                        break 'done;
                    }
                }
                i += 1;
            }

            /* If not found, try to parse COFF debug info */
            i = 0;
            while i < nDbg {
                if (*dbg.offset(i as isize)).Type == IMAGE_DEBUG_TYPE_COFF {
                    msc_dbg.root = mapping.offset((*dbg.offset(i as isize)).PointerToRawData as isize);
                    ret = coff_process_info(&raw mut msc_dbg);
                    if ret != 0 {
                        break 'done;
                    }
                }
                i += 1;
            }
        }

        /* FIXME: this should be supported... this is the debug information for
         * functions compiled without a frame pointer (FPO = frame pointer omission)
         * the associated data helps finding out the relevant information
         */
        i = 0;
        while i < nDbg {
            if (*dbg.offset(i as isize)).Type == IMAGE_DEBUG_TYPE_FPO {
                FIXME!("This guy has FPO information\n");
            }
            i += 1;
        }
        ret
    });
    match guarded {
        Some(r) => r,
        None => {
            ERR!("Got a page fault while loading symbols\n");
            FALSE
        }
    }
}

// msc.c:85-89 `struct pdb_module_info` (module-private, translated from its C definition).
#[repr(C)]
pub struct pdb_module_info {
    pub used_subfiles: u32,
    pub pdb_files: [pdb_file_info; CV_MAX_MODULES],
}
