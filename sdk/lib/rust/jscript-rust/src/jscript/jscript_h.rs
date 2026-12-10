use crate::jscript::dispex::disp_call_value_with_caller;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

#[repr(C)]
pub struct jsdisp_t_placeholder {
    _opaque: [u8; 0],
}





#[repr(C)]
pub struct jsdisp_t_def {
    pub IWineJSDispatch_iface: IWineJSDispatch,
    pub ref_: LONG,
    pub has_weak_refs: BOOLEAN,
    pub extensible: BOOLEAN,
    pub gc_marked: BOOLEAN,
    pub is_constructor: BOOLEAN,
    pub buf_size: DWORD,
    pub prop_cnt: DWORD,
    pub props: *mut dispex_prop_t,
    pub ctx: *mut script_ctx_t,
    pub prototype: *mut jsdisp_t,
    pub builtin_info: *const builtin_info_t,
    pub entry: list,
}



pub const SP_CALLER_UNINITIALIZED: *mut IServiceProvider = usize::MAX as *mut IServiceProvider;

#[repr(C)]
pub struct _script_ctx_t_anon {
    pub global: *mut jsdisp_t,
    pub function_constr: *mut jsdisp_t,
    pub array_constr: *mut jsdisp_t,
    pub bool_constr: *mut jsdisp_t,
    pub date_constr: *mut jsdisp_t,
    pub enumerator_constr: *mut jsdisp_t,
    pub error_constr: *mut jsdisp_t,
    pub eval_error_constr: *mut jsdisp_t,
    pub range_error_constr: *mut jsdisp_t,
    pub reference_error_constr: *mut jsdisp_t,
    pub regexp_error_constr: *mut jsdisp_t,
    pub syntax_error_constr: *mut jsdisp_t,
    pub type_error_constr: *mut jsdisp_t,
    pub uri_error_constr: *mut jsdisp_t,
    pub number_constr: *mut jsdisp_t,
    pub object_constr: *mut jsdisp_t,
    pub object_prototype: *mut jsdisp_t,
    pub regexp_constr: *mut jsdisp_t,
    pub string_constr: *mut jsdisp_t,
    pub vbarray_constr: *mut jsdisp_t,
    pub arraybuf_constr: *mut jsdisp_t,
    pub dataview_constr: *mut jsdisp_t,
    pub map_prototype: *mut jsdisp_t,
    pub set_prototype: *mut jsdisp_t,
    pub weakmap_prototype: *mut jsdisp_t,
}

#[repr(C)]
pub union _script_ctx_t_union {
    pub s: core::mem::ManuallyDrop<_script_ctx_t_anon>,
    pub global_objects: [*mut jsdisp_t; 25],
}

const _: () = assert!(
    core::mem::offset_of!(_script_ctx_t_anon, weakmap_prototype)
        + core::mem::size_of::<*mut jsdisp_t>()
        == core::mem::size_of::<[*mut jsdisp_t; 25]>()
);

pub const JS_E_TO_PRIMITIVE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_TO_PRIMITIVE as u32)) as HRESULT;
pub const JS_E_INVALIDARG: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_INVALID_CALL_ARG as u32)) as HRESULT;
pub const JS_E_SUBSCRIPT_OUT_OF_RANGE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_SUBSCRIPT_OUT_OF_RANGE as u32)) as HRESULT;
pub const JS_E_STACK_OVERFLOW: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_STACK_OVERFLOW as u32)) as HRESULT;
pub const JS_E_OBJECT_REQUIRED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_OBJECT_REQUIRED as u32)) as HRESULT;
pub const JS_E_CANNOT_CREATE_OBJ: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_CREATE_OBJ_ERROR as u32)) as HRESULT;
pub const JS_E_INVALID_PROPERTY: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NO_PROPERTY as u32)) as HRESULT;
pub const JS_E_INVALID_ACTION: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_UNSUPPORTED_ACTION as u32)) as HRESULT;
pub const JS_E_MISSING_ARG: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_ARG_NOT_OPT as u32)) as HRESULT;
pub const JS_E_OBJECT_NOT_COLLECTION: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_OBJECT_NOT_COLLECTION as u32)) as HRESULT;
pub const JS_E_SYNTAX: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_SYNTAX_ERROR as u32)) as HRESULT;
pub const JS_E_MISSING_SEMICOLON: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_SEMICOLON as u32)) as HRESULT;
pub const JS_E_MISSING_LBRACKET: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_LBRACKET as u32)) as HRESULT;
pub const JS_E_MISSING_RBRACKET: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_RBRACKET as u32)) as HRESULT;
pub const JS_E_EXPECTED_IDENTIFIER: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_EXPECTED_IDENTIFIER as u32)) as HRESULT;
pub const JS_E_EXPECTED_ASSIGN: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_EXPECTED_ASSIGN as u32)) as HRESULT;
pub const JS_E_INVALID_CHAR: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_INVALID_CHAR as u32)) as HRESULT;
pub const JS_E_UNTERMINATED_STRING: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_UNTERMINATED_STR as u32)) as HRESULT;
pub const JS_E_MISPLACED_RETURN: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_MISPLACED_RETURN as u32)) as HRESULT;
pub const JS_E_INVALID_BREAK: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_INVALID_BREAK as u32)) as HRESULT;
pub const JS_E_INVALID_CONTINUE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_INVALID_CONTINUE as u32)) as HRESULT;
pub const JS_E_LABEL_REDEFINED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_LABEL_REDEFINED as u32)) as HRESULT;
pub const JS_E_LABEL_NOT_FOUND: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_LABEL_NOT_FOUND as u32)) as HRESULT;
pub const JS_E_EXPECTED_CCEND: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_EXPECTED_CCEND as u32)) as HRESULT;
pub const JS_E_DISABLED_CC: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_DISABLED_CC as u32)) as HRESULT;
pub const JS_E_EXPECTED_AT: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_EXPECTED_AT as u32)) as HRESULT;
pub const JS_E_FUNCTION_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NOT_FUNC as u32)) as HRESULT;
pub const JS_E_DATE_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NOT_DATE as u32)) as HRESULT;
pub const JS_E_NUMBER_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NOT_NUM as u32)) as HRESULT;
pub const JS_E_OBJECT_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_OBJECT_EXPECTED as u32)) as HRESULT;
pub const JS_E_ILLEGAL_ASSIGN: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_ILLEGAL_ASSIGN as u32)) as HRESULT;
pub const JS_E_UNDEFINED_VARIABLE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_UNDEFINED as u32)) as HRESULT;
pub const JS_E_BOOLEAN_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NOT_BOOL as u32)) as HRESULT;
pub const JS_E_VBARRAY_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NOT_VBARRAY as u32)) as HRESULT;
pub const JS_E_INVALID_DELETE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_INVALID_DELETE as u32)) as HRESULT;
pub const JS_E_JSCRIPT_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_JSCRIPT_EXPECTED as u32)) as HRESULT;
pub const JS_E_ENUMERATOR_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_ENUMERATOR_EXPECTED as u32)) as HRESULT;
pub const JS_E_REGEXP_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_REGEXP_EXPECTED as u32)) as HRESULT;
pub const JS_E_REGEXP_SYNTAX: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_REGEXP_SYNTAX_ERROR as u32)) as HRESULT;
pub const JS_E_UNEXPECTED_QUANTIFIER: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_UNEXPECTED_QUANTIFIER as u32)) as HRESULT;
pub const JS_E_EXCEPTION_THROWN: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_EXCEPTION_THROWN as u32)) as HRESULT;
pub const JS_E_INVALID_URI_CODING: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_URI_INVALID_CODING as u32)) as HRESULT;
pub const JS_E_INVALID_URI_CHAR: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_URI_INVALID_CHAR as u32)) as HRESULT;
pub const JS_E_FRACTION_DIGITS_OUT_OF_RANGE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_FRACTION_DIGITS_OUT_OF_RANGE as u32)) as HRESULT;
pub const JS_E_PRECISION_OUT_OF_RANGE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_PRECISION_OUT_OF_RANGE as u32)) as HRESULT;
pub const JS_E_INVALID_LENGTH: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_INVALID_LENGTH as u32)) as HRESULT;
pub const JS_E_ARRAY_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_ARRAY_EXPECTED as u32)) as HRESULT;
pub const JS_E_CYCLIC_PROTO_VALUE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_CYCLIC_PROTO_VALUE as u32)) as HRESULT;
pub const JS_E_CANNOT_CREATE_FOR_NONEXTENSIBLE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_CREATE_FOR_NONEXTENSIBLE as u32)) as HRESULT;
pub const JS_E_OBJECT_NONEXTENSIBLE: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_OBJECT_NONEXTENSIBLE as u32)) as HRESULT;
pub const JS_E_NONCONFIGURABLE_REDEFINED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NONCONFIGURABLE_REDEFINED as u32)) as HRESULT;
pub const JS_E_NONWRITABLE_MODIFIED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NONWRITABLE_MODIFIED as u32)) as HRESULT;
pub const JS_E_NOT_DATAVIEW: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_NOT_DATAVIEW as u32)) as HRESULT;
pub const JS_E_DATAVIEW_NO_ARGUMENT: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_DATAVIEW_NO_ARGUMENT as u32)) as HRESULT;
pub const JS_E_DATAVIEW_INVALID_ACCESS: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_DATAVIEW_INVALID_ACCESS as u32)) as HRESULT;
pub const JS_E_DATAVIEW_INVALID_OFFSET: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_DATAVIEW_INVALID_OFFSET as u32)) as HRESULT;
pub const JS_E_WRONG_THIS: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_WRONG_THIS as u32)) as HRESULT;
pub const JS_E_KEY_NOT_OBJECT: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_KEY_NOT_OBJECT as u32)) as HRESULT;
pub const JS_E_ARRAYBUFFER_EXPECTED: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_ARRAYBUFFER_EXPECTED as u32)) as HRESULT;
pub const JS_E_PROP_DESC_MISMATCH: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_PROP_DESC_MISMATCH as u32)) as HRESULT;
pub const JS_E_INVALID_WRITABLE_PROP_DESC: HRESULT = (0x8000_0000u32 | ((FACILITY_CONTROL as u32) << 16) | (IDS_INVALID_WRITABLE_PROP_DESC as u32)) as HRESULT;

pub unsafe extern "C" fn to_disp(jsdisp: *mut jsdisp_t) -> *mut IDispatch {
    return core::ptr::addr_of_mut!((*jsdisp).IWineJSDispatch_iface) as *mut IDispatch;
}

pub unsafe extern "C" fn to_dispex(jsdisp: *mut jsdisp_t) -> *mut IDispatchEx {
    return core::ptr::addr_of_mut!((*jsdisp).IWineJSDispatch_iface) as *mut IDispatchEx;
}

pub unsafe extern "C" fn is_digit(c: WCHAR) -> BOOL {
    return ('0' as i32 <= c as i32 && c as i32 <= '9' as i32) as i32;
}

pub unsafe extern "C" fn script_addref(ctx: *mut script_ctx_t) {
    (*ctx).ref_ += 1;
}

pub unsafe extern "C" fn is_class(jsdisp: *mut jsdisp_t, class: jsclass_t) -> BOOL {
    return ((*(*jsdisp).builtin_info).class == class) as BOOL;
}

pub unsafe extern "C" fn is_int32(d: f64) -> i32 {
    return (((INT32_MIN) as f64) <= d && d <= ((INT32_MAX) as f64) && ((d as i32) as f64) == d) as i32;
}

pub unsafe extern "C" fn make_grfdex(ctx: *mut script_ctx_t, flags: DWORD) -> DWORD {
    return (((*ctx).version & 0xff) << 28) | flags;
}

pub unsafe extern "C" fn disp_call_value(ctx: *mut script_ctx_t, disp: *mut IDispatch, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return disp_call_value_with_caller(ctx, disp, vthis, flags, argc, argv, r, core::ptr::addr_of_mut!((*(*ctx).jscaller).IServiceProvider_iface));
}

pub unsafe extern "C" fn is_jscript_error(hres: HRESULT) -> BOOL {
    return (HRESULT_FACILITY!(hres) == FACILITY_CONTROL as i32) as BOOL;
}

pub unsafe extern "C" fn lock_module() {
    InterlockedIncrement(core::ptr::addr_of_mut!(module_ref) as *mut i32);
}

pub unsafe extern "C" fn unlock_module() {
    InterlockedDecrement(core::ptr::addr_of_mut!(module_ref));
}
