// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::effect::get_parameter_by_name;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub component_size: ::core::ffi::c_uint,
    pub type_0: pres_value_type,
}

static mut pres_op_info: [op_info; 25] = unsafe {
    [
        op_info {
            opcode: 0 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"nop\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 0 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: None,
        },
        op_info {
            opcode: 0x100 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"mov\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_mov
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x101 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"neg\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_neg
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x103 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"rcp\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_rcp
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x104 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"frc\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_frc
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x105 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"exp\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_exp
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x106 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"log\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_log
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x107 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"rsq\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_rsq
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x108 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"sin\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_sin
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x109 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"cos\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_cos
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x10a as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"asin\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_asin
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x10b as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"acos\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_acos
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x10c as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"atan\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 1 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_atan
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x200 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"min\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_min
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x201 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"max\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_max
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x202 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"lt\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_lt
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x203 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"ge\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_ge
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x204 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"add\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_add
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x205 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"mul\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_mul
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x206 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"atan2\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_atan2
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x208 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"div\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_div
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x300 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"cmp\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 3 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_cmp
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x500 as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"dot\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            input_count: 2 as ::core::ffi::c_uint,
            func_all_comps: 1 as BOOL,
            func: Some(
                pres_dot
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x70e as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"d3ds_dotswiz\0\0\0\0",
            ),
            input_count: 6 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_dotswiz6
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
        op_info {
            opcode: 0x70e as ::core::ffi::c_uint,
            mnem: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"d3ds_dotswiz\0\0\0\0",
            ),
            input_count: 8 as ::core::ffi::c_uint,
            func_all_comps: 0 as BOOL,
            func: Some(
                pres_dotswiz8
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_double,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_double,
            ),
        },
    ]
};

static mut table_info: [C2RustUnnamed_19; 7] = [
    C2RustUnnamed_19 {
        component_size: ::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_uint,
        type_0: PRES_VT_DOUBLE,
    },
    C2RustUnnamed_19 {
        component_size: ::core::mem::size_of::<::core::ffi::c_float>() as ::core::ffi::c_uint,
        type_0: PRES_VT_FLOAT,
    },
    C2RustUnnamed_19 {
        component_size: ::core::mem::size_of::<::core::ffi::c_float>() as ::core::ffi::c_uint,
        type_0: PRES_VT_FLOAT,
    },
    C2RustUnnamed_19 {
        component_size: ::core::mem::size_of::<::core::ffi::c_float>() as ::core::ffi::c_uint,
        type_0: PRES_VT_FLOAT,
    },
    C2RustUnnamed_19 {
        component_size: ::core::mem::size_of::<BOOL>() as ::core::ffi::c_uint,
        type_0: PRES_VT_BOOL,
    },
    C2RustUnnamed_19 {
        component_size: ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        type_0: PRES_VT_INT,
    },
    C2RustUnnamed_19 {
        component_size: ::core::mem::size_of::<::core::ffi::c_float>() as ::core::ffi::c_uint,
        type_0: PRES_VT_FLOAT,
    },
];

static mut table_symbol: [*const ::core::ffi::c_char; 8] = [
    b"imm\0" as *const u8 as *const ::core::ffi::c_char,
    b"c\0" as *const u8 as *const ::core::ffi::c_char,
    b"v\0" as *const u8 as *const ::core::ffi::c_char,
    b"oc\0" as *const u8 as *const ::core::ffi::c_char,
    b"ob\0" as *const u8 as *const ::core::ffi::c_char,
    b"oi\0" as *const u8 as *const ::core::ffi::c_char,
    b"r\0" as *const u8 as *const ::core::ffi::c_char,
    b"(null)\0" as *const u8 as *const ::core::ffi::c_char,
];

static mut pres_regset2table: [pres_reg_tables; 4] = [
    PRES_REGTAB_OBCONST,
    PRES_REGTAB_OICONST,
    PRES_REGTAB_CONST,
    PRES_REGTAB_COUNT,
];

static mut shad_regset2table: [pres_reg_tables; 4] = [
    PRES_REGTAB_OBCONST,
    PRES_REGTAB_OICONST,
    PRES_REGTAB_OCONST,
    PRES_REGTAB_COUNT,
];

pub type pres_ops = i32;
pub const PRESHADER_OP_NOP: pres_ops = 0;
pub const PRESHADER_OP_MOV: pres_ops = 1;
pub const PRESHADER_OP_NEG: pres_ops = 2;
pub const PRESHADER_OP_RCP: pres_ops = 3;
pub const PRESHADER_OP_FRC: pres_ops = 4;
pub const PRESHADER_OP_EXP: pres_ops = 5;
pub const PRESHADER_OP_LOG: pres_ops = 6;
pub const PRESHADER_OP_RSQ: pres_ops = 7;
pub const PRESHADER_OP_SIN: pres_ops = 8;
pub const PRESHADER_OP_COS: pres_ops = 9;
pub const PRESHADER_OP_ASIN: pres_ops = 10;
pub const PRESHADER_OP_ACOS: pres_ops = 11;
pub const PRESHADER_OP_ATAN: pres_ops = 12;
pub const PRESHADER_OP_MIN: pres_ops = 13;
pub const PRESHADER_OP_MAX: pres_ops = 14;
pub const PRESHADER_OP_LT: pres_ops = 15;
pub const PRESHADER_OP_GE: pres_ops = 16;
pub const PRESHADER_OP_ADD: pres_ops = 17;
pub const PRESHADER_OP_MUL: pres_ops = 18;
pub const PRESHADER_OP_ATAN2: pres_ops = 19;
pub const PRESHADER_OP_DIV: pres_ops = 20;
pub const PRESHADER_OP_CMP: pres_ops = 21;
pub const PRESHADER_OP_DOT: pres_ops = 22;
pub const PRESHADER_OP_DOTSWIZ6: pres_ops = 23;
pub const PRESHADER_OP_DOTSWIZ8: pres_ops = 24;

pub type pres_op_func = Option<unsafe extern "C" fn(args: *mut f64, n: i32) -> f64>;

pub const PRES_OPCODE_MASK: u32 = 0x7ff00000;
pub const PRES_OPCODE_SHIFT: u32 = 20;
pub const PRES_SCALAR_FLAG: u32 = 0x80000000;
pub const PRES_NCOMP_MASK: u32 = 0x0000ffff;
pub const FOURCC_PRES: u32 = 0x53455250;
pub const FOURCC_CLIT: u32 = 0x54494c43;
pub const FOURCC_FXLC: u32 = 0x434c5846;
pub const FOURCC_PRSI: u32 = 0x49535250;
pub const PRES_SIGN: u32 = 0x46580000;

#[repr(C)]
pub struct op_info {
    pub opcode: u32,
    pub mnem: [core::ffi::c_char; 16],
    pub input_count: u32,
    pub func_all_comps: i32,
    pub func: pres_op_func,
}

pub type pres_value_type = i32;
pub const PRES_VT_FLOAT: pres_value_type = 0;
pub const PRES_VT_DOUBLE: pres_value_type = 1;
pub const PRES_VT_INT: pres_value_type = 2;
pub const PRES_VT_BOOL: pres_value_type = 3;
pub const PRES_VT_COUNT: pres_value_type = 4;

#[repr(C)]
pub struct d3dx_pres_reg {
    pub table: pres_reg_tables,
    pub offset: u32,
}

#[repr(C)]
pub struct d3dx_pres_operand {
    pub reg: d3dx_pres_reg,
    pub index_reg: d3dx_pres_reg,
}

pub const MAX_INPUTS_COUNT: usize = 8;

#[repr(C)]
pub struct d3dx_pres_ins {
    pub op: pres_ops,
    pub scalar_op: i32,
    pub component_count: u32,
    pub inputs: [d3dx_pres_operand; MAX_INPUTS_COUNT],
    pub output: d3dx_pres_operand,
}

#[repr(C)]
pub struct const_upload_info {
    pub transpose: i32,
    pub major: u32,
    pub minor: u32,
    pub major_stride: u32,
    pub major_count: u32,
    pub count: u32,
    pub minor_remainder: u32,
}

pub const PRES_BITMASK_BLOCK_SIZE: usize = (core::mem::size_of::<u32>() * 8);
pub const INITIAL_CONST_SET_SIZE: usize = 16;
pub const ARGS_ARRAY_SIZE: usize = 8;
unsafe extern "C" fn to_signed_nan(v: f64) -> f64 {
    let signed_nan = f64::from_bits(0xfff8000000000000);
    if isnan(v) != 0 { signed_nan } else { v }
}
unsafe extern "C" fn pres_mov(args: *mut f64, n: i32) -> f64 {
    *args.offset(0 as isize)
}
unsafe extern "C" fn pres_add(args: *mut f64, n: i32) -> f64 {
    let _ = n;
    *args.offset(0 as isize) + *args.offset(1 as isize)
}
unsafe extern "C" fn pres_mul(args: *mut f64, n: i32) -> f64 {
    *args.offset(0 as isize) * *args.offset(1 as isize)
}
unsafe extern "C" fn pres_dot(args: *mut f64, n: i32) -> f64 {
    let mut i: i32;
    let mut sum: f64;

    sum = 0.0;
    i = 0 as i32;
    while i < n {
        sum += *args.offset(i as isize) * *args.offset((i + n) as isize);
        i += 1;
    }
    sum
}
unsafe extern "C" fn pres_dotswiz6(args: *mut f64, n: i32) -> f64 {
    pres_dot(args, 3)
}
unsafe extern "C" fn pres_dotswiz8(args: *mut f64, n: i32) -> f64 {
    pres_dot(args, 4)
}
unsafe extern "C" fn pres_neg(args: *mut f64, n: i32) -> f64 {
    -*args.offset(0 as isize)
}
unsafe extern "C" fn pres_rcp(args: *mut f64, n: i32) -> f64 {
    1.0 / *args.offset(0 as isize)
}
unsafe extern "C" fn pres_lt(args: *mut f64, n: i32) -> f64 {
    if *args.offset(0 as isize) < *args.offset(1 as isize) {
        1.0
    } else {
        0.0
    }
}
unsafe extern "C" fn pres_ge(args: *mut f64, n: i32) -> f64 {
    if *args.offset(0 as isize) >= *args.offset(1 as isize) { 1.0 } else { 0.0 }
}
unsafe extern "C" fn pres_frc(args: *mut f64, n: i32) -> f64 {
    let _ = n;
    *args.add(0 as usize) - floor(*args.add(0 as usize))
}
unsafe extern "C" fn pres_min(args: *mut f64, n: i32) -> f64 {
    let _ = n;
    fmin(*args.offset(0 as isize), *args.offset(1 as isize))
}
unsafe extern "C" fn pres_max(args: *mut f64, n: i32) -> f64 {
    let _ = n;
    fmax(*args.offset(0 as isize), *args.offset(1 as isize))
}
unsafe extern "C" fn pres_cmp(args: *mut f64, n: i32) -> f64 {
    let _ = n;
    if *args.offset(0 as isize) >= 0.0 {
        *args.offset(1 as isize)
    } else {
        *args.offset(2 as isize)
    }
}
unsafe extern "C" fn pres_sin(args: *mut f64, n: i32) -> f64 {
    sin(*args.offset(0 as isize))
}
unsafe extern "C" fn pres_cos(args: *mut f64, n: i32) -> f64 {
    let _ = n;
    cos(*args.offset(0 as isize))
}
unsafe extern "C" fn pres_rsq(args: *mut f64, n: i32) -> f64 {
    let mut v: f64;
    v = fabs(*args.offset(0 as isize));
    if v == 0.0 {
        return INFINITY;
    } else {
        return 1.0 / sqrt(v);
    }
}
unsafe extern "C" fn pres_exp(args: *mut f64, n: i32) -> f64 {
    pow(2.0f64, *args.offset(0 as isize))
}
unsafe extern "C" fn pres_log(args: *mut f64, n: i32) -> f64 {
    let mut v: f64;
    v = fabs(*args.offset(0 as isize));
    if v == 0.0 {
        return 0.0;
    } else {
        return log2(v);
    }
}
unsafe extern "C" fn pres_asin(args: *mut f64, n: i32) -> f64 {
    to_signed_nan(asin(*args.offset(0 as isize)))
}
unsafe extern "C" fn pres_acos(args: *mut f64, n: i32) -> f64 {
    to_signed_nan(acos(*args.offset(0 as isize)))
}
unsafe extern "C" fn pres_atan(args: *mut f64, n: core::ffi::c_int) -> f64 {
    return atan(*args.offset(0 as isize));
}
unsafe extern "C" fn pres_atan2(args: *mut f64, n: i32) -> f64 {
    atan2(*args.offset(0 as isize), *args.offset(1 as isize))
}
unsafe extern "C" fn pres_div(args: *mut f64, n: i32) -> f64 {
    0.0f64
}
unsafe extern "C" fn table_type_from_param_type(type_0: D3DXPARAMETER_TYPE) -> pres_value_type {
    match type_0 {
        D3DXPT_FLOAT => return PRES_VT_FLOAT,
        D3DXPT_INT => return PRES_VT_INT,
        D3DXPT_BOOL => return PRES_VT_BOOL,
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"table_type_from_param_type\0" as *const u8
                        as *const ::core::ffi::c_char,
                    282 as ::core::ffi::c_int,
                    b"Unsupported type %u.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    type_0 as ::core::ffi::c_uint,
                );
            }
            return PRES_VT_COUNT;
        }
    }
}
unsafe extern "C" fn get_reg_offset(table: ::core::ffi::c_uint, offset: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    if table == PRES_REGTAB_OBCONST { offset } else { offset >> 2 }
}
unsafe extern "C" fn get_offset_reg(table: core::ffi::c_uint, reg_idx: core::ffi::c_uint) -> core::ffi::c_uint {
    if table == PRES_REGTAB_OBCONST {
        reg_idx
    } else {
        reg_idx << 2
    }
}
unsafe extern "C" fn get_reg_components(table: core::ffi::c_uint) -> core::ffi::c_uint {
    return get_offset_reg(table, 1);
}
unsafe extern "C" fn regstore_alloc_table(rs: *mut d3dx_regstore, table: core::ffi::c_uint) -> HRESULT {
    let mut size: core::ffi::c_uint = 0;
    size = get_offset_reg(table, (*rs).table_sizes[table as usize])
        .wrapping_mul(table_info[table as usize].component_size);
    if size != 0 {
        (*rs).tables[table as usize] = calloc(1 as _, size as _);
        if (*rs).tables[table as usize].is_null() {
            return E_OUTOFMEMORY;
        }
    }
    return D3D_OK;
}
unsafe extern "C" fn regstore_free_tables(rs: *mut d3dx_regstore) {
    let mut i: u32 = 0;
    while i < PRES_REGTAB_COUNT {
        free((*rs).tables[i as usize]);
        i += 1;
    }
}
unsafe extern "C" fn regstore_set_values(
    rs: *mut d3dx_regstore,
    table: u32,
    data: *const core::ffi::c_void,
    start_offset: u32,
    count: u32,
) {
    let mut dst: *mut BYTE = (*rs).tables[table as usize] as *mut BYTE;
    let src: *const BYTE = data as *const BYTE;
    let mut size: u32 = 0;
    dst = dst.offset(start_offset.wrapping_mul(table_info[table as usize].component_size) as isize);
    size = count.wrapping_mul(table_info[table as usize].component_size);
    let d = dst as usize;
    let s = src as usize;
    assert!((s < d && (size as usize) <= d - s) || (s > d && (size as usize) <= s - d));
    memcpy(dst as *mut core::ffi::c_void, src as *const core::ffi::c_void, size as usize);
}
unsafe extern "C" fn regstore_get_double(rs: *mut d3dx_regstore, table: ::core::ffi::c_uint, offset: ::core::ffi::c_uint) -> ::core::ffi::c_double {
    let mut p: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    p = ((*rs).tables[table as usize] as *mut BYTE).offset(
        table_info[table as usize].component_size.wrapping_mul(offset) as isize,
    );
    match table_info[table as usize].type_ as ::core::ffi::c_uint {
        PRES_VT_FLOAT => return *(p as *mut ::core::ffi::c_float) as ::core::ffi::c_double,
        PRES_VT_DOUBLE => return *(p as *mut ::core::ffi::c_double),
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"regstore_get_double\0" as *const u8 as *const ::core::ffi::c_char,
                    353 as ::core::ffi::c_int,
                    b"Unexpected preshader input from table %u.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    table,
                );
            }
            return NAN;
        }
    }
}
unsafe extern "C" fn regstore_set_double(rs: *mut d3dx_regstore, table: ::core::ffi::c_uint, offset: ::core::ffi::c_uint, v: ::core::ffi::c_double) {
    let mut p: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    p = ((*rs).tables[table as usize] as *mut BYTE).offset(
        table_info[table as usize]
            .component_size
            .wrapping_mul(offset) as isize,
    );
    match table_info[table as usize].type_ as ::core::ffi::c_uint {
        PRES_VT_FLOAT => {
            *(p as *mut ::core::ffi::c_float) = v as ::core::ffi::c_float;
        }
        PRES_VT_DOUBLE => {
            *(p as *mut ::core::ffi::c_double) = v;
        }
        PRES_VT_INT => {
            *(p as *mut ::core::ffi::c_int) = lrint(v) as ::core::ffi::c_int;
        }
        PRES_VT_BOOL => {
            *(p as *mut BOOL) = (v != 0.) as ::core::ffi::c_int as BOOL;
        }
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"regstore_set_double\0" as *const u8 as *const ::core::ffi::c_char,
                    370 as ::core::ffi::c_int,
                    b"Bad type %u.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    table_info[table as usize].type_ as ::core::ffi::c_uint,
                );
            }
        }
    }
}
unsafe extern "C" fn dump_bytecode(data: *mut core::ffi::c_void, mut size: core::ffi::c_uint) {
    let bytecode: *mut core::ffi::c_uint = data as *mut core::ffi::c_uint;
    let mut i: core::ffi::c_uint;
    let mut j: core::ffi::c_uint;
    let mut n: core::ffi::c_uint;
    size = size.wrapping_div(core::mem::size_of::<core::ffi::c_uint>() as core::ffi::c_uint);
    i = 0;
    while i < size {
        n = min(size.wrapping_sub(i), 8);
        j = 0;
        while j < n {
            if (*__wine_dbch___default).flags as core::ffi::c_int
                & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0"
                        as *const u8 as *const core::ffi::c_char,
                    b"dump_bytecode\0" as *const u8 as *const core::ffi::c_char,
                    386 as core::ffi::c_int,
                    b"0x%08x,\0" as *const u8 as *const core::ffi::c_char,
                    *bytecode.offset(i.wrapping_add(j) as isize),
                );
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(n);
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/directx/wine/d3dx9_36/preshader.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"dump_bytecode\0" as *const u8 as *const core::ffi::c_char,
                388 as core::ffi::c_int,
                b"\n\0" as *const u8 as *const core::ffi::c_char,
            );
        }
    }
}
unsafe extern "C" fn find_bytecode_comment(
    mut ptr: *mut core::ffi::c_uint,
    mut count: core::ffi::c_uint,
    mut fourcc: core::ffi::c_uint,
    mut size: *mut core::ffi::c_uint,
) -> *mut core::ffi::c_uint {
    while count > 2 && (*ptr & 0xffff) == 0xfffe
    {
        let mut section_size: core::ffi::c_uint;

        section_size = *ptr >> 16;
        if section_size == 0 || section_size.wrapping_add(1) > count {
            break;
        }
        if *ptr.offset(1) == fourcc {
            *size = section_size;
            return ptr.offset(2);
        }
        count = count.wrapping_sub(section_size.wrapping_add(1));
        ptr = ptr.offset(section_size.wrapping_add(1) as isize);
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn parse_pres_reg(mut ptr: *mut u32, reg: *mut d3dx_pres_reg) -> *mut u32 {
    static reg_table: [pres_reg_tables; 8] = [
        PRES_REGTAB_COUNT, PRES_REGTAB_IMMED, PRES_REGTAB_CONST, PRES_REGTAB_INPUT,
        PRES_REGTAB_OCONST, PRES_REGTAB_OBCONST, PRES_REGTAB_OICONST, PRES_REGTAB_TEMP,
    ];

    if *ptr as usize >= ARRAY_SIZE!(reg_table) as usize
        || reg_table[*ptr as usize] as u32 == PRES_REGTAB_COUNT as u32
    {
        return core::ptr::null_mut();
    }

    let fresh21 = ptr;
    ptr = ptr.add(1);
    (*reg).table = reg_table[*fresh21 as usize];
    let fresh22 = ptr;
    ptr = ptr.add(1);
    (*reg).offset = *fresh22;
    ptr
}
unsafe extern "C" fn parse_pres_arg(mut ptr: *mut u32, count: u32, opr: *mut d3dx_pres_operand) -> *mut u32 {
    if count < 3 || (*ptr != 0 && count < 5) {
        WARN!(b"Byte code buffer ends unexpectedly, count %u.\n\0".as_ptr() as PCHAR, count);
        return core::ptr::null_mut();
    }

    if *ptr != 0 {
        if *ptr != 1 {
            return core::ptr::null_mut();
        }
        ptr = parse_pres_reg(ptr.add(1 as usize), core::ptr::addr_of_mut!((*opr).index_reg));
        if ptr.is_null() {
            return core::ptr::null_mut();
        }
    } else {
        (*opr).index_reg.table = PRES_REGTAB_COUNT;
        ptr = ptr.add(1);
    }

    ptr = parse_pres_reg(ptr, core::ptr::addr_of_mut!((*opr).reg));

    if (*opr).reg.table as u32 == PRES_REGTAB_OBCONST as u32 {
        (*opr).reg.offset /= 4;
    }
    ptr
}
unsafe extern "C" fn parse_pres_ins(ptr: *mut u32, count: u32, ins: *mut d3dx_pres_ins) -> *mut u32 {
    let mut ptr = ptr;
    let mut count = count;
    let mut ins_code: u32;
    let mut ins_raw: u32;
    let mut input_count: u32;
    let mut i: u32;

    if count < 2 {
        WARN!(b"Byte code buffer ends unexpectedly.\n\0".as_ptr() as PCHAR);
        return core::ptr::null_mut();
    }

    ins_raw = *ptr;
    ptr = ptr.offset(1);
    ins_code = (ins_raw & PRES_OPCODE_MASK) >> PRES_OPCODE_SHIFT;
    (*ins).component_count = ins_raw & PRES_NCOMP_MASK;
    (*ins).scalar_op = ((ins_raw & PRES_SCALAR_FLAG) != 0) as BOOL;

    if (*ins).component_count < 1 || (*ins).component_count > 4 {
        return core::ptr::null_mut();
    }

    input_count = *ptr;
    ptr = ptr.offset(1);
    count = count.wrapping_sub(2);

    i = 0;
    while (i as usize) < (ARRAY_SIZE!(pres_op_info) as usize) {
        if ins_code == pres_op_info[i as usize].opcode && input_count == pres_op_info[i as usize].input_count {
            break;
        }
        i = i.wrapping_add(1);
    }
    if i as usize == (ARRAY_SIZE!(pres_op_info) as usize) {
        FIXME!(
            b"Unknown opcode %#x, input_count %u, raw %#x.\n\0".as_ptr() as PCHAR,
            ins_code,
            input_count,
            ins_raw,
        );
        return core::ptr::null_mut();
    }
    (*ins).op = i as pres_ops;

    if input_count as usize > (ARRAY_SIZE!((*ins).inputs) as usize) {
        FIXME!(
            b"Actual input args count %u exceeds inputs array size, instruction %s.\n\0".as_ptr() as PCHAR,
            input_count,
            pres_op_info[i as usize].mnem.as_ptr(),
        );
        return core::ptr::null_mut();
    }

    i = 0;
    while i < input_count {
        let mut p: *mut u32;

        p = parse_pres_arg(ptr, count, core::ptr::addr_of_mut!((*ins).inputs[i as usize]));
        if p.is_null() {
            return core::ptr::null_mut();
        }
        count = count.wrapping_sub(p.offset_from(ptr) as u32);
        ptr = p;
        i = i.wrapping_add(1);
    }

    ptr = parse_pres_arg(ptr, count, core::ptr::addr_of_mut!((*ins).output));
    if (*ins).output.index_reg.table as u32 != PRES_REGTAB_COUNT as u32 {
        FIXME!(b"Relative addressing in output register not supported.\n\0".as_ptr() as PCHAR);
        return core::ptr::null_mut();
    }

    if get_reg_offset(
        (*ins).output.reg.table as u32,
        (*ins).output.reg.offset.wrapping_add(
            if pres_op_info[(*ins).op as usize].func_all_comps != 0 {
                0
            } else {
                (*ins).component_count.wrapping_sub(1)
            },
        ),
    ) != get_reg_offset((*ins).output.reg.table as u32, (*ins).output.reg.offset)
    {
        FIXME!(b"Instructions outputting multiple registers are not supported.\n\0".as_ptr() as PCHAR);
        return core::ptr::null_mut();
    }

    ptr
}
unsafe extern "C" fn get_ctab_constant_desc(
    ctab: *mut ID3DXConstantTable,
    hc: D3DXHANDLE,
    desc: *mut D3DXCONSTANT_DESC,
    constantinfo_reserved: *mut WORD,
) -> HRESULT {
    let constant: *const ctab_constant = d3dx_shader_get_ctab_constant(ctab, hc);

    if constant.is_null() {
        if !constantinfo_reserved.is_null() {
            *constantinfo_reserved = 0;
        }
        return D3DERR_INVALIDCALL;
    }
    *desc = (*constant).desc;
    if !constantinfo_reserved.is_null() {
        *constantinfo_reserved = (*constant).constantinfo_reserved;
    }
    return D3D_OK;
}
unsafe extern "C" fn get_const_upload_info(const_set: *mut d3dx_const_param_eval_output, info: *mut const_upload_info) {
    let param: *mut d3dx_parameter = (*const_set).param;
    let table: ::core::ffi::c_uint = (*const_set).table as ::core::ffi::c_uint;
    (*info).transpose = (((*const_set).constant_class as ::core::ffi::c_uint == D3DXPC_MATRIX_COLUMNS as ::core::ffi::c_uint
        && (*param).class as ::core::ffi::c_uint == D3DXPC_MATRIX_ROWS as ::core::ffi::c_uint)
        || ((*param).class as ::core::ffi::c_uint == D3DXPC_MATRIX_COLUMNS as ::core::ffi::c_uint
            && (*const_set).constant_class as ::core::ffi::c_uint == D3DXPC_MATRIX_ROWS as ::core::ffi::c_uint)) as ::core::ffi::c_int as BOOL;
    if (*const_set).constant_class as ::core::ffi::c_uint == D3DXPC_MATRIX_COLUMNS as ::core::ffi::c_uint {
        (*info).major = (*param).columns;
        (*info).minor = (*param).rows;
    } else {
        (*info).major = (*param).rows;
        (*info).minor = (*param).columns;
    }

    if get_reg_components(table) == 1 as ::core::ffi::c_uint {
        let const_length: ::core::ffi::c_uint = get_offset_reg(table, (*const_set).register_count);
        (*info).major_stride = (*info).minor;
        (*info).major_count = const_length.wrapping_div((*info).major_stride);
        (*info).minor_remainder = const_length.wrapping_rem((*info).major_stride);
    } else {
        (*info).major_stride = get_reg_components(table);
        (*info).major_count = (*const_set).register_count;
        (*info).minor_remainder = 0 as ::core::ffi::c_uint;
    }
    (*info).count = (*info)
        .major_count
        .wrapping_mul((*info).minor)
        .wrapping_add((*info).minor_remainder);
}
unsafe extern "C" fn append_const_set(const_tab: *mut d3dx_const_tab, set: *mut d3dx_const_param_eval_output) -> HRESULT {
    if (*const_tab).const_set_count >= (*const_tab).const_set_size {
        let mut new_size: u32;
        let mut new_alloc: *mut d3dx_const_param_eval_output;

        if (*const_tab).const_set_size == 0 {
            new_size = (INITIAL_CONST_SET_SIZE as u32);
            new_alloc = malloc(core::mem::size_of::<d3dx_const_param_eval_output>().wrapping_mul(new_size as usize)) as *mut d3dx_const_param_eval_output;
            if new_alloc.is_null() {
                ERR!(b"Out of memory.\n\0".as_ptr() as PCHAR);
                return E_OUTOFMEMORY;
            }
        } else {
            new_size = (*const_tab).const_set_size.wrapping_mul(2);
            new_alloc = realloc((*const_tab).const_set as *mut core::ffi::c_void, core::mem::size_of::<d3dx_const_param_eval_output>().wrapping_mul(new_size as usize)) as *mut d3dx_const_param_eval_output;
            if new_alloc.is_null() {
                ERR!(b"Out of memory.\n\0".as_ptr() as PCHAR);
                return E_OUTOFMEMORY;
            }
        }
        (*const_tab).const_set = new_alloc;
        (*const_tab).const_set_size = new_size;
    }
    let fresh16 = (*const_tab).const_set_count;
    (*const_tab).const_set_count = (*const_tab).const_set_count.wrapping_add(1);
    *(*const_tab).const_set.offset(fresh16 as isize) = *set;
    return D3D_OK;
}
unsafe extern "C" fn append_pres_const_sets_for_shader_input(
    const_tab: *mut d3dx_const_tab,
    pres: *mut d3dx_preshader,
) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut const_set: d3dx_const_param_eval_output = core::mem::zeroed();
    while i < (*pres).ins_count {
        let ins: *const d3dx_pres_ins = (*pres).ins.offset(i as isize) as *mut d3dx_pres_ins;
        let reg: *const d3dx_pres_reg = &raw const (*ins).output.reg;
        if !((*reg).table as ::core::ffi::c_uint
            == PRES_REGTAB_TEMP as ::core::ffi::c_uint)
        {
            const_set.register_index =
                get_reg_offset((*reg).table as ::core::ffi::c_uint, (*reg).offset);
            const_set.register_count = 1 as ::core::ffi::c_uint;
            const_set.table = (*reg).table;
            const_set.constant_class = D3DXPC_FORCE_DWORD;
            const_set.element_count = 1 as ::core::ffi::c_uint;
            append_const_set(const_tab, &raw mut const_set);
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn compare_const_set(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let r1: *const d3dx_const_param_eval_output = a as *const d3dx_const_param_eval_output;
    let r2: *const d3dx_const_param_eval_output = b as *const d3dx_const_param_eval_output;
    if (*r1).table as core::ffi::c_uint != (*r2).table as core::ffi::c_uint {
        return ((*r1).table as core::ffi::c_uint).wrapping_sub((*r2).table as core::ffi::c_uint) as core::ffi::c_int;
    }
    return (*r1).register_index.wrapping_sub((*r2).register_index) as core::ffi::c_int;
}
unsafe extern "C" fn merge_const_set_entries(
    const_tab: *mut d3dx_const_tab,
    param: *mut d3dx_parameter,
    mut index: ::core::ffi::c_uint,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0;
    let start_index: ::core::ffi::c_uint = index;
    let mut current_data: *mut DWORD = ::core::ptr::null_mut::<DWORD>();
    let mut current_table: pres_reg_tables = PRES_REGTAB_IMMED;
    let mut current_start_offset: ::core::ffi::c_uint = 0;
    let mut element_count: ::core::ffi::c_uint = 0;
    let mut first_const: *mut d3dx_const_param_eval_output =
        ::core::ptr::null_mut::<d3dx_const_param_eval_output>();

    if (*const_tab).const_set_count == 0 {
        return D3D_OK;
    }

    while index < (*const_tab).const_set_count.wrapping_sub(1) {
        first_const = (*const_tab).const_set.offset(index as isize) as *mut d3dx_const_param_eval_output;
        current_data = (*(*first_const).param).data as *mut DWORD;
        current_table = (*first_const).table;
        current_start_offset = get_offset_reg(
            current_table as ::core::ffi::c_uint,
            (*first_const).register_index,
        );
        element_count = 0;

        i = index;
        while i < (*const_tab).const_set_count {
            let const_set: *mut d3dx_const_param_eval_output =
                (*const_tab).const_set.offset(i as isize) as *mut d3dx_const_param_eval_output;
            let count: ::core::ffi::c_uint = get_offset_reg(
                (*const_set).table as ::core::ffi::c_uint,
                (*const_set).register_count.wrapping_mul((*const_set).element_count),
            );
            let start_offset: ::core::ffi::c_uint = get_offset_reg(
                (*const_set).table as ::core::ffi::c_uint,
                (*const_set).register_index,
            );

            if !((*const_set).table as ::core::ffi::c_uint == current_table as ::core::ffi::c_uint
                && current_start_offset == start_offset
                && (*const_set).direct_copy == (*first_const).direct_copy
                && current_data == (*(*const_set).param).data as *mut DWORD
                && ((*const_set).direct_copy != 0
                    || ((*(*first_const).param).type_ as ::core::ffi::c_uint
                        == (*(*const_set).param).type_ as ::core::ffi::c_uint
                        && (*(*first_const).param).class as ::core::ffi::c_uint
                            == (*(*const_set).param).class as ::core::ffi::c_uint
                        && (*(*first_const).param).columns == (*(*const_set).param).columns
                        && (*(*first_const).param).rows == (*(*const_set).param).rows
                        && (*first_const).register_count == (*const_set).register_count
                        && (i == (*const_tab).const_set_count.wrapping_sub(1)
                            || (*(*first_const).param).element_count
                                == (*(*const_set).param).element_count))))
            {
                break;
            }

            current_start_offset = current_start_offset.wrapping_add(count);
            current_data = current_data.offset(
                (if (*const_set).direct_copy != 0 {
                    count
                } else {
                    (*(*const_set).param)
                        .rows
                        .wrapping_mul((*(*const_set).param).columns)
                        .wrapping_mul((*const_set).element_count)
                }) as isize,
            );
            element_count = element_count.wrapping_add((*const_set).element_count);
            i = i.wrapping_add(1);
        }

        if i > index.wrapping_add(1) {
            (*first_const).element_count = element_count;
            if (*first_const).direct_copy != 0 {
                (*first_const).element_count = 1;
                if index == start_index
                    && !((*param).type_ as ::core::ffi::c_uint
                        == D3DXPT_VOID as ::core::ffi::c_uint
                        && (*param).class as ::core::ffi::c_uint
                            == D3DXPC_STRUCT as ::core::ffi::c_uint)
                {
                    if table_type_from_param_type((*param).type_) as ::core::ffi::c_uint
                        == PRES_VT_COUNT as ::core::ffi::c_uint
                    {
                        return D3DERR_INVALIDCALL;
                    }
                    (*first_const).param = param;
                }
                (*first_const).register_count = get_reg_offset(
                    current_table as ::core::ffi::c_uint,
                    current_start_offset,
                )
                .wrapping_sub((*first_const).register_index);
            }
            memmove(
                (*const_tab)
                    .const_set
                    .offset(index.wrapping_add(1) as isize)
                    as *mut d3dx_const_param_eval_output as *mut ::core::ffi::c_void,
                (*const_tab).const_set.offset(i as isize) as *mut d3dx_const_param_eval_output
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<d3dx_const_param_eval_output>() as size_t)
                    .wrapping_mul((*const_tab).const_set_count.wrapping_sub(i) as size_t),
            );
            (*const_tab).const_set_count = (*const_tab).const_set_count.wrapping_sub(
                i.wrapping_sub(index).wrapping_sub(1),
            );
        }

        index = i;
    }

    D3D_OK
}
unsafe extern "C" fn init_set_constants_param(
    const_tab: *mut d3dx_const_tab,
    ctab: *mut ID3DXConstantTable,
    hc: D3DXHANDLE,
    param: *mut d3dx_parameter,
) -> HRESULT {
    let mut desc: D3DXCONSTANT_DESC = core::mem::zeroed();
    let mut const_count: core::ffi::c_uint = 0;
    let mut param_count: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut get_element: BOOL = 0;
    let mut const_set: d3dx_const_param_eval_output = core::mem::zeroed();
    let mut info: const_upload_info = core::mem::zeroed();
    let mut table_type: pres_value_type = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if (get_ctab_constant_desc(ctab, hc, &mut desc, core::ptr::null_mut())) < 0 {
        return D3DERR_INVALIDCALL;
    }

    if (*param).element_count != 0 {
        param_count = (*param).element_count;
        const_count = desc.Elements;
        get_element = (TRUE) as BOOL;
    } else {
        if desc.Elements > 1 {
            return D3DERR_INVALIDCALL;
        }
        param_count = (*param).member_count;
        const_count = desc.StructMembers;
        get_element = (FALSE) as BOOL;
    }
    if const_count != param_count {
        return D3DERR_INVALIDCALL;
    }
    if const_count != 0 {
        let mut ret: HRESULT = D3D_OK;
        let mut hc_element: D3DXHANDLE = core::ptr::null_mut();
        let index: core::ffi::c_uint = (*const_tab).const_set_count;

        i = 0;
        while i < const_count {
            if get_element != 0 {
                hc_element = ID3DXConstantTable_GetConstantElement(ctab, hc, i);
            } else {
                hc_element = ID3DXConstantTable_GetConstant(ctab, hc, i);
            }
            if hc_element.is_null() {
                hr = D3DERR_INVALIDCALL;
            } else {
                hr = init_set_constants_param(
                    const_tab,
                    ctab,
                    hc_element,
                    (*param).members.offset(i as isize) as *mut d3dx_parameter,
                );
            }
            if hr < 0 {
                ret = hr;
            }
            i += 1;
        }
        if ret < 0 {
            return ret;
        }
        return merge_const_set_entries(const_tab, param, index);
    }

    const_set.element_count = 1;
    const_set.param = param;
    const_set.constant_class = desc.Class;
    if (desc.RegisterSet as usize) >= (ARRAY_SIZE!(shad_regset2table) as usize) {
        return D3DERR_INVALIDCALL;
    }
    const_set.register_index = desc.RegisterIndex;
    const_set.table = (*((*const_tab).regset2table).add(desc.RegisterSet as usize));
    if (const_set.table as core::ffi::c_uint) >= PRES_REGTAB_COUNT {
        ERR!(b"Unexpected register set %u.\n\0".as_ptr() as PCHAR, desc.RegisterSet);
        return D3DERR_INVALIDCALL;
    }
    assert!(table_info[const_set.table as usize].component_size == core::mem::size_of::<core::ffi::c_uint>() as core::ffi::c_uint);
    assert!((*param).bytes / ((*param).rows * (*param).columns) == core::mem::size_of::<core::ffi::c_uint>() as core::ffi::c_uint);
    const_set.register_count = desc.RegisterCount;
    table_type = table_info[const_set.table as usize].type_;
    get_const_upload_info(&mut const_set, &mut info);
    if info.count == 0 {
        return D3D_OK;
    }

    if table_type_from_param_type((*param).type_) == PRES_VT_COUNT {
        return D3DERR_INVALIDCALL;
    }

    const_set.direct_copy = (table_type_from_param_type((*param).type_) == table_type
        && info.transpose == 0
        && info.minor == info.major_stride
        && info.count == get_offset_reg(const_set.table as core::ffi::c_uint, const_set.register_count)
        && (info.count as usize) * core::mem::size_of::<core::ffi::c_uint>() <= (*param).bytes as usize) as BOOL;
    if info.minor_remainder != 0 && const_set.direct_copy == 0 && info.transpose == 0 {
        FIXME!(
            b"Incomplete last row for not transposed matrix which cannot be directly copied, parameter %s.\n\0".as_ptr() as PCHAR,
            debugstr_a((*param).name),
        );
    }

    if info.major_count > info.major
        || (info.major_count == info.major && info.minor_remainder != 0)
    {
        WARN!(b"Constant dimensions exceed parameter size.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    hr = append_const_set(const_tab, &mut const_set);
    if hr < 0 {
        return hr;
    }

    return D3D_OK;
}
unsafe extern "C" fn get_constants_desc(
    byte_code: *mut ::core::ffi::c_uint,
    out: *mut d3dx_const_tab,
    parameters: *mut d3dx_parameters_store,
    skip_constants: *mut *const ::core::ffi::c_char,
    skip_constants_count: ::core::ffi::c_uint,
    pres: *mut d3dx_preshader,
) -> HRESULT {
    let mut ctab: *mut ID3DXConstantTable = core::ptr::null_mut();
    let mut cdesc: *mut D3DXCONSTANT_DESC = core::ptr::null_mut();
    let mut inputs_param: *mut *mut d3dx_parameter = core::ptr::null_mut();
    let mut desc: D3DXCONSTANTTABLE_DESC = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut hc: D3DXHANDLE = core::ptr::null();
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;

    hr = D3DXGetShaderConstantTable(byte_code as *mut DWORD, &mut ctab);
    if hr < 0 || ctab.is_null() {
        TRACE!(b"Could not get CTAB data, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        return D3D_OK;
    }

    'cleanup: {
        hr = ID3DXConstantTable_GetDesc(ctab, &mut desc);
        if hr < 0 {
            FIXME!(b"Could not get CTAB desc, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
            break 'cleanup;
        }

        cdesc = malloc(
            core::mem::size_of::<D3DXCONSTANT_DESC>().wrapping_mul(desc.Constants as usize),
        ) as *mut D3DXCONSTANT_DESC;
        (*out).inputs = cdesc;
        inputs_param = malloc(
            core::mem::size_of::<*mut d3dx_parameter>().wrapping_mul(desc.Constants as usize),
        ) as *mut *mut d3dx_parameter;
        (*out).inputs_param = inputs_param;
        if cdesc.is_null() || inputs_param.is_null() {
            hr = E_OUTOFMEMORY;
            break 'cleanup;
        }

        i = 0;
        while i < desc.Constants {
            'item: {
                let index: ::core::ffi::c_uint = (*out).input_count;
                let mut constantinfo_reserved: WORD = 0;

                hc = ID3DXConstantTable_GetConstant(ctab, core::ptr::null(), i);
                if hc.is_null() {
                    FIXME!(b"Null constant handle.\n\0".as_ptr() as PCHAR);
                    break 'cleanup;
                }
                hr = get_ctab_constant_desc(
                    ctab,
                    hc,
                    cdesc.offset(index as isize),
                    &mut constantinfo_reserved,
                );
                if hr < 0 {
                    break 'cleanup;
                }

                *inputs_param.offset(index as isize) = get_parameter_by_name(
                    parameters,
                    core::ptr::null_mut(),
                    (*cdesc.offset(index as isize)).Name,
                );
                if (*inputs_param.offset(index as isize)).is_null() {
                    WARN!(
                        b"Could not find parameter %s in effect.\n\0".as_ptr() as PCHAR,
                        (*cdesc.offset(index as isize)).Name,
                    );
                    break 'item;
                }

                if (*cdesc.offset(index as isize)).Class as ::core::ffi::c_uint
                    == D3DXPC_OBJECT
                {
                    TRACE!(
                        b"Object %s, parameter %p.\n\0".as_ptr() as PCHAR,
                        (*cdesc.offset(index as isize)).Name,
                        *inputs_param.offset(index as isize),
                    );
                    if (*cdesc.offset(index as isize)).RegisterSet as ::core::ffi::c_uint
                        != D3DXRS_SAMPLER
                        || (**inputs_param.offset(index as isize)).class as ::core::ffi::c_uint
                            != D3DXPC_OBJECT
                        || is_param_type_sampler((**inputs_param.offset(index as isize)).type_)
                            == 0
                    {
                        WARN!(
                            b"Unexpected object type, constant %s.\n\0".as_ptr() as PCHAR,
                            debugstr_a((*cdesc.offset(index as isize)).Name),
                        );
                        hr = D3DERR_INVALIDCALL;
                        break 'cleanup;
                    } else if max(
                        (**inputs_param.offset(index as isize)).element_count,
                        1,
                    ) < (*cdesc.offset(index as isize)).RegisterCount
                    {
                        WARN!(
                            b"Register count exceeds parameter size, constant %s.\n\0".as_ptr()
                                as PCHAR,
                            debugstr_a((*cdesc.offset(index as isize)).Name),
                        );
                        hr = D3DERR_INVALIDCALL;
                        break 'cleanup;
                    }
                }

                if is_top_level_parameter(*inputs_param.offset(index as isize)) == 0 {
                    WARN!(
                        b"Expected top level parameter '%s'.\n\0".as_ptr() as PCHAR,
                        debugstr_a((*cdesc.offset(index as isize)).Name),
                    );
                    hr = E_FAIL;
                    break 'cleanup;
                }

                j = 0;
                while j < skip_constants_count {
                    if strcmp(
                        (*cdesc.offset(index as isize)).Name,
                        *skip_constants.offset(j as isize),
                    ) == 0
                    {
                        if constantinfo_reserved == 0 {
                            WARN!(
                                b"skip_constants parameter %s is not register bound.\n\0"
                                    .as_ptr() as PCHAR,
                                (*cdesc.offset(index as isize)).Name,
                            );
                            hr = D3DERR_INVALIDCALL;
                            break 'cleanup;
                        }
                        TRACE!(
                            b"Skipping constant %s.\n\0".as_ptr() as PCHAR,
                            (*cdesc.offset(index as isize)).Name,
                        );
                        break;
                    }
                    j = j.wrapping_add(1);
                }
                if j < skip_constants_count {
                    break 'item;
                }

                (*out).input_count = (*out).input_count.wrapping_add(1);
                if (**inputs_param.offset(index as isize)).class as ::core::ffi::c_uint
                    == D3DXPC_OBJECT
                {
                    break 'item;
                }
                hr = init_set_constants_param(
                    out,
                    ctab,
                    hc,
                    *inputs_param.offset(index as isize),
                );
                if hr < 0 {
                    break 'cleanup;
                }
            }
            i = i.wrapping_add(1);
        }

        if !pres.is_null() {
            append_pres_const_sets_for_shader_input(out, pres);
        }
        if (*out).const_set_count != 0 {
            let mut new_alloc: *mut d3dx_const_param_eval_output;

            qsort(
                (*out).const_set as *mut ::core::ffi::c_void,
                (*out).const_set_count as usize,
                core::mem::size_of::<d3dx_const_param_eval_output>(),
                Some(
                    compare_const_set
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
            );

            let cs = (*out).const_set;
            i = 0;
            while i < (*out).const_set_count.wrapping_sub(1) {
                if (*cs.offset(i as isize)).constant_class as ::core::ffi::c_uint
                    == D3DXPC_FORCE_DWORD
                    && (*cs.offset(i.wrapping_add(1) as isize))
                        .constant_class as ::core::ffi::c_uint
                        == D3DXPC_FORCE_DWORD
                    && (*cs.offset(i as isize)).table
                        == (*cs.offset(i.wrapping_add(1) as isize)).table
                    && (*cs.offset(i as isize))
                        .register_index
                        .wrapping_add((*cs.offset(i as isize)).register_count)
                        >= (*cs.offset(i.wrapping_add(1) as isize))
                            .register_index
                {
                    assert!(
                        (*cs.offset(i as isize))
                            .register_index
                            .wrapping_add((*cs.offset(i as isize)).register_count)
                            <= (*cs.offset(i.wrapping_add(1) as isize))
                                .register_index
                                .wrapping_add(1),
                    );
                    (*cs.offset(i as isize)).register_count =
                        (*cs.offset(i.wrapping_add(1) as isize))
                            .register_index
                            .wrapping_add(1)
                            .wrapping_sub((*cs.offset(i as isize)).register_index);
                    memmove(
                        cs.offset(i.wrapping_add(1) as isize)
                            as *mut ::core::ffi::c_void,
                        cs.offset(i.wrapping_add(2) as isize)
                            as *const ::core::ffi::c_void,
                        core::mem::size_of::<d3dx_const_param_eval_output>().wrapping_mul(
                            (*out)
                                .const_set_count
                                .wrapping_sub(i)
                                .wrapping_sub(2)
                                as usize,
                        ),
                    );
                    (*out).const_set_count = (*out).const_set_count.wrapping_sub(1);
                } else {
                    i = i.wrapping_add(1);
                }
            }

            new_alloc = realloc(
                (*out).const_set as *mut ::core::ffi::c_void,
                core::mem::size_of::<d3dx_const_param_eval_output>()
                    .wrapping_mul((*out).const_set_count as usize),
            ) as *mut d3dx_const_param_eval_output;
            if !new_alloc.is_null() {
                (*out).const_set = new_alloc;
                (*out).const_set_size = (*out).const_set_count;
            } else {
                WARN!(b"Out of memory.\n\0".as_ptr() as PCHAR);
            }
        }
    }

    ID3DXConstantTable_Release(ctab);
    hr
}
unsafe extern "C" fn update_table_size(table_sizes: *mut u32, table: u32, max_register: u32) {
    if table < PRES_REGTAB_COUNT {
        *table_sizes.add(table as usize) = max(*table_sizes.add(table as usize), max_register.wrapping_add(1));
    }
}
unsafe extern "C" fn update_table_sizes_consts(table_sizes: *mut u32, ctab: *mut d3dx_const_tab) {
    let mut i: u32;
    let mut table: u32;
    let mut max_register: u32;

    i = 0;
    while i < (*ctab).input_count {
        if (*(*ctab).inputs.add(i as usize)).RegisterCount == 0 {
            i = i.wrapping_add(1);
            continue;
        }
        max_register = (*(*ctab).inputs.add(i as usize))
            .RegisterIndex
            .wrapping_add((*(*ctab).inputs.add(i as usize)).RegisterCount)
            .wrapping_sub(1);
        table = *(*ctab)
            .regset2table
            .add((*(*ctab).inputs.add(i as usize)).RegisterSet as usize) as u32;
        update_table_size(table_sizes, table, max_register);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn dump_arg(rs: *mut d3dx_regstore, arg: *const d3dx_pres_operand, component_count: ::core::ffi::c_int) {
    static mut xyzw_str: *const ::core::ffi::c_char = b"xyzw\0".as_ptr() as *const ::core::ffi::c_char;
    let mut i: ::core::ffi::c_uint = 0;
    let mut table: ::core::ffi::c_uint = 0;
    let mut reg_offset: ::core::ffi::c_uint = 0;

    table = (*arg).reg.table as ::core::ffi::c_uint;
    if table == PRES_REGTAB_IMMED && (*arg).index_reg.table as ::core::ffi::c_uint == PRES_REGTAB_COUNT {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/directx/wine/d3dx9_36/preshader.c\0".as_ptr() as *const ::core::ffi::c_char,
                b"dump_arg\0".as_ptr() as *const ::core::ffi::c_char,
                1026 as ::core::ffi::c_int,
                b"(\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        i = 0 as ::core::ffi::c_uint;
        while i < component_count as ::core::ffi::c_uint {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0".as_ptr() as *const ::core::ffi::c_char,
                    b"dump_arg\0".as_ptr() as *const ::core::ffi::c_char,
                    1029 as ::core::ffi::c_int,
                    if i < (component_count - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint {
                        b"%.16e, \0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"%.16e\0".as_ptr() as *const ::core::ffi::c_char
                    },
                    *((*rs).tables[PRES_REGTAB_IMMED as usize] as *mut ::core::ffi::c_double)
                        .offset((*arg).reg.offset.wrapping_add(i) as isize),
                );
            }
            i = i.wrapping_add(1);
        }
        if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/directx/wine/d3dx9_36/preshader.c\0".as_ptr() as *const ::core::ffi::c_char,
                b"dump_arg\0".as_ptr() as *const ::core::ffi::c_char,
                1030 as ::core::ffi::c_int,
                b")\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    } else {
        reg_offset = get_reg_offset(table, (*arg).reg.offset);

        if (*arg).index_reg.table as ::core::ffi::c_uint == PRES_REGTAB_COUNT {
            if table == PRES_REGTAB_INPUT && reg_offset < 2 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
                    let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_2: __wine_debug_class = __WINE_DBCL_TRACE;
                    ros_dbg_log(
                        __dbcl_2,
                        __dbch_2,
                        b"dll/directx/wine/d3dx9_36/preshader.c\0".as_ptr() as *const ::core::ffi::c_char,
                        b"dump_arg\0".as_ptr() as *const ::core::ffi::c_char,
                        1039 as ::core::ffi::c_int,
                        b"%s%s.\0".as_ptr() as *const ::core::ffi::c_char,
                        table_symbol[table as usize],
                        if reg_offset != 0 {
                            b"PSize\0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"Pos\0".as_ptr() as *const ::core::ffi::c_char
                        },
                    );
                }
            } else if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
                let __dbch_3: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_3: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_3,
                    __dbch_3,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0".as_ptr() as *const ::core::ffi::c_char,
                    b"dump_arg\0".as_ptr() as *const ::core::ffi::c_char,
                    1041 as ::core::ffi::c_int,
                    b"%s%u.\0".as_ptr() as *const ::core::ffi::c_char,
                    table_symbol[table as usize],
                    reg_offset,
                );
            }
        } else {
            let mut index_reg: ::core::ffi::c_uint = 0;
            index_reg = get_reg_offset((*arg).index_reg.table as ::core::ffi::c_uint, (*arg).index_reg.offset);
            if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
                let __dbch_4: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_4: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_4,
                    __dbch_4,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0".as_ptr() as *const ::core::ffi::c_char,
                    b"dump_arg\0".as_ptr() as *const ::core::ffi::c_char,
                    1050 as ::core::ffi::c_int,
                    b"%s[%u + %s%u.%c].\0".as_ptr() as *const ::core::ffi::c_char,
                    table_symbol[table as usize],
                    reg_offset,
                    table_symbol[(*arg).index_reg.table as usize],
                    index_reg,
                    *xyzw_str.offset(
                        (*arg).index_reg.offset.wrapping_sub(get_offset_reg((*arg).index_reg.table as ::core::ffi::c_uint, index_reg)) as isize,
                    ) as ::core::ffi::c_int,
                );
            }
        }

        i = 0 as ::core::ffi::c_uint;
        while i < component_count as ::core::ffi::c_uint {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
                let __dbch_5: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_5: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_5,
                    __dbch_5,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0".as_ptr() as *const ::core::ffi::c_char,
                    b"dump_arg\0".as_ptr() as *const ::core::ffi::c_char,
                    1053 as ::core::ffi::c_int,
                    b"%c\0".as_ptr() as *const ::core::ffi::c_char,
                    *xyzw_str.offset(
                        (*arg).reg.offset.wrapping_add(i).wrapping_rem(4 as ::core::ffi::c_uint) as isize,
                    ) as ::core::ffi::c_int,
                );
            }
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn dump_registers(ctab: *mut d3dx_const_tab) {
    let mut table: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*ctab).input_count {
        table = *(*ctab)
            .regset2table
            .offset((*(*ctab).inputs.offset(i as isize)).RegisterSet as isize)
            as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn dump_ins(rs: *mut d3dx_regstore, ins: *const d3dx_pres_ins) {
    let mut i: ::core::ffi::c_uint = 0;
    dump_arg(
        rs,
        &raw const (*ins).output,
        (if pres_op_info[(*ins).op as usize].func_all_comps != 0 {
            1
        } else {
            (*ins).component_count
        }) as ::core::ffi::c_int,
    );
    while i < pres_op_info[(*ins).op as usize].input_count {
        dump_arg(
            rs,
            (&raw const (*ins).inputs as *const d3dx_pres_operand).offset(i as isize),
            (if (*ins).scalar_op != 0 && i == 0 {
                1
            } else {
                (*ins).component_count
            }) as ::core::ffi::c_int,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn dump_preshader(pres: *mut d3dx_preshader) {
    macro_rules! TRACE {
        ($line:expr, $fmt:expr $(, $arg:expr)*) => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"dump_preshader\0" as *const u8 as *const ::core::ffi::c_char,
                    $line as ::core::ffi::c_int,
                    $fmt $(, $arg)*
                );
            }
        };
    }

    let mut i: ::core::ffi::c_uint = 0;
    let mut immediate_count: ::core::ffi::c_uint = (*pres).regs.table_sizes
        [PRES_REGTAB_IMMED as usize]
        .wrapping_mul(4 as ::core::ffi::c_uint);
    let immediates: *const ::core::ffi::c_double = (*pres).regs.tables
        [PRES_REGTAB_IMMED as usize]
        as *const ::core::ffi::c_double;

    if immediate_count != 0 {
        TRACE!(1089, b"// Immediates:\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < immediate_count {
        if i.wrapping_rem(4 as ::core::ffi::c_uint) == 0 {
            TRACE!(1093, b"// \0" as *const u8 as *const ::core::ffi::c_char);
        }
        TRACE!(
            1094,
            b"%.8e\0" as *const u8 as *const ::core::ffi::c_char,
            *immediates.offset(i as isize)
        );
        if i.wrapping_rem(4 as ::core::ffi::c_uint)
            == 3 as ::core::ffi::c_uint
        {
            TRACE!(1096, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        } else {
            TRACE!(1098, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }

    TRACE!(1100, b"// Preshader registers:\n\0" as *const u8 as *const ::core::ffi::c_char);
    dump_registers(&raw mut (*pres).inputs);
    TRACE!(1102, b"preshader\n\0" as *const u8 as *const ::core::ffi::c_char);

    i = 0 as ::core::ffi::c_uint;
    while i < (*pres).ins_count {
        dump_ins(
            &raw mut (*pres).regs,
            (*pres).ins.offset(i as isize) as *mut d3dx_pres_ins,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn parse_preshader(
    pres: *mut d3dx_preshader,
    ptr: *mut ::core::ffi::c_uint,
    count: ::core::ffi::c_uint,
    parameters: *mut d3dx_parameters_store,
) -> HRESULT {
    let mut p: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut const_count: ::core::ffi::c_uint = 0;
    let mut magic: ::core::ffi::c_uint = 0;
    let mut dconst: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut hr: HRESULT = 0;
    let mut saved_word: ::core::ffi::c_uint = 0;
    let mut section_size: ::core::ffi::c_uint = 0;

    magic = *ptr;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/preshader.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
            1119 as ::core::ffi::c_int,
            b"Preshader version %#x.\n\0" as *const u8 as *const ::core::ffi::c_char,
            *ptr,
        );
    }

    if count == 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/directx/wine/d3dx9_36/preshader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
                1123 as ::core::ffi::c_int,
                b"Unexpected end of byte code buffer.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    p = find_bytecode_comment(
        ptr.offset(1 as isize),
        count.wrapping_sub(1),
        FOURCC_CLIT as ::core::ffi::c_uint,
        &raw mut section_size,
    );
    if !p.is_null() {
        let fresh17 = p;
        p = p.offset(1);
        const_count = *fresh17;
        if const_count as usize
            > ((section_size.wrapping_sub(1)) as usize).wrapping_div(
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_uint>() as usize),
            )
        {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_WARN;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/directx/wine/d3dx9_36/preshader.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
                    1133 as ::core::ffi::c_int,
                    b"Byte code buffer ends unexpectedly.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return D3DXERR_INVALIDDATA as HRESULT;
        }
        dconst = p as *mut ::core::ffi::c_double;
    } else {
        const_count = 0 as ::core::ffi::c_uint;
        dconst = ::core::ptr::null_mut::<::core::ffi::c_double>();
    }

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_2: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_2,
            __dbch_2,
            b"dll/directx/wine/d3dx9_36/preshader.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
            1143 as ::core::ffi::c_int,
            b"%u double constants.\n\0" as *const u8 as *const ::core::ffi::c_char,
            const_count,
        );
    }

    p = find_bytecode_comment(
        ptr.offset(1 as isize),
        count.wrapping_sub(1),
        FOURCC_FXLC as ::core::ffi::c_uint,
        &raw mut section_size,
    );
    if p.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch_3: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_3: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_3,
                __dbch_3,
                b"dll/directx/wine/d3dx9_36/preshader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
                1148 as ::core::ffi::c_int,
                b"Could not find preshader code.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return D3D_OK as HRESULT;
    }
    let fresh18 = p;
    p = p.offset(1);
    (*pres).ins_count = *fresh18;
    section_size = section_size.wrapping_sub(1);
    if (*pres).ins_count as usize
        > (UINT_MAX as usize).wrapping_div(::core::mem::size_of::<d3dx_pres_ins>() as usize)
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch_4: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_4: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_4,
                __dbch_4,
                b"dll/directx/wine/d3dx9_36/preshader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
                1155 as ::core::ffi::c_int,
                b"Invalid instruction count %u.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*pres).ins_count,
            );
        }
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch_5: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_5: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_5,
            __dbch_5,
            b"dll/directx/wine/d3dx9_36/preshader.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
            1158 as ::core::ffi::c_int,
            b"%u instructions.\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*pres).ins_count,
        );
    }

    (*pres).ins = calloc(
        (*pres).ins_count as usize,
        ::core::mem::size_of::<d3dx_pres_ins>() as usize,
    ) as *mut d3dx_pres_ins;
    if (*pres).ins.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*pres).ins_count {
        let mut ptr_next: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();

        ptr_next = parse_pres_ins(
            p,
            section_size,
            (*pres).ins.offset(i as isize) as *mut d3dx_pres_ins,
        );
        if ptr_next.is_null() {
            return D3DXERR_INVALIDDATA as HRESULT;
        }
        section_size = (section_size as ::core::ffi::c_longlong
            - ptr_next.offset_from(p) as ::core::ffi::c_longlong)
            as ::core::ffi::c_uint;
        p = ptr_next;
        i = i.wrapping_add(1);
    }

    (*pres).inputs.regset2table = &raw const pres_regset2table as *const pres_reg_tables;

    saved_word = *ptr;
    *ptr = 0xfffe0000 as ::core::ffi::c_uint;
    hr = get_constants_desc(
        ptr,
        &raw mut (*pres).inputs,
        parameters,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        0 as ::core::ffi::c_uint,
        ::core::ptr::null_mut::<d3dx_preshader>(),
    );
    *ptr = saved_word;
    if hr < 0 as HRESULT {
        return hr;
    }

    if const_count.wrapping_rem(get_reg_components(
        PRES_REGTAB_IMMED as ::core::ffi::c_uint,
    )) != 0
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_6: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_6: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_6,
                __dbch_6,
                b"dll/directx/wine/d3dx9_36/preshader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
                1185 as ::core::ffi::c_int,
                b"const_count %u is not a multiple of %u.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                const_count,
                get_reg_components(PRES_REGTAB_IMMED as ::core::ffi::c_uint),
            );
        }
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    (*pres).regs.table_sizes[PRES_REGTAB_IMMED as usize] = get_reg_offset(
        PRES_REGTAB_IMMED as ::core::ffi::c_uint,
        const_count,
    );
    if magic == FOURCC_TX_1 as ::core::ffi::c_uint {
        (*pres).regs.table_sizes[PRES_REGTAB_INPUT as usize] =
            2 as ::core::ffi::c_uint;
    }

    update_table_sizes_consts(
        &raw mut (*pres).regs.table_sizes as *mut ::core::ffi::c_uint,
        &raw mut (*pres).inputs,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*pres).ins_count {
        j = 0 as ::core::ffi::c_uint;
        while j < pres_op_info[(*(*pres).ins.offset(i as isize)).op as usize].input_count {
            let mut table: pres_reg_tables = PRES_REGTAB_IMMED;
            let mut reg_idx: ::core::ffi::c_uint = 0;

            if (*(*pres).ins.offset(i as isize)).inputs[j as usize]
                .index_reg
                .table as ::core::ffi::c_uint
                == PRES_REGTAB_COUNT as ::core::ffi::c_uint
            {
                let mut last_component_index: ::core::ffi::c_uint =
                    if (*(*pres).ins.offset(i as isize)).scalar_op != 0 && j == 0 {
                        0 as ::core::ffi::c_uint
                    } else {
                        (*(*pres).ins.offset(i as isize))
                            .component_count
                            .wrapping_sub(1 as ::core::ffi::c_uint)
                    };

                table = (*(*pres).ins.offset(i as isize)).inputs[j as usize]
                    .reg
                    .table;
                reg_idx = get_reg_offset(
                    table as ::core::ffi::c_uint,
                    (*(*pres).ins.offset(i as isize)).inputs[j as usize]
                        .reg
                        .offset
                        .wrapping_add(last_component_index),
                );
            } else {
                table = (*(*pres).ins.offset(i as isize)).inputs[j as usize]
                    .index_reg
                    .table;
                reg_idx = get_reg_offset(
                    table as ::core::ffi::c_uint,
                    (*(*pres).ins.offset(i as isize)).inputs[j as usize]
                        .index_reg
                        .offset,
                );
            }
            if reg_idx >= (*pres).regs.table_sizes[table as usize] {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch_7: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_7: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl_7,
                        __dbch_7,
                        b"dll/directx/wine/d3dx9_36/preshader.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"parse_preshader\0" as *const u8 as *const ::core::ffi::c_char,
                        1218 as ::core::ffi::c_int,
                        b"Out of bounds register index, i %u, j %u, table %u, reg_idx %u, preshader parsing failed.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        i,
                        j,
                        table as ::core::ffi::c_uint,
                        reg_idx,
                    );
                }
                return D3DXERR_INVALIDDATA as HRESULT;
            }
            j = j.wrapping_add(1);
        }
        update_table_size(
            &raw mut (*pres).regs.table_sizes as *mut ::core::ffi::c_uint,
            (*(*pres).ins.offset(i as isize)).output.reg.table as ::core::ffi::c_uint,
            get_reg_offset(
                (*(*pres).ins.offset(i as isize)).output.reg.table as ::core::ffi::c_uint,
                (*(*pres).ins.offset(i as isize)).output.reg.offset,
            ),
        );
        i = i.wrapping_add(1);
    }

    if regstore_alloc_table(
        &raw mut (*pres).regs,
        PRES_REGTAB_IMMED as ::core::ffi::c_uint,
    ) < 0 as HRESULT
    {
        return E_OUTOFMEMORY as HRESULT;
    }
    regstore_set_values(
        &raw mut (*pres).regs,
        PRES_REGTAB_IMMED as ::core::ffi::c_uint,
        dconst as *const ::core::ffi::c_void,
        0 as ::core::ffi::c_uint,
        const_count,
    );

    return D3D_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_create_param_eval(
    parameters: *mut d3dx_parameters_store,
    byte_code: *mut core::ffi::c_void,
    byte_code_size: core::ffi::c_uint,
    type_: D3DXPARAMETER_TYPE,
    peval_out: *mut *mut d3dx_param_eval,
    version_counter: *mut ULONG64,
    skip_constants: *mut *const core::ffi::c_char,
    skip_constants_count: core::ffi::c_uint,
) -> HRESULT {
    let mut peval: *mut d3dx_param_eval = core::ptr::null_mut();
    let mut ptr: *mut core::ffi::c_uint = core::ptr::null_mut();
    let mut shader_ptr: *mut core::ffi::c_uint = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut shader: BOOL = 0;
    let mut count: core::ffi::c_uint;
    let mut pres_size: core::ffi::c_uint = 0;
    let mut ret: HRESULT = 0;

    count = byte_code_size / core::mem::size_of::<core::ffi::c_uint>() as core::ffi::c_uint;
    if byte_code.is_null() || count == 0 {
        *peval_out = core::ptr::null_mut();
        return D3D_OK;
    }

    'err_out: {
        peval = calloc(
            1,
            core::mem::size_of::<d3dx_param_eval>() as size_t,
        ) as *mut d3dx_param_eval;
        if peval.is_null() {
            ret = E_OUTOFMEMORY;
            break 'err_out;
        }
        (*peval).version_counter = version_counter;

        (*peval).param_type = type_;
        match type_ as core::ffi::c_uint {
            D3DXPT_VERTEXSHADER | D3DXPT_PIXELSHADER => {
                shader = TRUE as BOOL;
            }
            _ => {
                shader = FALSE as BOOL;
            }
        }
        (*peval).shader_inputs.regset2table =
            &raw const shad_regset2table as *const pres_reg_tables;

        ptr = byte_code as *mut core::ffi::c_uint;
        if shader != 0 {
            if (*ptr & 0xfffe0000) != 0xfffe0000 {
                ret = D3DXERR_INVALIDDATA;
                break 'err_out;
            }
            shader_ptr = ptr;
            ptr = find_bytecode_comment(
                ptr.add(1 as usize),
                count.wrapping_sub(1),
                FOURCC_PRES as core::ffi::c_uint,
                &raw mut pres_size,
            );
            if ptr.is_null() {
                TRACE!(b"No preshader found.\n\0".as_ptr() as PCHAR);
            }
        } else {
            pres_size = count;
        }

        if !ptr.is_null() && {
            ret = parse_preshader(&raw mut (*peval).pres, ptr, pres_size, parameters);
            ret < 0
        } {
            dump_bytecode(byte_code, byte_code_size);
            break 'err_out;
        }

        if shader != 0 {
            ret = get_constants_desc(
                shader_ptr,
                &raw mut (*peval).shader_inputs,
                parameters,
                skip_constants,
                skip_constants_count,
                &raw mut (*peval).pres,
            );
            if ret < 0 {
                break 'err_out;
            }
            update_table_sizes_consts(
                &raw mut (*peval).pres.regs.table_sizes as *mut core::ffi::c_uint,
                &raw mut (*peval).shader_inputs,
            );
        }

        i = PRES_REGTAB_FIRST_SHADER;
        while i < PRES_REGTAB_COUNT {
            ret = regstore_alloc_table(&raw mut (*peval).pres.regs, i);
            if ret < 0 {
                break 'err_out;
            }
            i = i.wrapping_add(1);
        }

        if ((TRACE_ON!(d3dx)) != 0) {
            dump_bytecode(byte_code, byte_code_size);
            dump_preshader(&raw mut (*peval).pres);
            if shader != 0 {
                dump_registers(&raw mut (*peval).shader_inputs);
            }
        }
        *peval_out = peval;
        return D3D_OK;
    }

    WARN!(b"Error creating parameter evaluator.\n\0".as_ptr() as PCHAR);
    if ((TRACE_ON!(d3dx)) != 0) {
        dump_bytecode(byte_code, byte_code_size);
    }

    d3dx_free_param_eval(peval);
    *peval_out = core::ptr::null_mut();
    return ret;
}
unsafe extern "C" fn d3dx_free_const_tab(ctab: *mut d3dx_const_tab) {
    free((*ctab).inputs as *mut core::ffi::c_void);
    free((*ctab).inputs_param as *mut core::ffi::c_void);
    free((*ctab).const_set as *mut core::ffi::c_void);
}
unsafe extern "C" fn d3dx_free_preshader(pres: *mut d3dx_preshader) {
    free((*pres).ins as *mut core::ffi::c_void);

    regstore_free_tables(core::ptr::addr_of_mut!((*pres).regs));
    d3dx_free_const_tab(core::ptr::addr_of_mut!((*pres).inputs));
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_free_param_eval(peval: *mut d3dx_param_eval) {
    if peval.is_null() {
        return;
    }
    d3dx_free_preshader(core::ptr::addr_of_mut!((*peval).pres));
    d3dx_free_const_tab(core::ptr::addr_of_mut!((*peval).shader_inputs));
    free(peval as *mut core::ffi::c_void);
}
unsafe extern "C" fn pres_int_from_float(out: *mut core::ffi::c_void, in_: *const core::ffi::c_void, count: core::ffi::c_uint) {
    let mut i: core::ffi::c_uint = 0;
    let in_float: *const core::ffi::c_float = in_ as *const core::ffi::c_float;
    let out_int: *mut core::ffi::c_int = out as *mut core::ffi::c_int;
    i = 0;
    while i < count {
        *out_int.offset(i as isize) = *in_float.offset(i as isize) as core::ffi::c_int;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_bool_from_value(out: *mut core::ffi::c_void, in_: *const core::ffi::c_void, count: core::ffi::c_uint) {
    let mut i: core::ffi::c_uint = 0;
    let in_dword: *const DWORD = in_ as *const DWORD;
    let out_bool: *mut BOOL = out as *mut BOOL;

    while i < count {
        *out_bool.add(i as usize) = (*in_dword.add(i as usize) != 0) as BOOL;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_float_from_int(out: *mut core::ffi::c_void, in_: *const core::ffi::c_void, count: core::ffi::c_uint) {
    let mut i: core::ffi::c_uint = 0;
    let in_int: *const core::ffi::c_int = in_ as *const core::ffi::c_int;
    let out_float: *mut core::ffi::c_float = out as *mut core::ffi::c_float;

    while i < count {
        *out_float.offset(i as isize) = *in_int.offset(i as isize) as core::ffi::c_float;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_float_from_bool(out: *mut core::ffi::c_void, in_: *const core::ffi::c_void, count: core::ffi::c_uint) {
    let mut i: core::ffi::c_uint = 0;
    let in_bool: *const BOOL = in_ as *const BOOL;
    let out_float: *mut f32 = out as *mut f32;

    while i < count {
        *out_float.add(i as usize) = if *in_bool.add(i as usize) != 0 { 1.0f32 } else { 0.0f32 };
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_int_from_bool(out: *mut core::ffi::c_void, in_0: *const core::ffi::c_void, count: core::ffi::c_uint) {
    let mut i: core::ffi::c_uint = 0;
    let in_bool: *const core::ffi::c_float = in_0 as *const core::ffi::c_float;
    let out_int: *mut core::ffi::c_int = out as *mut core::ffi::c_int;
    while i < count {
        *out_int.add(i as usize) = (*in_bool.add(i as usize) != 0.0) as core::ffi::c_int;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn regstore_set_data(rs: *mut d3dx_regstore, table: u32, offset: u32, in_: *const u32, count: u32, param_type: pres_value_type) {
    type conv_func = unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, u32);
    static SET_CONST_FUNCS: [[Option<conv_func>; (PRES_VT_COUNT as _)]; (PRES_VT_COUNT as _)] = [
        [
            None,
            None,
            Some(pres_int_from_float as conv_func),
            Some(pres_bool_from_value as conv_func),
        ],
        [None, None, None, None],
        [
            Some(pres_float_from_int as conv_func),
            None,
            None,
            Some(pres_bool_from_value as conv_func),
        ],
        [
            Some(pres_float_from_bool as conv_func),
            None,
            Some(pres_int_from_bool as conv_func),
            None,
        ],
    ];
    let table_type: pres_value_type = table_info[table as usize].type_;

    if param_type as core::ffi::c_uint == table_type as core::ffi::c_uint {
        regstore_set_values(rs, table, in_ as *const core::ffi::c_void, offset, count);
        return;
    }

    SET_CONST_FUNCS[param_type as usize][table_type as usize].unwrap_unchecked()(
        ((*rs).tables[table as usize] as *mut u32).offset(offset as isize) as *mut core::ffi::c_void,
        in_ as *const core::ffi::c_void,
        count,
    );
}
unsafe extern "C" fn set_constants_device(
    manager: *mut ID3DXEffectStateManager,
    device: *mut IDirect3DDevice9,
    type_: D3DXPARAMETER_TYPE,
    table: pres_reg_tables,
    ptr: *mut ::core::ffi::c_void,
    start: ::core::ffi::c_uint,
    count: ::core::ffi::c_uint,
) -> HRESULT {
    if type_ as ::core::ffi::c_uint == D3DXPT_VERTEXSHADER {
        match table as ::core::ffi::c_uint {
            PRES_REGTAB_OCONST => {
                return SET_D3D_STATE_(manager, device, SetVertexShaderConstantF, start, ptr, count);
            }
            PRES_REGTAB_OICONST => {
                return SET_D3D_STATE_(manager, device, SetVertexShaderConstantI, start, ptr, count);
            }
            PRES_REGTAB_OBCONST => {
                return SET_D3D_STATE_(manager, device, SetVertexShaderConstantB, start, ptr, count);
            }
            _ => {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/preshader.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"set_constants_device\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1456 as ::core::ffi::c_int,
                        b"Unexpected register table %u.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        table as ::core::ffi::c_uint,
                    );
                }
                return D3DERR_INVALIDCALL;
            }
        }
    } else if type_ as ::core::ffi::c_uint == D3DXPT_PIXELSHADER {
        match table as ::core::ffi::c_uint {
            PRES_REGTAB_OCONST => {
                return SET_D3D_STATE_(manager, device, SetPixelShaderConstantF, start, ptr, count);
            }
            PRES_REGTAB_OICONST => {
                return SET_D3D_STATE_(manager, device, SetPixelShaderConstantI, start, ptr, count);
            }
            PRES_REGTAB_OBCONST => {
                return SET_D3D_STATE_(manager, device, SetPixelShaderConstantB, start, ptr, count);
            }
            _ => {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl_0,
                        __dbch_0,
                        b"dll/directx/wine/d3dx9_36/preshader.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"set_constants_device\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1471 as ::core::ffi::c_int,
                        b"Unexpected register table %u.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        table as ::core::ffi::c_uint,
                    );
                }
                return D3DERR_INVALIDCALL;
            }
        }
    } else {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/directx/wine/d3dx9_36/preshader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"set_constants_device\0" as *const u8 as *const ::core::ffi::c_char,
                1477 as ::core::ffi::c_int,
                b"Unexpected parameter type %u.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                type_ as ::core::ffi::c_uint,
            );
        }
        return D3DERR_INVALIDCALL;
    }
}
unsafe extern "C" fn set_constants(rs: *mut d3dx_regstore, const_tab: *mut d3dx_const_tab, new_update_version: ULONG64, manager: *mut ID3DXEffectStateManager, device: *mut IDirect3DDevice9, type_0: D3DXPARAMETER_TYPE, device_update_all: BOOL, pres_dirty: BOOL) -> HRESULT {
    let mut const_idx: ::core::ffi::c_uint = 0;
    let mut current_start: ::core::ffi::c_uint = 0;
    let mut current_count: ::core::ffi::c_uint = 0;
    let mut current_table: pres_reg_tables = PRES_REGTAB_COUNT;
    let update_device: BOOL = (!manager.is_null() || !device.is_null()) as BOOL;
    let mut hr: HRESULT = 0;
    let mut result: HRESULT = D3D_OK;
    let update_version: ULONG64 = (*const_tab).update_version;

    const_idx = 0;
    while const_idx < (*const_tab).const_set_count {
        let const_set: *mut d3dx_const_param_eval_output =
            (*const_tab).const_set.offset(const_idx as isize) as *mut d3dx_const_param_eval_output;
        let table: pres_reg_tables = (*const_set).table;
        let param: *mut d3dx_parameter = (*const_set).param;
        let mut element: ::core::ffi::c_uint = 0;
        let mut i: ::core::ffi::c_uint = 0;
        let mut j: ::core::ffi::c_uint = 0;
        let mut start_offset: ::core::ffi::c_uint = 0;
        let mut info: const_upload_info = const_upload_info {
            transpose: 0,
            major: 0,
            minor: 0,
            major_stride: 0,
            major_count: 0,
            count: 0,
            minor_remainder: 0,
        };
        let mut data: *mut ::core::ffi::c_uint = ::core::ptr::null_mut();
        let mut param_type: pres_value_type = PRES_VT_FLOAT;

        if !param.is_null() && is_param_dirty(param, update_version) != 0 {
            data = (*param).data as *mut ::core::ffi::c_uint;
            start_offset = get_offset_reg(table as ::core::ffi::c_uint, (*const_set).register_index);
            if (*const_set).direct_copy != 0 {
                regstore_set_values(
                    rs,
                    table as ::core::ffi::c_uint,
                    data as *const ::core::ffi::c_void,
                    start_offset,
                    get_offset_reg(table as ::core::ffi::c_uint, (*const_set).register_count),
                );
            } else {
                param_type = table_type_from_param_type((*param).type_);
                if (*const_set).constant_class as ::core::ffi::c_uint == D3DXPC_SCALAR
                    || (*const_set).constant_class as ::core::ffi::c_uint == D3DXPC_VECTOR
                {
                    let count: ::core::ffi::c_uint = max((*param).rows, (*param).columns);

                    if count >= get_reg_components(table as ::core::ffi::c_uint) {
                        regstore_set_data(
                            rs,
                            table as ::core::ffi::c_uint,
                            start_offset,
                            data,
                            count.wrapping_mul((*const_set).element_count),
                            param_type,
                        );
                    } else {
                        element = 0;
                        while element < (*const_set).element_count {
                            regstore_set_data(
                                rs,
                                table as ::core::ffi::c_uint,
                                start_offset.wrapping_add(get_offset_reg(
                                    table as ::core::ffi::c_uint,
                                    element,
                                )),
                                data.offset(element.wrapping_mul(count) as isize) as *mut ::core::ffi::c_uint,
                                count,
                                param_type,
                            );
                            element = element.wrapping_add(1);
                        }
                    }
                } else {
                    get_const_upload_info(const_set, &mut info);
                    element = 0;
                    while element < (*const_set).element_count {
                        let out: *mut ::core::ffi::c_uint = ((*rs).tables[table as usize]
                            as *mut ::core::ffi::c_uint)
                            .offset(start_offset as isize);
                        if info.transpose != 0 {
                            i = 0;
                            while i < info.major_count {
                                j = 0;
                                while j < info.minor {
                                    *out.offset(i.wrapping_mul(info.major_stride).wrapping_add(j) as isize) =
                                        *data.offset(i.wrapping_add(j.wrapping_mul(info.major)) as isize);
                                    j = j.wrapping_add(1);
                                }
                                i = i.wrapping_add(1);
                            }
                            j = 0;
                            while j < info.minor_remainder {
                                *out.offset(i.wrapping_mul(info.major_stride).wrapping_add(j) as isize) =
                                    *data.offset(i.wrapping_add(j.wrapping_mul(info.major)) as isize);
                                j = j.wrapping_add(1);
                            }
                        } else {
                            i = 0;
                            while i < info.major_count {
                                j = 0;
                                while j < info.minor {
                                    *out.offset(i.wrapping_mul(info.major_stride).wrapping_add(j) as isize) =
                                        *data.offset(i.wrapping_mul(info.minor).wrapping_add(j) as isize);
                                    j = j.wrapping_add(1);
                                }
                                i = i.wrapping_add(1);
                            }
                        }
                        start_offset = start_offset.wrapping_add(get_offset_reg(
                            table as ::core::ffi::c_uint,
                            (*const_set).register_count,
                        ));
                        data = data.offset((*param).rows.wrapping_mul((*param).columns) as isize);
                        element = element.wrapping_add(1);
                    }
                    start_offset = get_offset_reg(table as ::core::ffi::c_uint, (*const_set).register_index);
                    if table_info[table as usize].type_ as ::core::ffi::c_uint != param_type as ::core::ffi::c_uint {
                        regstore_set_data(
                            rs,
                            table as ::core::ffi::c_uint,
                            start_offset,
                            ((*rs).tables[table as usize] as *mut ::core::ffi::c_uint)
                                .offset(start_offset as isize),
                            get_offset_reg(table as ::core::ffi::c_uint, (*const_set).register_count)
                                .wrapping_mul((*const_set).element_count),
                            param_type,
                        );
                    }
                }
            }
        }
        const_idx = const_idx.wrapping_add(1);
    }
    (*const_tab).update_version = new_update_version;
    if update_device == 0 {
        return D3D_OK;
    }

    const_idx = 0;
    while const_idx < (*const_tab).const_set_count {
        let const_set: *mut d3dx_const_param_eval_output =
            (*const_tab).const_set.offset(const_idx as isize) as *mut d3dx_const_param_eval_output;

        if device_update_all != 0
            || (if !(*const_set).param.is_null() {
                is_param_dirty((*const_set).param, update_version)
            } else {
                pres_dirty
            }) != 0
        {
            let table_0: pres_reg_tables = (*const_set).table;

            if table_0 as ::core::ffi::c_uint == current_table as ::core::ffi::c_uint
                && current_start.wrapping_add(current_count) == (*const_set).register_index
            {
                current_count = current_count.wrapping_add(
                    (*const_set).register_count.wrapping_mul((*const_set).element_count),
                );
            } else {
                if current_count != 0 {
                    hr = set_constants_device(
                        manager,
                        device,
                        type_0,
                        current_table,
                        ((*rs).tables[current_table as usize] as *mut DWORD).offset(
                            get_offset_reg(current_table as ::core::ffi::c_uint, current_start) as isize,
                        ) as *mut ::core::ffi::c_void,
                        current_start,
                        current_count,
                    );
                    if hr < 0 {
                        result = hr;
                    }
                }
                current_table = table_0;
                current_start = (*const_set).register_index;
                current_count = (*const_set).register_count.wrapping_mul((*const_set).element_count);
            }
        }
        const_idx = const_idx.wrapping_add(1);
    }
    if current_count != 0 {
        hr = set_constants_device(
            manager,
            device,
            type_0,
            current_table,
            ((*rs).tables[current_table as usize] as *mut DWORD).offset(
                get_offset_reg(current_table as ::core::ffi::c_uint, current_start) as isize,
            ) as *mut ::core::ffi::c_void,
            current_start,
            current_count,
        );
        if hr < 0 {
            result = hr;
        }
    }
    return result;
}

unsafe extern "C" fn exec_get_reg_value(
    rs: *mut d3dx_regstore,
    table: pres_reg_tables,
    offset: u32,
) -> double {
    regstore_get_double(rs, table, offset)
}
unsafe extern "C" fn exec_get_arg(rs: *mut d3dx_regstore, opr: *const d3dx_pres_operand, comp: core::ffi::c_uint) -> core::ffi::c_double {
    let mut offset: core::ffi::c_uint;
    let mut base_index: core::ffi::c_uint;
    let mut reg_index: core::ffi::c_uint;
    let table: core::ffi::c_uint;

    table = (*opr).reg.table as core::ffi::c_uint;

    if (*opr).index_reg.table as core::ffi::c_uint == PRES_REGTAB_COUNT {
        base_index = 0;
    } else {
        base_index = lrint(exec_get_reg_value(rs, (*opr).index_reg.table, (*opr).index_reg.offset)) as core::ffi::c_uint;
    }

    offset = get_offset_reg(table, base_index)
        .wrapping_add((*opr).reg.offset)
        .wrapping_add(comp);
    reg_index = get_reg_offset(table, offset);

    if reg_index >= (*rs).table_sizes[table as usize] {
        let mut wrap_size: core::ffi::c_uint;

        if table == PRES_REGTAB_CONST {
            wrap_size = 1;
            while wrap_size < (*rs).table_sizes[table as usize] {
                wrap_size <<= 1;
            }
        } else {
            wrap_size = (*rs).table_sizes[table as usize];
        }

        WARN!(
            b"Wrapping register index %u, table %u, wrap_size %u, table size %u.\n\0".as_ptr() as PCHAR,
            reg_index,
            table,
            wrap_size,
            (*rs).table_sizes[table as usize],
        );

        reg_index = reg_index.wrapping_rem(wrap_size);

        if reg_index >= (*rs).table_sizes[table as usize] {
            return 0.0;
        }

        offset = get_offset_reg(table, reg_index)
            .wrapping_add(offset.wrapping_rem(get_reg_components(table)));
    }

    exec_get_reg_value(rs, table as pres_reg_tables, offset)
}
unsafe extern "C" fn exec_set_arg(rs: *mut d3dx_regstore, reg: *const d3dx_pres_reg, comp: ::core::ffi::c_uint, res: ::core::ffi::c_double) {
    regstore_set_double(rs, (*reg).table as ::core::ffi::c_uint, (*reg).offset.wrapping_add(comp), res);
}
unsafe extern "C" fn execute_preshader(pres: *mut d3dx_preshader) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut k: ::core::ffi::c_uint = 0;
    let mut args: [::core::ffi::c_double; ARGS_ARRAY_SIZE] = [0.0; ARGS_ARRAY_SIZE];
    let mut res: ::core::ffi::c_double = 0.0;
    i = 0;
    while i < (*pres).ins_count {
        let mut ins: *const d3dx_pres_ins = core::ptr::null::<d3dx_pres_ins>();
        let mut oi: *const op_info = core::ptr::null::<op_info>();
        ins = (*pres).ins.offset(i as isize) as *mut d3dx_pres_ins;
        oi = (&raw const pres_op_info as *const op_info).offset((*ins).op as isize) as *const op_info;
        if (*oi).func_all_comps != 0 {
            if (*oi).input_count.wrapping_mul((*ins).component_count) > (ARGS_ARRAY_SIZE as u32) {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/preshader.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"execute_preshader\0" as *const u8 as *const ::core::ffi::c_char,
                        1675 as ::core::ffi::c_int,
                        b"Too many arguments (%u) for one instruction.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*oi).input_count.wrapping_mul((*ins).component_count),
                    );
                }
                return E_FAIL;
            }
            k = 0;
            while k < (*oi).input_count {
                j = 0;
                while j < (*ins).component_count {
                    args[k.wrapping_mul((*ins).component_count).wrapping_add(j) as usize] =
                        exec_get_arg(
                            &raw mut (*pres).regs,
                            (&raw const (*ins).inputs as *const d3dx_pres_operand)
                                .offset(k as isize) as *const d3dx_pres_operand,
                            if (*ins).scalar_op != 0 && k == 0 {
                                0
                            } else {
                                j
                            },
                        );
                    j = j.wrapping_add(1);
                }
                k = k.wrapping_add(1);
            }
            res = (*oi).func.unwrap_unchecked()(
                &raw mut args as *mut ::core::ffi::c_double,
                (*ins).component_count as ::core::ffi::c_int,
            );
            exec_set_arg(
                &raw mut (*pres).regs,
                &raw const (*ins).output.reg,
                0,
                res,
            );
        } else {
            j = 0;
            while j < (*ins).component_count {
                k = 0;
                while k < (*oi).input_count {
                    args[k as usize] = exec_get_arg(
                        &raw mut (*pres).regs,
                        (&raw const (*ins).inputs as *const d3dx_pres_operand).offset(k as isize)
                            as *const d3dx_pres_operand,
                        if (*ins).scalar_op != 0 && k == 0 {
                            0
                        } else {
                            j
                        },
                    );
                    k = k.wrapping_add(1);
                }
                res = (*oi).func.unwrap_unchecked()(
                    &raw mut args as *mut ::core::ffi::c_double,
                    (*ins).component_count as ::core::ffi::c_int,
                );
                exec_set_arg(&raw mut (*pres).regs, &raw const (*ins).output.reg, j, res);
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    return D3D_OK;
}
unsafe extern "C" fn is_const_tab_input_dirty(ctab: *mut d3dx_const_tab, mut update_version: ULONG64) -> BOOL {
    let mut i: ::core::ffi::c_uint;
    if update_version == ULONG64_MAX {
        update_version = (*ctab).update_version;
    }
    i = 0;
    while i < (*ctab).input_count {
        if is_top_level_param_dirty(
            top_level_parameter_from_parameter(*(*ctab).inputs_param.add(i as usize)),
            update_version,
        ) != 0
        {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    (FALSE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn is_param_eval_input_dirty(peval: *mut d3dx_param_eval, update_version: ULONG64) -> BOOL {
    return (is_const_tab_input_dirty(core::ptr::addr_of_mut!((*peval).pres.inputs), update_version) != 0
        || is_const_tab_input_dirty(core::ptr::addr_of_mut!((*peval).shader_inputs), update_version) != 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_evaluate_parameter(peval: *mut d3dx_param_eval, param: *const d3dx_parameter, param_value: *mut core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut elements: core::ffi::c_uint = 0;
    let mut elements_param: core::ffi::c_uint = 0;
    let mut elements_table: core::ffi::c_uint = 0;
    let mut is_dirty: BOOL = 0;
    let mut oc: *mut f32 = core::ptr::null_mut();

    is_dirty = is_const_tab_input_dirty(core::ptr::addr_of_mut!((*peval).pres.inputs), ULONG64_MAX);
    if is_dirty != 0 {
        set_constants(
            core::ptr::addr_of_mut!((*peval).pres.regs),
            core::ptr::addr_of_mut!((*peval).pres.inputs),
            next_update_version((*peval).version_counter),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            (*peval).param_type,
            (FALSE) as BOOL,
            (FALSE) as BOOL,
        );
    }

    if is_dirty != 0 || (*peval).pres.regs.table_sizes[PRES_REGTAB_INPUT as usize] != 0 {
        hr = execute_preshader(core::ptr::addr_of_mut!((*peval).pres));
        if hr < 0 {
            return hr;
        }
    }

    elements_table = get_offset_reg(
        PRES_REGTAB_OCONST,
        (*peval).pres.regs.table_sizes[PRES_REGTAB_OCONST as usize],
    );
    elements_param = ((*param).bytes as usize / core::mem::size_of::<core::ffi::c_uint>()) as core::ffi::c_uint;
    elements = min(elements_table, elements_param);
    oc = (*peval).pres.regs.tables[PRES_REGTAB_OCONST as usize] as *mut f32;
    i = 0;
    while i < elements {
        set_number(
            (param_value as *mut core::ffi::c_uint).offset(i as isize) as *mut core::ffi::c_void,
            (*param).type_,
            oc.offset(i as isize) as *const core::ffi::c_void,
            D3DXPT_FLOAT,
        );
        i = i.wrapping_add(1);
    }
    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_param_eval_set_shader_constants(manager: *mut ID3DXEffectStateManager, device: *mut IDirect3DDevice9, peval: *mut d3dx_param_eval, update_all: BOOL) -> HRESULT {
    let mut hr: HRESULT;
    let pres: *mut d3dx_preshader = core::ptr::addr_of_mut!((*peval).pres);
    let rs: *mut d3dx_regstore = core::ptr::addr_of_mut!((*pres).regs);
    let new_update_version: ULONG64 = next_update_version((*peval).version_counter);
    let mut pres_dirty: BOOL = (FALSE) as BOOL;

    if is_const_tab_input_dirty(core::ptr::addr_of_mut!((*pres).inputs), ULONG64_MAX) != 0 {
        set_constants(
            rs,
            core::ptr::addr_of_mut!((*pres).inputs),
            new_update_version,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            (*peval).param_type,
            (FALSE) as BOOL,
            (FALSE) as BOOL,
        );
        hr = execute_preshader(pres);
        if hr < 0 {
            return hr;
        }
        pres_dirty = (TRUE) as BOOL;
    }

    return set_constants(
        rs,
        core::ptr::addr_of_mut!((*peval).shader_inputs),
        new_update_version,
        manager,
        device,
        (*peval).param_type,
        update_all,
        pres_dirty,
    );
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2016 Paul Gofman
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
//
// #include "d3dx9_private.h"
//
// #include <float.h>
// #include <math.h>
// #include <assert.h>
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// enum pres_ops
// {
//     PRESHADER_OP_NOP,
//     PRESHADER_OP_MOV,
//     PRESHADER_OP_NEG,
//     PRESHADER_OP_RCP,
//     PRESHADER_OP_FRC,
//     PRESHADER_OP_EXP,
//     PRESHADER_OP_LOG,
//     PRESHADER_OP_RSQ,
//     PRESHADER_OP_SIN,
//     PRESHADER_OP_COS,
//     PRESHADER_OP_ASIN,
//     PRESHADER_OP_ACOS,
//     PRESHADER_OP_ATAN,
//     PRESHADER_OP_MIN,
//     PRESHADER_OP_MAX,
//     PRESHADER_OP_LT,
//     PRESHADER_OP_GE,
//     PRESHADER_OP_ADD,
//     PRESHADER_OP_MUL,
//     PRESHADER_OP_ATAN2,
//     PRESHADER_OP_DIV,
//     PRESHADER_OP_CMP,
//     PRESHADER_OP_DOT,
//     PRESHADER_OP_DOTSWIZ6,
//     PRESHADER_OP_DOTSWIZ8,
// };
//
// typedef double (*pres_op_func)(double *args, int n);
//
// static double to_signed_nan(double v)
// {
//     static const union
//     {
//         ULONG64 ulong64_value;
//         double double_value;
//     }
//     signed_nan =
//     {
//         0xfff8000000000000
//     };
//
//     return isnan(v) ? signed_nan.double_value : v;
// }
//
// static double pres_mov(double *args, int n) {return args[0];}
// static double pres_add(double *args, int n) {return args[0] + args[1];}
// static double pres_mul(double *args, int n) {return args[0] * args[1];}
// static double pres_dot(double *args, int n)
// {
//     int i;
//     double sum;
//
//     sum = 0.0;
//     for (i = 0; i < n; ++i)
//         sum += args[i] * args[i + n];
//     return sum;
// }
//
// static double pres_dotswiz6(double *args, int n)
// {
//     return pres_dot(args, 3);
// }
//
// static double pres_dotswiz8(double *args, int n)
// {
//     return pres_dot(args, 4);
// }
//
// static double pres_neg(double *args, int n) {return -args[0];}
// static double pres_rcp(double *args, int n) {return 1.0 / args[0];}
// static double pres_lt(double *args, int n)  {return args[0] < args[1] ? 1.0 : 0.0;}
// static double pres_ge(double *args, int n)  {return args[0] >= args[1] ? 1.0 : 0.0;}
// static double pres_frc(double *args, int n) {return args[0] - floor(args[0]);}
// static double pres_min(double *args, int n) {return fmin(args[0], args[1]);}
// static double pres_max(double *args, int n) {return fmax(args[0], args[1]);}
// static double pres_cmp(double *args, int n) {return args[0] >= 0.0 ? args[1] : args[2];}
// static double pres_sin(double *args, int n) {return sin(args[0]);}
// static double pres_cos(double *args, int n) {return cos(args[0]);}
// static double pres_rsq(double *args, int n)
// {
//     double v;
//
//     v = fabs(args[0]);
//     if (v == 0.0)
//         return INFINITY;
//     else
//         return 1.0 / sqrt(v);
// }
// static double pres_exp(double *args, int n) {return pow(2.0, args[0]);}
// static double pres_log(double *args, int n)
// {
//     double v;
//
//     v = fabs(args[0]);
//     if (v == 0.0)
//         return 0.0;
//     else
//         return log2(v);
// }
// static double pres_asin(double *args, int n) {return to_signed_nan(asin(args[0]));}
// static double pres_acos(double *args, int n) {return to_signed_nan(acos(args[0]));}
// static double pres_atan(double *args, int n) {return atan(args[0]);}
// static double pres_atan2(double *args, int n) {return atan2(args[0], args[1]);}
//
// /* According to the test results 'div' operation always returns 0. Compiler does not seem to ever
//  * generate it, using rcp + mul instead, so probably it is not implemented in native d3dx. */
// static double pres_div(double *args, int n) {return 0.0;}
//
// #define PRES_OPCODE_MASK 0x7ff00000
// #define PRES_OPCODE_SHIFT 20
// #define PRES_SCALAR_FLAG 0x80000000
// #define PRES_NCOMP_MASK  0x0000ffff
//
// #define FOURCC_PRES 0x53455250
// #define FOURCC_CLIT 0x54494c43
// #define FOURCC_FXLC 0x434c5846
// #define FOURCC_PRSI 0x49535250
// #define PRES_SIGN 0x46580000
//
// struct op_info
// {
//     unsigned int opcode;
//     char mnem[16];
//     unsigned int input_count;
//     BOOL func_all_comps;
//     pres_op_func func;
// };
//
// static const struct op_info pres_op_info[] =
// {
//     {0x000, "nop", 0, 0, NULL    }, /* PRESHADER_OP_NOP */
//     {0x100, "mov", 1, 0, pres_mov}, /* PRESHADER_OP_MOV */
//     {0x101, "neg", 1, 0, pres_neg}, /* PRESHADER_OP_NEG */
//     {0x103, "rcp", 1, 0, pres_rcp}, /* PRESHADER_OP_RCP */
//     {0x104, "frc", 1, 0, pres_frc}, /* PRESHADER_OP_FRC */
//     {0x105, "exp", 1, 0, pres_exp}, /* PRESHADER_OP_EXP */
//     {0x106, "log", 1, 0, pres_log}, /* PRESHADER_OP_LOG */
//     {0x107, "rsq", 1, 0, pres_rsq}, /* PRESHADER_OP_RSQ */
//     {0x108, "sin", 1, 0, pres_sin}, /* PRESHADER_OP_SIN */
//     {0x109, "cos", 1, 0, pres_cos}, /* PRESHADER_OP_COS */
//     {0x10a, "asin", 1, 0, pres_asin}, /* PRESHADER_OP_ASIN */
//     {0x10b, "acos", 1, 0, pres_acos}, /* PRESHADER_OP_ACOS */
//     {0x10c, "atan", 1, 0, pres_atan}, /* PRESHADER_OP_ATAN */
//     {0x200, "min", 2, 0, pres_min}, /* PRESHADER_OP_MIN */
//     {0x201, "max", 2, 0, pres_max}, /* PRESHADER_OP_MAX */
//     {0x202, "lt",  2, 0, pres_lt }, /* PRESHADER_OP_LT  */
//     {0x203, "ge",  2, 0, pres_ge }, /* PRESHADER_OP_GE  */
//     {0x204, "add", 2, 0, pres_add}, /* PRESHADER_OP_ADD */
//     {0x205, "mul", 2, 0, pres_mul}, /* PRESHADER_OP_MUL */
//     {0x206, "atan2", 2, 0, pres_atan2}, /* PRESHADER_OP_ATAN2 */
//     {0x208, "div", 2, 0, pres_div}, /* PRESHADER_OP_DIV */
//     {0x300, "cmp", 3, 0, pres_cmp}, /* PRESHADER_OP_CMP */
//     {0x500, "dot", 2, 1, pres_dot}, /* PRESHADER_OP_DOT */
//     {0x70e, "d3ds_dotswiz", 6, 0, pres_dotswiz6}, /* PRESHADER_OP_DOTSWIZ6 */
//     {0x70e, "d3ds_dotswiz", 8, 0, pres_dotswiz8}, /* PRESHADER_OP_DOTSWIZ8 */
// };
//
// enum pres_value_type
// {
//     PRES_VT_FLOAT,
//     PRES_VT_DOUBLE,
//     PRES_VT_INT,
//     PRES_VT_BOOL,
//     PRES_VT_COUNT
// };
//
// static const struct
// {
//     unsigned int component_size;
//     enum pres_value_type type;
// }
// table_info[] =
// {
//     {sizeof(double), PRES_VT_DOUBLE}, /* PRES_REGTAB_IMMED */
//     {sizeof(float),  PRES_VT_FLOAT }, /* PRES_REGTAB_CONST */
//     {sizeof(float),  PRES_VT_FLOAT }, /* PRES_REGTAB_INPUT */
//     {sizeof(float),  PRES_VT_FLOAT }, /* PRES_REGTAB_OCONST */
//     {sizeof(BOOL),   PRES_VT_BOOL  }, /* PRES_REGTAB_OBCONST */
//     {sizeof(int),    PRES_VT_INT,  }, /* PRES_REGTAB_OICONST */
//     /* TODO: use double precision for 64 bit */
//     {sizeof(float),  PRES_VT_FLOAT }  /* PRES_REGTAB_TEMP */
// };
//
// static const char *table_symbol[] =
// {
//     "imm", "c", "v", "oc", "ob", "oi", "r", "(null)",
// };
//
// static const enum pres_reg_tables pres_regset2table[] =
// {
//     PRES_REGTAB_OBCONST,  /* D3DXRS_BOOL */
//     PRES_REGTAB_OICONST,  /* D3DXRS_INT4 */
//     PRES_REGTAB_CONST,    /* D3DXRS_FLOAT4 */
//     PRES_REGTAB_COUNT,     /* D3DXRS_SAMPLER */
// };
//
// static const enum pres_reg_tables shad_regset2table[] =
// {
//     PRES_REGTAB_OBCONST,  /* D3DXRS_BOOL */
//     PRES_REGTAB_OICONST,  /* D3DXRS_INT4 */
//     PRES_REGTAB_OCONST,   /* D3DXRS_FLOAT4 */
//     PRES_REGTAB_COUNT,     /* D3DXRS_SAMPLER */
// };
//
// struct d3dx_pres_reg
// {
//     enum pres_reg_tables table;
//     /* offset is component index, not register index, e. g.
//        offset for component c3.y is 13 (3 * 4 + 1) */
//     unsigned int offset;
// };
//
// struct d3dx_pres_operand
// {
//     struct d3dx_pres_reg reg;
//     struct d3dx_pres_reg index_reg;
// };
//
// #define MAX_INPUTS_COUNT 8
//
// struct d3dx_pres_ins
// {
//     enum pres_ops op;
//     /* first input argument is scalar,
//        scalar component is propagated */
//     BOOL scalar_op;
//     unsigned int component_count;
//     struct d3dx_pres_operand inputs[MAX_INPUTS_COUNT];
//     struct d3dx_pres_operand output;
// };
//
// struct const_upload_info
// {
//     BOOL transpose;
//     unsigned int major, minor;
//     unsigned int major_stride;
//     unsigned int major_count;
//     unsigned int count;
//     unsigned int minor_remainder;
// };
//
// static enum pres_value_type table_type_from_param_type(D3DXPARAMETER_TYPE type)
// {
//     switch (type)
//     {
//         case D3DXPT_FLOAT:
//             return PRES_VT_FLOAT;
//         case D3DXPT_INT:
//             return PRES_VT_INT;
//         case D3DXPT_BOOL:
//             return PRES_VT_BOOL;
//         default:
//             FIXME("Unsupported type %u.\n", type);
//             return PRES_VT_COUNT;
//     }
// }
//
// static unsigned int get_reg_offset(unsigned int table, unsigned int offset)
// {
//     return table == PRES_REGTAB_OBCONST ? offset : offset >> 2;
// }
//
// static unsigned int get_offset_reg(unsigned int table, unsigned int reg_idx)
// {
//     return table == PRES_REGTAB_OBCONST ? reg_idx : reg_idx << 2;
// }
//
// static unsigned int get_reg_components(unsigned int table)
// {
//     return get_offset_reg(table, 1);
// }
//
// #define PRES_BITMASK_BLOCK_SIZE (sizeof(unsigned int) * 8)
//
// static HRESULT regstore_alloc_table(struct d3dx_regstore *rs, unsigned int table)
// {
//     unsigned int size;
//
//     size = get_offset_reg(table, rs->table_sizes[table]) * table_info[table].component_size;
//     if (size)
//     {
//         rs->tables[table] = calloc(1, size);
//         if (!rs->tables[table])
//             return E_OUTOFMEMORY;
//     }
//     return D3D_OK;
// }
//
// static void regstore_free_tables(struct d3dx_regstore *rs)
// {
//     unsigned int i;
//
//     for (i = 0; i < PRES_REGTAB_COUNT; ++i)
//     {
//         free(rs->tables[i]);
//     }
// }
//
// static void regstore_set_values(struct d3dx_regstore *rs, unsigned int table, const void *data,
//         unsigned int start_offset, unsigned int count)
// {
//     BYTE *dst = rs->tables[table];
//     const BYTE *src = data;
//     unsigned int size;
//
//     dst += start_offset * table_info[table].component_size;
//     size = count * table_info[table].component_size;
//     assert((src < dst && size <= dst - src) || (src > dst && size <= src - dst));
//     memcpy(dst, src, size);
// }
//
// static double regstore_get_double(struct d3dx_regstore *rs, unsigned int table, unsigned int offset)
// {
//     BYTE *p;
//
//     p = (BYTE *)rs->tables[table] + table_info[table].component_size * offset;
//     switch (table_info[table].type)
//     {
//         case PRES_VT_FLOAT:
//             return *(float *)p;
//         case PRES_VT_DOUBLE:
//             return *(double *)p;
//         default:
//             FIXME("Unexpected preshader input from table %u.\n", table);
//             return NAN;
//     }
// }
//
// static void regstore_set_double(struct d3dx_regstore *rs, unsigned int table, unsigned int offset, double v)
// {
//     BYTE *p;
//
//     p = (BYTE *)rs->tables[table] + table_info[table].component_size * offset;
//     switch (table_info[table].type)
//     {
//         case PRES_VT_FLOAT : *(float *)p = v; break;
//         case PRES_VT_DOUBLE: *(double *)p = v; break;
//         case PRES_VT_INT   : *(int *)p = lrint(v); break;
//         case PRES_VT_BOOL  : *(BOOL *)p = !!v; break;
//         default:
//             FIXME("Bad type %u.\n", table_info[table].type);
//             break;
//     }
// }
//
// static void dump_bytecode(void *data, unsigned int size)
// {
//     unsigned int *bytecode = (unsigned int *)data;
//     unsigned int i, j, n;
//
//     size /= sizeof(*bytecode);
//     i = 0;
//     while (i < size)
//     {
//         n = min(size - i, 8);
//         for (j = 0; j < n; ++j)
//             TRACE("0x%08x,", bytecode[i + j]);
//         i += n;
//         TRACE("\n");
//     }
// }
//
// static unsigned int *find_bytecode_comment(unsigned int *ptr, unsigned int count,
//         unsigned int fourcc, unsigned int *size)
// {
//     /* Provide at least one value in comment section on non-NULL return. */
//     while (count > 2 && (*ptr & 0xffff) == 0xfffe)
//     {
//         unsigned int section_size;
//
//         section_size = (*ptr >> 16);
//         if (!section_size || section_size + 1 > count)
//             break;
//         if (*(ptr + 1) == fourcc)
//         {
//             *size = section_size;
//             return ptr + 2;
//         }
//         count -= section_size + 1;
//         ptr += section_size + 1;
//     }
//     return NULL;
// }
//
// static unsigned int *parse_pres_reg(unsigned int *ptr, struct d3dx_pres_reg *reg)
// {
//     static const enum pres_reg_tables reg_table[8] =
//     {
//         PRES_REGTAB_COUNT, PRES_REGTAB_IMMED, PRES_REGTAB_CONST, PRES_REGTAB_INPUT,
//         PRES_REGTAB_OCONST, PRES_REGTAB_OBCONST, PRES_REGTAB_OICONST, PRES_REGTAB_TEMP
//     };
//
//     if (*ptr >= ARRAY_SIZE(reg_table) || reg_table[*ptr] == PRES_REGTAB_COUNT)
//     {
//         FIXME("Unsupported register table %#x.\n", *ptr);
//         return NULL;
//     }
//
//     reg->table = reg_table[*ptr++];
//     reg->offset = *ptr++;
//     return ptr;
// }
//
// static unsigned int *parse_pres_arg(unsigned int *ptr, unsigned int count, struct d3dx_pres_operand *opr)
// {
//     if (count < 3 || (*ptr && count < 5))
//     {
//         WARN("Byte code buffer ends unexpectedly, count %u.\n", count);
//         return NULL;
//     }
//
//     if (*ptr)
//     {
//         if (*ptr != 1)
//         {
//             FIXME("Unknown relative addressing flag, word %#x.\n", *ptr);
//             return NULL;
//         }
//         ptr = parse_pres_reg(ptr + 1, &opr->index_reg);
//         if (!ptr)
//             return NULL;
//     }
//     else
//     {
//         opr->index_reg.table = PRES_REGTAB_COUNT;
//         ++ptr;
//     }
//
//     ptr = parse_pres_reg(ptr, &opr->reg);
//
//     if (opr->reg.table == PRES_REGTAB_OBCONST)
//         opr->reg.offset /= 4;
//     return ptr;
// }
//
// static unsigned int *parse_pres_ins(unsigned int *ptr, unsigned int count, struct d3dx_pres_ins *ins)
// {
//     unsigned int ins_code, ins_raw;
//     unsigned int input_count;
//     unsigned int i;
//
//     if (count < 2)
//     {
//         WARN("Byte code buffer ends unexpectedly.\n");
//         return NULL;
//     }
//
//     ins_raw = *ptr++;
//     ins_code = (ins_raw & PRES_OPCODE_MASK) >> PRES_OPCODE_SHIFT;
//     ins->component_count = ins_raw & PRES_NCOMP_MASK;
//     ins->scalar_op = !!(ins_raw & PRES_SCALAR_FLAG);
//
//     if (ins->component_count < 1 || ins->component_count > 4)
//     {
//         FIXME("Unsupported number of components %u.\n", ins->component_count);
//         return NULL;
//     }
//     input_count = *ptr++;
//     count -= 2;
//     for (i = 0; i < ARRAY_SIZE(pres_op_info); ++i)
//         if (ins_code == pres_op_info[i].opcode && input_count == pres_op_info[i].input_count)
//             break;
//     if (i == ARRAY_SIZE(pres_op_info))
//     {
//         FIXME("Unknown opcode %#x, input_count %u, raw %#x.\n", ins_code, input_count, ins_raw);
//         return NULL;
//     }
//     ins->op = i;
//     if (input_count > ARRAY_SIZE(ins->inputs))
//     {
//         FIXME("Actual input args count %u exceeds inputs array size, instruction %s.\n", input_count,
//                 pres_op_info[i].mnem);
//         return NULL;
//     }
//     for (i = 0; i < input_count; ++i)
//     {
//         unsigned int *p;
//
//         p = parse_pres_arg(ptr, count, &ins->inputs[i]);
//         if (!p)
//             return NULL;
//         count -= p - ptr;
//         ptr = p;
//     }
//     ptr = parse_pres_arg(ptr, count, &ins->output);
//     if (ins->output.index_reg.table != PRES_REGTAB_COUNT)
//     {
//         FIXME("Relative addressing in output register not supported.\n");
//         return NULL;
//     }
//     if (get_reg_offset(ins->output.reg.table, ins->output.reg.offset
//             + (pres_op_info[ins->op].func_all_comps ? 0 : ins->component_count - 1))
//             != get_reg_offset(ins->output.reg.table, ins->output.reg.offset))
//     {
//         FIXME("Instructions outputting multiple registers are not supported.\n");
//         return NULL;
//     }
//     return ptr;
// }
//
// static HRESULT get_ctab_constant_desc(ID3DXConstantTable *ctab, D3DXHANDLE hc, D3DXCONSTANT_DESC *desc,
//         WORD *constantinfo_reserved)
// {
//     const struct ctab_constant *constant = d3dx_shader_get_ctab_constant(ctab, hc);
//
//     if (!constant)
//     {
//         FIXME("Could not get constant desc.\n");
//         if (constantinfo_reserved)
//             *constantinfo_reserved = 0;
//         return D3DERR_INVALIDCALL;
//     }
//     *desc = constant->desc;
//     if (constantinfo_reserved)
//         *constantinfo_reserved = constant->constantinfo_reserved;
//     return D3D_OK;
// }
//
// static void get_const_upload_info(struct d3dx_const_param_eval_output *const_set,
//         struct const_upload_info *info)
// {
//     struct d3dx_parameter *param = const_set->param;
//     unsigned int table = const_set->table;
//
//     info->transpose = (const_set->constant_class == D3DXPC_MATRIX_COLUMNS && param->class == D3DXPC_MATRIX_ROWS)
//             || (param->class == D3DXPC_MATRIX_COLUMNS && const_set->constant_class == D3DXPC_MATRIX_ROWS);
//     if (const_set->constant_class == D3DXPC_MATRIX_COLUMNS)
//     {
//         info->major = param->columns;
//         info->minor = param->rows;
//     }
//     else
//     {
//         info->major = param->rows;
//         info->minor = param->columns;
//     }
//
//     if (get_reg_components(table) == 1)
//     {
//         unsigned int const_length = get_offset_reg(table, const_set->register_count);
//
//         info->major_stride = info->minor;
//         info->major_count = const_length / info->major_stride;
//         info->minor_remainder = const_length % info->major_stride;
//     }
//     else
//     {
//         info->major_stride = get_reg_components(table);
//         info->major_count = const_set->register_count;
//         info->minor_remainder = 0;
//     }
//     info->count = info->major_count * info->minor + info->minor_remainder;
// }
//
// #define INITIAL_CONST_SET_SIZE 16
//
// static HRESULT append_const_set(struct d3dx_const_tab *const_tab, struct d3dx_const_param_eval_output *set)
// {
//     if (const_tab->const_set_count >= const_tab->const_set_size)
//     {
//         unsigned int new_size;
//         struct d3dx_const_param_eval_output *new_alloc;
//
//         if (!const_tab->const_set_size)
//         {
//             new_size = INITIAL_CONST_SET_SIZE;
//             new_alloc = malloc(sizeof(*const_tab->const_set) * new_size);
//             if (!new_alloc)
//             {
//                 ERR("Out of memory.\n");
//                 return E_OUTOFMEMORY;
//             }
//         }
//         else
//         {
//             new_size = const_tab->const_set_size * 2;
//             new_alloc = realloc(const_tab->const_set, sizeof(*const_tab->const_set) * new_size);
//             if (!new_alloc)
//             {
//                 ERR("Out of memory.\n");
//                 return E_OUTOFMEMORY;
//             }
//         }
//         const_tab->const_set = new_alloc;
//         const_tab->const_set_size = new_size;
//     }
//     const_tab->const_set[const_tab->const_set_count++] = *set;
//     return D3D_OK;
// }
//
// static void append_pres_const_sets_for_shader_input(struct d3dx_const_tab *const_tab,
//         struct d3dx_preshader *pres)
// {
//     unsigned int i;
//     struct d3dx_const_param_eval_output const_set = {NULL};
//
//     for (i = 0; i < pres->ins_count; ++i)
//     {
//         const struct d3dx_pres_ins *ins = &pres->ins[i];
//         const struct d3dx_pres_reg *reg = &ins->output.reg;
//
//         if (reg->table == PRES_REGTAB_TEMP)
//             continue;
//
//         const_set.register_index = get_reg_offset(reg->table, reg->offset);
//         const_set.register_count = 1;
//         const_set.table = reg->table;
//         const_set.constant_class = D3DXPC_FORCE_DWORD;
//         const_set.element_count = 1;
//         append_const_set(const_tab, &const_set);
//     }
// }
//
// static int __cdecl compare_const_set(const void *a, const void *b)
// {
//     const struct d3dx_const_param_eval_output *r1 = a;
//     const struct d3dx_const_param_eval_output *r2 = b;
//
//     if (r1->table != r2->table)
//         return r1->table - r2->table;
//     return r1->register_index - r2->register_index;
// }
//
// static HRESULT merge_const_set_entries(struct d3dx_const_tab *const_tab,
//         struct d3dx_parameter *param, unsigned int index)
// {
//     unsigned int i, start_index = index;
//     DWORD *current_data;
//     enum pres_reg_tables current_table;
//     unsigned int current_start_offset, element_count;
//     struct d3dx_const_param_eval_output *first_const;
//
//     if (!const_tab->const_set_count)
//         return D3D_OK;
//
//     while (index < const_tab->const_set_count - 1)
//     {
//         first_const = &const_tab->const_set[index];
//         current_data = first_const->param->data;
//         current_table = first_const->table;
//         current_start_offset = get_offset_reg(current_table, first_const->register_index);
//         element_count = 0;
//         for (i = index; i < const_tab->const_set_count; ++i)
//         {
//             struct d3dx_const_param_eval_output *const_set = &const_tab->const_set[i];
//             unsigned int count = get_offset_reg(const_set->table,
//                     const_set->register_count * const_set->element_count);
//             unsigned int start_offset = get_offset_reg(const_set->table, const_set->register_index);
//
//             if (!(const_set->table == current_table && current_start_offset == start_offset
//                     && const_set->direct_copy == first_const->direct_copy
//                     && current_data == const_set->param->data
//                     && (const_set->direct_copy || (first_const->param->type == const_set->param->type
//                     && first_const->param->class == const_set->param->class
//                     && first_const->param->columns == const_set->param->columns
//                     && first_const->param->rows == const_set->param->rows
//                     && first_const->register_count == const_set->register_count
//                     && (i == const_tab->const_set_count - 1
//                     || first_const->param->element_count == const_set->param->element_count)))))
//                 break;
//
//             current_start_offset += count;
//             current_data += const_set->direct_copy ? count : const_set->param->rows
//                     * const_set->param->columns * const_set->element_count;
//             element_count += const_set->element_count;
//         }
//
//         if (i > index + 1)
//         {
//             TRACE("Merging %u child parameters for %s, not merging %u, direct_copy %#x.\n", i - index,
//                     debugstr_a(param->name), const_tab->const_set_count - i, first_const->direct_copy);
//
//             first_const->element_count = element_count;
//             if (first_const->direct_copy)
//             {
//                 first_const->element_count = 1;
//                 if (index == start_index
//                         && !(param->type == D3DXPT_VOID && param->class == D3DXPC_STRUCT))
//                 {
//                     if (table_type_from_param_type(param->type) == PRES_VT_COUNT)
//                         return D3DERR_INVALIDCALL;
//                     first_const->param = param;
//                 }
//                 first_const->register_count = get_reg_offset(current_table, current_start_offset)
//                         - first_const->register_index;
//             }
//             memmove(&const_tab->const_set[index + 1], &const_tab->const_set[i],
//                     sizeof(*const_tab->const_set) * (const_tab->const_set_count - i));
//             const_tab->const_set_count -= i - index - 1;
//         }
//         else
//         {
//             TRACE("Not merging %u child parameters for %s, direct_copy %#x.\n",
//                     const_tab->const_set_count - i, debugstr_a(param->name), first_const->direct_copy);
//         }
//         index = i;
//     }
//     return D3D_OK;
// }
//
// static HRESULT init_set_constants_param(struct d3dx_const_tab *const_tab, ID3DXConstantTable *ctab,
//         D3DXHANDLE hc, struct d3dx_parameter *param)
// {
//     D3DXCONSTANT_DESC desc;
//     unsigned int const_count, param_count, i;
//     BOOL get_element;
//     struct d3dx_const_param_eval_output const_set;
//     struct const_upload_info info;
//     enum pres_value_type table_type;
//     HRESULT hr;
//
//     if (FAILED(get_ctab_constant_desc(ctab, hc, &desc, NULL)))
//         return D3DERR_INVALIDCALL;
//
//     if (param->element_count)
//     {
//         param_count = param->element_count;
//         const_count = desc.Elements;
//         get_element = TRUE;
//     }
//     else
//     {
//         if (desc.Elements > 1)
//         {
//             FIXME("Unexpected number of constant elements %u.\n", desc.Elements);
//             return D3DERR_INVALIDCALL;
//         }
//         param_count = param->member_count;
//         const_count = desc.StructMembers;
//         get_element = FALSE;
//     }
//     if (const_count != param_count)
//     {
//         FIXME("Number of elements or struct members differs between parameter (%u) and constant (%u).\n",
//                 param_count, const_count);
//         return D3DERR_INVALIDCALL;
//     }
//     if (const_count)
//     {
//         HRESULT ret = D3D_OK;
//         D3DXHANDLE hc_element;
//         unsigned int index = const_tab->const_set_count;
//
//         for (i = 0; i < const_count; ++i)
//         {
//             if (get_element)
//                 hc_element = ID3DXConstantTable_GetConstantElement(ctab, hc, i);
//             else
//                 hc_element = ID3DXConstantTable_GetConstant(ctab, hc, i);
//             if (!hc_element)
//             {
//                 FIXME("Could not get constant.\n");
//                 hr = D3DERR_INVALIDCALL;
//             }
//             else
//             {
//                 hr = init_set_constants_param(const_tab, ctab, hc_element, &param->members[i]);
//             }
//             if (FAILED(hr))
//                 ret = hr;
//         }
//         if (FAILED(ret))
//             return ret;
//         return merge_const_set_entries(const_tab, param, index);
//     }
//
//     TRACE("Constant %s, rows %u, columns %u, class %u, bytes %u.\n",
//             debugstr_a(desc.Name), desc.Rows, desc.Columns, desc.Class, desc.Bytes);
//     TRACE("Parameter %s, rows %u, columns %u, class %u, flags %#x, bytes %u.\n",
//             debugstr_a(param->name), param->rows, param->columns, param->class,
//             param->flags, param->bytes);
//
//     const_set.element_count = 1;
//     const_set.param = param;
//     const_set.constant_class = desc.Class;
//     if (desc.RegisterSet >= ARRAY_SIZE(shad_regset2table))
//     {
//         FIXME("Unknown register set %u.\n", desc.RegisterSet);
//         return D3DERR_INVALIDCALL;
//     }
//     const_set.register_index = desc.RegisterIndex;
//     const_set.table = const_tab->regset2table[desc.RegisterSet];
//     if (const_set.table >= PRES_REGTAB_COUNT)
//     {
//         ERR("Unexpected register set %u.\n", desc.RegisterSet);
//         return D3DERR_INVALIDCALL;
//     }
//     assert(table_info[const_set.table].component_size == sizeof(unsigned int));
//     assert(param->bytes / (param->rows * param->columns) == sizeof(unsigned int));
//     const_set.register_count = desc.RegisterCount;
//     table_type = table_info[const_set.table].type;
//     get_const_upload_info(&const_set, &info);
//     if (!info.count)
//     {
//         TRACE("%s has zero count, skipping.\n", debugstr_a(param->name));
//         return D3D_OK;
//     }
//
//     if (table_type_from_param_type(param->type) == PRES_VT_COUNT)
//         return D3DERR_INVALIDCALL;
//
//     const_set.direct_copy = table_type_from_param_type(param->type) == table_type
//             && !info.transpose && info.minor == info.major_stride
//             && info.count == get_offset_reg(const_set.table, const_set.register_count)
//             && info.count * sizeof(unsigned int) <= param->bytes;
//     if (info.minor_remainder && !const_set.direct_copy && !info.transpose)
//         FIXME("Incomplete last row for not transposed matrix which cannot be directly copied, parameter %s.\n",
//                 debugstr_a(param->name));
//
//     if (info.major_count > info.major
//             || (info.major_count == info.major && info.minor_remainder))
//     {
//         WARN("Constant dimensions exceed parameter size.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (FAILED(hr = append_const_set(const_tab, &const_set)))
//         return hr;
//
//     return D3D_OK;
// }
//
// static HRESULT get_constants_desc(unsigned int *byte_code, struct d3dx_const_tab *out,
//         struct d3dx_parameters_store *parameters, const char **skip_constants,
//         unsigned int skip_constants_count, struct d3dx_preshader *pres)
// {
//     ID3DXConstantTable *ctab;
//     D3DXCONSTANT_DESC *cdesc;
//     struct d3dx_parameter **inputs_param;
//     D3DXCONSTANTTABLE_DESC desc;
//     HRESULT hr;
//     D3DXHANDLE hc;
//     unsigned int i, j;
//
//     hr = D3DXGetShaderConstantTable((DWORD *)byte_code, &ctab);
//     if (FAILED(hr) || !ctab)
//     {
//         TRACE("Could not get CTAB data, hr %#lx.\n", hr);
//         /* returning OK, shaders and preshaders without CTAB are valid */
//         return D3D_OK;
//     }
//     if (FAILED(hr = ID3DXConstantTable_GetDesc(ctab, &desc)))
//     {
//         FIXME("Could not get CTAB desc, hr %#lx.\n", hr);
//         goto cleanup;
//     }
//
//     out->inputs = cdesc = malloc(sizeof(*cdesc) * desc.Constants);
//     out->inputs_param = inputs_param = malloc(sizeof(*inputs_param) * desc.Constants);
//     if (!cdesc || !inputs_param)
//     {
//         hr = E_OUTOFMEMORY;
//         goto cleanup;
//     }
//
//     for (i = 0; i < desc.Constants; ++i)
//     {
//         unsigned int index = out->input_count;
//         WORD constantinfo_reserved;
//
//         hc = ID3DXConstantTable_GetConstant(ctab, NULL, i);
//         if (!hc)
//         {
//             FIXME("Null constant handle.\n");
//             goto cleanup;
//         }
//         if (FAILED(hr = get_ctab_constant_desc(ctab, hc, &cdesc[index], &constantinfo_reserved)))
//             goto cleanup;
//         inputs_param[index] = get_parameter_by_name(parameters, NULL, cdesc[index].Name);
//         if (!inputs_param[index])
//         {
//             WARN("Could not find parameter %s in effect.\n", cdesc[index].Name);
//             continue;
//         }
//         if (cdesc[index].Class == D3DXPC_OBJECT)
//         {
//             TRACE("Object %s, parameter %p.\n", cdesc[index].Name, inputs_param[index]);
//             if (cdesc[index].RegisterSet != D3DXRS_SAMPLER || inputs_param[index]->class != D3DXPC_OBJECT
//                     || !is_param_type_sampler(inputs_param[index]->type))
//             {
//                 WARN("Unexpected object type, constant %s.\n", debugstr_a(cdesc[index].Name));
//                 hr = D3DERR_INVALIDCALL;
//                 goto cleanup;
//             }
//             if (max(inputs_param[index]->element_count, 1) < cdesc[index].RegisterCount)
//             {
//                 WARN("Register count exceeds parameter size, constant %s.\n", debugstr_a(cdesc[index].Name));
//                 hr = D3DERR_INVALIDCALL;
//                 goto cleanup;
//             }
//         }
//         if (!is_top_level_parameter(inputs_param[index]))
//         {
//             WARN("Expected top level parameter '%s'.\n", debugstr_a(cdesc[index].Name));
//             hr = E_FAIL;
//             goto cleanup;
//         }
//
//         for (j = 0; j < skip_constants_count; ++j)
//         {
//             if (!strcmp(cdesc[index].Name, skip_constants[j]))
//             {
//                 if (!constantinfo_reserved)
//                 {
//                     WARN("skip_constants parameter %s is not register bound.\n",
//                             cdesc[index].Name);
//                     hr = D3DERR_INVALIDCALL;
//                     goto cleanup;
//                 }
//                 TRACE("Skipping constant %s.\n", cdesc[index].Name);
//                 break;
//             }
//         }
//         if (j < skip_constants_count)
//             continue;
//         ++out->input_count;
//         if (inputs_param[index]->class == D3DXPC_OBJECT)
//             continue;
//         if (FAILED(hr = init_set_constants_param(out, ctab, hc, inputs_param[index])))
//             goto cleanup;
//     }
//     if (pres)
//         append_pres_const_sets_for_shader_input(out, pres);
//     if (out->const_set_count)
//     {
//         struct d3dx_const_param_eval_output *new_alloc;
//
//         qsort(out->const_set, out->const_set_count, sizeof(*out->const_set), compare_const_set);
//
//         i = 0;
//         while (i < out->const_set_count - 1)
//         {
//             if (out->const_set[i].constant_class == D3DXPC_FORCE_DWORD
//                     && out->const_set[i + 1].constant_class == D3DXPC_FORCE_DWORD
//                     && out->const_set[i].table == out->const_set[i + 1].table
//                     && out->const_set[i].register_index + out->const_set[i].register_count
//                     >= out->const_set[i + 1].register_index)
//             {
//                 assert(out->const_set[i].register_index + out->const_set[i].register_count
//                         <= out->const_set[i + 1].register_index + 1);
//                 out->const_set[i].register_count = out->const_set[i + 1].register_index + 1
//                         - out->const_set[i].register_index;
//                 memmove(&out->const_set[i + 1], &out->const_set[i + 2], sizeof(out->const_set[i])
//                         * (out->const_set_count - i - 2));
//                 --out->const_set_count;
//             }
//             else
//             {
//                 ++i;
//             }
//         }
//
//         new_alloc = realloc(out->const_set, sizeof(*out->const_set) * out->const_set_count);
//         if (new_alloc)
//         {
//             out->const_set = new_alloc;
//             out->const_set_size = out->const_set_count;
//         }
//         else
//         {
//             WARN("Out of memory.\n");
//         }
//     }
// cleanup:
//     ID3DXConstantTable_Release(ctab);
//     return hr;
// }
//
// static void update_table_size(unsigned int *table_sizes, unsigned int table, unsigned int max_register)
// {
//     if (table < PRES_REGTAB_COUNT)
//         table_sizes[table] = max(table_sizes[table], max_register + 1);
// }
//
// static void update_table_sizes_consts(unsigned int *table_sizes, struct d3dx_const_tab *ctab)
// {
//     unsigned int i, table, max_register;
//
//     for (i = 0; i < ctab->input_count; ++i)
//     {
//         if (!ctab->inputs[i].RegisterCount)
//             continue;
//         max_register = ctab->inputs[i].RegisterIndex + ctab->inputs[i].RegisterCount - 1;
//         table = ctab->regset2table[ctab->inputs[i].RegisterSet];
//         update_table_size(table_sizes, table, max_register);
//     }
// }
//
// static void dump_arg(struct d3dx_regstore *rs, const struct d3dx_pres_operand *arg, int component_count)
// {
//     static const char *xyzw_str = "xyzw";
//     unsigned int i, table, reg_offset;
//
//     table = arg->reg.table;
//     if (table == PRES_REGTAB_IMMED && arg->index_reg.table == PRES_REGTAB_COUNT)
//     {
//         TRACE("(");
//         for (i = 0; i < component_count; ++i)
//             TRACE(i < component_count - 1 ? "%.16e, " : "%.16e",
//                     ((double *)rs->tables[PRES_REGTAB_IMMED])[arg->reg.offset + i]);
//         TRACE(")");
//     }
//     else
//     {
//         reg_offset = get_reg_offset(table, arg->reg.offset);
//
//         if (arg->index_reg.table == PRES_REGTAB_COUNT)
//         {
//             if (table == PRES_REGTAB_INPUT && reg_offset < 2)
//                 TRACE("%s%s.", table_symbol[table], reg_offset ? "PSize" : "Pos");
//             else
//                 TRACE("%s%u.", table_symbol[table], reg_offset);
//         }
//         else
//         {
//             unsigned int index_reg;
//
//             index_reg = get_reg_offset(arg->index_reg.table, arg->index_reg.offset);
//             TRACE("%s[%u + %s%u.%c].", table_symbol[table], reg_offset,
//                     table_symbol[arg->index_reg.table], index_reg,
//                     xyzw_str[arg->index_reg.offset - get_offset_reg(arg->index_reg.table, index_reg)]);
//         }
//         for (i = 0; i < component_count; ++i)
//             TRACE("%c", xyzw_str[(arg->reg.offset + i) % 4]);
//     }
// }
//
// static void dump_registers(struct d3dx_const_tab *ctab)
// {
//     unsigned int table, i;
//
//     for (i = 0; i < ctab->input_count; ++i)
//     {
//         table = ctab->regset2table[ctab->inputs[i].RegisterSet];
//         TRACE("//   %-12s %s%-4u %u\n", ctab->inputs_param[i] ? ctab->inputs_param[i]->name : "(nil)",
//                 table_symbol[table], ctab->inputs[i].RegisterIndex, ctab->inputs[i].RegisterCount);
//     }
// }
//
// static void dump_ins(struct d3dx_regstore *rs, const struct d3dx_pres_ins *ins)
// {
//     unsigned int i;
//
//     TRACE("%s ", pres_op_info[ins->op].mnem);
//     dump_arg(rs, &ins->output, pres_op_info[ins->op].func_all_comps ? 1 : ins->component_count);
//     for (i = 0; i < pres_op_info[ins->op].input_count; ++i)
//     {
//         TRACE(", ");
//         dump_arg(rs, &ins->inputs[i], ins->scalar_op && !i ? 1 : ins->component_count);
//     }
//     TRACE("\n");
// }
//
// static void dump_preshader(struct d3dx_preshader *pres)
// {
//     unsigned int i, immediate_count = pres->regs.table_sizes[PRES_REGTAB_IMMED] * 4;
//     const double *immediates = pres->regs.tables[PRES_REGTAB_IMMED];
//
//     if (immediate_count)
//         TRACE("// Immediates:\n");
//     for (i = 0; i < immediate_count; ++i)
//     {
//         if (!(i % 4))
//             TRACE("// ");
//         TRACE("%.8e", immediates[i]);
//         if (i % 4 == 3)
//             TRACE("\n");
//         else
//             TRACE(", ");
//     }
//     TRACE("// Preshader registers:\n");
//     dump_registers(&pres->inputs);
//     TRACE("preshader\n");
//     for (i = 0; i < pres->ins_count; ++i)
//         dump_ins(&pres->regs, &pres->ins[i]);
// }
//
// static HRESULT parse_preshader(struct d3dx_preshader *pres, unsigned int *ptr, unsigned int count,
//         struct d3dx_parameters_store *parameters)
// {
//     unsigned int *p;
//     unsigned int i, j, const_count, magic;
//     double *dconst;
//     HRESULT hr;
//     unsigned int saved_word;
//     unsigned int section_size;
//
//     magic = *ptr;
//
//     TRACE("Preshader version %#x.\n", *ptr);
//
//     if (!count)
//     {
//         WARN("Unexpected end of byte code buffer.\n");
//         return D3DXERR_INVALIDDATA;
//     }
//
//     p = find_bytecode_comment(ptr + 1, count - 1, FOURCC_CLIT, &section_size);
//     if (p)
//     {
//         const_count = *p++;
//         if (const_count > (section_size - 1) / (sizeof(double) / sizeof(unsigned int)))
//         {
//             WARN("Byte code buffer ends unexpectedly.\n");
//             return D3DXERR_INVALIDDATA;
//         }
//         dconst = (double *)p;
//     }
//     else
//     {
//         const_count = 0;
//         dconst = NULL;
//     }
//     TRACE("%u double constants.\n", const_count);
//
//     p = find_bytecode_comment(ptr + 1, count - 1, FOURCC_FXLC, &section_size);
//     if (!p)
//     {
//         WARN("Could not find preshader code.\n");
//         return D3D_OK;
//     }
//     pres->ins_count = *p++;
//     --section_size;
//     if (pres->ins_count > UINT_MAX / sizeof(*pres->ins))
//     {
//         WARN("Invalid instruction count %u.\n", pres->ins_count);
//         return D3DXERR_INVALIDDATA;
//     }
//     TRACE("%u instructions.\n", pres->ins_count);
//     pres->ins = calloc(pres->ins_count, sizeof(*pres->ins));
//     if (!pres->ins)
//         return E_OUTOFMEMORY;
//     for (i = 0; i < pres->ins_count; ++i)
//     {
//         unsigned int *ptr_next;
//
//         ptr_next = parse_pres_ins(p, section_size, &pres->ins[i]);
//         if (!ptr_next)
//             return D3DXERR_INVALIDDATA;
//         section_size -= ptr_next - p;
//         p = ptr_next;
//     }
//
//     pres->inputs.regset2table = pres_regset2table;
//
//     saved_word = *ptr;
//     *ptr = 0xfffe0000;
//     hr = get_constants_desc(ptr, &pres->inputs, parameters, NULL, 0, NULL);
//     *ptr = saved_word;
//     if (FAILED(hr))
//         return hr;
//
//     if (const_count % get_reg_components(PRES_REGTAB_IMMED))
//     {
//         FIXME("const_count %u is not a multiple of %u.\n", const_count,
//                 get_reg_components(PRES_REGTAB_IMMED));
//         return D3DXERR_INVALIDDATA;
//     }
//     pres->regs.table_sizes[PRES_REGTAB_IMMED] = get_reg_offset(PRES_REGTAB_IMMED, const_count);
//     if (magic == FOURCC_TX_1)
//         pres->regs.table_sizes[PRES_REGTAB_INPUT] = 2;
//
//     update_table_sizes_consts(pres->regs.table_sizes, &pres->inputs);
//     for (i = 0; i < pres->ins_count; ++i)
//     {
//         for (j = 0; j < pres_op_info[pres->ins[i].op].input_count; ++j)
//         {
//             enum pres_reg_tables table;
//             unsigned int reg_idx;
//
//             if (pres->ins[i].inputs[j].index_reg.table == PRES_REGTAB_COUNT)
//             {
//                 unsigned int last_component_index = pres->ins[i].scalar_op && !j ? 0
//                         : pres->ins[i].component_count - 1;
//
//                 table = pres->ins[i].inputs[j].reg.table;
//                 reg_idx = get_reg_offset(table, pres->ins[i].inputs[j].reg.offset
//                         + last_component_index);
//             }
//             else
//             {
//                 table = pres->ins[i].inputs[j].index_reg.table;
//                 reg_idx = get_reg_offset(table, pres->ins[i].inputs[j].index_reg.offset);
//             }
//             if (reg_idx >= pres->regs.table_sizes[table])
//             {
//                 /* Native accepts these broken preshaders. */
//                 FIXME("Out of bounds register index, i %u, j %u, table %u, reg_idx %u, preshader parsing failed.\n",
//                         i, j, table, reg_idx);
//                 return D3DXERR_INVALIDDATA;
//             }
//         }
//         update_table_size(pres->regs.table_sizes, pres->ins[i].output.reg.table,
//                 get_reg_offset(pres->ins[i].output.reg.table, pres->ins[i].output.reg.offset));
//     }
//     if (FAILED(regstore_alloc_table(&pres->regs, PRES_REGTAB_IMMED)))
//         return E_OUTOFMEMORY;
//     regstore_set_values(&pres->regs, PRES_REGTAB_IMMED, dconst, 0, const_count);
//
//     return D3D_OK;
// }
//
// HRESULT d3dx_create_param_eval(struct d3dx_parameters_store *parameters, void *byte_code, unsigned int byte_code_size,
//         D3DXPARAMETER_TYPE type, struct d3dx_param_eval **peval_out, ULONG64 *version_counter,
//         const char **skip_constants, unsigned int skip_constants_count)
// {
//     struct d3dx_param_eval *peval;
//     unsigned int *ptr, *shader_ptr = NULL;
//     unsigned int i;
//     BOOL shader;
//     unsigned int count, pres_size;
//     HRESULT ret;
//
//     TRACE("parameters %p, byte_code %p, byte_code_size %u, type %u, peval_out %p.\n",
//             parameters, byte_code, byte_code_size, type, peval_out);
//
//     count = byte_code_size / sizeof(unsigned int);
//     if (!byte_code || !count)
//     {
//         *peval_out = NULL;
//         return D3D_OK;
//     }
//
//     peval = calloc(1, sizeof(*peval));
//     if (!peval)
//     {
//         ret = E_OUTOFMEMORY;
//         goto err_out;
//     }
//     peval->version_counter = version_counter;
//
//     peval->param_type = type;
//     switch (type)
//     {
//         case D3DXPT_VERTEXSHADER:
//         case D3DXPT_PIXELSHADER:
//             shader = TRUE;
//             break;
//         default:
//             shader = FALSE;
//             break;
//     }
//     peval->shader_inputs.regset2table = shad_regset2table;
//
//     ptr = (unsigned int *)byte_code;
//     if (shader)
//     {
//         if ((*ptr & 0xfffe0000) != 0xfffe0000)
//         {
//             FIXME("Invalid shader signature %#x.\n", *ptr);
//             ret = D3DXERR_INVALIDDATA;
//             goto err_out;
//         }
//         TRACE("Shader version %#x.\n", *ptr & 0xffff);
//         shader_ptr = ptr;
//         ptr = find_bytecode_comment(ptr + 1, count - 1, FOURCC_PRES, &pres_size);
//         if (!ptr)
//             TRACE("No preshader found.\n");
//     }
//     else
//     {
//         pres_size = count;
//     }
//
//     if (ptr && FAILED(ret = parse_preshader(&peval->pres, ptr, pres_size, parameters)))
//     {
//         FIXME("Failed parsing preshader, byte code for analysis follows.\n");
//         dump_bytecode(byte_code, byte_code_size);
//         goto err_out;
//     }
//
//     if (shader)
//     {
//         if (FAILED(ret = get_constants_desc(shader_ptr, &peval->shader_inputs, parameters,
//                 skip_constants, skip_constants_count, &peval->pres)))
//         {
//             TRACE("Could not get shader constant table, hr %#lx.\n", ret);
//             goto err_out;
//         }
//         update_table_sizes_consts(peval->pres.regs.table_sizes, &peval->shader_inputs);
//     }
//
//     for (i = PRES_REGTAB_FIRST_SHADER; i < PRES_REGTAB_COUNT; ++i)
//     {
//         if (FAILED(ret = regstore_alloc_table(&peval->pres.regs, i)))
//             goto err_out;
//     }
//
//     if (TRACE_ON(d3dx))
//     {
//         dump_bytecode(byte_code, byte_code_size);
//         dump_preshader(&peval->pres);
//         if (shader)
//         {
//             TRACE("// Shader registers:\n");
//             dump_registers(&peval->shader_inputs);
//         }
//     }
//     *peval_out = peval;
//     TRACE("Created parameter evaluator %p.\n", *peval_out);
//     return D3D_OK;
//
// err_out:
//     WARN("Error creating parameter evaluator.\n");
//     if (TRACE_ON(d3dx))
//         dump_bytecode(byte_code, byte_code_size);
//
//     d3dx_free_param_eval(peval);
//     *peval_out = NULL;
//     return ret;
// }
//
// static void d3dx_free_const_tab(struct d3dx_const_tab *ctab)
// {
//     free(ctab->inputs);
//     free(ctab->inputs_param);
//     free(ctab->const_set);
// }
//
// static void d3dx_free_preshader(struct d3dx_preshader *pres)
// {
//     free(pres->ins);
//
//     regstore_free_tables(&pres->regs);
//     d3dx_free_const_tab(&pres->inputs);
// }
//
// void d3dx_free_param_eval(struct d3dx_param_eval *peval)
// {
//     TRACE("peval %p.\n", peval);
//
//     if (!peval)
//         return;
//
//     d3dx_free_preshader(&peval->pres);
//     d3dx_free_const_tab(&peval->shader_inputs);
//     free(peval);
// }
//
// static void pres_int_from_float(void *out, const void *in, unsigned int count)
// {
//     unsigned int i;
//     const float *in_float = in;
//     int *out_int = out;
//
//     for (i = 0; i < count; ++i)
//         out_int[i] = in_float[i];
// }
//
// static void pres_bool_from_value(void *out, const void *in, unsigned int count)
// {
//     unsigned int i;
//     const DWORD *in_dword = in;
//     BOOL *out_bool = out;
//
//     for (i = 0; i < count; ++i)
//         out_bool[i] = !!in_dword[i];
// }
//
// static void pres_float_from_int(void *out, const void *in, unsigned int count)
// {
//     unsigned int i;
//     const int *in_int = in;
//     float *out_float = out;
//
//     for (i = 0; i < count; ++i)
//         out_float[i] = in_int[i];
// }
//
// static void pres_float_from_bool(void *out, const void *in, unsigned int count)
// {
//     unsigned int i;
//     const BOOL *in_bool = in;
//     float *out_float = out;
//
//     for (i = 0; i < count; ++i)
//         out_float[i] = !!in_bool[i];
// }
//
// static void pres_int_from_bool(void *out, const void *in, unsigned int count)
// {
//     unsigned int i;
//     const float *in_bool = in;
//     int *out_int = out;
//
//     for (i = 0; i < count; ++i)
//         out_int[i] = !!in_bool[i];
// }
//
// static void regstore_set_data(struct d3dx_regstore *rs, unsigned int table,
//         unsigned int offset, const unsigned int *in, unsigned int count, enum pres_value_type param_type)
// {
//     typedef void (*conv_func)(void *out, const void *in, unsigned int count);
//     static const conv_func set_const_funcs[PRES_VT_COUNT][PRES_VT_COUNT] =
//     {
//         {NULL,                 NULL, pres_int_from_float, pres_bool_from_value},
//         {NULL,                 NULL, NULL,                NULL},
//         {pres_float_from_int,  NULL, NULL,                pres_bool_from_value},
//         {pres_float_from_bool, NULL, pres_int_from_bool,  NULL}
//     };
//     enum pres_value_type table_type = table_info[table].type;
//
//     if (param_type == table_type)
//     {
//         regstore_set_values(rs, table, in, offset, count);
//         return;
//     }
//
//     set_const_funcs[param_type][table_type]((unsigned int *)rs->tables[table] + offset, in, count);
// }
//
// static HRESULT set_constants_device(ID3DXEffectStateManager *manager, struct IDirect3DDevice9 *device,
//         D3DXPARAMETER_TYPE type, enum pres_reg_tables table, void *ptr,
//         unsigned int start, unsigned int count)
// {
//     if (type == D3DXPT_VERTEXSHADER)
//     {
//         switch(table)
//         {
//             case PRES_REGTAB_OCONST:
//                 return SET_D3D_STATE_(manager, device, SetVertexShaderConstantF, start, ptr, count);
//             case PRES_REGTAB_OICONST:
//                 return SET_D3D_STATE_(manager, device, SetVertexShaderConstantI, start, ptr, count);
//             case PRES_REGTAB_OBCONST:
//                 return SET_D3D_STATE_(manager, device, SetVertexShaderConstantB, start, ptr, count);
//             default:
//                 FIXME("Unexpected register table %u.\n", table);
//                 return D3DERR_INVALIDCALL;
//         }
//     }
//     else if (type == D3DXPT_PIXELSHADER)
//     {
//         switch(table)
//         {
//             case PRES_REGTAB_OCONST:
//                 return SET_D3D_STATE_(manager, device, SetPixelShaderConstantF, start, ptr, count);
//             case PRES_REGTAB_OICONST:
//                 return SET_D3D_STATE_(manager, device, SetPixelShaderConstantI, start, ptr, count);
//             case PRES_REGTAB_OBCONST:
//                 return SET_D3D_STATE_(manager, device, SetPixelShaderConstantB, start, ptr, count);
//             default:
//                 FIXME("Unexpected register table %u.\n", table);
//                 return D3DERR_INVALIDCALL;
//         }
//     }
//     else
//     {
//         FIXME("Unexpected parameter type %u.\n", type);
//         return D3DERR_INVALIDCALL;
//     }
// }
//
// static HRESULT set_constants(struct d3dx_regstore *rs, struct d3dx_const_tab *const_tab,
//         ULONG64 new_update_version, ID3DXEffectStateManager *manager, struct IDirect3DDevice9 *device,
//         D3DXPARAMETER_TYPE type, BOOL device_update_all, BOOL pres_dirty)
// {
//     unsigned int const_idx;
//     unsigned int current_start = 0, current_count = 0;
//     enum pres_reg_tables current_table = PRES_REGTAB_COUNT;
//     BOOL update_device = manager || device;
//     HRESULT hr, result = D3D_OK;
//     ULONG64 update_version = const_tab->update_version;
//
//     for (const_idx = 0; const_idx < const_tab->const_set_count; ++const_idx)
//     {
//         struct d3dx_const_param_eval_output *const_set = &const_tab->const_set[const_idx];
//         enum pres_reg_tables table = const_set->table;
//         struct d3dx_parameter *param = const_set->param;
//         unsigned int element, i, j, start_offset;
//         struct const_upload_info info;
//         unsigned int *data;
//         enum pres_value_type param_type;
//
//         if (!(param && is_param_dirty(param, update_version)))
//             continue;
//
//         data = param->data;
//         start_offset = get_offset_reg(table, const_set->register_index);
//         if (const_set->direct_copy)
//         {
//             regstore_set_values(rs, table, data, start_offset,
//                     get_offset_reg(table, const_set->register_count));
//             continue;
//         }
//         param_type = table_type_from_param_type(param->type);
//         if (const_set->constant_class == D3DXPC_SCALAR || const_set->constant_class == D3DXPC_VECTOR)
//         {
//             unsigned int count = max(param->rows, param->columns);
//
//             if (count >= get_reg_components(table))
//             {
//                 regstore_set_data(rs, table, start_offset, data,
//                         count * const_set->element_count, param_type);
//             }
//             else
//             {
//                 for (element = 0; element < const_set->element_count; ++element)
//                     regstore_set_data(rs, table, start_offset + get_offset_reg(table, element),
//                             &data[element * count], count, param_type);
//             }
//             continue;
//         }
//         get_const_upload_info(const_set, &info);
//         for (element = 0; element < const_set->element_count; ++element)
//         {
//             unsigned int *out = (unsigned int *)rs->tables[table] + start_offset;
//
//             /* Store reshaped but (possibly) not converted yet data temporarily in the same constants buffer.
//              * All the supported types of parameters and table values have the same size. */
//             if (info.transpose)
//             {
//                 for (i = 0; i < info.major_count; ++i)
//                     for (j = 0; j < info.minor; ++j)
//                         out[i * info.major_stride + j] = data[i + j * info.major];
//
//                 for (j = 0; j < info.minor_remainder; ++j)
//                     out[i * info.major_stride + j] = data[i + j * info.major];
//             }
//             else
//             {
//                 for (i = 0; i < info.major_count; ++i)
//                     for (j = 0; j < info.minor; ++j)
//                         out[i * info.major_stride + j] = data[i * info.minor + j];
//             }
//             start_offset += get_offset_reg(table, const_set->register_count);
//             data += param->rows * param->columns;
//         }
//         start_offset = get_offset_reg(table, const_set->register_index);
//         if (table_info[table].type != param_type)
//             regstore_set_data(rs, table, start_offset, (unsigned int *)rs->tables[table] + start_offset,
//                     get_offset_reg(table, const_set->register_count) * const_set->element_count, param_type);
//     }
//     const_tab->update_version = new_update_version;
//     if (!update_device)
//         return D3D_OK;
//
//     for (const_idx = 0; const_idx < const_tab->const_set_count; ++const_idx)
//     {
//         struct d3dx_const_param_eval_output *const_set = &const_tab->const_set[const_idx];
//
//         if (device_update_all || (const_set->param
//                 ? is_param_dirty(const_set->param, update_version) : pres_dirty))
//         {
//             enum pres_reg_tables table = const_set->table;
//
//             if (table == current_table && current_start + current_count == const_set->register_index)
//             {
//                 current_count += const_set->register_count * const_set->element_count;
//             }
//             else
//             {
//                 if (current_count)
//                 {
//                     if (FAILED(hr = set_constants_device(manager, device, type, current_table,
//                             (DWORD *)rs->tables[current_table]
//                             + get_offset_reg(current_table, current_start), current_start, current_count)))
//                         result = hr;
//                 }
//                 current_table = table;
//                 current_start = const_set->register_index;
//                 current_count = const_set->register_count * const_set->element_count;
//             }
//         }
//     }
//     if (current_count)
//     {
//         if (FAILED(hr = set_constants_device(manager, device, type, current_table,
//                 (DWORD *)rs->tables[current_table]
//                 + get_offset_reg(current_table, current_start), current_start, current_count)))
//             result = hr;
//     }
//     return result;
// }
//
// static double exec_get_reg_value(struct d3dx_regstore *rs, enum pres_reg_tables table, unsigned int offset)
// {
//     return regstore_get_double(rs, table, offset);
// }
//
// static double exec_get_arg(struct d3dx_regstore *rs, const struct d3dx_pres_operand *opr, unsigned int comp)
// {
//     unsigned int offset, base_index, reg_index, table;
//
//     table = opr->reg.table;
//
//     if (opr->index_reg.table == PRES_REGTAB_COUNT)
//         base_index = 0;
//     else
//         base_index = lrint(exec_get_reg_value(rs, opr->index_reg.table, opr->index_reg.offset));
//
//     offset = get_offset_reg(table, base_index) + opr->reg.offset + comp;
//     reg_index = get_reg_offset(table, offset);
//
//     if (reg_index >= rs->table_sizes[table])
//     {
//         unsigned int wrap_size;
//
//         if (table == PRES_REGTAB_CONST)
//         {
//             /* As it can be guessed from tests, offset into floating constant table is wrapped
//              * to the nearest power of 2 and not to the actual table size. */
//             for (wrap_size = 1; wrap_size < rs->table_sizes[table]; wrap_size <<= 1)
//                 ;
//         }
//         else
//         {
//             wrap_size = rs->table_sizes[table];
//         }
//         WARN("Wrapping register index %u, table %u, wrap_size %u, table size %u.\n",
//                 reg_index, table, wrap_size, rs->table_sizes[table]);
//         reg_index %= wrap_size;
//
//         if (reg_index >= rs->table_sizes[table])
//             return 0.0;
//
//         offset = get_offset_reg(table, reg_index) + offset % get_reg_components(table);
//     }
//
//     return exec_get_reg_value(rs, table, offset);
// }
//
// static void exec_set_arg(struct d3dx_regstore *rs, const struct d3dx_pres_reg *reg,
//         unsigned int comp, double res)
// {
//     regstore_set_double(rs, reg->table, reg->offset + comp, res);
// }
//
// #define ARGS_ARRAY_SIZE 8
// static HRESULT execute_preshader(struct d3dx_preshader *pres)
// {
//     unsigned int i, j, k;
//     double args[ARGS_ARRAY_SIZE];
//     double res;
//
//     for (i = 0; i < pres->ins_count; ++i)
//     {
//         const struct d3dx_pres_ins *ins;
//         const struct op_info *oi;
//
//         ins = &pres->ins[i];
//         oi = &pres_op_info[ins->op];
//         if (oi->func_all_comps)
//         {
//             if (oi->input_count * ins->component_count > ARGS_ARRAY_SIZE)
//             {
//                 FIXME("Too many arguments (%u) for one instruction.\n", oi->input_count * ins->component_count);
//                 return E_FAIL;
//             }
//             for (k = 0; k < oi->input_count; ++k)
//                 for (j = 0; j < ins->component_count; ++j)
//                     args[k * ins->component_count + j] = exec_get_arg(&pres->regs, &ins->inputs[k],
//                             ins->scalar_op && !k ? 0 : j);
//             res = oi->func(args, ins->component_count);
//
//             /* only 'dot' instruction currently falls here */
//             exec_set_arg(&pres->regs, &ins->output.reg, 0, res);
//         }
//         else
//         {
//             for (j = 0; j < ins->component_count; ++j)
//             {
//                 for (k = 0; k < oi->input_count; ++k)
//                     args[k] = exec_get_arg(&pres->regs, &ins->inputs[k], ins->scalar_op && !k ? 0 : j);
//                 res = oi->func(args, ins->component_count);
//                 exec_set_arg(&pres->regs, &ins->output.reg, j, res);
//             }
//         }
//     }
//     return D3D_OK;
// }
//
// static BOOL is_const_tab_input_dirty(struct d3dx_const_tab *ctab, ULONG64 update_version)
// {
//     unsigned int i;
//
//     if (update_version == ULONG64_MAX)
//         update_version = ctab->update_version;
//     for (i = 0; i < ctab->input_count; ++i)
//     {
//         if (is_top_level_param_dirty(top_level_parameter_from_parameter(ctab->inputs_param[i]),
//                 update_version))
//             return TRUE;
//     }
//     return FALSE;
// }
//
// BOOL is_param_eval_input_dirty(struct d3dx_param_eval *peval, ULONG64 update_version)
// {
//     return is_const_tab_input_dirty(&peval->pres.inputs, update_version)
//             || is_const_tab_input_dirty(&peval->shader_inputs, update_version);
// }
//
// HRESULT d3dx_evaluate_parameter(struct d3dx_param_eval *peval, const struct d3dx_parameter *param,
//         void *param_value)
// {
//     HRESULT hr;
//     unsigned int i;
//     unsigned int elements, elements_param, elements_table;
//     BOOL is_dirty;
//     float *oc;
//
//     TRACE("peval %p, param %p, param_value %p.\n", peval, param, param_value);
//
//     if ((is_dirty = is_const_tab_input_dirty(&peval->pres.inputs, ULONG64_MAX)))
//     {
//         set_constants(&peval->pres.regs, &peval->pres.inputs,
//                 next_update_version(peval->version_counter), NULL, NULL,
//                 peval->param_type, FALSE, FALSE);
//     }
//
//     if (is_dirty || peval->pres.regs.table_sizes[PRES_REGTAB_INPUT])
//     {
//         if (FAILED(hr = execute_preshader(&peval->pres)))
//             return hr;
//     }
//
//     elements_table = get_offset_reg(PRES_REGTAB_OCONST, peval->pres.regs.table_sizes[PRES_REGTAB_OCONST]);
//     elements_param = param->bytes / sizeof(unsigned int);
//     elements = min(elements_table, elements_param);
//     oc = (float *)peval->pres.regs.tables[PRES_REGTAB_OCONST];
//     for (i = 0; i < elements; ++i)
//         set_number((unsigned int *)param_value + i, param->type, oc + i, D3DXPT_FLOAT);
//     return D3D_OK;
// }
//
// HRESULT d3dx_param_eval_set_shader_constants(ID3DXEffectStateManager *manager, struct IDirect3DDevice9 *device,
//         struct d3dx_param_eval *peval, BOOL update_all)
// {
//     HRESULT hr;
//     struct d3dx_preshader *pres = &peval->pres;
//     struct d3dx_regstore *rs = &pres->regs;
//     ULONG64 new_update_version = next_update_version(peval->version_counter);
//     BOOL pres_dirty = FALSE;
//
//     TRACE("device %p, peval %p, param_type %u.\n", device, peval, peval->param_type);
//
//     if (is_const_tab_input_dirty(&pres->inputs, ULONG64_MAX))
//     {
//         set_constants(rs, &pres->inputs, new_update_version,
//                 NULL, NULL, peval->param_type, FALSE, FALSE);
//         if (FAILED(hr = execute_preshader(pres)))
//             return hr;
//         pres_dirty = TRUE;
//     }
//
//     return set_constants(rs, &peval->shader_inputs, new_update_version,
//             manager, device, peval->param_type, update_all, pres_dirty);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
