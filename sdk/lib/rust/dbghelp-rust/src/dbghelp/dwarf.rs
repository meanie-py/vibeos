use crate::dbghelp::dbghelp::process_find_by_handle;
use crate::prelude::*;
use core::ffi::c_void;
// dwarf.h enumerators (dll/win32/dbghelp/dwarf.h): C enum values, which are int-typed.
pub const DW_ATE_void: c_int = 0x0;
pub const DW_AT_abstract_origin: c_int = 0x31;
pub const DW_AT_bit_offset: c_int = 0x0c;
pub const DW_AT_bit_size: c_int = 0x0d;
pub const DW_AT_byte_size: c_int = 0x0b;
pub const DW_AT_comp_dir: c_int = 0x1b;
pub const DW_AT_const_value: c_int = 0x1c;
pub const DW_AT_count: c_int = 0x37;
pub const DW_AT_data_member_location: c_int = 0x38;
pub const DW_AT_declaration: c_int = 0x3c;
pub const DW_AT_encoding: c_int = 0x3e;
pub const DW_AT_external: c_int = 0x3f;
pub const DW_AT_frame_base: c_int = 0x40;
pub const DW_AT_high_pc: c_int = 0x12;
pub const DW_AT_inline: c_int = 0x20;
pub const DW_AT_location: c_int = 0x02;
pub const DW_AT_low_pc: c_int = 0x11;
pub const DW_AT_lower_bound: c_int = 0x22;
pub const DW_AT_name: c_int = 0x03;
pub const DW_AT_ranges: c_int = 0x55;
pub const DW_AT_sibling: c_int = 0x01;
pub const DW_AT_specification: c_int = 0x47;
pub const DW_AT_stmt_list: c_int = 0x10;
pub const DW_AT_type: c_int = 0x49;
pub const DW_AT_upper_bound: c_int = 0x2f;
pub const DW_CFA_GNU_args_size: c_int = 0x2e;
pub const DW_CFA_advance_loc: c_int = 0x40;
pub const DW_CFA_advance_loc1: c_int = 0x02;
pub const DW_CFA_advance_loc2: c_int = 0x03;
pub const DW_CFA_advance_loc4: c_int = 0x04;
pub const DW_CFA_def_cfa: c_int = 0x0c;
pub const DW_CFA_def_cfa_expression: c_int = 0x0f;
pub const DW_CFA_def_cfa_offset: c_int = 0x0e;
pub const DW_CFA_def_cfa_offset_sf: c_int = 0x13;
pub const DW_CFA_def_cfa_register: c_int = 0x0d;
pub const DW_CFA_def_cfa_sf: c_int = 0x12;
pub const DW_CFA_expression: c_int = 0x10;
pub const DW_CFA_nop: c_int = 0x00;
pub const DW_CFA_offset: c_int = 0x80;
pub const DW_CFA_offset_extended: c_int = 0x05;
pub const DW_CFA_offset_extended_sf: c_int = 0x11;
pub const DW_CFA_register: c_int = 0x09;
pub const DW_CFA_remember_state: c_int = 0x0a;
pub const DW_CFA_restore: c_int = 0xc0;
pub const DW_CFA_restore_extended: c_int = 0x06;
pub const DW_CFA_restore_state: c_int = 0x0b;
pub const DW_CFA_same_value: c_int = 0x08;
pub const DW_CFA_set_loc: c_int = 0x01;
pub const DW_CFA_undefined: c_int = 0x07;
pub const DW_CFA_val_expression: c_int = 0x16;
pub const DW_FORM_addr: c_int = 0x01;
pub const DW_FORM_block: c_int = 0x09;
pub const DW_FORM_block1: c_int = 0x0a;
pub const DW_FORM_block2: c_int = 0x03;
pub const DW_FORM_block4: c_int = 0x04;
pub const DW_FORM_data1: c_int = 0x0b;
pub const DW_FORM_data2: c_int = 0x05;
pub const DW_FORM_data4: c_int = 0x06;
pub const DW_FORM_data8: c_int = 0x07;
pub const DW_FORM_flag: c_int = 0x0c;
pub const DW_FORM_flag_present: c_int = 0x19;
pub const DW_FORM_ref1: c_int = 0x11;
pub const DW_FORM_ref2: c_int = 0x12;
pub const DW_FORM_ref4: c_int = 0x13;
pub const DW_FORM_ref8: c_int = 0x14;
pub const DW_FORM_ref_addr: c_int = 0x10;
pub const DW_FORM_ref_udata: c_int = 0x15;
pub const DW_FORM_sdata: c_int = 0x0d;
pub const DW_FORM_string: c_int = 0x08;
pub const DW_FORM_strp: c_int = 0x0e;
pub const DW_FORM_udata: c_int = 0x0f;
pub const DW_OP_GNU_encoded_addr: c_int = 0xf1;
pub const DW_OP_abs: c_int = 0x19;
pub const DW_OP_addr: c_int = 0x03;
pub const DW_OP_and: c_int = 0x1a;
pub const DW_OP_bra: c_int = 0x28;
pub const DW_OP_breg0: c_int = 0x70;
pub const DW_OP_breg31: c_int = 0x8f;
pub const DW_OP_bregx: c_int = 0x92;
pub const DW_OP_const1s: c_int = 0x09;
pub const DW_OP_const1u: c_int = 0x08;
pub const DW_OP_const2s: c_int = 0x0b;
pub const DW_OP_const2u: c_int = 0x0a;
pub const DW_OP_const4s: c_int = 0x0d;
pub const DW_OP_const4u: c_int = 0x0c;
pub const DW_OP_const8s: c_int = 0x0f;
pub const DW_OP_const8u: c_int = 0x0e;
pub const DW_OP_consts: c_int = 0x11;
pub const DW_OP_constu: c_int = 0x10;
pub const DW_OP_deref: c_int = 0x06;
pub const DW_OP_deref_size: c_int = 0x94;
pub const DW_OP_div: c_int = 0x1b;
pub const DW_OP_drop: c_int = 0x13;
pub const DW_OP_dup: c_int = 0x12;
pub const DW_OP_eq: c_int = 0x29;
pub const DW_OP_ge: c_int = 0x2a;
pub const DW_OP_gt: c_int = 0x2b;
pub const DW_OP_le: c_int = 0x2c;
pub const DW_OP_lit0: c_int = 0x30;
pub const DW_OP_lit31: c_int = 0x4f;
pub const DW_OP_lo_user: c_int = 0xe0;
pub const DW_OP_lt: c_int = 0x2d;
pub const DW_OP_minus: c_int = 0x1c;
pub const DW_OP_mod: c_int = 0x1d;
pub const DW_OP_mul: c_int = 0x1e;
pub const DW_OP_ne: c_int = 0x2e;
pub const DW_OP_neg: c_int = 0x1f;
pub const DW_OP_nop: c_int = 0x96;
pub const DW_OP_not: c_int = 0x20;
pub const DW_OP_or: c_int = 0x21;
pub const DW_OP_over: c_int = 0x14;
pub const DW_OP_pick: c_int = 0x15;
pub const DW_OP_plus: c_int = 0x22;
pub const DW_OP_plus_uconst: c_int = 0x23;
pub const DW_OP_reg0: c_int = 0x50;
pub const DW_OP_reg31: c_int = 0x6f;
pub const DW_OP_regx: c_int = 0x90;
pub const DW_OP_rot: c_int = 0x17;
pub const DW_OP_shl: c_int = 0x24;
pub const DW_OP_shr: c_int = 0x25;
pub const DW_OP_shra: c_int = 0x26;
pub const DW_OP_skip: c_int = 0x2f;
pub const DW_OP_swap: c_int = 0x16;
pub const DW_OP_xor: c_int = 0x27;
pub const DW_TAG_GNU_call_site: c_int = 0x4109;
pub const DW_TAG_array_type: c_int = 0x01;
pub const DW_TAG_base_type: c_int = 0x24;
pub const DW_TAG_class_type: c_int = 0x02;
pub const DW_TAG_compile_unit: c_int = 0x11;
pub const DW_TAG_const_type: c_int = 0x26;
pub const DW_TAG_enumeration_type: c_int = 0x04;
pub const DW_TAG_enumerator: c_int = 0x28;
pub const DW_TAG_formal_parameter: c_int = 0x05;
pub const DW_TAG_imported_declaration: c_int = 0x08;
pub const DW_TAG_imported_module: c_int = 0x3a;
pub const DW_TAG_inlined_subroutine: c_int = 0x1d;
pub const DW_TAG_label: c_int = 0x0a;
pub const DW_TAG_lexical_block: c_int = 0x0b;
pub const DW_TAG_namespace: c_int = 0x39;
pub const DW_TAG_pointer_type: c_int = 0x0f;
pub const DW_TAG_ptr_to_member_type: c_int = 0x1f;
pub const DW_TAG_reference_type: c_int = 0x10;
pub const DW_TAG_structure_type: c_int = 0x13;
pub const DW_TAG_subprogram: c_int = 0x2e;
pub const DW_TAG_subrange_type: c_int = 0x21;
pub const DW_TAG_subroutine_type: c_int = 0x15;
pub const DW_TAG_typedef: c_int = 0x16;
pub const DW_TAG_union_type: c_int = 0x17;
pub const DW_TAG_unspecified_parameters: c_int = 0x18;
pub const DW_TAG_unspecified_type: c_int = 0x3b;
pub const DW_TAG_variable: c_int = 0x34;
pub const DW_TAG_volatile_type: c_int = 0x35;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct dwarf2_abbrev_entry_attr_s {
    pub attribute: ULONG_PTR,
    pub form: ULONG_PTR,
    pub next: *mut dwarf2_abbrev_entry_attr_s,
}
pub type dwarf2_abbrev_entry_attr_t = dwarf2_abbrev_entry_attr_s;
pub type Pdwarf2_abbrev_entry_attr_t = *mut dwarf2_abbrev_entry_attr_t;

#[repr(C)]
pub struct dwarf2_abbrev_entry_s {
    pub entry_code: ULONG_PTR,
    pub tag: ULONG_PTR,
    pub have_child: u8,
    pub num_attr: u32,
    pub attrs: *mut dwarf2_abbrev_entry_attr_t,
}
pub type dwarf2_abbrev_entry_t = dwarf2_abbrev_entry_s;
pub type Pdwarf2_abbrev_entry_t = *mut dwarf2_abbrev_entry_t;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct dwarf2_block {
    pub size: u32,
    pub ptr: *const u8,
}

// enum { attr_direct, attr_abstract_origin, attr_specification }
pub const attr_direct: u32 = 0;
pub const attr_abstract_origin: u32 = 1;
pub const attr_specification: u32 = 2;

#[repr(C)]
pub union attribute_u {
    pub uvalue: ULONG_PTR,
    pub lluvalue: ULONGLONG,
    pub svalue: LONG_PTR,
    pub string: *const i8,
    pub block: dwarf2_block,
}

#[repr(C)]
pub struct attribute {
    pub form: ULONG_PTR,
    pub gotten_from: u32,
    pub u: attribute_u,
}

#[repr(C)]
pub struct dwarf2_debug_info_s {
    pub abbrev: *const dwarf2_abbrev_entry_t,
    pub symt: *mut symt,
    pub data: *mut *const u8,
    pub children: vector,
    pub parent: *mut dwarf2_debug_info_s,
}
pub type dwarf2_debug_info_t = dwarf2_debug_info_s;
pub type Pdwarf2_debug_info_t = *mut dwarf2_debug_info_t;

#[repr(C)]
pub struct dwarf2_section_s {
    pub compressed: BOOL,
    pub address: *const u8,
    pub size: u32,
    pub rva: DWORD_PTR,
}
pub type dwarf2_section_t = dwarf2_section_s;
pub type Pdwarf2_section_t = *mut dwarf2_section_t;

// enum dwarf2_sections { section_debug, section_string, section_abbrev, section_line, section_ranges, section_max }
pub const section_debug: u32 = 0;
pub const section_string: u32 = 1;
pub const section_abbrev: u32 = 2;
pub const section_line: u32 = 3;
pub const section_ranges: u32 = 4;
pub const section_max: u32 = 5;

#[repr(C)]
pub struct dwarf2_traverse_context_s {
    pub data: *const u8,
    pub end_data: *const u8,
    pub word_size: u8,
}
pub type dwarf2_traverse_context_t = dwarf2_traverse_context_s;
pub type Pdwarf2_traverse_context_t = *mut dwarf2_traverse_context_t;

pub const sc_void: usize = 0;
pub const sc_int1: usize = 1;
pub const sc_int2: usize = 2;
pub const sc_int4: usize = 3;
pub const sc_num: usize = 4;

#[repr(C)]
pub struct dwarf2_parse_context_s {
    pub sections: *const dwarf2_section_t,
    pub section: u32,
    pub pool: pool,
    pub module: *mut module,
    pub compiland: *mut symt_compiland,
    pub thunks: *const elf_thunk_area,
    pub abbrev_table: sparse_array,
    pub debug_info_table: sparse_array,
    pub load_offset: ULONG_PTR,
    pub ref_offset: ULONG_PTR,
    pub symt_cache: [*mut symt; sc_num], // void, int1, int2, int4
    pub cpp_name: *mut i8,
}
pub type dwarf2_parse_context_t = dwarf2_parse_context_s;
pub type Pdwarf2_parse_context_t = *mut dwarf2_parse_context_t;

pub const loc_dwarf2_location_list: u32 = loc_user as u32 + 0;
pub const loc_dwarf2_block: u32 = loc_user as u32 + 1;

pub const Wine_DW_no_register: ::core::ffi::c_int = 0x7FFFFFFF;

#[repr(C)]
pub struct dwarf2_subprogram_s {
    pub ctx: *mut dwarf2_parse_context_t,
    pub func: *mut symt_function,
    pub non_computed_variable: BOOL,
    pub frame: location,
}
pub type dwarf2_subprogram_t = dwarf2_subprogram_s;
pub type Pdwarf2_subprogram_t = *mut dwarf2_subprogram_t;

// enum reg_rule
pub const RULE_UNSET: u32 = 0;          // not set at all
pub const RULE_UNDEFINED: u32 = 1;      // undefined value
pub const RULE_SAME: u32 = 2;           // same value as previous frame
pub const RULE_CFA_OFFSET: u32 = 3;     // stored at cfa offset
pub const RULE_OTHER_REG: u32 = 4;      // stored in other register
pub const RULE_EXPRESSION: u32 = 5;     // address specified by expression
pub const RULE_VAL_EXPRESSION: u32 = 6; // value specified by expression

pub const NB_FRAME_REGS: usize = 64;
pub const MAX_SAVED_STATES: usize = 16;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct frame_state {
    pub cfa_offset: ULONG_PTR,
    pub cfa_reg: u8,
    pub cfa_rule: u32,
    pub rules: [u32; NB_FRAME_REGS],
    pub regs: [ULONG_PTR; NB_FRAME_REGS],
}

#[repr(C)]
pub struct frame_info {
    pub ip: ULONG_PTR,
    pub code_align: ULONG_PTR,
    pub data_align: LONG_PTR,
    pub retaddr_reg: u8,
    pub fde_encoding: u8,
    pub lsda_encoding: u8,
    pub signal_frame: u8,
    pub aug_z_format: u8,
    pub state_sp: u8,
    pub state: frame_state,
    pub state_stack: [frame_state; MAX_SAVED_STATES],
}

unsafe extern "C" fn dwarf2_get_byte(ptr: *const u8) -> u8 {
    return *ptr;
}

unsafe extern "C" fn dwarf2_parse_byte(ctx: *mut dwarf2_traverse_context_t) -> u8 {
    let uvalue: u8 = dwarf2_get_byte((*ctx).data);
    (*ctx).data = (*ctx).data.add(1);
    return uvalue;
}

unsafe extern "C" fn dwarf2_get_u2(ptr: *const u8) -> u16 {
    return *(ptr as *const UINT16);
}

unsafe extern "C" fn dwarf2_parse_u2(ctx: *mut dwarf2_traverse_context_t) -> u16 {
    let uvalue: u16 = dwarf2_get_u2((*ctx).data);
    (*ctx).data = (*ctx).data.offset(2 as isize);
    return uvalue;
}

unsafe extern "C" fn dwarf2_get_u4(ptr: *const ::core::ffi::c_uchar) -> ULONG_PTR {
    return *(ptr as *const UINT32) as ULONG_PTR;
}

unsafe extern "C" fn dwarf2_parse_u4(ctx: *mut dwarf2_traverse_context_t) -> ULONG_PTR {
    let uvalue: ULONG_PTR = dwarf2_get_u4((*ctx).data);
    (*ctx).data = (*ctx).data.offset(4 as isize);
    return uvalue;
}

unsafe extern "C" fn dwarf2_get_u8(ptr: *const u8) -> DWORD64 {
    return *(ptr as *const UINT64);
}

unsafe extern "C" fn dwarf2_parse_u8(ctx: *mut dwarf2_traverse_context_t) -> DWORD64 {
    let uvalue: DWORD64 = dwarf2_get_u8((*ctx).data);
    (*ctx).data = (*ctx).data.add(8 as usize);
    return uvalue;
}

unsafe extern "C" fn dwarf2_get_leb128_as_unsigned(mut ptr: *const ::core::ffi::c_uchar, mut end: *mut *const ::core::ffi::c_uchar) -> ULONG_PTR {
    let mut ret: ULONG_PTR = 0 as ULONG_PTR;
    let mut byte: ::core::ffi::c_uchar = 0;
    let mut shift: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    loop {
        let fresh16 = ptr;
        ptr = ptr.add(1);
        byte = dwarf2_get_byte(fresh16);
        ret |= ((byte as ::core::ffi::c_int & 0x7f as ::core::ffi::c_int) << shift) as ULONG_PTR;
        shift = shift.wrapping_add(7 as ::core::ffi::c_uint);
        if !(byte as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int != 0) {
            break;
        }
    }
    if !end.is_null() {
        *end = ptr;
    }
    return ret;
}

unsafe extern "C" fn dwarf2_leb128_as_unsigned(ctx: *mut dwarf2_traverse_context_t) -> ULONG_PTR {
    let mut ret: ULONG_PTR;

    assert!(!ctx.is_null());

    ret = dwarf2_get_leb128_as_unsigned((*ctx).data, &raw mut (*ctx).data);

    return ret;
}

unsafe extern "C" fn dwarf2_get_leb128_as_signed(
    mut ptr: *const ::core::ffi::c_uchar,
    mut end: *mut *const ::core::ffi::c_uchar,
) -> LONG_PTR {
    let mut ret: LONG_PTR = 0 as LONG_PTR;
    let mut byte: ::core::ffi::c_uchar = 0;
    let mut shift: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let size: ::core::ffi::c_uint = (::core::mem::size_of::<::core::ffi::c_int>() as usize)
        .wrapping_mul(8 as usize) as ::core::ffi::c_uint;
    loop {
        let fresh17 = ptr;
        ptr = ptr.offset(1);
        byte = dwarf2_get_byte(fresh17);
        ret |= ((byte as ::core::ffi::c_int & 0x7f as ::core::ffi::c_int)
            << shift) as LONG_PTR;
        shift = shift.wrapping_add(7 as ::core::ffi::c_uint);
        if !(byte as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int != 0) {
            break;
        }
    }
    if !end.is_null() {
        *end = ptr;
    }
    if shift < size
        && byte as ::core::ffi::c_int & 0x40 as ::core::ffi::c_int != 0
    {
        ret |= -((1 as ::core::ffi::c_int) << shift) as LONG_PTR;
    }
    return ret;
}

unsafe extern "C" fn dwarf2_leb128_as_signed(ctx: *mut dwarf2_traverse_context_t) -> LONG_PTR {
    let mut ret: LONG_PTR = 0;

    ASSERT!(!ctx.is_null());

    ret = dwarf2_get_leb128_as_signed((*ctx).data, core::ptr::addr_of_mut!((*ctx).data));
    return ret;
}

unsafe extern "C" fn dwarf2_leb128_length(ctx: *const dwarf2_traverse_context_t) -> ::core::ffi::c_uint {
    let mut ret: ::core::ffi::c_uint;
    ret = 0;
    while *(*ctx).data.offset(ret as isize) & 0x80 != 0 {
        ret = ret.wrapping_add(1);
    }
    return ret.wrapping_add(1);
}

unsafe extern "C" fn dwarf2_get_addr(ptr: *const u8, word_size: u32) -> ULONG_PTR {
    let mut ret: ULONG_PTR;
    match word_size {
        4 => {
            ret = dwarf2_get_u4(ptr);
        }
        8 => {
            ret = dwarf2_get_u8(ptr) as ULONG_PTR;
        }
        _ => {
            FIXME!("Unsupported Word Size %u\n", word_size);
            ret = 0;
        }
    }
    return ret;
}

unsafe extern "C" fn dwarf2_parse_addr(ctx: *mut dwarf2_traverse_context_t) -> ULONG_PTR {
    let mut ret: ULONG_PTR = dwarf2_get_addr((*ctx).data, (*ctx).word_size as core::ffi::c_uint);
    (*ctx).data = (*ctx).data.offset((*ctx).word_size as core::ffi::c_int as isize);
    return ret;
}

unsafe extern "C" fn dwarf2_debug_traverse_ctx(
    ctx: *const dwarf2_traverse_context_t,
) -> *const ::core::ffi::c_char {
    return wine_dbg_sprintf(
        b"ctx(%p)\0" as *const u8 as *const ::core::ffi::c_char,
        (*ctx).data,
    );
}

unsafe extern "C" fn dwarf2_debug_ctx(ctx: *const dwarf2_parse_context_t) -> *const ::core::ffi::c_char {
    return wine_dbg_sprintf(
        b"ctx(%p,%s)\0" as *const u8 as *const ::core::ffi::c_char,
        ctx,
        debugstr_w(core::ptr::addr_of_mut!((*(*ctx).module).module.ModuleName) as *mut WCHAR),
    );
}

unsafe extern "C" fn dwarf2_debug_di(di: *const dwarf2_debug_info_t) -> *const i8 {
    return wine_dbg_sprintf(
        b"debug_info(abbrev:%p,symt:%p)\0".as_ptr() as *const i8,
        (*di).abbrev,
        (*di).symt,
    );
}

unsafe extern "C" fn dwarf2_abbrev_table_find_entry(
    abbrev_table: *const sparse_array,
    entry_code: ULONG_PTR,
) -> *mut dwarf2_abbrev_entry_t {
    ASSERT!(!abbrev_table.is_null());
    return sparse_array_find(abbrev_table, entry_code) as *mut dwarf2_abbrev_entry_t;
}

unsafe extern "C" fn dwarf2_parse_abbrev_set(
    abbrev_ctx: *mut dwarf2_traverse_context_t,
    abbrev_table: *mut sparse_array,
    pool: *mut pool,
) {
    let mut entry_code: ULONG_PTR;
    let mut abbrev_entry: *mut dwarf2_abbrev_entry_t;
    let mut new: *mut dwarf2_abbrev_entry_attr_t = core::ptr::null_mut();
    let mut last: *mut dwarf2_abbrev_entry_attr_t = core::ptr::null_mut();
    let mut attribute: ULONG_PTR;
    let mut form: ULONG_PTR;

    assert!(!abbrev_ctx.is_null());

    TRACE!(
        "%s, end at %p\n",
        dwarf2_debug_traverse_ctx(abbrev_ctx),
        (*abbrev_ctx).end_data
    );

    sparse_array_init(
        abbrev_table,
        core::mem::size_of::<dwarf2_abbrev_entry_t>() as core::ffi::c_uint,
        32,
    );
    while (*abbrev_ctx).data < (*abbrev_ctx).end_data {
        TRACE!("now at %s\n", dwarf2_debug_traverse_ctx(abbrev_ctx));

        entry_code = dwarf2_leb128_as_unsigned(abbrev_ctx);

        TRACE!("found entry_code %lu\n", entry_code);

        if entry_code == 0 {
            TRACE!(
                "NULL entry code at %s\n",
                dwarf2_debug_traverse_ctx(abbrev_ctx)
            );
            break;
        }
        abbrev_entry =
            sparse_array_add(abbrev_table, entry_code, pool) as *mut dwarf2_abbrev_entry_t;
        assert!(!abbrev_entry.is_null());

        (*abbrev_entry).entry_code = entry_code;
        (*abbrev_entry).tag = dwarf2_leb128_as_unsigned(abbrev_ctx);
        (*abbrev_entry).have_child = dwarf2_parse_byte(abbrev_ctx);
        (*abbrev_entry).attrs = core::ptr::null_mut();
        (*abbrev_entry).num_attr = 0;

        TRACE!(
            "table:(%p,#%u) entry_code(%lu) tag(0x%lx) have_child(%u) -> %p\n",
            abbrev_table,
            sparse_array_length(abbrev_table),
            entry_code,
            (*abbrev_entry).tag,
            (*abbrev_entry).have_child as core::ffi::c_int,
            abbrev_entry
        );

        last = core::ptr::null_mut();
        while 1 != 0 {
            attribute = dwarf2_leb128_as_unsigned(abbrev_ctx);
            form = dwarf2_leb128_as_unsigned(abbrev_ctx);
            if attribute == 0 {
                break;
            }

            new = pool_alloc(pool, core::mem::size_of::<dwarf2_abbrev_entry_attr_t>())
                as *mut dwarf2_abbrev_entry_attr_t;
            assert!(!new.is_null());

            (*new).attribute = attribute;
            (*new).form = form;
            (*new).next = core::ptr::null_mut();
            if !(*abbrev_entry).attrs.is_null() {
                (*last).next = new;
            } else {
                (*abbrev_entry).attrs = new;
            }
            last = new;
            (*abbrev_entry).num_attr += 1;
        }
    }

    TRACE!(
        "found %u entries\n",
        sparse_array_length(abbrev_table)
    );
}

unsafe extern "C" fn dwarf2_swallow_attribute(
    mut ctx: *mut dwarf2_traverse_context_t,
    mut abbrev_attr: *const dwarf2_abbrev_entry_attr_t,
) {
    let mut step: u32;
    TRACE!("(attr:0x%lx,form:0x%lx)\n", (*abbrev_attr).attribute, (*abbrev_attr).form);
    match (*abbrev_attr).form {
        25 => {
            step = 0;
        }
        16 | 1 => {
            step = (*ctx).word_size as u32;
        }
        12 | 11 | 17 => {
            step = 1;
        }
        5 | 18 => {
            step = 2;
        }
        6 | 19 | 14 => {
            step = 4;
        }
        7 | 20 => {
            step = 8;
        }
        13 | 21 | 15 => {
            step = dwarf2_leb128_length(ctx) as u32;
        }
        8 => {
            step = (strlen((*ctx).data as *const i8).wrapping_add(1)) as u32;
        }
        9 => {
            step = dwarf2_leb128_as_unsigned(ctx) as u32;
        }
        10 => {
            step = dwarf2_parse_byte(ctx) as u32;
        }
        3 => {
            step = dwarf2_parse_u2(ctx) as u32;
        }
        4 => {
            step = dwarf2_parse_u4(ctx) as u32;
        }
        _ => {
            FIXME!("Unhandled attribute form %lx\n", (*abbrev_attr).form);
            return;
        }
    }
    (*ctx).data = (*ctx).data.offset(step as isize);
}

unsafe extern "C" fn dwarf2_fill_attr(
    ctx: *const dwarf2_parse_context_t,
    abbrev_attr: *const dwarf2_abbrev_entry_attr_t,
    data: *const u8,
    attr: *mut attribute,
) {
    (*attr).form = (*abbrev_attr).form;
    match (*attr).form {
        16 | 1 => {
            // DW_FORM_ref_addr / DW_FORM_addr
            (*attr).u.uvalue = dwarf2_get_addr(
                data,
                (*(*(*(*ctx).module).format_info[DFI_DWARF as usize]).u.dwarf2_info).word_size as u32,
            );
            TRACE!("addr<0x%lx>\n", (*attr).u.uvalue);
        }
        12 => {
            // DW_FORM_flag
            (*attr).u.uvalue = dwarf2_get_byte(data) as ULONG_PTR;
            TRACE!("flag<0x%lx>\n", (*attr).u.uvalue);
        }
        25 => {
            // DW_FORM_flag_present
            (*attr).u.uvalue = 1 as ULONG_PTR;
            TRACE!("flag_present\n");
        }
        11 => {
            // DW_FORM_data1
            (*attr).u.uvalue = dwarf2_get_byte(data) as ULONG_PTR;
            TRACE!("data1<%lu>\n", (*attr).u.uvalue);
        }
        5 => {
            // DW_FORM_data2
            (*attr).u.uvalue = dwarf2_get_u2(data) as ULONG_PTR;
            TRACE!("data2<%lu>\n", (*attr).u.uvalue);
        }
        6 => {
            // DW_FORM_data4
            (*attr).u.uvalue = dwarf2_get_u4(data);
            TRACE!("data4<%lu>\n", (*attr).u.uvalue);
        }
        7 => {
            // DW_FORM_data8
            (*attr).u.lluvalue = dwarf2_get_u8(data) as ULONGLONG;
            TRACE!("data8<%s>\n", wine_dbgstr_longlong((*attr).u.lluvalue as ULONGLONG));
        }
        17 => {
            // DW_FORM_ref1
            (*attr).u.uvalue = (*ctx)
                .ref_offset
                .wrapping_add(dwarf2_get_byte(data) as ULONG_PTR);
            TRACE!("ref1<0x%lx>\n", (*attr).u.uvalue);
        }
        18 => {
            // DW_FORM_ref2
            (*attr).u.uvalue = (*ctx)
                .ref_offset
                .wrapping_add(dwarf2_get_u2(data) as ULONG_PTR);
            TRACE!("ref2<0x%lx>\n", (*attr).u.uvalue);
        }
        19 => {
            // DW_FORM_ref4
            (*attr).u.uvalue = (*ctx)
                .ref_offset
                .wrapping_add(dwarf2_get_u4(data));
            TRACE!("ref4<0x%lx>\n", (*attr).u.uvalue);
        }
        20 => {
            // DW_FORM_ref8
            FIXME!("Unhandled 64-bit support\n");
        }
        13 => {
            // DW_FORM_sdata
            (*attr).u.svalue = dwarf2_get_leb128_as_signed(
                data,
                core::ptr::null_mut::<*const u8>(),
            );
        }
        21 => {
            // DW_FORM_ref_udata
            (*attr).u.uvalue = dwarf2_get_leb128_as_unsigned(
                data,
                core::ptr::null_mut::<*const u8>(),
            );
        }
        15 => {
            // DW_FORM_udata
            (*attr).u.uvalue = dwarf2_get_leb128_as_unsigned(
                data,
                core::ptr::null_mut::<*const u8>(),
            );
        }
        8 => {
            // DW_FORM_string
            (*attr).u.string = data as *const ::core::ffi::c_char;
            TRACE!("string<%s>\n", debugstr_a((*attr).u.string));
        }
        14 => {
            // DW_FORM_strp
            {
                let offset: ULONG_PTR = dwarf2_get_u4(data);
                (*attr).u.string = ((*(*ctx)
                    .sections
                    .offset(section_string as isize))
                .address as *const ::core::ffi::c_char)
                    .offset(offset as isize);
            }
            TRACE!("strp<%s>\n", debugstr_a((*attr).u.string));
        }
        9 => {
            // DW_FORM_block
            (*attr).u.block.size = dwarf2_get_leb128_as_unsigned(
                data,
                core::ptr::addr_of_mut!((*attr).u.block.ptr),
            ) as u32;
        }
        10 => {
            // DW_FORM_block1
            (*attr).u.block.size = dwarf2_get_byte(data) as u32;
            (*attr).u.block.ptr = data.offset(1 as isize);
        }
        3 => {
            // DW_FORM_block2
            (*attr).u.block.size = dwarf2_get_u2(data) as u32;
            (*attr).u.block.ptr = data.offset(2 as isize);
        }
        4 => {
            // DW_FORM_block4
            (*attr).u.block.size = dwarf2_get_u4(data) as u32;
            (*attr).u.block.ptr = data.offset(4 as isize);
        }
        _ => {
            FIXME!("Unhandled attribute form %lx\n", (*abbrev_attr).form);
        }
    };
}

unsafe extern "C" fn dwarf2_find_attribute(
    ctx: *const dwarf2_parse_context_t,
    di: *const dwarf2_debug_info_t,
    at: ::core::ffi::c_int, // C: `enum DW_AT at` (dwarf.h), an int
    attr: *mut attribute,
) -> BOOL {
    let mut di = di;
    let mut i: ::core::ffi::c_uint = 0;
    let mut refidx: ::core::ffi::c_uint = 0;
    let mut abbrev_attr: *mut dwarf2_abbrev_entry_attr_t =
        ::core::ptr::null_mut::<dwarf2_abbrev_entry_attr_t>();
    let mut ref_abbrev_attr: *mut dwarf2_abbrev_entry_attr_t =
        ::core::ptr::null_mut::<dwarf2_abbrev_entry_attr_t>();

    (*attr).gotten_from = attr_direct;
    while !di.is_null() {
        ref_abbrev_attr = ::core::ptr::null_mut::<dwarf2_abbrev_entry_attr_t>();
        i = 0;
        abbrev_attr = (*(*di).abbrev).attrs;
        while !abbrev_attr.is_null() {
            if (*abbrev_attr).attribute == at as ULONG_PTR {
                dwarf2_fill_attr(ctx, abbrev_attr, *(*di).data.offset(i as isize), attr);
                return TRUE;
            }
            if ((*abbrev_attr).attribute == DW_AT_abstract_origin as ULONG_PTR
                || (*abbrev_attr).attribute == DW_AT_specification as ULONG_PTR)
                && at != DW_AT_sibling as ::core::ffi::c_int
            {
                if !ref_abbrev_attr.is_null() {
                    FIXME!(
                        "two references %lx and %lx\n",
                        (*ref_abbrev_attr).attribute,
                        (*abbrev_attr).attribute
                    );
                }
                ref_abbrev_attr = abbrev_attr;
                refidx = i;
                (*attr).gotten_from = if (*abbrev_attr).attribute
                    == DW_AT_abstract_origin as ULONG_PTR
                {
                    attr_abstract_origin
                } else {
                    attr_specification
                };
            }
            i = i.wrapping_add(1);
            abbrev_attr = (*abbrev_attr).next as *mut dwarf2_abbrev_entry_attr_t;
        }
        /* do we have either an abstract origin or a specification debug entry to look into ? */
        if ref_abbrev_attr.is_null() {
            break;
        }
        dwarf2_fill_attr(
            ctx,
            ref_abbrev_attr,
            *(*di).data.offset(refidx as isize),
            attr,
        );
        di = sparse_array_find(
            core::ptr::addr_of!((*ctx).debug_info_table),
            (*attr).u.uvalue,
        ) as *const dwarf2_debug_info_t;
        if di.is_null() {
            FIXME!("Should have found the debug info entry\n");
        }
    }
    return FALSE;
}

unsafe extern "C" fn dwarf2_map_register(
    mut regno: ::core::ffi::c_int,
    mut module: *const module,
) -> ::core::ffi::c_uint {
    if regno == Wine_DW_no_register {
        WINE_FIXME!("What the heck map reg 0x%x\n", regno);
        return 0;
    }
    return (*dbghelp_current_cpu)
        .map_dwarf_register
        .unwrap_unchecked()(
        regno as ::core::ffi::c_uint, module, FALSE
    );
}

unsafe extern "C" fn compute_location(
    module: *const module,
    ctx: *mut dwarf2_traverse_context_t,
    loc: *mut location,
    hproc: HANDLE,
    frame: *const location,
) -> location_error {
    let mut tmp: DWORD_PTR = 0;
    let mut stack: [DWORD_PTR; 64] = [0; 64];
    let mut stk: ::core::ffi::c_uint = 0;
    let mut op: ::core::ffi::c_uchar = 0;
    let mut piece_found: BOOL = FALSE;

    stk = 0 as ::core::ffi::c_uint;
    stack[stk as usize] = 0 as DWORD_PTR;

    (*loc).set_kind(loc_absolute as ::core::ffi::c_int as ::core::ffi::c_uint);
    (*loc).reg = Wine_DW_no_register as ::core::ffi::c_uint;

    while (*ctx).data < (*ctx).end_data {
        op = dwarf2_parse_byte(ctx);

        if op as ::core::ffi::c_int >= DW_OP_lit0 as ::core::ffi::c_int
            && op as ::core::ffi::c_int <= DW_OP_lit31 as ::core::ffi::c_int
        {
            stk = stk.wrapping_add(1);
            stack[stk as usize] =
                (op as ::core::ffi::c_int - DW_OP_lit0 as ::core::ffi::c_int) as DWORD_PTR;
        } else if op as ::core::ffi::c_int >= DW_OP_reg0 as ::core::ffi::c_int
            && op as ::core::ffi::c_int <= DW_OP_reg31 as ::core::ffi::c_int
        {
            /* dbghelp APIs don't know how to cope with this anyway
             * (for example 'long long' stored in two registers)
             * FIXME: We should tell winedbg how to deal with it (sigh)
             */
            if piece_found == 0 {
                let mut cvreg: DWORD = dwarf2_map_register(
                    op as ::core::ffi::c_int - DW_OP_reg0 as ::core::ffi::c_int,
                    module,
                ) as DWORD;
                if (*loc).reg != Wine_DW_no_register as ::core::ffi::c_uint {
                    FIXME!(
                        "Only supporting one reg (%s/%d -> %s/%d)\n",
                        (*dbghelp_current_cpu).fetch_regname.unwrap_unchecked()((*loc).reg),
                        (*loc).reg,
                        (*dbghelp_current_cpu).fetch_regname.unwrap_unchecked()(cvreg as ::core::ffi::c_uint),
                        cvreg
                    );
                }
                (*loc).reg = cvreg as ::core::ffi::c_uint;
            }
            (*loc).set_kind(loc_register as ::core::ffi::c_int as ::core::ffi::c_uint);
        } else if op as ::core::ffi::c_int >= DW_OP_breg0 as ::core::ffi::c_int
            && op as ::core::ffi::c_int <= DW_OP_breg31 as ::core::ffi::c_int
        {
            /* dbghelp APIs don't know how to cope with this anyway
             * (for example 'long long' stored in two registers)
             * FIXME: We should tell winedbg how to deal with it (sigh)
             */
            if piece_found == 0 {
                let mut cvreg: DWORD = dwarf2_map_register(
                    op as ::core::ffi::c_int - DW_OP_breg0 as ::core::ffi::c_int,
                    module,
                ) as DWORD;
                if (*loc).reg != Wine_DW_no_register as ::core::ffi::c_uint {
                    FIXME!(
                        "Only supporting one breg (%s/%d -> %s/%d)\n",
                        (*dbghelp_current_cpu).fetch_regname.unwrap_unchecked()((*loc).reg),
                        (*loc).reg,
                        (*dbghelp_current_cpu).fetch_regname.unwrap_unchecked()(cvreg as ::core::ffi::c_uint),
                        cvreg
                    );
                }
                (*loc).reg = cvreg as ::core::ffi::c_uint;
            }
            stk = stk.wrapping_add(1);
            stack[stk as usize] = dwarf2_leb128_as_signed(ctx) as DWORD_PTR;
            (*loc).set_kind(loc_regrel as ::core::ffi::c_int as ::core::ffi::c_uint);
        } else {
            match op as ::core::ffi::c_int {
                3 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_addr(ctx) as DWORD_PTR;
                }
                8 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_byte(ctx) as DWORD_PTR;
                }
                9 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_byte(ctx) as DWORD_PTR;
                }
                10 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_u2(ctx) as DWORD_PTR;
                }
                11 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_u2(ctx) as DWORD_PTR;
                }
                12 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_u4(ctx) as DWORD_PTR;
                }
                13 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_u4(ctx) as DWORD_PTR;
                }
                14 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_u8(ctx) as DWORD_PTR;
                }
                15 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_parse_u8(ctx) as DWORD_PTR;
                }
                16 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_leb128_as_unsigned(ctx) as DWORD_PTR;
                }
                17 => {
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_leb128_as_signed(ctx) as DWORD_PTR;
                }
                18 => {
                    stack[stk.wrapping_add(1 as ::core::ffi::c_uint) as usize] =
                        stack[stk as usize];
                    stk = stk.wrapping_add(1);
                }
                19 => {
                    stk = stk.wrapping_sub(1);
                }
                20 => {
                    stack[stk.wrapping_add(1 as ::core::ffi::c_uint) as usize] =
                        stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize];
                    stk = stk.wrapping_add(1);
                }
                21 => {
                    stack[stk.wrapping_add(1 as ::core::ffi::c_uint) as usize] = stack
                        [stk.wrapping_sub(dwarf2_parse_byte(ctx) as ::core::ffi::c_uint) as usize];
                    stk = stk.wrapping_add(1);
                }
                22 => {
                    tmp = stack[stk as usize];
                    stack[stk as usize] =
                        stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize];
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] = tmp;
                }
                23 => {
                    tmp = stack[stk as usize];
                    stack[stk as usize] =
                        stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize];
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] =
                        stack[stk.wrapping_sub(2 as ::core::ffi::c_uint) as usize];
                    stack[stk.wrapping_sub(2 as ::core::ffi::c_uint) as usize] = tmp;
                }
                25 => {
                    stack[stk as usize] = (if ::core::mem::size_of::<DWORD_PTR>() as usize
                        == 8 as usize
                    {
                        llabs(stack[stk as usize] as INT64)
                    } else {
                        abs(stack[stk as usize] as INT32) as INT64
                    }) as DWORD_PTR;
                }
                31 => {
                    stack[stk as usize] = stack[stk as usize].wrapping_neg();
                }
                32 => {
                    stack[stk as usize] = !stack[stk as usize];
                }
                26 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] &=
                        stack[stk as usize];
                    stk = stk.wrapping_sub(1);
                }
                33 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] |=
                        stack[stk as usize];
                    stk = stk.wrapping_sub(1);
                }
                28 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] = stack
                        [stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                        .wrapping_sub(stack[stk as usize]);
                    stk = stk.wrapping_sub(1);
                }
                30 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] = stack
                        [stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                        .wrapping_mul(stack[stk as usize]);
                    stk = stk.wrapping_sub(1);
                }
                34 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] = stack
                        [stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                        .wrapping_add(stack[stk as usize]);
                    stk = stk.wrapping_sub(1);
                }
                39 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] ^=
                        stack[stk as usize];
                    stk = stk.wrapping_sub(1);
                }
                36 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] <<=
                        stack[stk as usize];
                    stk = stk.wrapping_sub(1);
                }
                37 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] >>=
                        stack[stk as usize];
                    stk = stk.wrapping_sub(1);
                }
                35 => {
                    stack[stk as usize] = (stack[stk as usize] as ULONG_PTR)
                        .wrapping_add(dwarf2_leb128_as_unsigned(ctx))
                        as DWORD_PTR as DWORD_PTR;
                }
                38 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] =
                        stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize].wrapping_div(
                            ((1 as ::core::ffi::c_int) << stack[stk as usize]) as DWORD_PTR,
                        );
                    stk = stk.wrapping_sub(1);
                }
                27 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] = stack
                        [stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                        .wrapping_div(stack[stk as usize]);
                    stk = stk.wrapping_sub(1);
                }
                29 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] = stack
                        [stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                        .wrapping_rem(stack[stk as usize]);
                    stk = stk.wrapping_sub(1);
                }
                42 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] =
                        (stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                            >= stack[stk as usize]) as ::core::ffi::c_int as DWORD_PTR;
                    stk = stk.wrapping_sub(1);
                }
                43 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] =
                        (stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                            > stack[stk as usize]) as ::core::ffi::c_int as DWORD_PTR;
                    stk = stk.wrapping_sub(1);
                }
                44 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] =
                        (stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                            <= stack[stk as usize]) as ::core::ffi::c_int as DWORD_PTR;
                    stk = stk.wrapping_sub(1);
                }
                45 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] =
                        (stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                            < stack[stk as usize]) as ::core::ffi::c_int as DWORD_PTR;
                    stk = stk.wrapping_sub(1);
                }
                41 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] =
                        (stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                            == stack[stk as usize]) as ::core::ffi::c_int as DWORD_PTR;
                    stk = stk.wrapping_sub(1);
                }
                46 => {
                    stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize] =
                        (stack[stk.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                            != stack[stk as usize]) as ::core::ffi::c_int as DWORD_PTR;
                    stk = stk.wrapping_sub(1);
                }
                47 => {
                    tmp = dwarf2_parse_u2(ctx) as DWORD_PTR;
                    (*ctx).data = (*ctx).data.offset(tmp as isize);
                }
                40 => {
                    tmp = dwarf2_parse_u2(ctx) as DWORD_PTR;
                    let fresh19 = stk;
                    stk = stk.wrapping_sub(1);
                    if stack[fresh19 as usize] == 0 {
                        (*ctx).data = (*ctx).data.offset(tmp as isize);
                    }
                }
                144 => {
                    tmp = dwarf2_leb128_as_unsigned(ctx) as DWORD_PTR;
                    if piece_found == 0 {
                        if (*loc).reg != Wine_DW_no_register as ::core::ffi::c_uint {
                            FIXME!("Only supporting one reg\n");
                        }
                        (*loc).reg = dwarf2_map_register(tmp as ::core::ffi::c_int, module);
                    }
                    (*loc).set_kind(loc_register as ::core::ffi::c_int as ::core::ffi::c_uint);
                }
                146 => {
                    tmp = dwarf2_leb128_as_unsigned(ctx) as DWORD_PTR;
                    if (*loc).reg != Wine_DW_no_register as ::core::ffi::c_uint {
                        FIXME!("Only supporting one regx\n");
                    }
                    (*loc).reg = dwarf2_map_register(tmp as ::core::ffi::c_int, module);
                    stk = stk.wrapping_add(1);
                    stack[stk as usize] = dwarf2_leb128_as_signed(ctx) as DWORD_PTR;
                    (*loc).set_kind(loc_regrel as ::core::ffi::c_int as ::core::ffi::c_uint);
                }
                145 => {
                    if (*loc).reg != Wine_DW_no_register as ::core::ffi::c_uint {
                        FIXME!(
                            "Only supporting one reg (%s/%d -> -2)\n",
                            (*dbghelp_current_cpu).fetch_regname.unwrap_unchecked()((*loc).reg),
                            (*loc).reg
                        );
                    }
                    if !frame.is_null()
                        && (*frame).kind() as ::core::ffi::c_int == loc_register as ::core::ffi::c_int
                    {
                        (*loc).set_kind(loc_regrel as ::core::ffi::c_int as ::core::ffi::c_uint);
                        (*loc).reg = (*frame).reg;
                        stk = stk.wrapping_add(1);
                        stack[stk as usize] = dwarf2_leb128_as_signed(ctx) as DWORD_PTR;
                    } else if !frame.is_null()
                        && (*frame).kind() as ::core::ffi::c_int == loc_regrel as ::core::ffi::c_int
                    {
                        (*loc).set_kind(loc_regrel as ::core::ffi::c_int as ::core::ffi::c_uint);
                        (*loc).reg = (*frame).reg;
                        stk = stk.wrapping_add(1);
                        stack[stk as usize] = (dwarf2_leb128_as_signed(ctx) as ULONG_PTR)
                            .wrapping_add((*frame).offset)
                            as DWORD_PTR;
                    } else {
                        /* FIXME: this could be later optimized by not recomputing
                         * this very location expression
                         */
                        (*loc).set_kind(
                            (loc_user as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint,
                        );
                        stk = stk.wrapping_add(1);
                        stack[stk as usize] = dwarf2_leb128_as_signed(ctx) as DWORD_PTR;
                    }
                }
                147 => {
                    let mut sz: ::core::ffi::c_uint =
                        dwarf2_leb128_as_unsigned(ctx) as ::core::ffi::c_uint;
                    WARN!("Not handling OP_piece (size=%d)\n", sz);
                    piece_found = TRUE;
                }
                6 => {
                    if stk == 0 {
                        return 0 as location_error;
                    }
                    if (*loc).reg != Wine_DW_no_register as ::core::ffi::c_uint {
                        WARN!("Too complex expression for deref\n");
                        return loc_err_too_complex;
                    }
                    if !hproc.is_null() {
                        let fresh20 = stk;
                        stk = stk.wrapping_sub(1);
                        let mut addr: DWORD_PTR = stack[fresh20 as usize];
                        let mut deref: DWORD_PTR = 0 as DWORD_PTR;
                        if ReadProcessMemory(
                            hproc,
                            addr as *mut ::core::ffi::c_void as LPCVOID,
                            ::core::ptr::addr_of_mut!(deref) as LPVOID,
                            (*ctx).word_size as SIZE_T,
                            ::core::ptr::null_mut::<ULONG_PTR>(),
                        ) == 0
                        {
                            WARN!("Couldn't read memory at %lx\n", addr);
                            return loc_err_cant_read;
                        }
                        stk = stk.wrapping_add(1);
                        stack[stk as usize] = deref;
                    } else {
                        (*loc).set_kind(
                            (loc_user as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint,
                        );
                    }
                }
                148 => {
                    if stk == 0 {
                        return 0 as location_error;
                    }
                    if (*loc).reg != Wine_DW_no_register as ::core::ffi::c_uint {
                        WARN!("Too complex expression for deref\n");
                        return loc_err_too_complex;
                    }
                    if !hproc.is_null() {
                        let fresh21 = stk;
                        stk = stk.wrapping_sub(1);
                        let mut addr_0: DWORD_PTR = stack[fresh21 as usize];
                        let mut derefsize: BYTE = dwarf2_parse_byte(ctx) as BYTE;
                        let mut deref_0: DWORD64 = 0;
                        if ReadProcessMemory(
                            hproc,
                            addr_0 as *mut ::core::ffi::c_void as LPCVOID,
                            ::core::ptr::addr_of_mut!(deref_0) as LPVOID,
                            derefsize as SIZE_T,
                            ::core::ptr::null_mut::<ULONG_PTR>(),
                        ) == 0
                        {
                            WARN!("Couldn't read memory at %lx\n", addr_0);
                            return loc_err_cant_read;
                        }
                        match derefsize as ::core::ffi::c_int {
                            1 => {
                                stk = stk.wrapping_add(1);
                                stack[stk as usize] =
                                    *(::core::ptr::addr_of_mut!(deref_0) as *mut ::core::ffi::c_uchar) as DWORD_PTR;
                            }
                            2 => {
                                stk = stk.wrapping_add(1);
                                stack[stk as usize] =
                                    *(::core::ptr::addr_of_mut!(deref_0) as *mut ::core::ffi::c_ushort) as DWORD_PTR;
                            }
                            4 => {
                                stk = stk.wrapping_add(1);
                                stack[stk as usize] =
                                    *(::core::ptr::addr_of_mut!(deref_0) as *mut DWORD) as DWORD_PTR;
                            }
                            8 => {
                                if (*ctx).word_size as ::core::ffi::c_int >= derefsize as ::core::ffi::c_int {
                                    stk = stk.wrapping_add(1);
                                    stack[stk as usize] = deref_0 as DWORD_PTR;
                                }
                            }
                            _ => {}
                        }
                    } else {
                        dwarf2_parse_byte(ctx);
                        (*loc).set_kind(
                            (loc_user as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint,
                        );
                    }
                }
                150 | 159 => {}
                _ => {
                    if (op as ::core::ffi::c_int) < DW_OP_lo_user as ::core::ffi::c_int {
                        FIXME!("Unhandled attr op: %x\n", op as ::core::ffi::c_int);
                    }
                    return loc_err_internal;
                }
            }
        }
    }
    (*loc).offset = stack[stk as usize] as ULONG_PTR;
    return 0 as location_error;
}

unsafe extern "C" fn dwarf2_compute_location_attr(
    ctx: *mut dwarf2_parse_context_t,
    di: *const dwarf2_debug_info_t,
    dw: ULONG_PTR,
    loc: *mut location,
    frame: *const location,
) -> BOOL {
    let mut xloc: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };

    if dwarf2_find_attribute(ctx, di, dw as ::core::ffi::c_int, core::ptr::addr_of_mut!(xloc)) == 0 {
        return FALSE;
    }

    match xloc.form {
        11 | 5 | 15 | 13 => {
            (*loc).set_kind(loc_absolute as ::core::ffi::c_uint);
            (*loc).reg = 0 as ::core::ffi::c_uint;
            (*loc).offset = xloc.u.uvalue;
            return TRUE;
        }
        6 | 7 => {
            (*loc).set_kind((loc_user as ::core::ffi::c_int + 0) as ::core::ffi::c_uint);
            (*loc).reg = Wine_DW_no_register as ::core::ffi::c_uint;
            (*loc).offset = xloc.u.uvalue;
            return TRUE;
        }
        9 | 10 | 3 | 4 => {}
        _ => {
            FIXME!("Unsupported yet form %lx\n", xloc.form);
            return FALSE;
        }
    }

    /* assume we have a block form */

    if xloc.u.block.size != 0 {
        let mut lctx: dwarf2_traverse_context_t = dwarf2_traverse_context_t {
            data: core::ptr::null::<::core::ffi::c_uchar>(),
            end_data: core::ptr::null::<::core::ffi::c_uchar>(),
            word_size: 0,
        };
        let mut err: location_error = 0 as location_error;

        lctx.data = xloc.u.block.ptr;
        lctx.end_data = xloc.u.block.ptr.offset(xloc.u.block.size as isize);
        lctx.word_size = (*(*(*(*ctx).module).format_info[DFI_DWARF as usize]).u.dwarf2_info)
            .word_size;

        err = compute_location((*ctx).module, core::ptr::addr_of_mut!(lctx), loc, core::ptr::null_mut(), frame);
        if (err as ::core::ffi::c_int) < 0 {
            (*loc).set_kind(loc_error as ::core::ffi::c_uint);
            (*loc).reg = err as ::core::ffi::c_uint;
        } else if (*loc).kind() == (loc_user as ::core::ffi::c_int + 1) as ::core::ffi::c_uint {
            let ptr: *mut ::core::ffi::c_uint = pool_alloc(
                core::ptr::addr_of_mut!((*(*ctx).module).pool),
                (core::mem::size_of::<::core::ffi::c_uint>() as size_t)
                    .wrapping_add(xloc.u.block.size as size_t),
            ) as *mut ::core::ffi::c_uint;
            *ptr = xloc.u.block.size;
            memcpy(
                ptr.offset(1 as isize) as *mut ::core::ffi::c_void,
                xloc.u.block.ptr as *const ::core::ffi::c_void,
                xloc.u.block.size as size_t,
            );
            (*loc).offset = ptr as ULONG_PTR;
            compute_location((*ctx).module, core::ptr::addr_of_mut!(lctx), loc, core::ptr::null_mut(), frame);
        }
    }
    return TRUE;
}

unsafe extern "C" fn dwarf2_lookup_type(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *const dwarf2_debug_info_t,
) -> *mut symt {
    let mut attr: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut type_0: *mut dwarf2_debug_info_t = ::core::ptr::null_mut::<dwarf2_debug_info_t>();
    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_type as ::core::ffi::c_int,
        &raw mut attr,
    ) == 0
    {
        return ::core::ptr::null_mut::<symt>();
    }
    type_0 = sparse_array_find(&raw mut (*ctx).debug_info_table, attr.u.uvalue)
        as *mut dwarf2_debug_info_t;
    if type_0.is_null() {
        WINE_FIXME!("Unable to find back reference to type %lx\n", attr.u.uvalue);
        return ::core::ptr::null_mut::<symt>();
    }
    if (*type_0).symt.is_null() {
        dwarf2_load_one_entry(ctx, type_0);
        if (*type_0).symt.is_null() {
            WINE_FIXME!("Unable to load forward reference for tag %lx\n", (*(*type_0).abbrev).tag);
        }
    }
    return (*type_0).symt;
}

unsafe extern "C" fn dwarf2_get_cpp_name(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
    mut name: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut last: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut diname: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut spec: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    if (*(*di).abbrev).tag == DW_TAG_compile_unit as ULONG_PTR {
        return name;
    }
    if (*ctx).cpp_name.is_null() {
        (*ctx).cpp_name =
            pool_alloc(&raw mut (*ctx).pool, MAX_SYM_NAME as size_t)
                as *mut ::core::ffi::c_char;
    }
    last = (*ctx)
        .cpp_name
        .offset(MAX_SYM_NAME as isize)
        .offset(-(strlen(name) as isize))
        .offset(-(1 as isize));
    strcpy(last, name);

    /* if the di is a definition, but has also a (previous) declaration, then scope must
     * be gotten from declaration not definition
     */
    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_specification as ::core::ffi::c_int,
        &raw mut spec,
    ) != 0
        && spec.gotten_from as ::core::ffi::c_uint
            == attr_direct as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        di = sparse_array_find(&raw mut (*ctx).debug_info_table, spec.u.uvalue)
            as *mut dwarf2_debug_info_t;
        if di.is_null() {
            FIXME!("Should have found the debug info entry\n");
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    }

    di = (*di).parent as *mut dwarf2_debug_info_t;
    while !di.is_null() {
        match (*(*di).abbrev).tag {
            57 | 19 | 2 | 56 | 23 => {
                if dwarf2_find_attribute(
                    ctx,
                    di,
                    DW_AT_name as ::core::ffi::c_int,
                    &raw mut diname,
                ) != 0
                {
                    let mut len: size_t = strlen(diname.u.string);
                    last = last.offset(-((2 as size_t).wrapping_add(len) as isize));
                    if last < (*ctx).cpp_name {
                        return ::core::ptr::null::<::core::ffi::c_char>();
                    }
                    memcpy(
                        last as *mut ::core::ffi::c_void,
                        diname.u.string as *const ::core::ffi::c_void,
                        len,
                    );
                    let fresh18: *mut ::core::ffi::c_char =
                        last.offset(len.wrapping_add(1 as size_t) as isize);
                    *fresh18 = ':' as i32 as ::core::ffi::c_char;
                    *last.offset(len as isize) = *fresh18;
                }
            }
            _ => {}
        }
        di = (*di).parent as *mut dwarf2_debug_info_t;
    }
    return last;
}

unsafe extern "C" fn dwarf2_read_range(ctx: *mut dwarf2_parse_context_t, di: *const dwarf2_debug_info_t, plow: *mut ULONG_PTR, phigh: *mut ULONG_PTR) -> BOOL {
    let mut range: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };

    if dwarf2_find_attribute(ctx, di, DW_AT_ranges, core::ptr::addr_of_mut!(range)) != 0 {
        let mut traverse: dwarf2_traverse_context_t = dwarf2_traverse_context_t {
            data: core::ptr::null(),
            end_data: core::ptr::null(),
            word_size: 0,
        };
        let mut low: ULONG_PTR = 0;
        let mut high: ULONG_PTR = 0;

        traverse.data = (*(*ctx).sections.add(section_ranges as usize))
            .address
            .add(range.u.uvalue as usize);
        traverse.end_data = (*(*ctx).sections.add(section_ranges as usize))
            .address
            .add((*(*ctx).sections.add(section_ranges as usize)).size as usize);
        traverse.word_size = (*(*(*(*ctx).module).format_info[DFI_DWARF as usize]).u.dwarf2_info).word_size;

        *plow = ULONG_MAX as ULONG_PTR;
        *phigh = 0;

        while traverse.data.add(2 as usize * traverse.word_size as usize) < traverse.end_data {
            low = dwarf2_parse_addr(core::ptr::addr_of_mut!(traverse));
            high = dwarf2_parse_addr(core::ptr::addr_of_mut!(traverse));

            if low == 0 && high == 0 {
                break;
            }
            if low == ULONG_MAX as ULONG_PTR {
                FIXME!("unsupported yet (base address selection)\n");
            }
            if low < *plow {
                *plow = low;
            }
            if high > *phigh {
                *phigh = high;
            }
        }

        if *plow == ULONG_MAX as ULONG_PTR || *phigh == 0 {
            return FALSE;
        }
        if *plow == *phigh {
            return FALSE;
        }

        return TRUE;
    } else {
        let mut low_pc: attribute = attribute {
            form: 0,
            gotten_from: attr_direct,
            u: attribute_u { uvalue: 0 },
        };
        let mut high_pc: attribute = attribute {
            form: 0,
            gotten_from: attr_direct,
            u: attribute_u { uvalue: 0 },
        };

        if dwarf2_find_attribute(ctx, di, DW_AT_low_pc, core::ptr::addr_of_mut!(low_pc)) == 0
            || dwarf2_find_attribute(ctx, di, DW_AT_high_pc, core::ptr::addr_of_mut!(high_pc)) == 0
        {
            return FALSE;
        }
        *plow = low_pc.u.uvalue;
        *phigh = high_pc.u.uvalue;
        return TRUE;
    }
}

unsafe extern "C" fn dwarf2_read_one_debug_info(
    ctx: *mut dwarf2_parse_context_t,
    traverse: *mut dwarf2_traverse_context_t,
    parent_di: *mut dwarf2_debug_info_t,
    pdi: *mut *mut dwarf2_debug_info_t,
) -> BOOL {
    let mut abbrev: *const dwarf2_abbrev_entry_t = core::ptr::null::<dwarf2_abbrev_entry_t>();
    let mut entry_code: ULONG_PTR;
    let mut offset: ULONG_PTR;
    let mut di: *mut dwarf2_debug_info_t = core::ptr::null_mut::<dwarf2_debug_info_t>();
    let mut child: *mut dwarf2_debug_info_t = core::ptr::null_mut::<dwarf2_debug_info_t>();
    let mut where_: *mut *mut dwarf2_debug_info_t =
        core::ptr::null_mut::<*mut dwarf2_debug_info_t>();
    let mut attr: *mut dwarf2_abbrev_entry_attr_t =
        core::ptr::null_mut::<dwarf2_abbrev_entry_attr_t>();
    let mut i: ::core::ffi::c_uint;
    let mut sibling: attribute = core::mem::zeroed();

    offset = (*traverse)
        .data
        .offset_from((*(*ctx).sections.add((*ctx).section as usize)).address)
        as ULONG_PTR;
    entry_code = dwarf2_leb128_as_unsigned(traverse);

    if entry_code == 0 {
        *pdi = core::ptr::null_mut::<dwarf2_debug_info_t>();
        return TRUE;
    }
    abbrev = dwarf2_abbrev_table_find_entry(core::ptr::addr_of_mut!((*ctx).abbrev_table), entry_code);
    if abbrev.is_null() {
        WARN!("Cannot find abbrev entry for %lu at 0x%lx\n", entry_code, offset);
        return FALSE;
    }
    di = sparse_array_add(
        core::ptr::addr_of_mut!((*ctx).debug_info_table),
        offset,
        core::ptr::addr_of_mut!((*ctx).pool),
    ) as *mut dwarf2_debug_info_t;
    if di.is_null() {
        return FALSE;
    }
    (*di).abbrev = abbrev;
    (*di).symt = core::ptr::null_mut::<symt>();
    (*di).parent = parent_di as *mut dwarf2_debug_info_s;

    if (*abbrev).num_attr != 0 {
        (*di).data = pool_alloc(
            core::ptr::addr_of_mut!((*ctx).pool),
            ((*abbrev).num_attr as usize)
                .wrapping_mul(::core::mem::size_of::<*const ::core::ffi::c_char>()),
        ) as *mut *const ::core::ffi::c_uchar;
        i = 0;
        attr = (*abbrev).attrs;
        while !attr.is_null() {
            *(*di).data.add(i as usize) = (*traverse).data;
            dwarf2_swallow_attribute(traverse, attr);
            i = i.wrapping_add(1);
            attr = (*attr).next as *mut dwarf2_abbrev_entry_attr_t;
        }
    } else {
        (*di).data = core::ptr::null_mut::<*const ::core::ffi::c_uchar>();
    }

    if (*abbrev).have_child != 0 {
        vector_init(
            core::ptr::addr_of_mut!((*di).children),
            ::core::mem::size_of::<*mut dwarf2_debug_info_t>() as ::core::ffi::c_uint,
            16,
        );
        while (*traverse).data < (*traverse).end_data {
            if dwarf2_read_one_debug_info(
                ctx,
                traverse,
                di,
                core::ptr::addr_of_mut!(child),
            ) == 0
            {
                return FALSE;
            }
            if child.is_null() {
                break;
            }
            where_ = vector_add(
                core::ptr::addr_of_mut!((*di).children),
                core::ptr::addr_of_mut!((*ctx).pool),
            ) as *mut *mut dwarf2_debug_info_t;
            if where_.is_null() {
                return FALSE;
            }
            *where_ = child;
        }
    }

    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_sibling as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(sibling),
    ) != 0
        && (*traverse).data
            != (*(*ctx).sections.add((*ctx).section as usize))
                .address
                .add(sibling.u.uvalue as usize)
    {
        WARN!(
            "setting cursor for %s to next sibling <0x%lx>\n",
            dwarf2_debug_traverse_ctx(traverse),
            sibling.u.uvalue
        );
        (*traverse).data = (*(*ctx).sections.add((*ctx).section as usize))
            .address
            .add(sibling.u.uvalue as usize);
    }
    *pdi = di;
    return TRUE;
}

unsafe extern "C" fn dwarf2_get_di_children(
    ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
) -> *mut vector {
    let mut spec: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };

    while !di.is_null() {
        if (*(*di).abbrev).have_child != 0 {
            return core::ptr::addr_of_mut!((*di).children);
        }
        if dwarf2_find_attribute(
            ctx,
            di,
            DW_AT_specification as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(spec),
        ) == 0
        {
            break;
        }
        di = sparse_array_find(
            core::ptr::addr_of_mut!((*ctx).debug_info_table),
            spec.u.uvalue,
        ) as *mut dwarf2_debug_info_t;
        if di.is_null() {
            FIXME!("Should have found the debug info entry\n");
        }
    }
    return core::ptr::null_mut::<vector>();
}

unsafe extern "C" fn dwarf2_parse_base_type(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
) -> *mut symt {
    let mut name: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut size: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut encoding: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut bt: BasicType = btNoType;
    let mut cache_idx: ::core::ffi::c_int = -1;
    if !(*di).symt.is_null() {
        return (*di).symt;
    }
    WINE_TRACE!("%s, for %s\n", dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));
    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_name as ::core::ffi::c_int,
        &raw mut name,
    ) == 0
    {
        name.u.string = ::core::ptr::null::<::core::ffi::c_char>();
    }
    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_byte_size as ::core::ffi::c_int,
        &raw mut size,
    ) == 0
    {
        size.u.uvalue = 0 as ULONG_PTR;
    }
    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_encoding as ::core::ffi::c_int,
        &raw mut encoding,
    ) == 0
    {
        encoding.u.uvalue = DW_ATE_void as ::core::ffi::c_int as ULONG_PTR;
    }
    match encoding.u.uvalue {
        0 => {
            bt = btVoid;
        }
        1 => {
            bt = btULong;
        }
        2 => {
            bt = btBool;
        }
        3 => {
            bt = btComplex;
        }
        4 => {
            bt = btFloat;
        }
        5 => {
            bt = btInt;
        }
        7 => {
            bt = btUInt;
        }
        6 => {
            bt = btChar;
        }
        8 => {
            bt = btChar;
        }
        _ => {
            bt = btNoType;
        }
    }
    (*di).symt = &raw mut (*symt_new_basic(
        (*ctx).module,
        bt,
        name.u.string,
        size.u.uvalue as ::core::ffi::c_uint,
    ))
    .symt;
    match bt as ::core::ffi::c_uint {
        1 => {
            assert!(
                size.u.uvalue == 0 as ULONG_PTR,
            );
            cache_idx = sc_void as ::core::ffi::c_int;
        }
        6 => match size.u.uvalue {
            1 => {
                cache_idx = sc_int1 as ::core::ffi::c_int;
            }
            2 => {
                cache_idx = sc_int2 as ::core::ffi::c_int;
            }
            4 => {
                cache_idx = sc_int4 as ::core::ffi::c_int;
            }
            _ => {}
        },
        _ => {}
    }
    if cache_idx != -1 && (*ctx).symt_cache[cache_idx as usize].is_null() {
        (*ctx).symt_cache[cache_idx as usize] = (*di).symt;
    }
    if !dwarf2_get_di_children(ctx, di).is_null() {
        WINE_FIXME!("Unsupported children\n");
    }
    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_typedef(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
) -> *mut symt {
    let mut ref_type: *mut symt = core::ptr::null_mut::<symt>();
    let mut name: attribute = core::mem::zeroed();

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    TRACE!(
        "%s, for %lu\n",
        dwarf2_debug_ctx(ctx),
        (*(*di).abbrev).entry_code
    );

    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_name as ::core::ffi::c_int,
        &raw mut name,
    ) == 0
    {
        name.u.string = core::ptr::null::<::core::ffi::c_char>();
    }
    ref_type = dwarf2_lookup_type(ctx, di);

    if !name.u.string.is_null() {
        (*di).symt = &raw mut (*symt_new_typedef(
            (*ctx).module,
            ref_type,
            name.u.string,
        ))
        .symt;
    }
    if !dwarf2_get_di_children(ctx, di).is_null() {
        FIXME!("Unsupported children\n");
    }
    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_pointer_type(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
) -> *mut symt {
    let mut ref_type: *mut symt = core::ptr::null_mut::<symt>();
    let mut size: attribute = core::mem::zeroed();

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    WINE_TRACE!("%s, for %s\n", dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));

    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_byte_size as ::core::ffi::c_int,
        &raw mut size,
    ) == 0
    {
        size.u.uvalue = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize as ULONG_PTR;
    }

    ref_type = dwarf2_lookup_type(ctx, di);
    if ref_type.is_null() {
        ref_type = (*ctx).symt_cache[sc_void as usize];
        assert!(!ref_type.is_null());
    }

    (*di).symt = core::ptr::addr_of_mut!(
        (*symt_new_pointer((*ctx).module, ref_type, size.u.uvalue)).symt
    );

    if !dwarf2_get_di_children(ctx, di).is_null() {
        WINE_FIXME!("Unsupported children\n");
    }

    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_array_type(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
) -> *mut symt {
    let mut ref_type: *mut symt = core::ptr::null_mut::<symt>();
    let mut idx_type: *mut symt = core::ptr::null_mut::<symt>();
    let mut min: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut max: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut cnt: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut child: *mut dwarf2_debug_info_t = core::ptr::null_mut::<dwarf2_debug_info_t>();
    let mut i: core::ffi::c_uint;
    let mut children: *const vector;

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    ref_type = dwarf2_lookup_type(ctx, di);

    children = dwarf2_get_di_children(ctx, di);
    if children.is_null() {
        /* fake an array with unknown size */
        /* FIXME: int4 even on 64bit machines??? */
        idx_type = (*ctx).symt_cache[sc_int4 as usize];
        min.u.uvalue = 0 as ULONG_PTR;
        max.u.uvalue = (-(1 as i64)) as ULONG_PTR;
    } else {
        i = 0 as core::ffi::c_uint;
        while i < vector_length(children) as core::ffi::c_uint {
            child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);
            match (*(*child).abbrev).tag {
                33 /* DW_TAG_subrange_type */ => {
                    idx_type = dwarf2_lookup_type(ctx, child);
                    if dwarf2_find_attribute(ctx, child, DW_AT_lower_bound as ::core::ffi::c_int, &raw mut min) == 0 {
                        min.u.uvalue = 0 as ULONG_PTR;
                    }
                    if dwarf2_find_attribute(ctx, child, DW_AT_upper_bound as ::core::ffi::c_int, &raw mut max) == 0 {
                        max.u.uvalue = 0 as ULONG_PTR;
                    }
                    if dwarf2_find_attribute(ctx, child, DW_AT_count as ::core::ffi::c_int, &raw mut cnt) != 0 {
                        max.u.uvalue = min.u.uvalue.wrapping_add(cnt.u.uvalue);
                    }
                }
                _ => {
                    FIXME!(
                        "Unhandled Tag type 0x%lx at %s, for %s\n",
                        (*(*child).abbrev).tag,
                        dwarf2_debug_ctx(ctx),
                        dwarf2_debug_di(di)
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }
    (*di).symt = core::ptr::addr_of_mut!(
        (*symt_new_array(
            (*ctx).module,
            min.u.uvalue as core::ffi::c_int,
            max.u.uvalue as core::ffi::c_int,
            ref_type,
            idx_type,
        ))
        .symt
    );
    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_const_type(ctx: *mut dwarf2_parse_context_t, di: *mut dwarf2_debug_info_t) -> *mut symt {
    let mut ref_type: *mut symt;

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    if (*ctx).symt_cache.len() == 0 {
    }

    ref_type = dwarf2_lookup_type(ctx, di);
    if ref_type.is_null() {
        ref_type = (*ctx).symt_cache[sc_void as usize];
        assert!(!ref_type.is_null());
    }
    if !dwarf2_get_di_children(ctx, di).is_null() {
        FIXME!("Unsupported children\n");
    }
    (*di).symt = ref_type;

    return ref_type;
}

unsafe extern "C" fn dwarf2_parse_volatile_type(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
) -> *mut symt {
    let mut ref_type: *mut symt = ::core::ptr::null_mut::<symt>();
    if !(*di).symt.is_null() {
        return (*di).symt;
    }
    WINE_TRACE!("%s, for %s\n", dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));
    ref_type = dwarf2_lookup_type(ctx, di);
    if ref_type.is_null() {
        ref_type = (*ctx).symt_cache[sc_void as usize];
        if ref_type.is_null() {
            _assert(
                b"ref_type\0" as *const u8 as *const ::core::ffi::c_char,
                b"dll/win32/dbghelp/dwarf.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1335 as ::core::ffi::c_uint,
            );
        }
    }
    if !dwarf2_get_di_children(ctx, di).is_null() {
        WINE_FIXME!("Unsupported children\n");
    }
    (*di).symt = ref_type;
    return ref_type;
}

unsafe extern "C" fn dwarf2_parse_unspecified_type(
    ctx: *mut dwarf2_parse_context_t,
    di: *mut dwarf2_debug_info_t,
) -> *mut symt {
    let mut name: attribute = core::mem::zeroed();
    let mut size: attribute = core::mem::zeroed();
    let mut basic: *mut symt_basic = core::ptr::null_mut();

    TRACE!(
        "%s, for %s\n",
        dwarf2_debug_ctx(ctx),
        dwarf2_debug_di(di)
    );

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_name as ::core::ffi::c_int,
        &raw mut name,
    ) == 0
    {
        name.u.string = b"void\0" as *const u8 as *const ::core::ffi::c_char;
    }
    size.u.uvalue = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize as ULONG_PTR;

    basic = symt_new_basic(
        (*ctx).module,
        btVoid,
        name.u.string,
        size.u.uvalue as ::core::ffi::c_uint,
    );
    (*di).symt = &raw mut (*basic).symt;

    if (*ctx).symt_cache[sc_void as usize].is_null() {
        (*ctx).symt_cache[sc_void as usize] = (*di).symt;
    }

    if !dwarf2_get_di_children(ctx, di).is_null() {
        FIXME!("Unsupported children\n");
    }
    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_reference_type(ctx: *mut dwarf2_parse_context_t, di: *mut dwarf2_debug_info_t) -> *mut symt {
    let mut ref_type: *mut symt = core::ptr::null_mut();

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    TRACE!("%s, for %s\n", dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));

    ref_type = dwarf2_lookup_type(ctx, di);
    /* FIXME: for now, we hard-wire C++ references to pointers */
    let p = symt_new_pointer((*ctx).module, ref_type, core::mem::size_of::<*mut core::ffi::c_void>() as ULONG_PTR);
    (*di).symt = core::ptr::addr_of_mut!((*p).symt);

    if !dwarf2_get_di_children(ctx, di).is_null() {
        FIXME!("Unsupported children\n");
    }

    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_udt_member(
    ctx: *mut dwarf2_parse_context_t,
    di: *mut dwarf2_debug_info_t,
    parent: *mut symt_udt,
) {
    let mut elt_type: *mut symt = core::ptr::null_mut::<symt>();
    let mut name: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut bit_size: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut bit_offset: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    // dbghelp_private.h:151 `struct location` = island's full definition; `= {0}` is zeroed.
    let mut loc: location = core::mem::zeroed();

    assert!(!parent.is_null());

    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_name as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(name),
    ) == 0
    {
        name.u.string = core::ptr::null::<::core::ffi::c_char>();
    }
    elt_type = dwarf2_lookup_type(ctx, di);
    if dwarf2_compute_location_attr(
        ctx,
        di,
        DW_AT_data_member_location as ULONG_PTR,
        core::ptr::addr_of_mut!(loc),
        core::ptr::null::<location>(),
    ) != 0
    {
        if loc.kind() as ::core::ffi::c_int != loc_absolute as ::core::ffi::c_int {
            FIXME!("Found register, while not expecting it\n");
            loc.offset = 0;
        } else {
            TRACE!(
                "found member_location at %s -> %lu\n",
                dwarf2_debug_ctx(ctx),
                loc.offset
            );
        }
    } else {
        loc.offset = 0;
    }
    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_bit_size as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(bit_size),
    ) == 0
    {
        bit_size.u.uvalue = 0;
    }
    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_bit_offset as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(bit_offset),
    ) != 0
    {
        /* FIXME: we should only do this when implementation is LSB (which is
         * the case on i386 processors)
         */
        let mut nbytes: attribute = attribute {
            form: 0,
            gotten_from: attr_direct,
            u: attribute_u { uvalue: 0 },
        };
        if dwarf2_find_attribute(
            ctx,
            di,
            DW_AT_byte_size as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(nbytes),
        ) == 0
        {
            let mut size: DWORD64 = 0;
            nbytes.u.uvalue = if symt_get_info(
                (*ctx).module,
                elt_type,
                TI_GET_LENGTH,
                core::ptr::addr_of_mut!(size) as *mut ::core::ffi::c_void,
            ) != 0
            {
                size as ULONG_PTR
            } else {
                0
            };
        }
        bit_offset.u.uvalue = nbytes
            .u
            .uvalue
            .wrapping_mul(8 as ULONG_PTR)
            .wrapping_sub(bit_offset.u.uvalue)
            .wrapping_sub(bit_size.u.uvalue);
    } else {
        bit_offset.u.uvalue = 0;
    }
    symt_add_udt_element(
        (*ctx).module,
        parent,
        name.u.string,
        elt_type,
        (loc.offset << 3).wrapping_add(bit_offset.u.uvalue)
            as ::core::ffi::c_uint,
        bit_size.u.uvalue as ::core::ffi::c_uint,
    );

    if !dwarf2_get_di_children(ctx, di).is_null() {
        FIXME!("Unsupported children\n");
    }
}

unsafe extern "C" fn dwarf2_parse_udt_type(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
    mut udt: UdtKind,
) -> *mut symt {
    let mut name: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut size: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut children: *mut vector = ::core::ptr::null_mut::<vector>();
    let mut child: *mut dwarf2_debug_info_t = ::core::ptr::null_mut::<dwarf2_debug_info_t>();
    let mut i: ::core::ffi::c_uint = 0;
    if !(*di).symt.is_null() {
        return (*di).symt;
    }
    WINE_TRACE!("%s, for %s\n", dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));

    /* quirk... FIXME provide real support for anonymous UDTs */
    if dwarf2_find_attribute(ctx, di, DW_AT_name as ::core::ffi::c_int, &raw mut name) == 0
    {
        name.u.string = b"zz_anon_zz\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if dwarf2_find_attribute(ctx, di, DW_AT_byte_size as ::core::ffi::c_int, &raw mut size) == 0
    {
        size.u.uvalue = 0 as ULONG_PTR;
    }

    (*di).symt = &raw mut (*symt_new_udt(
        (*ctx).module,
        dwarf2_get_cpp_name(ctx, di, name.u.string),
        size.u.uvalue as ::core::ffi::c_uint,
        udt,
    ))
    .symt;

    children = dwarf2_get_di_children(ctx, di);
    if !children.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < vector_length(children) {
            child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);
            match (*(*child).abbrev).tag {
                1 => {
                    dwarf2_parse_array_type(ctx, di);
                }
                13 => {
                    dwarf2_parse_udt_member(ctx, child, (*di).symt as *mut symt_udt);
                }
                4 => {
                    dwarf2_parse_enumeration_type(ctx, child);
                }
                46 => {
                    dwarf2_parse_subprogram(ctx, child);
                }
                38 => {
                    dwarf2_parse_const_type(ctx, child);
                }
                /* FIXME: we need to handle nested udt definitions */
                /* FIXME: some C++ related stuff */
                19 | 2 | 23 | 22 | 28 | 47 | 48 | 52 | 8 | 31 | 16647 | 16648 => {}
                _ => {
                    WINE_FIXME!("Unhandled Tag type 0x%lx at %s, for %s\n", (*(*child).abbrev).tag, dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));
                }
            }
            i = i.wrapping_add(1);
        }
    }
    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_enumerator(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
    mut parent: *mut symt_enum,
) {
    let mut name: attribute = core::mem::zeroed();
    let mut value: attribute = core::mem::zeroed();

    TRACE!(
        "%s, for %s\n",
        dwarf2_debug_ctx(ctx),
        dwarf2_debug_di(di)
    );

    if dwarf2_find_attribute(ctx, di, DW_AT_name as ::core::ffi::c_int, core::ptr::addr_of_mut!(name)) == 0 {
        return;
    }
    if dwarf2_find_attribute(ctx, di, DW_AT_const_value as ::core::ffi::c_int, core::ptr::addr_of_mut!(value)) == 0 {
        value.u.svalue = 0;
    }
    symt_add_enum_element(
        (*ctx).module,
        parent,
        name.u.string,
        value.u.svalue as i32,
    );

    if !dwarf2_get_di_children(ctx, di).is_null() {
        FIXME!("Unsupported children\n");
    }
}

unsafe extern "C" fn dwarf2_parse_enumeration_type(
    mut ctx: *mut dwarf2_parse_context_t,
    mut di: *mut dwarf2_debug_info_t,
) -> *mut symt {
    let mut name: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut size: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut basetype: *mut symt_basic = ::core::ptr::null_mut::<symt_basic>();
    let mut children: *mut vector = ::core::ptr::null_mut::<vector>();
    let mut child: *mut dwarf2_debug_info_t = ::core::ptr::null_mut::<dwarf2_debug_info_t>();
    let mut i: ::core::ffi::c_uint = 0;

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    TRACE!(
        "%s, for %s\n",
        dwarf2_debug_ctx(ctx),
        dwarf2_debug_di(di)
    );

    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_name as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(name),
    ) == 0
    {
        name.u.string = ::core::ptr::null::<::core::ffi::c_char>();
    }
    if dwarf2_find_attribute(
        ctx,
        di,
        DW_AT_byte_size as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(size),
    ) == 0
    {
        size.u.uvalue = 4 as ULONG_PTR;
    }

    match size.u.uvalue {
        1 => {
            basetype = symt_new_basic(
                (*ctx).module,
                btInt,
                b"char\0" as *const u8 as *const ::core::ffi::c_char,
                1 as ::core::ffi::c_uint,
            );
        }
        2 => {
            basetype = symt_new_basic(
                (*ctx).module,
                btInt,
                b"short\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_uint,
            );
        }
        4 | _ => {
            basetype = symt_new_basic(
                (*ctx).module,
                btInt,
                b"int\0" as *const u8 as *const ::core::ffi::c_char,
                4 as ::core::ffi::c_uint,
            );
        }
    }

    let enm: *mut symt_enum = symt_new_enum(
        (*ctx).module,
        name.u.string,
        core::ptr::addr_of_mut!((*basetype).symt),
    );
    (*di).symt = core::ptr::addr_of_mut!((*enm).symt);

    children = dwarf2_get_di_children(ctx, di);
    /* FIXME: should we use the sibling stuff ?? */
    if !children.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < vector_length(children) {
            child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);

            match (*(*child).abbrev).tag as ::core::ffi::c_int {
                DW_TAG_enumerator => {
                    dwarf2_parse_enumerator(ctx, child, (*di).symt as *mut symt_enum);
                }
                _ => {
                    FIXME!(
                        "Unhandled Tag type 0x%lx at %s, for %s\n",
                        (*(*di).abbrev).tag,
                        dwarf2_debug_ctx(ctx),
                        dwarf2_debug_di(di)
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }
    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_variable(
    subpgm: *mut dwarf2_subprogram_t,
    block: *mut symt_block,
    di: *mut dwarf2_debug_info_t,
) {
    let mut param_type: *mut symt = core::ptr::null_mut();
    let mut name: attribute = core::mem::zeroed();
    let mut value: attribute = core::mem::zeroed();
    let mut loc: location = core::mem::zeroed();
    let mut is_pmt: BOOL = 0;

    is_pmt = (block.is_null()
        && (*(*di).abbrev).tag == DW_TAG_formal_parameter as ULONG_PTR) as BOOL;
    param_type = dwarf2_lookup_type((*subpgm).ctx, di);

    if dwarf2_find_attribute((*subpgm).ctx, di, DW_AT_name, core::ptr::addr_of_mut!(name)) == 0 {
        /* cannot do much without the name, the functions below won't like it. */
        return;
    }
    if dwarf2_compute_location_attr(
        (*subpgm).ctx,
        di,
        DW_AT_location as ULONG_PTR,
        core::ptr::addr_of_mut!(loc),
        core::ptr::addr_of_mut!((*subpgm).frame),
    ) != 0
    {
        let mut ext: attribute = core::mem::zeroed();

        match loc.kind() as i32 {
            0 => {
                /* loc_error */
            }
            2 => {
                /* loc_absolute: it's a global variable */
                /* FIXME: we don't handle its scope yet */
                if dwarf2_find_attribute((*subpgm).ctx, di, DW_AT_external, core::ptr::addr_of_mut!(ext)) == 0 {
                    ext.u.uvalue = 0 as ULONG_PTR;
                }
                loc.offset = loc.offset.wrapping_add((*(*subpgm).ctx).load_offset);
                symt_new_global_variable(
                    (*(*subpgm).ctx).module,
                    (*(*subpgm).ctx).compiland,
                    dwarf2_get_cpp_name((*subpgm).ctx, di, name.u.string),
                    (ext.u.uvalue == 0) as u32,
                    loc,
                    0,
                    param_type,
                );
            }
            3 | 4 => {
                /* loc_register / loc_regrel:
                 * either a pmt/variable relative to frame pointer or
                 * pmt/variable in a register
                 */
                assert!(!(*subpgm).func.is_null());
                symt_add_func_local(
                    (*(*subpgm).ctx).module,
                    (*subpgm).func,
                    (if is_pmt != 0 { DataIsParam as i32 } else { DataIsLocal as i32 }) as DataKind,
                    core::ptr::addr_of_mut!(loc),
                    block,
                    param_type,
                    name.u.string,
                );
            }
            _ => {
                (*subpgm).non_computed_variable = TRUE as BOOL;
                /* fall through */
                /* loc_register / loc_regrel body */
                assert!(!(*subpgm).func.is_null());
                symt_add_func_local(
                    (*(*subpgm).ctx).module,
                    (*subpgm).func,
                    (if is_pmt != 0 { DataIsParam as i32 } else { DataIsLocal as i32 }) as DataKind,
                    core::ptr::addr_of_mut!(loc),
                    block,
                    param_type,
                    name.u.string,
                );
            }
        }
    } else if dwarf2_find_attribute(
        (*subpgm).ctx,
        di,
        DW_AT_const_value,
        core::ptr::addr_of_mut!(value),
    ) != 0
    {
        let mut v: VARIANT = core::mem::zeroed();
        if !(*subpgm).func.is_null() {
            WARN!(
                "Unsupported constant %s in function\n",
                debugstr_a(name.u.string)
            );
        }
        if is_pmt != 0 {
            FIXME!(
                "Unsupported constant (parameter) %s in function\n",
                debugstr_a(name.u.string)
            );
        }
        match value.form {
            11 | 5 | 6 | 15 | 1 => {
                // DW_FORM_data1, data2, data4, udata, addr
                v.n1.n2.vt = VT_UI4 as VARTYPE;
                v.n1.n2.n3.lVal = value.u.uvalue as LONG;
            }
            7 => {
                // DW_FORM_data8
                v.n1.n2.vt = VT_UI8 as VARTYPE;
                v.n1.n2.n3.llVal = value.u.lluvalue as LONGLONG;
            }
            13 => {
                // DW_FORM_sdata
                v.n1.n2.vt = VT_I4 as VARTYPE;
                v.n1.n2.n3.lVal = value.u.svalue as LONG;
            }
            14 | 8 => {
                // DW_FORM_strp, DW_FORM_string
                /* FIXME: native doesn't report const strings from here !!
                 * however, the value of the string is in the code somewhere
                 */
                v.n1.n2.vt = (VT_I1 as VARTYPE | VT_BYREF);
                v.n1.n2.n3.byref = pool_strdup(
                    core::ptr::addr_of_mut!((*(*(*subpgm).ctx).module).pool),
                    value.u.string,
                ) as PVOID;
            }
            9 | 10 | 3 | 4 => {
                // DW_FORM_block, block1, block2, block4
                v.n1.n2.vt = VT_I4 as VARTYPE;
                match value.u.block.size {
                    1 => {
                        v.n1.n2.n3.lVal = *(value.u.block.ptr as *mut BYTE) as LONG;
                    }
                    2 => {
                        v.n1.n2.n3.lVal = *(value.u.block.ptr as *mut USHORT) as LONG;
                    }
                    4 => {
                        v.n1.n2.n3.lVal = *(value.u.block.ptr as *mut DWORD) as LONG;
                    }
                    _ => {
                        v.n1.n2.vt = (VT_I1 as VARTYPE | VT_BYREF);
                        v.n1.n2.n3.byref = pool_alloc(
                            core::ptr::addr_of_mut!((*(*(*subpgm).ctx).module).pool),
                            value.u.block.size as size_t,
                        ) as PVOID;
                        memcpy(
                            v.n1.n2.n3.byref as *mut core::ffi::c_void,
                            value.u.block.ptr as *const core::ffi::c_void,
                            value.u.block.size as size_t,
                        );
                    }
                }
            }
            _ => {
                FIXME!(
                    "Unsupported form for const value %s (%lx)\n",
                    debugstr_a(name.u.string),
                    value.form
                );
                v.n1.n2.vt = VT_EMPTY as VARTYPE;
            }
        }
        (*di).symt = core::ptr::addr_of_mut!(
            (*symt_new_constant(
                (*(*subpgm).ctx).module,
                (*(*subpgm).ctx).compiland,
                name.u.string,
                param_type,
                core::ptr::addr_of_mut!(v),
            ))
            .symt
        );
    } else {
        /* variable has been optimized away... report anyway */
        loc.set_kind(loc_error as u32);
        loc.reg = loc_err_no_location as u32;
        if !(*subpgm).func.is_null() {
            symt_add_func_local(
                (*(*subpgm).ctx).module,
                (*subpgm).func,
                (if is_pmt != 0 { DataIsParam as i32 } else { DataIsLocal as i32 }) as DataKind,
                core::ptr::addr_of_mut!(loc),
                block,
                param_type,
                name.u.string,
            );
        } else {
            WARN!(
                "dropping global variable %s which has been optimized away\n",
                debugstr_a(name.u.string)
            );
        }
    }
    if is_pmt != 0 && !(*subpgm).func.is_null() && !(*(*subpgm).func).type_.is_null() {
        symt_add_function_signature_parameter(
            (*(*subpgm).ctx).module,
            (*(*subpgm).func).type_ as *mut symt_function_signature,
            param_type,
        );
    }

    if !dwarf2_get_di_children((*subpgm).ctx, di).is_null() {
        FIXME!("Unsupported children\n");
    }
}

unsafe extern "C" fn dwarf2_parse_subprogram_label(
    mut subpgm: *mut dwarf2_subprogram_t,
    mut di: *const dwarf2_debug_info_t,
) {
    let mut name: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    let mut low_pc: attribute = attribute {
        form: 0,
        gotten_from: attr_direct,
        u: attribute_u { uvalue: 0 },
    };
    // dbghelp_private.h:151 `struct location` = island's full definition; `= {0}` is zeroed.
    let mut loc: location = core::mem::zeroed();
    TRACE!(
        "%s, for %s\n",
        dwarf2_debug_ctx((*subpgm).ctx),
        dwarf2_debug_di(di)
    );
    if dwarf2_find_attribute(
        (*subpgm).ctx,
        di,
        DW_AT_low_pc as ::core::ffi::c_int,
        &raw mut low_pc,
    ) == 0
    {
        low_pc.u.uvalue = 0;
    }
    if dwarf2_find_attribute(
        (*subpgm).ctx,
        di,
        DW_AT_name as ::core::ffi::c_int,
        &raw mut name,
    ) == 0
    {
        name.u.string = ::core::ptr::null::<::core::ffi::c_char>();
    }
    loc.set_kind(loc_absolute as ::core::ffi::c_int as ::core::ffi::c_uint as ::core::ffi::c_uint);
    loc.offset = (*(*subpgm).ctx).load_offset.wrapping_add(low_pc.u.uvalue);
    symt_add_function_point(
        (*(*subpgm).ctx).module,
        (*subpgm).func,
        SymTagLabel,
        &raw mut loc,
        name.u.string,
    );
}

unsafe extern "C" fn dwarf2_parse_inlined_subroutine(
    subpgm: *mut dwarf2_subprogram_t,
    parent_block: *mut symt_block,
    di: *mut dwarf2_debug_info_t,
) {
    let mut block: *mut symt_block = core::ptr::null_mut();
    let mut low_pc: ULONG_PTR = 0;
    let mut high_pc: ULONG_PTR = 0;
    let mut children: *mut vector = core::ptr::null_mut();
    let mut child: *mut dwarf2_debug_info_t = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;

    TRACE!("dwarf2_parse_inlined_subroutine\n");

    if dwarf2_read_range((*subpgm).ctx, di, &raw mut low_pc, &raw mut high_pc) == 0 {
        FIXME!("cannot read range\n");
        return;
    }

    block = symt_open_func_block(
        (*(*subpgm).ctx).module,
        (*subpgm).func,
        parent_block,
        (*(*subpgm).ctx)
            .load_offset
            .wrapping_add(low_pc)
            .wrapping_sub((*(*subpgm).func).address) as ::core::ffi::c_uint,
        high_pc.wrapping_sub(low_pc) as ::core::ffi::c_uint,
    );

    children = dwarf2_get_di_children((*subpgm).ctx, di);
    if !children.is_null() {
        while i < vector_length(children) {
            child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);

            match (*(*child).abbrev).tag {
                // DW_TAG_formal_parameter, DW_TAG_variable
                5 | 52 => {
                    dwarf2_parse_variable(subpgm, block, child);
                }
                // DW_TAG_lexical_block
                11 => {
                    dwarf2_parse_subprogram_block(subpgm, block, child);
                }
                // DW_TAG_inlined_subroutine
                29 => {
                    dwarf2_parse_inlined_subroutine(subpgm, block, child);
                }
                // DW_TAG_label
                10 => {
                    dwarf2_parse_subprogram_label(subpgm, child);
                }
                // DW_TAG_GNU_call_site: not properly supported by dbghelp interface, skip
                16649 => {}
                _ => {
                    FIXME!(
                        "Unhandled Tag type 0x%lx at %s, for %s\n",
                        (*(*child).abbrev).tag,
                        dwarf2_debug_ctx((*subpgm).ctx),
                        dwarf2_debug_di(di)
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }

    symt_close_func_block(
        (*(*subpgm).ctx).module,
        (*subpgm).func,
        block,
        0,
    );
}

unsafe extern "C" fn dwarf2_parse_subprogram_block(
    subpgm: *mut dwarf2_subprogram_t,
    parent_block: *mut symt_block,
    di: *mut dwarf2_debug_info_t,
) {
    let mut block: *mut symt_block = core::ptr::null_mut();
    let mut low_pc: ULONG_PTR = 0;
    let mut high_pc: ULONG_PTR = 0;
    let mut children: *mut vector = core::ptr::null_mut();
    let mut child: *mut dwarf2_debug_info_t = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;

    TRACE!(
        "%s, for %s\n",
        dwarf2_debug_ctx((*subpgm).ctx),
        dwarf2_debug_di(di)
    );

    if dwarf2_read_range((*subpgm).ctx, di, core::ptr::addr_of_mut!(low_pc), core::ptr::addr_of_mut!(high_pc)) == 0 {
        WARN!("no range\n");
        return;
    }

    block = symt_open_func_block(
        (*(*subpgm).ctx).module,
        (*subpgm).func,
        parent_block,
        (*(*subpgm).ctx)
            .load_offset
            .wrapping_add(low_pc)
            .wrapping_sub((*(*subpgm).func).address) as core::ffi::c_uint,
        high_pc.wrapping_sub(low_pc) as core::ffi::c_uint,
    );

    children = dwarf2_get_di_children((*subpgm).ctx, di);
    if !children.is_null() {
        i = 0;
        while i < vector_length(children) {
            child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);

            match (*(*child).abbrev).tag {
                29 => {
                    dwarf2_parse_inlined_subroutine(subpgm, block, child);
                }
                52 => {
                    dwarf2_parse_variable(subpgm, block, child);
                }
                15 => {
                    dwarf2_parse_pointer_type((*subpgm).ctx, di);
                }
                21 => {
                    dwarf2_parse_subroutine_type((*subpgm).ctx, di);
                }
                38 => {
                    dwarf2_parse_const_type((*subpgm).ctx, di);
                }
                11 => {
                    dwarf2_parse_subprogram_block(subpgm, block, child);
                }
                10 => {
                    dwarf2_parse_subprogram_label(subpgm, child);
                }
                // FIXME: likely a declaration (to be checked); skip for now
                // DW_TAG_subprogram, DW_TAG_formal_parameter, DW_TAG_imported_module,
                // DW_TAG_GNU_call_site, DW_TAG_class_type, DW_TAG_structure_type,
                // DW_TAG_union_type, DW_TAG_enumeration_type, DW_TAG_typedef
                46 | 5 | 58 | 16649 | 2 | 19 | 23 | 4 | 22 => {}
                _ => {
                    FIXME!(
                        "Unhandled Tag type 0x%lx at %s, for %s\n",
                        (*(*child).abbrev).tag,
                        dwarf2_debug_ctx((*subpgm).ctx),
                        dwarf2_debug_di(di)
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }

    symt_close_func_block(
        (*(*subpgm).ctx).module,
        (*subpgm).func,
        block,
        0,
    );
}

unsafe extern "C" fn dwarf2_parse_subprogram(
    ctx: *mut dwarf2_parse_context_t,
    di: *mut dwarf2_debug_info_t,
) -> *mut symt {
    let mut name: attribute = core::mem::zeroed();
    let mut low_pc: ULONG_PTR = 0;
    let mut high_pc: ULONG_PTR = 0;
    let mut is_decl: attribute = core::mem::zeroed();
    let mut inline_flags: attribute = core::mem::zeroed();
    let mut ret_type: *mut symt = core::ptr::null_mut::<symt>();
    let mut sig_type: *mut symt_function_signature = core::ptr::null_mut::<symt_function_signature>();
    let mut subpgm: dwarf2_subprogram_t = core::mem::zeroed();
    let mut children: *mut vector = core::ptr::null_mut::<vector>();
    let mut child: *mut dwarf2_debug_info_t = core::ptr::null_mut::<dwarf2_debug_info_t>();
    let mut i: u32 = 0;

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    TRACE!("%s, for %s\n", dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));

    if dwarf2_find_attribute(ctx, di, DW_AT_name as ::core::ffi::c_int, &raw mut name) == 0 {
        WARN!("No name for function... dropping function\n");
        return core::ptr::null_mut::<symt>();
    }
    /* if it's an abstract representation of an inline function, there should be
     * a concrete object that we'll handle
     */
    if dwarf2_find_attribute(ctx, di, DW_AT_inline as ::core::ffi::c_int, &raw mut inline_flags) != 0
        && inline_flags.u.uvalue != DW_INL_not_inlined as ULONG_PTR
    {
        TRACE!(
            "Function %s declared as inlined (%ld)... skipping\n",
            debugstr_a(name.u.string),
            inline_flags.u.uvalue
        );
        return core::ptr::null_mut::<symt>();
    }

    if dwarf2_find_attribute(ctx, di, DW_AT_declaration as ::core::ffi::c_int, &raw mut is_decl) != 0
        && is_decl.u.uvalue != 0
        && is_decl.gotten_from as u32 == attr_direct as u32
    {
        /* it's a real declaration, skip it */
        return core::ptr::null_mut::<symt>();
    }
    if dwarf2_read_range(ctx, di, &raw mut low_pc, &raw mut high_pc) == 0 {
        WARN!(
            "cannot get range for %s\n",
            debugstr_a(name.u.string)
        );
        return core::ptr::null_mut::<symt>();
    }
    /* As functions (defined as inline assembly) get debug info with dwarf
     * (not the case for stabs), we just drop Wine's thunks here...
     * Actual thunks will be created in elf_module from the symbol table
     */
    #[cfg(any())] // C: #ifndef __REACTOS__
    {
        if elf_is_in_thunk_area((*ctx).load_offset.wrapping_add(low_pc), (*ctx).thunks)
            >= 0
        {
            return core::ptr::null_mut::<symt>();
        }
    }
    ret_type = dwarf2_lookup_type(ctx, di);
    if ret_type.is_null() {
        ret_type = (*ctx).symt_cache[sc_void as usize];
        assert!(!ret_type.is_null());
    }
    /* FIXME: assuming C source code */
    sig_type = symt_new_function_signature((*ctx).module, ret_type, CV_CALL_FAR_C);
    subpgm.func = symt_new_function(
        (*ctx).module,
        (*ctx).compiland,
        dwarf2_get_cpp_name(ctx, di, name.u.string),
        (*ctx).load_offset.wrapping_add(low_pc),
        high_pc.wrapping_sub(low_pc),
        &raw mut (*sig_type).symt,
    );
    (*di).symt = &raw mut (*subpgm.func).symt;
    subpgm.ctx = ctx;
    if dwarf2_compute_location_attr(
        ctx,
        di,
        DW_AT_frame_base as ULONG_PTR,
        &raw mut subpgm.frame,
        core::ptr::null::<location>(),
    ) == 0
    {
        /* on stack !! */
        subpgm.frame.set_kind(loc_regrel as u32);
        subpgm.frame.reg = (*dbghelp_current_cpu).frame_regno as u32;
        subpgm.frame.offset = 0;
    }
    subpgm.non_computed_variable = FALSE;

    children = dwarf2_get_di_children(ctx, di);
    if !children.is_null() {
        i = 0;
        while i < vector_length(children) {
            child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);

            match (*(*child).abbrev).tag {
                52 | 5 => {
                    dwarf2_parse_variable(&raw mut subpgm, core::ptr::null_mut::<symt_block>(), child);
                }
                11 => {
                    dwarf2_parse_subprogram_block(&raw mut subpgm, core::ptr::null_mut::<symt_block>(), child);
                }
                29 => {
                    dwarf2_parse_inlined_subroutine(&raw mut subpgm, core::ptr::null_mut::<symt_block>(), child);
                }
                15 => {
                    dwarf2_parse_pointer_type(subpgm.ctx, di);
                }
                38 => {
                    dwarf2_parse_const_type(subpgm.ctx, di);
                }
                10 => {
                    dwarf2_parse_subprogram_label(&raw mut subpgm, child);
                }
                46 | 2 | 19 | 23 | 4 | 22 | 24 | 47 | 48 | 16649 | 16647 | 16648 => {
                    /* the type referred to will be loaded when we need it, so skip it /
                       FIXME: no support in dbghelp's internals so far / FIXME: likely a
                       declaration (to be checked), skip it for now */
                }
                _ => {
                    FIXME!(
                        "Unhandled Tag type 0x%lx at %s, for %s\n",
                        (*(*child).abbrev).tag,
                        dwarf2_debug_ctx(ctx),
                        dwarf2_debug_di(di)
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }

    if subpgm.non_computed_variable != 0
        || subpgm.frame.kind() as i32 >= loc_user as i32
    {
        symt_add_function_point(
            (*ctx).module,
            subpgm.func,
            SymTagCustom,
            &raw mut subpgm.frame,
            core::ptr::null::<core::ffi::c_char>(),
        );
    }
    if !subpgm.func.is_null() {
        symt_normalize_function((*subpgm.ctx).module, subpgm.func);
    }

    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_subroutine_type(ctx: *mut dwarf2_parse_context_t, di: *mut dwarf2_debug_info_t) -> *mut symt {
    let mut ret_type: *mut symt = core::ptr::null_mut();
    let mut sig_type: *mut symt_function_signature = core::ptr::null_mut();
    let mut children: *mut vector = core::ptr::null_mut();
    let mut child: *mut dwarf2_debug_info_t = core::ptr::null_mut();
    let mut i: u32;

    if !(*di).symt.is_null() {
        return (*di).symt;
    }

    WINE_TRACE!("%s, for %s\n", dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));

    ret_type = dwarf2_lookup_type(ctx, di);
    if ret_type.is_null() {
        ret_type = (*ctx).symt_cache[0]; // sc_void
        assert!(!ret_type.is_null());
    }

    /* FIXME: assuming C source code */
    sig_type = symt_new_function_signature((*ctx).module, ret_type, CV_CALL_FAR_C);

    children = dwarf2_get_di_children(ctx, di);
    if !children.is_null() {
        i = 0;
        while i < vector_length(children) {
            child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);

            match (*(*child).abbrev).tag {
                5 => {
                    // DW_TAG_formal_parameter
                    symt_add_function_signature_parameter(
                        (*ctx).module,
                        sig_type,
                        dwarf2_lookup_type(ctx, child),
                    );
                }
                24 => {
                    // DW_TAG_unspecified_parameters
                    WARN!("Unsupported unspecified parameters\n");
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }

    (*di).symt = core::ptr::addr_of_mut!((*sig_type).symt);
    return (*di).symt;
}

unsafe extern "C" fn dwarf2_parse_namespace(ctx: *mut dwarf2_parse_context_t, di: *mut dwarf2_debug_info_t) {
    let mut children: *mut vector = core::ptr::null_mut();
    let mut child: *mut dwarf2_debug_info_t = core::ptr::null_mut();
    let mut i: u32;
    if !(*di).symt.is_null() {
        return;
    }
    TRACE!("%s, for %s\n", dwarf2_debug_ctx(ctx), dwarf2_debug_di(di));
    (*di).symt = (*ctx).symt_cache[sc_void as usize];
    children = dwarf2_get_di_children(ctx, di);
    if !children.is_null() {
        i = 0;
        while i < vector_length(children) {
            child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);
            dwarf2_load_one_entry(ctx, child);
            i = i.wrapping_add(1);
        }
    }
}

unsafe extern "C" fn dwarf2_load_one_entry(
    ctx: *mut dwarf2_parse_context_t,
    di: *mut dwarf2_debug_info_t,
) {
    match (*(*di).abbrev).tag {
        22 /* DW_TAG_typedef */ => {
            dwarf2_parse_typedef(ctx, di);
        }
        36 /* DW_TAG_base_type */ => {
            dwarf2_parse_base_type(ctx, di);
        }
        15 /* DW_TAG_pointer_type */ => {
            dwarf2_parse_pointer_type(ctx, di);
        }
        2 /* DW_TAG_class_type */ => {
            dwarf2_parse_udt_type(ctx, di, UdtClass);
        }
        19 /* DW_TAG_structure_type */ => {
            dwarf2_parse_udt_type(ctx, di, UdtStruct);
        }
        23 /* DW_TAG_union_type */ => {
            dwarf2_parse_udt_type(ctx, di, UdtUnion);
        }
        1 /* DW_TAG_array_type */ => {
            dwarf2_parse_array_type(ctx, di);
        }
        38 /* DW_TAG_const_type */ => {
            dwarf2_parse_const_type(ctx, di);
        }
        53 /* DW_TAG_volatile_type */ => {
            dwarf2_parse_volatile_type(ctx, di);
        }
        59 /* DW_TAG_unspecified_type */ => {
            dwarf2_parse_unspecified_type(ctx, di);
        }
        16 /* DW_TAG_reference_type */ => {
            dwarf2_parse_reference_type(ctx, di);
        }
        4 /* DW_TAG_enumeration_type */ => {
            dwarf2_parse_enumeration_type(ctx, di);
        }
        46 /* DW_TAG_subprogram */ => {
            dwarf2_parse_subprogram(ctx, di);
        }
        21 /* DW_TAG_subroutine_type */ => {
            dwarf2_parse_subroutine_type(ctx, di);
        }
        52 /* DW_TAG_variable */ => {
            let mut subpgm: dwarf2_subprogram_t = core::mem::zeroed();
            subpgm.ctx = ctx;
            subpgm.func = core::ptr::null_mut::<symt_function>();
            subpgm.frame.set_kind(loc_absolute as ::core::ffi::c_uint);
            subpgm.frame.offset = 0 as ULONG_PTR;
            subpgm.frame.reg = Wine_DW_no_register as ::core::ffi::c_uint;
            dwarf2_parse_variable(&raw mut subpgm, core::ptr::null_mut::<symt_block>(), di);
        }
        57 /* DW_TAG_namespace */ => {
            dwarf2_parse_namespace(ctx, di);
        }
        /* silence a couple of C++ defines */
        58 /* DW_TAG_imported_module */
        | 8 /* DW_TAG_imported_declaration */
        | 31 /* DW_TAG_ptr_to_member_type */ => {}
        _ => {
            FIXME!(
                "Unhandled Tag type 0x%lx at %s, for %lu\n",
                (*(*di).abbrev).tag,
                dwarf2_debug_ctx(ctx),
                (*(*di).abbrev).entry_code
            );
        }
    }
}

unsafe extern "C" fn dwarf2_set_line_number(
    module: *mut module,
    address: ULONG_PTR,
    v: *const vector,
    file: ::core::ffi::c_uint,
    line: ::core::ffi::c_uint,
) {
    let mut func: *mut symt_function = ::core::ptr::null_mut::<symt_function>();
    let mut symt: *mut symt_ht = ::core::ptr::null_mut::<symt_ht>();
    let mut psrc: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    if file == 0 || {
        psrc = vector_at(v, file.wrapping_sub(1 as ::core::ffi::c_uint))
            as *mut ::core::ffi::c_uint;
        psrc.is_null()
    } {
        return;
    }
    TRACE!(
        "%s %lx %s %u\n",
        debugstr_w(core::ptr::addr_of_mut!((*module).module.ModuleName) as *mut WCHAR),
        address,
        debugstr_a(source_get(module, *psrc)),
        line
    );
    symt = symt_find_nearest(module, address as DWORD_PTR);
    if symt.is_null()
        || (*symt).symt.tag as ::core::ffi::c_uint
            != SymTagFunction as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    func = symt as *mut symt_function;
    symt_add_func_line(
        module,
        func,
        *psrc,
        line as ::core::ffi::c_int,
        address.wrapping_sub((*func).address),
    );
}

unsafe extern "C" fn dwarf2_parse_line_numbers(
    sections: *const dwarf2_section_t,
    ctx: *mut dwarf2_parse_context_t,
    compile_dir: *const ::core::ffi::c_char,
    offset: ULONG_PTR,
) -> BOOL {
    let mut traverse: dwarf2_traverse_context_t = dwarf2_traverse_context_t {
        data: core::ptr::null::<u8>(),
        end_data: core::ptr::null::<u8>(),
        word_size: 0,
    };
    let mut length: ULONG_PTR = 0;
    let mut insn_size: ::core::ffi::c_uint = 0;
    let mut default_stmt: ::core::ffi::c_uint = 0;
    let mut line_range: ::core::ffi::c_uint = 0;
    let mut opcode_base: ::core::ffi::c_uint = 0;
    let mut line_base: ::core::ffi::c_int = 0;
    let mut opcode_len: *const u8 = core::ptr::null::<u8>();
    let mut dirs: vector = vector {
        buckets: core::ptr::null_mut(),
        elt_size: 0,
        shift: 0,
        num_elts: 0,
        num_buckets: 0,
        buckets_allocated: 0,
    };
    let mut files: vector = vector {
        buckets: core::ptr::null_mut(),
        elt_size: 0,
        shift: 0,
        num_elts: 0,
        num_buckets: 0,
        buckets_allocated: 0,
    };
    let mut p: *mut *const ::core::ffi::c_char = core::ptr::null_mut();

    /* section with line numbers stripped */
    if (*sections.offset(section_line as isize)).address
        == IMAGE_NO_MAP as *const u8
    {
        return FALSE;
    }

    if offset.wrapping_add(4 as ULONG_PTR)
        > (*sections.offset(section_line as isize)).size as ULONG_PTR
    {
        WARN!("out of bounds offset\n");
        return FALSE;
    }
    traverse.data = (*sections.offset(section_line as isize))
        .address
        .offset(offset as isize);
    traverse.end_data = traverse.data.offset(4 as isize);
    traverse.word_size = (*(*(*(*ctx).module).format_info
        [DFI_DWARF as usize])
        .u
        .dwarf2_info)
        .word_size;

    length = dwarf2_parse_u4(core::ptr::addr_of_mut!(traverse));
    traverse.end_data = (*sections.offset(section_line as isize))
        .address
        .offset(offset as isize)
        .offset(length as isize);

    if offset
        .wrapping_add(4 as ULONG_PTR)
        .wrapping_add(length)
        > (*sections.offset(section_line as isize)).size as ULONG_PTR
    {
        WARN!("out of bounds header\n");
        return FALSE;
    }
    dwarf2_parse_u2(core::ptr::addr_of_mut!(traverse)); /* version */
    dwarf2_parse_u4(core::ptr::addr_of_mut!(traverse)); /* header_len */
    insn_size = dwarf2_parse_byte(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;
    default_stmt = dwarf2_parse_byte(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;
    line_base = dwarf2_parse_byte(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_schar
        as ::core::ffi::c_int;
    line_range = dwarf2_parse_byte(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;
    opcode_base = dwarf2_parse_byte(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;

    opcode_len = traverse.data;
    traverse.data = traverse
        .data
        .offset(opcode_base.wrapping_sub(1 as ::core::ffi::c_uint) as isize);

    vector_init(
        core::ptr::addr_of_mut!(dirs),
        core::mem::size_of::<*const ::core::ffi::c_char>() as ::core::ffi::c_uint,
        4 as ::core::ffi::c_uint,
    );
    p = vector_add(core::ptr::addr_of_mut!(dirs), core::ptr::addr_of_mut!((*ctx).pool))
        as *mut *const ::core::ffi::c_char;
    *p = if !compile_dir.is_null() {
        compile_dir
    } else {
        b".\0".as_ptr() as *const ::core::ffi::c_char
    };
    while *traverse.data != 0 {
        let rel: *const ::core::ffi::c_char = traverse.data as *const ::core::ffi::c_char;
        let mut rellen: ::core::ffi::c_uint = strlen(rel) as ::core::ffi::c_uint;
        traverse.data = traverse
            .data
            .offset(rellen.wrapping_add(1 as ::core::ffi::c_uint) as isize);
        p = vector_add(core::ptr::addr_of_mut!(dirs), core::ptr::addr_of_mut!((*ctx).pool))
            as *mut *const ::core::ffi::c_char;

        if *rel as ::core::ffi::c_int == '/' as i32 || compile_dir.is_null() {
            *p = rel;
        } else {
            /* include directory relative to compile directory */
            let mut baselen: ::core::ffi::c_uint =
                strlen(compile_dir) as ::core::ffi::c_uint;
            let tmp: *mut ::core::ffi::c_char = pool_alloc(
                core::ptr::addr_of_mut!((*ctx).pool),
                baselen
                    .wrapping_add(1 as ::core::ffi::c_uint)
                    .wrapping_add(rellen)
                    .wrapping_add(1 as ::core::ffi::c_uint) as usize,
            ) as *mut ::core::ffi::c_char;
            strcpy(tmp, compile_dir);
            if *tmp.offset(baselen.wrapping_sub(1 as ::core::ffi::c_uint) as isize)
                as ::core::ffi::c_int
                != '/' as i32
            {
                let fresh15 = baselen;
                baselen = baselen.wrapping_add(1);
                *tmp.offset(fresh15 as isize) = '/' as i32 as ::core::ffi::c_char;
            }
            strcpy(tmp.offset(baselen as isize), rel);
            *p = tmp;
        }
    }
    traverse.data = traverse.data.offset(1);

    vector_init(
        core::ptr::addr_of_mut!(files),
        core::mem::size_of::<::core::ffi::c_uint>() as ::core::ffi::c_uint,
        16 as ::core::ffi::c_uint,
    );
    while *traverse.data != 0 {
        let mut dir_index: ::core::ffi::c_uint;
        let mut mod_time: ::core::ffi::c_uint;
        let name: *const ::core::ffi::c_char;
        let dir: *const ::core::ffi::c_char;
        let psrc: *mut ::core::ffi::c_uint;

        name = traverse.data as *const ::core::ffi::c_char;
        traverse.data = traverse
            .data
            .offset((strlen(name) + 1 as usize) as isize);
        dir_index = dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;
        mod_time = dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;
        length = dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse));
        dir = *(vector_at(core::ptr::addr_of_mut!(dirs), dir_index)
            as *mut *const ::core::ffi::c_char);
        psrc = vector_add(core::ptr::addr_of_mut!(files), core::ptr::addr_of_mut!((*ctx).pool))
            as *mut ::core::ffi::c_uint;
        *psrc = source_new((*ctx).module, dir, name);
    }
    traverse.data = traverse.data.offset(1);

    while traverse.data < traverse.end_data {
        let mut address: ULONG_PTR = 0 as ULONG_PTR;
        let mut file: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
        let mut line: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
        let mut is_stmt: ::core::ffi::c_uint = default_stmt;
        let mut end_sequence: BOOL = FALSE as BOOL;
        let mut opcode: ::core::ffi::c_uint;
        let mut extopcode: ::core::ffi::c_uint;
        let mut i: ::core::ffi::c_uint;

        while end_sequence == 0 {
            opcode = dwarf2_parse_byte(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;

            if opcode >= opcode_base {
                let delta: ::core::ffi::c_uint = opcode.wrapping_sub(opcode_base);

                address = address.wrapping_add(
                    delta.wrapping_div(line_range).wrapping_mul(insn_size) as ULONG_PTR,
                );
                line = line.wrapping_add(
                    (line_base as ::core::ffi::c_uint).wrapping_add(delta.wrapping_rem(line_range)),
                );
                dwarf2_set_line_number((*ctx).module, address, core::ptr::addr_of_mut!(files), file, line);
            } else {
                match opcode {
                    1 => {
                        /* DW_LNS_copy */
                        dwarf2_set_line_number((*ctx).module, address, core::ptr::addr_of_mut!(files), file, line);
                    }
                    2 => {
                        /* DW_LNS_advance_pc */
                        address = address.wrapping_add(
                            (insn_size as ULONG_PTR)
                                .wrapping_mul(dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse))),
                        );
                    }
                    3 => {
                        /* DW_LNS_advance_line */
                        line = (line as LONG_PTR
                            + dwarf2_leb128_as_signed(core::ptr::addr_of_mut!(traverse)))
                            as ::core::ffi::c_uint;
                    }
                    4 => {
                        /* DW_LNS_set_file */
                        file = dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;
                    }
                    5 => {
                        /* DW_LNS_set_column */
                        dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse));
                    }
                    6 => {
                        /* DW_LNS_negate_stmt */
                        is_stmt = (is_stmt == 0) as ::core::ffi::c_int as ::core::ffi::c_uint;
                    }
                    7 => {
                        /* DW_LNS_set_basic_block */
                    }
                    8 => {
                        /* DW_LNS_const_add_pc */
                        address = address.wrapping_add(
                            (255 as ::core::ffi::c_uint)
                                .wrapping_sub(opcode_base)
                                .wrapping_div(line_range)
                                .wrapping_mul(insn_size) as ULONG_PTR,
                        );
                    }
                    9 => {
                        /* DW_LNS_fixed_advance_pc */
                        address = address
                            .wrapping_add(dwarf2_parse_u2(core::ptr::addr_of_mut!(traverse)) as ULONG_PTR);
                    }
                    0 => {
                        /* DW_LNS_extended_op */
                        dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse));
                        extopcode = dwarf2_parse_byte(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;
                        match extopcode {
                            1 => {
                                /* DW_LNE_end_sequence */
                                dwarf2_set_line_number(
                                    (*ctx).module,
                                    address,
                                    core::ptr::addr_of_mut!(files),
                                    file,
                                    line,
                                );
                                end_sequence = TRUE as BOOL;
                            }
                            2 => {
                                /* DW_LNE_set_address */
                                address = (*ctx)
                                    .load_offset
                                    .wrapping_add(dwarf2_parse_addr(core::ptr::addr_of_mut!(traverse)));
                            }
                            3 => {
                                /* DW_LNE_define_file */
                                FIXME!(
                                    "not handled define file %s\n",
                                    debugstr_a(traverse.data as *mut ::core::ffi::c_char)
                                );
                                traverse.data = traverse.data.offset(
                                    (strlen(traverse.data as *const ::core::ffi::c_char)
                                        + 1 as usize)
                                        as isize,
                                );
                                dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse));
                                dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse));
                                dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse));
                            }
                            4 => {
                                /* DW_LNE_set_discriminator */
                                let descr: ::core::ffi::c_uint;
                                descr = dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse)) as ::core::ffi::c_uint;
                                WARN!("not handled discriminator %x\n", descr);
                            }
                            _ => {
                                FIXME!("Unsupported extended opcode %x\n", extopcode);
                            }
                        }
                    }
                    _ => {
                        WARN!("Unsupported opcode %x\n", opcode);
                        i = 0 as ::core::ffi::c_uint;
                        while i < *opcode_len.offset(opcode as isize) as ::core::ffi::c_uint {
                            dwarf2_leb128_as_unsigned(core::ptr::addr_of_mut!(traverse));
                            i = i.wrapping_add(1);
                        }
                    }
                }
            }
        }
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn dwarf2_parse_compilation_unit(
    sections: *const dwarf2_section_t,
    module: *mut module,
    thunks: *const elf_thunk_area,
    mod_ctx: *mut dwarf2_traverse_context_t,
    load_offset: ULONG_PTR,
) -> BOOL {
    const REACTOS_CLANG: bool = false;
    let mut ctx: dwarf2_parse_context_t = core::mem::zeroed();
    let mut abbrev_ctx: dwarf2_traverse_context_t = core::mem::zeroed();
    let mut di: *mut dwarf2_debug_info_t = core::ptr::null_mut::<dwarf2_debug_info_t>();
    let mut cu_ctx: dwarf2_traverse_context_t = core::mem::zeroed();
    let comp_unit_start: *const u8 = (*mod_ctx).data;
    let mut cu_length: ULONG_PTR = 0;
    let mut cu_version: u16 = 0;
    let mut cu_abbrev_offset: ULONG_PTR = 0;
    let mut ret: BOOL = FALSE;

    cu_length = dwarf2_parse_u4(mod_ctx);
    cu_ctx.data = (*mod_ctx).data;
    cu_ctx.end_data = (*mod_ctx).data.offset(cu_length as isize);
    (*mod_ctx).data = (*mod_ctx).data.offset(cu_length as isize);
    cu_version = dwarf2_parse_u2(core::ptr::addr_of_mut!(cu_ctx));
    cu_abbrev_offset = dwarf2_parse_u4(core::ptr::addr_of_mut!(cu_ctx));
    cu_ctx.word_size = dwarf2_parse_byte(core::ptr::addr_of_mut!(cu_ctx));

    TRACE!(
        "Compilation Unit Header found at 0x%x:\n",
        comp_unit_start.offset_from((*sections.offset(section_debug as isize)).address) as ::core::ffi::c_longlong as ::core::ffi::c_int
    );
    TRACE!("- length:        %lu\n", cu_length);
    TRACE!("- version:       %u\n", cu_version as ::core::ffi::c_int);
    TRACE!("- abbrev_offset: %lu\n", cu_abbrev_offset);
    TRACE!("- word_size:     %u\n", cu_ctx.word_size as ::core::ffi::c_int);

    if cu_version != 2 {
        WARN!(
            "%u DWARF version unsupported. Wine dbghelp only support DWARF 2.\n",
            cu_version as ::core::ffi::c_int
        );
        return FALSE;
    }

    (*(*(*module).format_info[(DFI_DWARF) as usize])
        .u
        .dwarf2_info)
        .word_size = cu_ctx.word_size;
    (*mod_ctx).word_size = cu_ctx.word_size;

    pool_init(core::ptr::addr_of_mut!(ctx.pool), 65536);
    ctx.sections = sections;
    ctx.section = section_debug as ::core::ffi::c_uint;
    ctx.module = module;
    ctx.thunks = thunks;
    ctx.load_offset = load_offset;
    ctx.ref_offset = comp_unit_start
        .offset_from((*sections.offset(section_debug as isize)).address)
        as ::core::ffi::c_longlong as ULONG_PTR;
    memset(
        core::ptr::addr_of_mut!(ctx.symt_cache) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<[*mut symt; 4]>(),
    );
    ctx.symt_cache[sc_void as usize] = core::ptr::addr_of_mut!(
        (*symt_new_basic(module, btVoid, b"void\0".as_ptr() as *const ::core::ffi::c_char, 0))
            .symt
    );
    ctx.cpp_name = core::ptr::null_mut::<::core::ffi::c_char>();

    abbrev_ctx.data = (*sections.offset(section_abbrev as isize))
        .address
        .offset(cu_abbrev_offset as isize);
    abbrev_ctx.end_data = (*sections.offset(section_abbrev as isize))
        .address
        .offset((*sections.offset(section_abbrev as isize)).size as isize);
    abbrev_ctx.word_size = cu_ctx.word_size;
    dwarf2_parse_abbrev_set(
        core::ptr::addr_of_mut!(abbrev_ctx),
        core::ptr::addr_of_mut!(ctx.abbrev_table),
        core::ptr::addr_of_mut!(ctx.pool),
    );

    sparse_array_init(
        core::ptr::addr_of_mut!(ctx.debug_info_table),
        core::mem::size_of::<dwarf2_debug_info_t>() as ::core::ffi::c_uint,
        128,
    );
    dwarf2_read_one_debug_info(
        core::ptr::addr_of_mut!(ctx),
        core::ptr::addr_of_mut!(cu_ctx),
        core::ptr::null_mut::<dwarf2_debug_info_t>(),
        core::ptr::addr_of_mut!(di),
    );

    if (*(*di).abbrev).tag == DW_TAG_compile_unit as ULONG_PTR {
        let mut name: attribute = core::mem::zeroed();
        let mut children: *mut vector = core::ptr::null_mut::<vector>();
        let mut child: *mut dwarf2_debug_info_t = core::ptr::null_mut::<dwarf2_debug_info_t>();
        let mut i: ::core::ffi::c_uint = 0;
        let mut stmt_list: attribute = core::mem::zeroed();
        let mut low_pc: attribute = core::mem::zeroed();
        let mut comp_dir: attribute = core::mem::zeroed();

        if dwarf2_find_attribute(
            core::ptr::addr_of_mut!(ctx),
            di,
            DW_AT_name as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(name),
        ) == 0
        {
            name.u.string = core::ptr::null::<::core::ffi::c_char>();
        }

        /* get working directory of current compilation unit */
        if dwarf2_find_attribute(
            core::ptr::addr_of_mut!(ctx),
            di,
            DW_AT_comp_dir as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(comp_dir),
        ) == 0
        {
            comp_dir.u.string = core::ptr::null::<::core::ffi::c_char>();
        }

        if dwarf2_find_attribute(
            core::ptr::addr_of_mut!(ctx),
            di,
            DW_AT_low_pc as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(low_pc),
        ) == 0
        {
            low_pc.u.uvalue = 0;
        }
        ctx.compiland = symt_new_compiland(
            module,
            ctx.load_offset.wrapping_add(low_pc.u.uvalue),
            source_new(module, comp_dir.u.string, name.u.string),
        );
        (*di).symt = core::ptr::addr_of_mut!((*ctx.compiland).symt);
        children = dwarf2_get_di_children(core::ptr::addr_of_mut!(ctx), di);
        if !children.is_null() {
            i = 0;
            while i < vector_length(children) {
                child = *(vector_at(children, i) as *mut *mut dwarf2_debug_info_t);
                dwarf2_load_one_entry(core::ptr::addr_of_mut!(ctx), child);
                i = i.wrapping_add(1);
            }
        }
        if dwarf2_find_attribute(
            core::ptr::addr_of_mut!(ctx),
            di,
            DW_AT_stmt_list as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(stmt_list),
        ) != 0
        {
            let mut stmt_list_val: ULONG_PTR = stmt_list.u.uvalue;
            let line_ok: BOOL = if REACTOS_CLANG {
                /* FIXME: Clang is recording this as an address, not an offset */
                if stmt_list_val as DWORD64 > (*module).module.BaseOfImage {
                    stmt_list_val = stmt_list_val.wrapping_sub(
                        ((*module).module.BaseOfImage as DWORD_PTR).wrapping_add(
                            (*sections.offset(section_line as isize)).rva,
                        ) as ULONG_PTR,
                    );
                }
                dwarf2_parse_line_numbers(
                    sections,
                    core::ptr::addr_of_mut!(ctx),
                    comp_dir.u.string,
                    stmt_list_val,
                )
            } else {
                dwarf2_parse_line_numbers(
                    sections,
                    core::ptr::addr_of_mut!(ctx),
                    comp_dir.u.string,
                    stmt_list.u.uvalue,
                )
            };
            if line_ok != 0 {
                (*module).module.LineNumbers = TRUE;
            }
        }
        ret = TRUE;
    } else {
        FIXME!("Should have a compilation unit here\n");
    }
    pool_destroy(core::ptr::addr_of_mut!(ctx.pool));
    return ret;
}

unsafe extern "C" fn dwarf2_lookup_loclist(modfmt: *const module_format, start: *const BYTE, ip: ULONG_PTR, lctx: *mut dwarf2_traverse_context_t) -> BOOL {
    let mut beg: DWORD_PTR = 0;
    let mut end: DWORD_PTR = 0;
    let mut ptr: *const BYTE = start;
    let mut len: DWORD = 0;
    while ptr < (*(*modfmt).u.dwarf2_info).debug_loc.address.add((*(*modfmt).u.dwarf2_info).debug_loc.size as usize) {
        beg = dwarf2_get_addr(ptr, (*(*modfmt).u.dwarf2_info).word_size as UINT32) as DWORD_PTR;
        ptr = ptr.add((*(*modfmt).u.dwarf2_info).word_size as usize);
        end = dwarf2_get_addr(ptr, (*(*modfmt).u.dwarf2_info).word_size as UINT32) as DWORD_PTR;
        ptr = ptr.add((*(*modfmt).u.dwarf2_info).word_size as usize);
        if beg == 0 && end == 0 {
            break;
        }
        len = dwarf2_get_u2(ptr) as DWORD;
        ptr = ptr.add(2);

        if beg <= ip && ip < end {
            (*lctx).data = ptr;
            (*lctx).end_data = ptr.add(len as usize);
            (*lctx).word_size = (*(*modfmt).u.dwarf2_info).word_size;
            return TRUE;
        }
        ptr = ptr.add(len as usize);
    }
    WARN!("Couldn't find ip in location list\n");
    return FALSE;
}

unsafe extern "C" fn loc_compute_frame(
    mut pcs: *mut process,
    mut modfmt: *const module_format,
    mut func: *const symt_function,
    mut ip: DWORD_PTR,
    mut frame: *mut location,
) -> location_error {
    let mut psym: *mut *mut symt = core::ptr::null_mut::<*mut symt>();
    let mut pframe: *mut location = core::ptr::null_mut::<location>();
    let mut lctx: dwarf2_traverse_context_t = dwarf2_traverse_context_t {
        data: core::ptr::null::<core::ffi::c_uchar>(),
        end_data: core::ptr::null::<core::ffi::c_uchar>(),
        word_size: 0,
    };
    let mut err: location_error = 0 as location_error;
    let mut i: core::ffi::c_uint = 0;
    i = 0 as core::ffi::c_uint;
    while i < vector_length(core::ptr::addr_of!((*func).vchildren)) as core::ffi::c_uint {
        psym = vector_at(core::ptr::addr_of!((*func).vchildren), i) as *mut *mut symt;
        if (**psym).tag as core::ffi::c_uint == SymTagCustom as core::ffi::c_int as core::ffi::c_uint {
            pframe = core::ptr::addr_of_mut!((*(*psym as *mut symt_hierarchy_point)).loc);
            match (*pframe).kind() as core::ffi::c_int {
                4 | 3 => {
                    *frame = *pframe;
                }
                6 => {
                    WARN!(
                        "Searching loclist for %s\n",
                        debugstr_a((*func).hash_elt.name)
                    );
                    if dwarf2_lookup_loclist(
                        modfmt,
                        (*(*modfmt).u.dwarf2_info)
                            .debug_loc
                            .address
                            .offset((*pframe).offset as isize),
                        ip as ULONG_PTR,
                        core::ptr::addr_of_mut!(lctx),
                    ) == 0
                    {
                        return loc_err_out_of_scope;
                    }
                    err = compute_location(
                        (*modfmt).module,
                        core::ptr::addr_of_mut!(lctx),
                        frame,
                        (*pcs).handle,
                        core::ptr::null::<location>(),
                    );
                    if (err as core::ffi::c_int) < 0 as core::ffi::c_int {
                        return err;
                    }
                    if (*frame).kind() as core::ffi::c_int >= loc_user as core::ffi::c_int {
                        WARN!("Couldn't compute runtime frame location\n");
                        return loc_err_too_complex;
                    }
                }
                _ => {
                    WARN!("Unsupported frame kind %d\n", (*pframe).kind() as core::ffi::c_int);
                    return loc_err_internal;
                }
            }
            return 0 as location_error;
        }
        i = i.wrapping_add(1);
    }
    WARN!("Couldn't find Custom function point, whilst location list offset is searched\n");
    return loc_err_internal;
}

unsafe extern "C" fn dwarf2_parse_augmentation_ptr(
    mut ctx: *mut dwarf2_traverse_context_t,
    mut encoding: ::core::ffi::c_uchar,
) -> ULONG_PTR {
    let mut base: ULONG_PTR = 0;
    if encoding as ::core::ffi::c_int == DW_EH_PE_omit {
        return 0 as ULONG_PTR;
    }
    match encoding as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int {
        DW_EH_PE_abs => {
            base = 0 as ULONG_PTR;
        }
        DW_EH_PE_pcrel => {
            base = (*ctx).data as ULONG_PTR;
        }
        _ => {
            FIXME!("unsupported encoding %02x\n", encoding as ::core::ffi::c_int);
            return 0 as ULONG_PTR;
        }
    }

    match encoding as ::core::ffi::c_int & 0x0f as ::core::ffi::c_int {
        DW_EH_PE_native => {
            return base.wrapping_add(dwarf2_parse_addr(ctx));
        }
        DW_EH_PE_leb128 => {
            return base.wrapping_add(dwarf2_leb128_as_unsigned(ctx));
        }
        DW_EH_PE_data2 => {
            return base.wrapping_add(dwarf2_parse_u2(ctx) as ULONG_PTR);
        }
        DW_EH_PE_data4 => {
            return base.wrapping_add(dwarf2_parse_u4(ctx));
        }
        DW_EH_PE_data8 => {
            return base.wrapping_add(dwarf2_parse_u8(ctx) as ULONG_PTR);
        }
        9 => {
            // DW_EH_PE_signed|DW_EH_PE_leb128
            return base.wrapping_add(dwarf2_leb128_as_signed(ctx) as ULONG_PTR);
        }
        10 => {
            // DW_EH_PE_signed|DW_EH_PE_data2
            return base.wrapping_add(
                dwarf2_parse_u2(ctx) as ::core::ffi::c_short as ULONG_PTR,
            );
        }
        11 => {
            // DW_EH_PE_signed|DW_EH_PE_data4
            return base.wrapping_add(
                dwarf2_parse_u4(ctx) as ::core::ffi::c_int as ULONG_PTR,
            );
        }
        12 => {
            // DW_EH_PE_signed|DW_EH_PE_data8
            return base.wrapping_add(dwarf2_parse_u8(ctx) as LONG64 as ULONG_PTR);
        }
        _ => {
            FIXME!("unsupported encoding %02x\n", encoding as ::core::ffi::c_int);
            return 0 as ULONG_PTR;
        }
    }
}

unsafe extern "C" fn parse_cie_details(
    mut ctx: *mut dwarf2_traverse_context_t,
    mut info: *mut frame_info,
) -> BOOL {
    let mut version: ::core::ffi::c_uchar;
    let mut augmentation: *const ::core::ffi::c_char;
    let mut end: *const ::core::ffi::c_uchar;
    let mut len: ULONG_PTR;

    memset(
        info as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<frame_info>() as usize,
    );
    (*info).lsda_encoding = DW_EH_PE_omit as ::core::ffi::c_uchar;
    (*info).aug_z_format = 0;

    /* parse the CIE first */
    version = dwarf2_parse_byte(ctx);
    if version as ::core::ffi::c_int != 1
        && version as ::core::ffi::c_int != 3
        && version as ::core::ffi::c_int != 4
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            FIXME!(
                "unknown CIE version %u at %p\n",
                version as ::core::ffi::c_int,
                (*ctx).data.offset(-1)
            );
        }
        return FALSE;
    }
    augmentation = (*ctx).data as *const ::core::ffi::c_char;
    (*ctx).data = (*ctx)
        .data
        .offset((strlen(augmentation) + 1) as isize);

    let mut fallthrough: bool = false;
    match version as ::core::ffi::c_int {
        4 => {
            /* skip 'address_size' and 'segment_size' */
            (*ctx).data = (*ctx).data.offset(2 as isize);
            /* fallthrough */
            fallthrough = true;
        }
        1 | 3 => {
            fallthrough = true;
        }
        _ => {
            ;
        }
    }
    if fallthrough {
        (*info).code_align = dwarf2_leb128_as_unsigned(ctx);
        (*info).data_align = dwarf2_leb128_as_signed(ctx);
        (*info).retaddr_reg = (if version as ::core::ffi::c_int == 1 {
            dwarf2_parse_byte(ctx) as ULONG_PTR
        } else {
            dwarf2_leb128_as_unsigned(ctx) as ULONG_PTR
        }) as ::core::ffi::c_uchar;
    }
    (*info).state.cfa_rule = RULE_CFA_OFFSET;

    end = ::core::ptr::null::<::core::ffi::c_uchar>();
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!(
            "\tparsing augmentation %s\n",
            debugstr_a(augmentation)
        );
    }
    if *augmentation != 0 {
        'dw: loop {
            'body: {
                match *augmentation as ::core::ffi::c_int {
                    122 => {
                        len = dwarf2_leb128_as_unsigned(ctx);
                        end = (*ctx).data.offset(len as isize);
                        (*info).aug_z_format = 1;
                        break 'body;
                    }
                    76 => {
                        (*info).lsda_encoding = dwarf2_parse_byte(ctx);
                        break 'body;
                    }
                    80 => {
                        let mut encoding: ::core::ffi::c_uchar = dwarf2_parse_byte(ctx);
                        /* throw away the indirect bit, as we don't care for the result */
                        encoding = (encoding as ::core::ffi::c_int & !DW_EH_PE_indirect)
                            as ::core::ffi::c_uchar;
                        dwarf2_parse_augmentation_ptr(ctx, encoding); /* handler */
                        break 'body;
                    }
                    82 => {
                        (*info).fde_encoding = dwarf2_parse_byte(ctx);
                        break 'body;
                    }
                    83 => {
                        (*info).signal_frame = 1;
                        break 'body;
                    }
                    _ => {}
                }
                if end.is_null() {
                    return FALSE;
                }
                break 'dw;
            }
            augmentation = augmentation.offset(1);
            if !(*augmentation != 0) {
                break 'dw;
            }
        }
    }
    if !end.is_null() {
        (*ctx).data = end;
    }
    return TRUE;
}

unsafe extern "C" fn dwarf2_get_cie(
    mut addr: ULONG_PTR,
    mut module: *mut module,
    mut delta: DWORD_PTR,
    mut fde_ctx: *mut dwarf2_traverse_context_t,
    mut cie_ctx: *mut dwarf2_traverse_context_t,
    mut info: *mut frame_info,
    mut in_eh_frame: BOOL,
) -> BOOL {
    let mut ptr_blk: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut cie_ptr: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut last_cie_ptr: *const ::core::ffi::c_uchar =
        !(0 as ::core::ffi::c_int) as *const ::core::ffi::c_uchar;
    let mut len: ::core::ffi::c_uint = 0;
    let mut id: ::core::ffi::c_uint = 0;
    let mut start: ULONG_PTR = 0;
    let mut range: ULONG_PTR = 0;
    let mut cie_id: ::core::ffi::c_uint = 0;
    let mut start_data: *const BYTE = (*fde_ctx).data as *const BYTE;
    cie_id = (if in_eh_frame != 0 {
        0 as ::core::ffi::c_int
    } else {
        DW_CIE_ID
    }) as ::core::ffi::c_uint;
    while (*fde_ctx)
        .data
        .offset((2 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as isize)
        < (*fde_ctx).end_data
    {
        if dwarf2_parse_u4(fde_ctx) != 0 {
            (*fde_ctx).data = (*fde_ctx).data.offset(-(4 as isize));
            break;
        }
    }
    loop {
        if !((*fde_ctx)
            .data
            .offset((2 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as isize)
            < (*fde_ctx).end_data)
        {
            break;
        }
        'body: {
            /* find the FDE for address addr (skip CIE) */
            len = dwarf2_parse_u4(fde_ctx) as ::core::ffi::c_uint;
            if len == 0xffffffff as ::core::ffi::c_uint {
                WINE_FIXME!("Unsupported yet 64-bit CIEs\n");
            }
            ptr_blk = (*fde_ctx).data.offset(len as isize);
            id = dwarf2_parse_u4(fde_ctx) as ::core::ffi::c_uint;
            if id == cie_id {
                last_cie_ptr = (*fde_ctx).data.offset(-(8 as isize));
                /* we need some bits out of the CIE in order to parse all contents */
                if parse_cie_details(fde_ctx, info) == 0 {
                    return FALSE;
                }
                (*cie_ctx).data = (*fde_ctx).data;
                (*cie_ctx).end_data = ptr_blk;
                (*cie_ctx).word_size = (*fde_ctx).word_size;
                break 'body;
            }
            cie_ptr = if in_eh_frame != 0 {
                (*fde_ctx)
                    .data
                    .offset(-(id as isize))
                    .offset(-(4 as isize))
            } else {
                start_data.offset(id as isize)
            };
            if cie_ptr != last_cie_ptr {
                last_cie_ptr = cie_ptr;
                (*cie_ctx).data = cie_ptr;
                (*cie_ctx).word_size = (*fde_ctx).word_size;
                (*cie_ctx).end_data = cie_ptr.offset(4 as isize);
                (*cie_ctx).end_data = cie_ptr
                    .offset(4 as isize)
                    .offset(dwarf2_parse_u4(cie_ctx) as isize);
                if dwarf2_parse_u4(cie_ctx) != cie_id as ULONG_PTR {
                    WINE_FIXME!("wrong CIE pointer at %x from FDE %x\n", cie_ptr.offset_from(start_data) as ::core::ffi::c_longlong as ::core::ffi::c_uint, (*fde_ctx).data.offset_from(start_data) as ::core::ffi::c_longlong as ::core::ffi::c_uint);
                    return FALSE;
                }
                if parse_cie_details(cie_ctx, info) == 0 {
                    return FALSE;
                }
            }
            start = (delta as ULONG_PTR)
                .wrapping_add(dwarf2_parse_augmentation_ptr(fde_ctx, (*info).fde_encoding));
            range = dwarf2_parse_augmentation_ptr(
                fde_ctx,
                ((*info).fde_encoding as ::core::ffi::c_int & 0x0F as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar,
            );

            if addr >= start && addr < start.wrapping_add(range) {
                /* reset the FDE context */
                (*fde_ctx).end_data = ptr_blk;

                (*info).ip = start;
                return TRUE;
            }
        }
        (*fde_ctx).data = ptr_blk;
    }
    return FALSE;
}

unsafe extern "C" fn valid_reg(reg: ULONG_PTR) -> ::core::ffi::c_int {
    if reg >= NB_FRAME_REGS as ULONG_PTR {
        FIXME!("unsupported reg %lx\n", reg);
    }
    return (reg < NB_FRAME_REGS as ULONG_PTR) as ::core::ffi::c_int;
}

unsafe extern "C" fn execute_cfa_instructions(
    module: *mut module,
    ctx: *mut dwarf2_traverse_context_t,
    last_ip: ULONG_PTR,
    info: *mut frame_info,
) {
    while (*ctx).data < (*ctx).end_data
        && (*info).ip <= last_ip.wrapping_add((*info).signal_frame as ULONG_PTR)
    {
        let op: u32 = dwarf2_parse_byte(ctx) as u32;

        if (op & 0xc0) != 0 {
            match op & 0xc0 {
                64 => {
                    // DW_CFA_advance_loc
                    let offset: ULONG_PTR =
                        ((op & 0x3f) as ULONG_PTR).wrapping_mul((*info).code_align);
                    TRACE!(
                        "%lx: DW_CFA_advance_loc %lu\n",
                        (*info).ip,
                        offset
                    );
                    (*info).ip = (*info).ip.wrapping_add(offset);
                }
                128 => {
                    // DW_CFA_offset
                    let reg: ULONG_PTR = (op & 0x3f) as ULONG_PTR;
                    let offset: LONG_PTR =
                        dwarf2_leb128_as_unsigned(ctx).wrapping_mul((*info).data_align as ULONG_PTR) as LONG_PTR;
                    if valid_reg(reg) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_offset %s, %ld\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            ),
                            offset
                        );
                        (*info).state.regs[reg as usize] = offset as ULONG_PTR;
                        (*info).state.rules[reg as usize] = RULE_CFA_OFFSET;
                    }
                }
                192 => {
                    // DW_CFA_restore
                    let reg_0: ULONG_PTR = (op & 0x3f) as ULONG_PTR;
                    if valid_reg(reg_0) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_restore %s\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_0 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            )
                        );
                        (*info).state.rules[reg_0 as usize] = RULE_UNSET;
                    }
                }
                _ => {}
            }
        } else {
            match op {
                0 => {
                    // DW_CFA_nop
                }
                1 => {
                    // DW_CFA_set_loc
                    let loc: ULONG_PTR = dwarf2_parse_augmentation_ptr(ctx, (*info).fde_encoding);
                    TRACE!("%lx: DW_CFA_set_loc %lx\n", (*info).ip, loc);
                    (*info).ip = loc;
                }
                2 => {
                    // DW_CFA_advance_loc1
                    let offset_1: ULONG_PTR =
                        (dwarf2_parse_byte(ctx) as ULONG_PTR).wrapping_mul((*info).code_align);
                    TRACE!(
                        "%lx: DW_CFA_advance_loc1 %lu\n",
                        (*info).ip,
                        offset_1
                    );
                    (*info).ip = (*info).ip.wrapping_add(offset_1);
                }
                3 => {
                    // DW_CFA_advance_loc2
                    let offset_2: ULONG_PTR =
                        (dwarf2_parse_u2(ctx) as ULONG_PTR).wrapping_mul((*info).code_align);
                    TRACE!(
                        "%lx: DW_CFA_advance_loc2 %lu\n",
                        (*info).ip,
                        offset_2
                    );
                    (*info).ip = (*info).ip.wrapping_add(offset_2);
                }
                4 => {
                    // DW_CFA_advance_loc4
                    let offset_3: ULONG_PTR =
                        (dwarf2_parse_u4(ctx) as ULONG_PTR).wrapping_mul((*info).code_align);
                    TRACE!(
                        "%lx: DW_CFA_advance_loc4 %lu\n",
                        (*info).ip,
                        offset_3
                    );
                    (*info).ip = (*info).ip.wrapping_add(offset_3);
                }
                5 | 17 => {
                    // DW_CFA_offset_extended / DW_CFA_offset_extended_sf
                    let reg_1: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    let offset_4: LONG_PTR = if op == 5 {
                        dwarf2_leb128_as_unsigned(ctx).wrapping_mul((*info).data_align as ULONG_PTR) as LONG_PTR
                    } else {
                        (dwarf2_leb128_as_signed(ctx) * (*info).data_align) as LONG_PTR
                    };
                    if valid_reg(reg_1) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_offset_extended %s, %ld\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_1 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            ),
                            offset_4
                        );
                        (*info).state.regs[reg_1 as usize] = offset_4 as ULONG_PTR;
                        (*info).state.rules[reg_1 as usize] = RULE_CFA_OFFSET;
                    }
                }
                6 => {
                    // DW_CFA_restore_extended
                    let reg_2: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    if valid_reg(reg_2) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_restore_extended %s\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_2 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            )
                        );
                        (*info).state.rules[reg_2 as usize] = RULE_UNSET;
                    }
                }
                7 => {
                    // DW_CFA_undefined
                    let reg_3: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    if valid_reg(reg_3) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_undefined %s\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_3 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            )
                        );
                        (*info).state.rules[reg_3 as usize] = RULE_UNDEFINED;
                    }
                }
                8 => {
                    // DW_CFA_same_value
                    let reg_4: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    if valid_reg(reg_4) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_same_value %s\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_4 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            )
                        );
                        (*info).state.regs[reg_4 as usize] = reg_4;
                        (*info).state.rules[reg_4 as usize] = RULE_SAME;
                    }
                }
                9 => {
                    // DW_CFA_register
                    let reg_5: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    let reg2: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    if valid_reg(reg_5) != 0 && valid_reg(reg2) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_register %s == %s\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_5 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            ),
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg2 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            )
                        );
                        (*info).state.regs[reg_5 as usize] = reg2;
                        (*info).state.rules[reg_5 as usize] = RULE_OTHER_REG;
                    }
                }
                10 => {
                    // DW_CFA_remember_state
                    TRACE!("%lx: DW_CFA_remember_state\n", (*info).ip);
                    if (*info).state_sp as usize >= MAX_SAVED_STATES {
                        FIXME!(
                            "%lx: DW_CFA_remember_state too many nested saves\n",
                            (*info).ip
                        );
                    } else {
                        let fresh24 = (*info).state_sp;
                        (*info).state_sp = (*info).state_sp.wrapping_add(1);
                        (*info).state_stack[fresh24 as usize] = (*info).state;
                    }
                }
                11 => {
                    // DW_CFA_restore_state
                    TRACE!("%lx: DW_CFA_restore_state\n", (*info).ip);
                    if (*info).state_sp == 0 {
                        FIXME!(
                            "%lx: DW_CFA_restore_state without corresponding save\n",
                            (*info).ip
                        );
                    } else {
                        (*info).state_sp = (*info).state_sp.wrapping_sub(1);
                        (*info).state = (*info).state_stack[(*info).state_sp as usize];
                    }
                }
                12 | 18 => {
                    // DW_CFA_def_cfa / DW_CFA_def_cfa_sf
                    let reg_6: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    let offset_5: ULONG_PTR = if op == 12 {
                        dwarf2_leb128_as_unsigned(ctx)
                    } else {
                        (dwarf2_leb128_as_signed(ctx) * (*info).data_align) as ULONG_PTR
                    };
                    if valid_reg(reg_6) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_def_cfa %s, %ld\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_6 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            ),
                            offset_5
                        );
                        (*info).state.cfa_reg = reg_6 as u8;
                        (*info).state.cfa_offset = offset_5;
                        (*info).state.cfa_rule = RULE_CFA_OFFSET;
                    }
                }
                13 => {
                    // DW_CFA_def_cfa_register
                    let reg_7: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    if valid_reg(reg_7) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_def_cfa_register %s\n",
                            (*info).ip,
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_7 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            )
                        );
                        (*info).state.cfa_reg = reg_7 as u8;
                        (*info).state.cfa_rule = RULE_CFA_OFFSET;
                    }
                }
                14 | 19 => {
                    // DW_CFA_def_cfa_offset / DW_CFA_def_cfa_offset_sf
                    let offset_6: ULONG_PTR = if op == 14 {
                        dwarf2_leb128_as_unsigned(ctx)
                    } else {
                        (dwarf2_leb128_as_signed(ctx) * (*info).data_align) as ULONG_PTR
                    };
                    TRACE!(
                        "%lx: DW_CFA_def_cfa_offset %ld\n",
                        (*info).ip,
                        offset_6
                    );
                    (*info).state.cfa_offset = offset_6;
                    (*info).state.cfa_rule = RULE_CFA_OFFSET;
                }
                15 => {
                    // DW_CFA_def_cfa_expression
                    let expr: ULONG_PTR = (*ctx).data as ULONG_PTR;
                    let len: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    TRACE!(
                        "%lx: DW_CFA_def_cfa_expression %lx-%lx\n",
                        (*info).ip,
                        expr,
                        expr.wrapping_add(len)
                    );
                    (*info).state.cfa_offset = expr;
                    (*info).state.cfa_rule = RULE_VAL_EXPRESSION;
                    (*ctx).data = (*ctx).data.offset(len as isize);
                }
                16 | 22 => {
                    // DW_CFA_expression / DW_CFA_val_expression
                    let reg_8: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    let expr_0: ULONG_PTR = (*ctx).data as ULONG_PTR;
                    let len_0: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    if valid_reg(reg_8) != 0 {
                        TRACE!(
                            "%lx: DW_CFA_%sexpression %s %lx-%lx\n",
                            (*info).ip,
                            if op == 16 { "" } else { "val_" },
                            ((*dbghelp_current_cpu).fetch_regname.unwrap_unchecked())(
                                ((*dbghelp_current_cpu).map_dwarf_register.unwrap_unchecked())(
                                    reg_8 as u32,
                                    module,
                                    1 as BOOL,
                                ),
                            ),
                            expr_0,
                            expr_0.wrapping_add(len_0)
                        );
                        (*info).state.regs[reg_8 as usize] = expr_0;
                        (*info).state.rules[reg_8 as usize] = if op == 16 {
                            RULE_EXPRESSION
                        } else {
                            RULE_VAL_EXPRESSION
                        };
                        (*ctx).data = (*ctx).data.offset(len_0 as isize);
                    }
                }
                46 => {
                    // DW_CFA_GNU_args_size
                    // FIXME: should check that GCC is the compiler for this CU
                    let args: ULONG_PTR = dwarf2_leb128_as_unsigned(ctx);
                    TRACE!(
                        "%lx: DW_CFA_GNU_args_size %lu\n",
                        (*info).ip,
                        args
                    );
                    // ignored
                }
                _ => {
                    FIXME!(
                        "%lx: unknown CFA opcode %02x\n",
                        (*info).ip,
                        op
                    );
                }
            }
        }
    }
}

unsafe extern "C" fn get_context_reg(
    mut module: *const module,
    mut csw: *mut cpu_stack_walk,
    mut context: *mut ctx,
    mut dw_reg: ULONG_PTR,
) -> DWORD64 {
    let mut regno: ::core::ffi::c_uint = (*(*csw).cpu)
        .map_dwarf_register
        .unwrap_unchecked()(
        dw_reg as ::core::ffi::c_uint, module, TRUE
    );
    let mut sz: ::core::ffi::c_uint = 0;
    let mut ptr: *mut ::core::ffi::c_void =
        (*(*csw).cpu)
            .fetch_context_reg
            .unwrap_unchecked()(context, regno, &raw mut sz);
    if sz == 8 as ::core::ffi::c_uint {
        return *(ptr as *mut DWORD64);
    } else if sz == 4 as ::core::ffi::c_uint {
        return *(ptr as *mut DWORD) as DWORD64;
    }
    WINE_FIXME!("unhandled size %d\n", sz);
    return 0 as DWORD64;
}

unsafe extern "C" fn set_context_reg(module: *const module, csw: *mut cpu_stack_walk, context: *mut ctx, dw_reg: ULONG_PTR, val: ULONG_PTR, isdebuggee: BOOL) {
    let regno: u32 = (*(*csw).cpu).map_dwarf_register.unwrap_unchecked()(dw_reg as u32, module, TRUE);
    let mut sz: u32 = 0;
    let ptr: *mut ULONG_PTR = (*(*csw).cpu).fetch_context_reg.unwrap_unchecked()(context, regno, core::ptr::addr_of_mut!(sz)) as *mut ULONG_PTR;

    if isdebuggee != 0 {
        let mut tmp: [i8; 16] = [0i8; 16];

        if sz as usize > 16 {
            return;
        }
        if sw_read_mem(csw, val as DWORD64, tmp.as_mut_ptr() as *mut core::ffi::c_void, sz as DWORD) == 0 {
            WARN!("Couldn't read memory at %p\n", val as *mut core::ffi::c_void);
            return;
        }
        memcpy(ptr as *mut core::ffi::c_void, tmp.as_ptr() as *const core::ffi::c_void, sz as usize);
    } else {
        if sz as usize != core::mem::size_of::<ULONG_PTR>() {
            return;
        }
        *ptr = val;
    }
}

unsafe extern "C" fn copy_context_reg(module: *const module, csw: *mut cpu_stack_walk, dstcontext: *mut ctx, dwregdst: ULONG_PTR, srccontext: *mut ctx, dwregsrc: ULONG_PTR) {
    let mut regdstno: core::ffi::c_uint = (*(*csw).cpu)
        .map_dwarf_register
        .unwrap_unchecked()(dwregdst as core::ffi::c_uint, module, TRUE);
    let mut szdst: core::ffi::c_uint = 0;
    let mut regsrcno: core::ffi::c_uint = (*(*csw).cpu)
        .map_dwarf_register
        .unwrap_unchecked()(dwregsrc as core::ffi::c_uint, module, TRUE);
    let mut szsrc: core::ffi::c_uint = 0;
    let mut ptrdst: *mut ULONG_PTR = (*(*csw).cpu)
        .fetch_context_reg
        .unwrap_unchecked()(dstcontext, regdstno, core::ptr::addr_of_mut!(szdst))
        as *mut ULONG_PTR;
    let mut ptrsrc: *mut ULONG_PTR = (*(*csw).cpu)
        .fetch_context_reg
        .unwrap_unchecked()(srccontext, regsrcno, core::ptr::addr_of_mut!(szsrc))
        as *mut ULONG_PTR;

    if szdst != szsrc {
        return;
    }
    memcpy(ptrdst as *mut core::ffi::c_void, ptrsrc as *const core::ffi::c_void, szdst as usize);
}

unsafe extern "C" fn eval_expression(
    module: *const module,
    csw: *mut cpu_stack_walk,
    zp: *const ::core::ffi::c_uchar,
    context: *mut ctx,
) -> ULONG_PTR {
    let mut ctx: dwarf2_traverse_context_t = dwarf2_traverse_context_t {
        data: ::core::ptr::null::<::core::ffi::c_uchar>(),
        end_data: ::core::ptr::null::<::core::ffi::c_uchar>(),
        word_size: 0,
    };
    let mut reg: ULONG_PTR = 0;
    let mut sz: ULONG_PTR = 0;
    let mut tmp: ULONG_PTR = 0;
    let mut stack: [DWORD64; 64] = [0; 64];
    let mut sp: ::core::ffi::c_int = -(1);
    let mut len: ULONG_PTR = 0;

    ctx.data = zp;
    ctx.end_data = zp.offset(4 as isize);
    len = dwarf2_leb128_as_unsigned(&raw mut ctx);
    ctx.end_data = ctx.data.offset(len as isize);
    ctx.word_size = (*(*(*module).format_info[DFI_DWARF as usize]).u.dwarf2_info).word_size;

    while ctx.data < ctx.end_data {
        let mut opcode: ::core::ffi::c_uchar = dwarf2_parse_byte(&raw mut ctx);

        if (opcode as ::core::ffi::c_int) >= 48 && (opcode as ::core::ffi::c_int) <= 79 {
            // DW_OP_lit0 .. DW_OP_lit31
            sp += 1;
            stack[sp as usize] = ((opcode as ::core::ffi::c_int) - 48) as DWORD64;
        } else if (opcode as ::core::ffi::c_int) >= 80 && (opcode as ::core::ffi::c_int) <= 111 {
            // DW_OP_reg0 .. DW_OP_reg31
            sp += 1;
            stack[sp as usize] = get_context_reg(
                module,
                csw,
                context,
                ((opcode as ::core::ffi::c_int) - 80) as ULONG_PTR,
            );
        } else if (opcode as ::core::ffi::c_int) >= 112 && (opcode as ::core::ffi::c_int) <= 143 {
            // DW_OP_breg0 .. DW_OP_breg31
            sp += 1;
            stack[sp as usize] = get_context_reg(
                module,
                csw,
                context,
                ((opcode as ::core::ffi::c_int) - 112) as ULONG_PTR,
            )
            .wrapping_add(dwarf2_leb128_as_signed(&raw mut ctx) as DWORD64);
        } else {
            match opcode as ::core::ffi::c_int {
                150 => {} // DW_OP_nop
                3 => {
                    // DW_OP_addr
                    sp += 1;
                    stack[sp as usize] = dwarf2_parse_addr(&raw mut ctx) as DWORD64;
                }
                8 => {
                    // DW_OP_const1u
                    sp += 1;
                    stack[sp as usize] = dwarf2_parse_byte(&raw mut ctx) as DWORD64;
                }
                9 => {
                    // DW_OP_const1s
                    sp += 1;
                    stack[sp as usize] =
                        dwarf2_parse_byte(&raw mut ctx) as ::core::ffi::c_schar as DWORD64;
                }
                10 => {
                    // DW_OP_const2u
                    sp += 1;
                    stack[sp as usize] = dwarf2_parse_u2(&raw mut ctx) as DWORD64;
                }
                11 => {
                    // DW_OP_const2s
                    sp += 1;
                    stack[sp as usize] =
                        dwarf2_parse_u2(&raw mut ctx) as ::core::ffi::c_short as DWORD64;
                }
                12 => {
                    // DW_OP_const4u
                    sp += 1;
                    stack[sp as usize] = dwarf2_parse_u4(&raw mut ctx) as DWORD64;
                }
                13 => {
                    // DW_OP_const4s
                    sp += 1;
                    stack[sp as usize] =
                        dwarf2_parse_u4(&raw mut ctx) as ::core::ffi::c_int as DWORD64;
                }
                14 => {
                    // DW_OP_const8u
                    sp += 1;
                    stack[sp as usize] = dwarf2_parse_u8(&raw mut ctx);
                }
                15 => {
                    // DW_OP_const8s
                    sp += 1;
                    stack[sp as usize] = dwarf2_parse_u8(&raw mut ctx) as LONG_PTR as DWORD64;
                }
                16 => {
                    // DW_OP_constu
                    sp += 1;
                    stack[sp as usize] = dwarf2_leb128_as_unsigned(&raw mut ctx) as DWORD64;
                }
                17 => {
                    // DW_OP_consts
                    sp += 1;
                    stack[sp as usize] = dwarf2_leb128_as_signed(&raw mut ctx) as DWORD64;
                }
                6 => {
                    // DW_OP_deref
                    tmp = 0;
                    if sw_read_mem(
                        csw,
                        stack[sp as usize],
                        ::core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_void,
                        ctx.word_size as DWORD,
                    ) == 0
                    {
                        ERR!(
                            "Couldn't read memory at %s\n",
                            wine_dbgstr_longlong(stack[sp as usize])
                        );
                        tmp = 0;
                    }
                    stack[sp as usize] = tmp as DWORD64;
                }
                18 => {
                    // DW_OP_dup
                    stack[(sp + 1) as usize] = stack[sp as usize];
                    sp += 1;
                }
                19 => {
                    // DW_OP_drop
                    sp -= 1;
                }
                20 => {
                    // DW_OP_over
                    stack[(sp + 1) as usize] =
                        stack[(sp - 1) as usize];
                    sp += 1;
                }
                21 => {
                    // DW_OP_pick
                    stack[(sp + 1) as usize] =
                        stack[(sp - dwarf2_parse_byte(&raw mut ctx) as ::core::ffi::c_int) as usize];
                    sp += 1;
                }
                22 => {
                    // DW_OP_swap
                    tmp = stack[sp as usize] as ULONG_PTR;
                    stack[sp as usize] = stack[(sp - 1) as usize];
                    stack[(sp - 1) as usize] = tmp as DWORD64;
                }
                23 => {
                    // DW_OP_rot
                    tmp = stack[sp as usize] as ULONG_PTR;
                    stack[sp as usize] = stack[(sp - 1) as usize];
                    stack[(sp - 1) as usize] =
                        stack[(sp - 2) as usize];
                    stack[(sp - 2) as usize] = tmp as DWORD64;
                }
                25 => {
                    // DW_OP_abs
                    stack[sp as usize] =
                        (if ::core::mem::size_of::<DWORD64>() as usize == 8 as usize {
                            llabs(stack[sp as usize] as INT64)
                        } else {
                            abs(stack[sp as usize] as INT32) as ::core::ffi::c_longlong
                        }) as DWORD64;
                }
                31 => {
                    // DW_OP_neg
                    stack[sp as usize] = stack[sp as usize].wrapping_neg();
                }
                32 => {
                    // DW_OP_not
                    stack[sp as usize] = !stack[sp as usize];
                }
                26 => {
                    // DW_OP_and
                    stack[(sp - 1) as usize] &= stack[sp as usize];
                    sp -= 1;
                }
                33 => {
                    // DW_OP_or
                    stack[(sp - 1) as usize] |= stack[sp as usize];
                    sp -= 1;
                }
                28 => {
                    // DW_OP_minus
                    stack[(sp - 1) as usize] = stack
                        [(sp - 1) as usize]
                        .wrapping_sub(stack[sp as usize]);
                    sp -= 1;
                }
                30 => {
                    // DW_OP_mul
                    stack[(sp - 1) as usize] = stack
                        [(sp - 1) as usize]
                        .wrapping_mul(stack[sp as usize]);
                    sp -= 1;
                }
                34 => {
                    // DW_OP_plus
                    stack[(sp - 1) as usize] = stack
                        [(sp - 1) as usize]
                        .wrapping_add(stack[sp as usize]);
                    sp -= 1;
                }
                39 => {
                    // DW_OP_xor
                    stack[(sp - 1) as usize] ^= stack[sp as usize];
                    sp -= 1;
                }
                36 => {
                    // DW_OP_shl
                    stack[(sp - 1) as usize] <<= stack[sp as usize];
                    sp -= 1;
                }
                37 => {
                    // DW_OP_shr
                    stack[(sp - 1) as usize] >>= stack[sp as usize];
                    sp -= 1;
                }
                35 => {
                    // DW_OP_plus_uconst
                    stack[sp as usize] = stack[sp as usize]
                        .wrapping_add(dwarf2_leb128_as_unsigned(&raw mut ctx) as DWORD64);
                }
                38 => {
                    // DW_OP_shra
                    stack[(sp - 1) as usize] =
                        ((stack[(sp - 1) as usize] as LONG_PTR)
                            / ((1 as ::core::ffi::c_int) << stack[sp as usize])
                                as LONG_PTR) as DWORD64;
                    sp -= 1;
                }
                27 => {
                    // DW_OP_div
                    stack[(sp - 1) as usize] =
                        ((stack[(sp - 1) as usize] as LONG_PTR)
                            / (stack[sp as usize] as LONG_PTR)) as DWORD64;
                    sp -= 1;
                }
                29 => {
                    // DW_OP_mod
                    stack[(sp - 1) as usize] =
                        ((stack[(sp - 1) as usize] as LONG_PTR)
                            % (stack[sp as usize] as LONG_PTR)) as DWORD64;
                    sp -= 1;
                }
                42 => {
                    // DW_OP_ge
                    stack[(sp - 1) as usize] =
                        ((stack[(sp - 1) as usize] as LONG_PTR)
                            >= (stack[sp as usize] as LONG_PTR)) as ::core::ffi::c_int as DWORD64;
                    sp -= 1;
                }
                43 => {
                    // DW_OP_gt
                    stack[(sp - 1) as usize] =
                        ((stack[(sp - 1) as usize] as LONG_PTR)
                            > (stack[sp as usize] as LONG_PTR)) as ::core::ffi::c_int as DWORD64;
                    sp -= 1;
                }
                44 => {
                    // DW_OP_le
                    stack[(sp - 1) as usize] =
                        ((stack[(sp - 1) as usize] as LONG_PTR)
                            <= (stack[sp as usize] as LONG_PTR)) as ::core::ffi::c_int as DWORD64;
                    sp -= 1;
                }
                45 => {
                    // DW_OP_lt
                    stack[(sp - 1) as usize] =
                        ((stack[(sp - 1) as usize] as LONG_PTR)
                            < (stack[sp as usize] as LONG_PTR)) as ::core::ffi::c_int as DWORD64;
                    sp -= 1;
                }
                41 => {
                    // DW_OP_eq
                    stack[(sp - 1) as usize] =
                        (stack[(sp - 1) as usize] == stack[sp as usize])
                            as ::core::ffi::c_int as DWORD64;
                    sp -= 1;
                }
                46 => {
                    // DW_OP_ne
                    stack[(sp - 1) as usize] =
                        (stack[(sp - 1) as usize] != stack[sp as usize])
                            as ::core::ffi::c_int as DWORD64;
                    sp -= 1;
                }
                47 => {
                    // DW_OP_skip
                    tmp = dwarf2_parse_u2(&raw mut ctx) as ::core::ffi::c_short as ULONG_PTR;
                    ctx.data = ctx.data.offset(tmp as isize);
                }
                40 => {
                    // DW_OP_bra
                    tmp = dwarf2_parse_u2(&raw mut ctx) as ::core::ffi::c_short as ULONG_PTR;
                    let fresh_sp = sp;
                    sp -= 1;
                    if stack[fresh_sp as usize] == 0 {
                        ctx.data = ctx.data.offset(tmp as isize);
                    }
                }
                241 => {
                    // DW_OP_GNU_encoded_addr
                    tmp = dwarf2_parse_byte(&raw mut ctx) as ULONG_PTR;
                    sp += 1;
                    stack[sp as usize] = dwarf2_parse_augmentation_ptr(
                        &raw mut ctx,
                        tmp as ::core::ffi::c_uchar,
                    ) as DWORD64;
                }
                144 => {
                    // DW_OP_regx
                    sp += 1;
                    stack[sp as usize] = get_context_reg(
                        module,
                        csw,
                        context,
                        dwarf2_leb128_as_unsigned(&raw mut ctx),
                    );
                }
                146 => {
                    // DW_OP_bregx
                    reg = dwarf2_leb128_as_unsigned(&raw mut ctx);
                    tmp = dwarf2_leb128_as_signed(&raw mut ctx) as ULONG_PTR;
                    sp += 1;
                    stack[sp as usize] = (get_context_reg(module, csw, context, reg) as ULONG_PTR)
                        .wrapping_add(tmp) as DWORD64;
                }
                148 => {
                    // DW_OP_deref_size
                    sz = dwarf2_parse_byte(&raw mut ctx) as ULONG_PTR;
                    if sw_read_mem(
                        csw,
                        stack[sp as usize],
                        ::core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_void,
                        sz as DWORD,
                    ) == 0
                    {
                        ERR!(
                            "Couldn't read memory at %s\n",
                            wine_dbgstr_longlong(stack[sp as usize])
                        );
                        tmp = 0;
                    }
                    /* do integral promotion */
                    match sz {
                        1 => {
                            stack[sp as usize] =
                                *(::core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_uchar) as DWORD64;
                        }
                        2 => {
                            stack[sp as usize] =
                                *(::core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_ushort) as DWORD64;
                        }
                        4 => {
                            stack[sp as usize] =
                                *(::core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_uint) as DWORD64;
                        }
                        8 => {
                            /* FIXME: won't work on 32bit platform */
                            stack[sp as usize] = *::core::ptr::addr_of_mut!(tmp) as DWORD64;
                        }
                        _ => {
                            FIXME!("Unknown size for deref 0x%lx\n", sz);
                        }
                    }
                }
                _ => {
                    FIXME!("unhandled opcode %02x\n", opcode as ::core::ffi::c_int);
                }
            }
        }
    }
    return stack[sp as usize] as ULONG_PTR;
}

unsafe extern "C" fn apply_frame_state(module: *const module, csw: *mut cpu_stack_walk, context: *mut ctx, state: *mut frame_state, cfa: *mut DWORD64) {
    let mut i: ::core::ffi::c_uint;
    let mut value: ULONG_PTR;
    let mut new_context: ctx = *context;

    match (*state).cfa_rule as ::core::ffi::c_uint {
        RULE_EXPRESSION => {
            *cfa = eval_expression(
                module,
                csw,
                (*state).cfa_offset as *const ::core::ffi::c_uchar,
                context,
            ) as DWORD64;
            if !(sw_read_mem(
                csw,
                *cfa,
                cfa as *mut ::core::ffi::c_void,
                (*(*csw).cpu).word_size,
            ) != 0)
            {
                WARN!(
                    "Couldn't read memory at %s\n",
                    wine_dbgstr_longlong(*cfa)
                );
                return;
            }
        }
        RULE_VAL_EXPRESSION => {
            *cfa = eval_expression(
                module,
                csw,
                (*state).cfa_offset as *const ::core::ffi::c_uchar,
                context,
            ) as DWORD64;
        }
        _ => {
            *cfa = (get_context_reg(module, csw, context, (*state).cfa_reg as ULONG_PTR)
                as ULONG_PTR)
                .wrapping_add((*state).cfa_offset) as DWORD64;
        }
    }
    if *cfa == 0 {
        return;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < NB_FRAME_REGS as ::core::ffi::c_uint {
        match (*state).rules[i as usize] as ::core::ffi::c_uint {
            RULE_UNSET | RULE_UNDEFINED | RULE_SAME => {}
            RULE_CFA_OFFSET => {
                set_context_reg(
                    module,
                    csw,
                    &raw mut new_context,
                    i as ULONG_PTR,
                    ((*cfa).wrapping_add((*state).regs[i as usize] as DWORD64)) as ULONG_PTR,
                    TRUE,
                );
            }
            RULE_OTHER_REG => {
                copy_context_reg(
                    module,
                    csw,
                    &raw mut new_context,
                    i as ULONG_PTR,
                    context,
                    (*state).regs[i as usize],
                );
            }
            RULE_EXPRESSION => {
                value = eval_expression(
                    module,
                    csw,
                    (*state).regs[i as usize] as *const ::core::ffi::c_uchar,
                    context,
                );
                set_context_reg(
                    module,
                    csw,
                    &raw mut new_context,
                    i as ULONG_PTR,
                    value,
                    TRUE,
                );
            }
            RULE_VAL_EXPRESSION => {
                value = eval_expression(
                    module,
                    csw,
                    (*state).regs[i as usize] as *const ::core::ffi::c_uchar,
                    context,
                );
                set_context_reg(
                    module,
                    csw,
                    &raw mut new_context,
                    i as ULONG_PTR,
                    value,
                    FALSE,
                );
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    *context = new_context;
}
#[no_mangle]
pub unsafe extern "C" fn dwarf2_virtual_unwind(
    csw: *mut cpu_stack_walk,
    ip: ULONG_PTR,
    context: *mut ctx,
    cfa: *mut DWORD64,
) -> BOOL {
    let mut pair: module_pair = core::mem::zeroed();
    let mut info: frame_info = core::mem::zeroed();
    let mut cie_ctx: dwarf2_traverse_context_t = core::mem::zeroed();
    let mut fde_ctx: dwarf2_traverse_context_t = core::mem::zeroed();
    let mut modfmt: *mut module_format = core::ptr::null_mut();
    let mut end: *const u8 = core::ptr::null();
    let mut delta: DWORD_PTR = 0;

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
    modfmt = (*pair.effective).format_info[DFI_DWARF as usize];
    if modfmt.is_null() {
        return FALSE;
    }
    memset(
        &raw mut info as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<frame_info>() as size_t,
    );
    fde_ctx.data = (*(*modfmt).u.dwarf2_info).eh_frame.address;
    fde_ctx.end_data = fde_ctx
        .data
        .offset((*(*modfmt).u.dwarf2_info).eh_frame.size as isize);
    fde_ctx.word_size = (*(*modfmt).u.dwarf2_info).word_size;
    /* let offsets relative to the eh_frame sections be correctly computed, as we'll map
     * in this process the IMAGE section at a different address as the one expected by
     * the image
     */
    delta = ((*pair.effective).module.BaseOfImage as DWORD_PTR)
        .wrapping_add((*(*modfmt).u.dwarf2_info).eh_frame.rva)
        .wrapping_sub((*(*modfmt).u.dwarf2_info).eh_frame.address as DWORD_PTR);
    if dwarf2_get_cie(
        ip,
        pair.effective,
        delta,
        &raw mut fde_ctx,
        &raw mut cie_ctx,
        &raw mut info,
        TRUE,
    ) == 0
    {
        fde_ctx.data = (*(*modfmt).u.dwarf2_info).debug_frame.address;
        fde_ctx.end_data = fde_ctx
            .data
            .offset((*(*modfmt).u.dwarf2_info).debug_frame.size as isize);
        fde_ctx.word_size = (*(*modfmt).u.dwarf2_info).word_size;
        delta = (*pair.effective).reloc_delta as DWORD_PTR;
        if dwarf2_get_cie(
            ip,
            pair.effective,
            delta,
            &raw mut fde_ctx,
            &raw mut cie_ctx,
            &raw mut info,
            FALSE,
        ) == 0
        {
            return FALSE;
        }
    }

    /* if at very beginning of function, return and use default unwinder */
    if ip == info.ip {
        return FALSE;
    }
    execute_cfa_instructions(pair.effective, &raw mut cie_ctx, ip, &raw mut info);

    if info.aug_z_format != 0 {
        /* get length of augmentation data */
        let len: ULONG_PTR = dwarf2_leb128_as_unsigned(&raw mut fde_ctx);
        end = fde_ctx.data.offset(len as isize);
    } else {
        end = core::ptr::null();
    }
    dwarf2_parse_augmentation_ptr(&raw mut fde_ctx, info.lsda_encoding); /* handler_data */
    if !end.is_null() {
        fde_ctx.data = end;
    }

    execute_cfa_instructions(pair.effective, &raw mut fde_ctx, ip, &raw mut info);

    /* if there is no information about retaddr, use default unwinder */
    if info.state.rules[info.retaddr_reg as usize] as u32 == RULE_UNSET as u32 {
        return FALSE;
    }

    apply_frame_state(pair.effective, csw, context, &raw mut info.state, cfa);

    return TRUE;
}

unsafe extern "C" fn dwarf2_location_compute(
    pcs: *mut process,
    modfmt: *const module_format,
    func: *const symt_function,
    loc: *mut location,
) {
    let mut frame: location = core::mem::zeroed(); // dbghelp_private.h:151 `= {0}`
    let mut ip: DWORD_PTR = 0;
    let mut err: ::core::ffi::c_int = 0;
    let mut lctx: dwarf2_traverse_context_t = dwarf2_traverse_context_s {
        data: ::core::ptr::null::<::core::ffi::c_uchar>(),
        end_data: ::core::ptr::null::<::core::ffi::c_uchar>(),
        word_size: 0,
    };

    if (*func).container.is_null()
        || (*(*func).container).tag as ::core::ffi::c_uint
            != SymTagCompiland as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WARN!(
            "We'd expect function %s's container to exist and be a compiland\n",
            debugstr_a((*func).hash_elt.name)
        );
        err = loc_err_internal as ::core::ffi::c_int;
    } else {
        /* instruction pointer relative to compiland's start */
        ip = ((*pcs).ctx_frame.InstructionOffset as ULONG_PTR)
            .wrapping_sub((*((*func).container as *mut symt_compiland)).address)
            as DWORD_PTR;

        err = loc_compute_frame(pcs, modfmt, func, ip, &raw mut frame)
            as ::core::ffi::c_int;
        if err == 0 as ::core::ffi::c_int {
            let mut do_compute: bool = false;
            match (*loc).kind() as ::core::ffi::c_int {
                6 => {
                    /* Then, if the variable has a location list, find it !! */
                    if dwarf2_lookup_loclist(
                        modfmt,
                        (*(*modfmt).u.dwarf2_info)
                            .debug_loc
                            .address
                            .offset((*loc).offset as isize),
                        ip as ULONG_PTR,
                        &raw mut lctx,
                    ) != 0
                    {
                        do_compute = true;
                    } else {
                        err = loc_err_out_of_scope as ::core::ffi::c_int;
                    }
                }
                7 => {
                    /* or if we have a copy of an existing block, get ready for it */
                    let mut ptr: *mut ::core::ffi::c_uint =
                        (*loc).offset as *mut ::core::ffi::c_uint;
                    lctx.data = ptr.offset(1 as isize) as *const BYTE
                        as *const ::core::ffi::c_uchar;
                    lctx.end_data = lctx.data.offset(*ptr as isize);
                    lctx.word_size = (*(*modfmt).u.dwarf2_info).word_size;
                    do_compute = true;
                }
                3 | 4 => {
                    /* loc_register / loc_regrel: nothing to do */
                }
                _ => {
                    WARN!("Unsupported local kind %d\n", (*loc).kind() as ::core::ffi::c_int);
                    err = loc_err_internal as ::core::ffi::c_int;
                }
            }
            if do_compute {
                /* now get the variable */
                err = compute_location(
                    (*modfmt).module,
                    &raw mut lctx,
                    loc,
                    (*pcs).handle,
                    &raw mut frame,
                ) as ::core::ffi::c_int;
            }
        }
    }
    if err < 0 as ::core::ffi::c_int {
        (*loc).set_kind(loc_register as ::core::ffi::c_int as ::core::ffi::c_uint);
        (*loc).reg = err as ::core::ffi::c_uint;
    }
}

unsafe extern "C" fn zalloc(r#priv: *mut ::core::ffi::c_void, items: uInt, sz: uInt) -> *mut ::core::ffi::c_void {
    return HeapAlloc(GetProcessHeap(), 0 as DWORD, items.wrapping_mul(sz) as SIZE_T) as *mut ::core::ffi::c_void;
}

unsafe extern "C" fn zfree(priv_: *mut ::core::ffi::c_void, addr: *mut ::core::ffi::c_void) {
    HeapFree(GetProcessHeap(), 0 as DWORD, addr);
}

unsafe extern "C" fn dwarf2_init_zsection(
    mut section: *mut dwarf2_section_t,
    mut zsectname: *const ::core::ffi::c_char,
    mut ism: *mut image_section_map,
) -> BOOL {
    let mut z: z_stream = z_stream_s {
        next_in: ::core::ptr::null::<Bytef>(),
        avail_in: 0,
        total_in: 0,
        next_out: ::core::ptr::null_mut::<Bytef>(),
        avail_out: 0,
        total_out: 0,
        msg: ::core::ptr::null::<::core::ffi::c_char>(),
        state: ::core::ptr::null_mut::<internal_state>(),
        zalloc: None,
        zfree: None,
        opaque: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        data_type: 0,
        adler: 0,
        reserved: 0,
    };
    let mut li: LARGE_INTEGER = core::mem::zeroed();
    let mut res: ::core::ffi::c_int = 0;
    let mut ret: BOOL = FALSE;
    let mut addr: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut sect: *mut BYTE = image_map_section(ism) as *mut BYTE;
    let mut sz: size_t = image_get_map_size(ism) as size_t;

    'out: {
        if sz <= 12 as size_t
            || memcmp(
                sect as *const ::core::ffi::c_void,
                b"ZLIB\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) != 0
        {
            ERR!(
                "invalid compressed section %s\n",
                debugstr_a(zsectname)
            );
            break 'out;
        }

        if false {
            li.u.HighPart = *(sect.offset(4 as isize) as *mut DWORD) as LONG;
            li.u.LowPart = *(sect.offset(8 as isize) as *mut DWORD) as DWORD;
        }
        li.u.HighPart = RtlUlongByteSwap(
            *(sect.offset(4 as isize) as *mut BYTE as *mut DWORD),
        ) as LONG;
        li.u.LowPart = RtlUlongByteSwap(
            *(sect.offset(8 as isize) as *mut BYTE as *mut DWORD),
        ) as DWORD;

        addr = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            li.QuadPart as SIZE_T,
        ) as *mut BYTE;
        if addr.is_null() {
            break 'out;
        }

        z.next_in = sect.offset(12 as isize) as *mut BYTE;
        z.avail_in = sz.wrapping_sub(12 as size_t) as uInt;
        z.opaque = NULL as voidpf;
        z.zalloc = Some(
            zalloc
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    uInt,
                    uInt,
                ) -> *mut ::core::ffi::c_void,
        ) as alloc_func;
        z.zfree = Some(
            zfree
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ) as free_func;

        res = inflateInit(&raw mut z);
        'out_free: {
            'out_end: {
                if res != Z_OK {
                    break 'out_free;
                }

                loop {
                    z.next_out = addr.offset(z.total_out as isize) as *mut Bytef;
                    z.avail_out = (li.QuadPart - z.total_out as LONGLONG) as uInt;
                    res = inflate(&raw mut z, Z_FINISH);
                    if !(z.avail_in != 0 && res == Z_STREAM_END) {
                        break;
                    }
                }

                if res != Z_STREAM_END {
                    break 'out_end;
                }

                ret = TRUE;
                (*section).compressed = TRUE;
                (*section).address = addr;
                (*section).rva = image_get_map_rva(ism);
                (*section).size = z.total_out as ::core::ffi::c_uint;
            }
            inflateEnd(&raw mut z);
        }
        if ret == 0 {
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                addr as PVOID,
            );
        }
    }
    image_unmap_section(ism);
    return ret;
}

unsafe extern "C" fn dwarf2_init_section(section: *mut dwarf2_section_t, fmap: *mut image_file_map, sectname: *const core::ffi::c_char, zsectname: *const core::ffi::c_char, ism: *mut image_section_map) -> BOOL {
    let mut local_ism: image_section_map = core::mem::zeroed();
    let mut ism = ism;

    if ism.is_null() {
        ism = core::ptr::addr_of_mut!(local_ism);
    }

    (*section).compressed = FALSE;
    if image_find_section(fmap, sectname, ism) != 0 {
        (*section).address = image_map_section(ism) as *const BYTE as *const core::ffi::c_uchar;
        (*section).size = image_get_map_size(ism);
        (*section).rva = image_get_map_rva(ism);
        return TRUE;
    }

    (*section).address = core::ptr::null::<core::ffi::c_uchar>();
    (*section).size = 0;
    (*section).rva = 0;

    if !zsectname.is_null() && image_find_section(fmap, zsectname, ism) != 0 {
        return dwarf2_init_zsection(section, zsectname, ism);
    }

    return FALSE;
}

unsafe extern "C" fn dwarf2_fini_section(section: *mut dwarf2_section_t) {
    if (*section).compressed != 0 {
        HeapFree(GetProcessHeap(), 0 as DWORD, (*section).address as PVOID);
    }
}

unsafe extern "C" fn dwarf2_module_remove(pcs: *mut process, modfmt: *mut module_format) {
    dwarf2_fini_section(core::ptr::addr_of_mut!((*(*modfmt).u.dwarf2_info).debug_loc));
    dwarf2_fini_section(core::ptr::addr_of_mut!((*(*modfmt).u.dwarf2_info).debug_frame));
    HeapFree(GetProcessHeap(), 0, modfmt as PVOID);
}
#[no_mangle]
pub unsafe extern "C" fn dwarf2_parse(mut module: *mut module, mut load_offset: ULONG_PTR, mut thunks: *const elf_thunk_area, mut fmap: *mut image_file_map) -> BOOL {
    let mut eh_frame: dwarf2_section_t = dwarf2_section_s {
        compressed: 0,
        address: ::core::ptr::null::<::core::ffi::c_uchar>(),
        size: 0,
        rva: 0,
    };
    let mut section: [dwarf2_section_t; 5] = [
        dwarf2_section_s {
            compressed: 0,
            address: ::core::ptr::null::<::core::ffi::c_uchar>(),
            size: 0,
            rva: 0,
        },
        dwarf2_section_s {
            compressed: 0,
            address: ::core::ptr::null::<::core::ffi::c_uchar>(),
            size: 0,
            rva: 0,
        },
        dwarf2_section_s {
            compressed: 0,
            address: ::core::ptr::null::<::core::ffi::c_uchar>(),
            size: 0,
            rva: 0,
        },
        dwarf2_section_s {
            compressed: 0,
            address: ::core::ptr::null::<::core::ffi::c_uchar>(),
            size: 0,
            rva: 0,
        },
        dwarf2_section_s {
            compressed: 0,
            address: ::core::ptr::null::<::core::ffi::c_uchar>(),
            size: 0,
            rva: 0,
        },
    ];
    let mut mod_ctx: dwarf2_traverse_context_t = dwarf2_traverse_context_s {
        data: ::core::ptr::null::<::core::ffi::c_uchar>(),
        end_data: ::core::ptr::null::<::core::ffi::c_uchar>(),
        word_size: 0,
    };
    let mut debug_sect: image_section_map = image_section_map {
        fmap: ::core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut debug_str_sect: image_section_map = image_section_map {
        fmap: ::core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut debug_abbrev_sect: image_section_map = image_section_map {
        fmap: ::core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut debug_line_sect: image_section_map = image_section_map {
        fmap: ::core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut debug_ranges_sect: image_section_map = image_section_map {
        fmap: ::core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut eh_frame_sect: image_section_map = image_section_map {
        fmap: ::core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut ret: BOOL = TRUE as BOOL;
    let mut dwarf2_modfmt: *mut module_format = ::core::ptr::null_mut::<module_format>();

    if dwarf2_init_section(
        &raw mut eh_frame,
        fmap,
        b".eh_frame\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        &raw mut eh_frame_sect,
    ) == 0
    {
        /* lld produces .eh_fram to avoid generating a long name */
        dwarf2_init_section(
            &raw mut eh_frame,
            fmap,
            b".eh_fram\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            &raw mut eh_frame_sect,
        );
    }
    dwarf2_init_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_debug as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
        fmap,
        b".debug_info\0" as *const u8 as *const ::core::ffi::c_char,
        b".zdebug_info\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut debug_sect,
    );
    dwarf2_init_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_abbrev as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
        fmap,
        b".debug_abbrev\0" as *const u8 as *const ::core::ffi::c_char,
        b".zdebug_abbrev\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut debug_abbrev_sect,
    );
    dwarf2_init_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_string as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
        fmap,
        b".debug_str\0" as *const u8 as *const ::core::ffi::c_char,
        b".zdebug_str\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut debug_str_sect,
    );
    dwarf2_init_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_line as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
        fmap,
        b".debug_line\0" as *const u8 as *const ::core::ffi::c_char,
        b".zdebug_line\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut debug_line_sect,
    );
    dwarf2_init_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_ranges as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
        fmap,
        b".debug_ranges\0" as *const u8 as *const ::core::ffi::c_char,
        b".zdebug_ranges\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut debug_ranges_sect,
    );

    'leave: {
        /* to do anything useful we need either .eh_frame or .debug_info */
        if (eh_frame.address.is_null()
            || eh_frame.address == IMAGE_NO_MAP as *const ::core::ffi::c_uchar)
            && (section[section_debug as ::core::ffi::c_int as usize]
                .address
                .is_null()
                || section[section_debug as ::core::ffi::c_int as usize].address
                    == IMAGE_NO_MAP as *const ::core::ffi::c_uchar)
        {
            ret = FALSE as BOOL;
            break 'leave;
        }

        if (*fmap).modtype as ::core::ffi::c_uint
            == DMT_ELF as ::core::ffi::c_uint
            && !debug_sect.fmap.is_null()
        {
            /* debug info might have a different base address than .so file
             * when elf file is prelinked after splitting off debug info
             * adjust symbol base addresses accordingly
             */
            load_offset = (load_offset as ::core::ffi::c_ulonglong).wrapping_add(
                (*fmap)
                    .u
                    .elf
                    .elf_start
                    .wrapping_sub((*debug_sect.fmap).u.elf.elf_start)
                    as ::core::ffi::c_ulonglong,
            ) as ULONG_PTR as ULONG_PTR;
        }

        mod_ctx.data = section[section_debug as ::core::ffi::c_int as usize].address;
        mod_ctx.end_data = mod_ctx
            .data
            .offset(section[section_debug as ::core::ffi::c_int as usize].size as isize);
        mod_ctx.word_size = 0 as ::core::ffi::c_uchar; /* will be correctly set later on */

        dwarf2_modfmt = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (::core::mem::size_of::<module_format>() as SIZE_T)
                .wrapping_add(::core::mem::size_of::<dwarf2_module_info_s>() as SIZE_T),
        ) as *mut module_format;
        if dwarf2_modfmt.is_null() {
            ret = FALSE as BOOL;
            break 'leave;
        }
        (*dwarf2_modfmt).module = module;
        (*dwarf2_modfmt).remove = Some(
            dwarf2_module_remove
                as unsafe extern "C" fn(*mut process, *mut module_format) -> (),
        )
            as Option<unsafe extern "C" fn(*mut process, *mut module_format) -> ()>;
        (*dwarf2_modfmt).loc_compute = Some(
            dwarf2_location_compute
                as unsafe extern "C" fn(
                    *mut process,
                    *const module_format,
                    *const symt_function,
                    *mut location,
                ) -> (),
        )
            as Option<
                unsafe extern "C" fn(
                    *mut process,
                    *const module_format,
                    *const symt_function,
                    *mut location,
                ) -> (),
            >;
        (*dwarf2_modfmt).u.dwarf2_info = dwarf2_modfmt
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut dwarf2_module_info_s;
        (*(*dwarf2_modfmt).u.dwarf2_info).word_size = 0 as ::core::ffi::c_uchar; /* will be correctly set later on */
        (*(*dwarf2_modfmt).module).format_info[DFI_DWARF as usize] = dwarf2_modfmt;

        /* As we'll need later some sections' content, we won't unmap these
         * sections upon existing this function
         */
        dwarf2_init_section(
            &raw mut (*(*dwarf2_modfmt).u.dwarf2_info).debug_loc,
            fmap,
            b".debug_loc\0" as *const u8 as *const ::core::ffi::c_char,
            b".zdebug_loc\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null_mut::<image_section_map>(),
        );
        dwarf2_init_section(
            &raw mut (*(*dwarf2_modfmt).u.dwarf2_info).debug_frame,
            fmap,
            b".debug_frame\0" as *const u8 as *const ::core::ffi::c_char,
            b".zdebug_frame\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null_mut::<image_section_map>(),
        );
        (*(*dwarf2_modfmt).u.dwarf2_info).eh_frame = eh_frame;

        while mod_ctx.data < mod_ctx.end_data {
            dwarf2_parse_compilation_unit(
                &raw mut section as *mut dwarf2_section_t,
                (*dwarf2_modfmt).module,
                thunks,
                &raw mut mod_ctx,
                load_offset,
            );
        }
        (*(*dwarf2_modfmt).module).module.SymType = SymDia as _;
        (*(*dwarf2_modfmt).module).module.CVSig = ('D' as DWORD
            | (('W' as DWORD) << 8)
            | (('A' as DWORD) << 16)
            | (('R' as DWORD) << 24))
            as DWORD;
        /* FIXME: we could have a finer grain here */
        (*(*dwarf2_modfmt).module).module.GlobalSymbols = TRUE as BOOL;
        (*(*dwarf2_modfmt).module).module.TypeInfo = TRUE as BOOL;
        (*(*dwarf2_modfmt).module).module.SourceIndexed = TRUE as BOOL;
        (*(*dwarf2_modfmt).module).module.Publics = TRUE as BOOL;

        /* set the word_size for eh_frame parsing */
        (*(*dwarf2_modfmt).u.dwarf2_info).word_size =
            (*fmap).addr_size.wrapping_div(8 as ::core::ffi::c_uint)
                as ::core::ffi::c_uchar;
    }

    /* leave: */
    dwarf2_fini_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_debug as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
    );
    dwarf2_fini_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_abbrev as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
    );
    dwarf2_fini_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_string as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
    );
    dwarf2_fini_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_line as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
    );
    dwarf2_fini_section(
        (&raw mut section as *mut dwarf2_section_t).offset(section_ranges as ::core::ffi::c_int as isize)
            as *mut dwarf2_section_t,
    );

    image_unmap_section(&raw mut debug_sect);
    image_unmap_section(&raw mut debug_abbrev_sect);
    image_unmap_section(&raw mut debug_str_sect);
    image_unmap_section(&raw mut debug_line_sect);
    image_unmap_section(&raw mut debug_ranges_sect);
    if ret == 0 {
        image_unmap_section(&raw mut eh_frame_sect);
    }

    return ret;
}

// dwarf.c:197-202 `struct dwarf2_module_info_s` (module-private, translated from its C definition).
#[repr(C)]
pub struct dwarf2_module_info_s {
    pub debug_loc: dwarf2_section_t,
    pub debug_frame: dwarf2_section_t,
    pub eh_frame: dwarf2_section_t,
    pub word_size: u8,
}
