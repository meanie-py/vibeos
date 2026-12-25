use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const OP_add: jsop_t = 0;
pub const OP_and: jsop_t = 1;
pub const OP_array: jsop_t = 2;
pub const OP_assign: jsop_t = 3;
pub const OP_assign_call: jsop_t = 4;
pub const OP_bool: jsop_t = 5;
pub const OP_bneg: jsop_t = 6;
pub const OP_call: jsop_t = 7;
pub const OP_call_eval: jsop_t = 8;
pub const OP_call_member: jsop_t = 9;
pub const OP_carray: jsop_t = 10;
pub const OP_carray_set: jsop_t = 11;
pub const OP_case: jsop_t = 12;
pub const OP_cnd_nz: jsop_t = 13;
pub const OP_cnd_z: jsop_t = 14;
pub const OP_delete: jsop_t = 15;
pub const OP_delete_ident: jsop_t = 16;
pub const OP_div: jsop_t = 17;
pub const OP_double: jsop_t = 18;
pub const OP_end_finally: jsop_t = 19;
pub const OP_enter_catch: jsop_t = 20;
pub const OP_eq: jsop_t = 21;
pub const OP_eq2: jsop_t = 22;
pub const OP_forin: jsop_t = 23;
pub const OP_func: jsop_t = 24;
pub const OP_gt: jsop_t = 25;
pub const OP_gteq: jsop_t = 26;
pub const OP_ident: jsop_t = 27;
pub const OP_identid: jsop_t = 28;
pub const OP_in: jsop_t = 29;
pub const OP_instanceof: jsop_t = 30;
pub const OP_int: jsop_t = 31;
pub const OP_jmp: jsop_t = 32;
pub const OP_jmp_z: jsop_t = 33;
pub const OP_local: jsop_t = 34;
pub const OP_local_ref: jsop_t = 35;
pub const OP_lshift: jsop_t = 36;
pub const OP_lt: jsop_t = 37;
pub const OP_lteq: jsop_t = 38;
pub const OP_member: jsop_t = 39;
pub const OP_memberid: jsop_t = 40;
pub const OP_minus: jsop_t = 41;
pub const OP_mod: jsop_t = 42;
pub const OP_mul: jsop_t = 43;
pub const OP_neg: jsop_t = 44;
pub const OP_neq: jsop_t = 45;
pub const OP_neq2: jsop_t = 46;
pub const OP_new: jsop_t = 47;
pub const OP_new_obj: jsop_t = 48;
pub const OP_null: jsop_t = 49;
pub const OP_obj_prop: jsop_t = 50;
pub const OP_or: jsop_t = 51;
pub const OP_pop: jsop_t = 52;
pub const OP_pop_except: jsop_t = 53;
pub const OP_pop_scope: jsop_t = 54;
pub const OP_postinc: jsop_t = 55;
pub const OP_preinc: jsop_t = 56;
pub const OP_push_acc: jsop_t = 57;
pub const OP_push_except: jsop_t = 58;
pub const OP_push_block_scope: jsop_t = 59;
pub const OP_push_with_scope: jsop_t = 60;
pub const OP_regexp: jsop_t = 61;
pub const OP_rshift: jsop_t = 62;
pub const OP_rshift2: jsop_t = 63;
pub const OP_str: jsop_t = 64;
pub const OP_this: jsop_t = 65;
pub const OP_throw: jsop_t = 66;
pub const OP_throw_ref: jsop_t = 67;
pub const OP_throw_type: jsop_t = 68;
pub const OP_tonum: jsop_t = 69;
pub const OP_typeof: jsop_t = 70;
pub const OP_typeofid: jsop_t = 71;
pub const OP_typeofident: jsop_t = 72;
pub const OP_refval: jsop_t = 73;
pub const OP_ret: jsop_t = 74;
pub const OP_set_member: jsop_t = 75;
pub const OP_setret: jsop_t = 76;
pub const OP_sub: jsop_t = 77;
pub const OP_to_string: jsop_t = 78;
pub const OP_undefined: jsop_t = 79;
pub const OP_void: jsop_t = 80;
pub const OP_xor: jsop_t = 81;


#[repr(C)]
pub union instr_t_u {
    pub arg: [instr_arg_t; 2],
    pub dbl: f64,
}


#[repr(C)]
pub struct function_code_t_variables {
    pub name: BSTR,
    pub func_id: i32, // -1 if not a function
}

#[repr(C)]
pub struct _bytecode_t_def {
    pub ref_: LONG,
    pub is_persistent: BOOL,

    pub instrs: *mut instr_t,
    pub heap: heap_pool_t,

    pub global_code: function_code_t,
    pub named_item: *mut named_item_t,

    pub source: *mut WCHAR,
    pub source_context: UINT64,
    pub start_line: u32,

    pub bstr_pool: *mut BSTR,
    pub bstr_pool_size: u32,
    pub bstr_cnt: u32,

    pub str_pool: *mut *mut jsstr_t,
    pub str_pool_size: u32,
    pub str_cnt: u32,

    pub entry: list,
}

pub unsafe extern "C" fn bytecode_addref(code: *mut bytecode_t) -> *mut bytecode_t {
    (*code).ref_ += 1;
    return code;
}

pub unsafe extern "C" fn scope_addref(mut scope: *mut scope_chain_t) -> *mut scope_chain_t {
    jsdisp_addref(core::ptr::addr_of_mut!((*scope).dispex));
    return scope;
}

pub unsafe extern "C" fn scope_release(scope: *mut scope_chain_t) {
    jsdisp_release(core::ptr::addr_of_mut!((*scope).dispex));
}
