use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const ULONG64_MAX: ULONG64 = !0u64;



pub type Pd3dx_include_from_file = *mut d3dx_include_from_file;

pub type Pd3dx_const_param_eval_output = *mut d3dx_const_param_eval_output;

pub type Pd3dx_const_tab = *mut d3dx_const_tab;

pub type Pd3dx_regstore = *mut d3dx_regstore;

pub type Pd3dx_preshader = *mut d3dx_preshader;

pub type Pd3dx_param_eval = *mut d3dx_param_eval;

pub type Pparam_rb_entry = *mut param_rb_entry;

pub type Pd3dx_parameter = *mut d3dx_parameter;

pub type Pd3dx_top_level_parameter = *mut d3dx_top_level_parameter;

pub type Pd3dx_shared_data = *mut d3dx_shared_data;

pub type Pd3dx_parameters_store = *mut d3dx_parameters_store;

pub type Pctab_constant = *mut ctab_constant;


pub type d3dx_pres_ins = ::core::ffi::c_void;
pub type d3dx_effect = ::core::ffi::c_void;

pub const D3DX_FILTER_TRIANGLE_DITHER_PLACEHOLDER: u32 = 0;
pub unsafe extern "C" fn d3dx9_handle_load_filter(filter: *mut DWORD) -> HRESULT {
    if *filter == D3DX_DEFAULT {
        *filter = D3DX_FILTER_TRIANGLE | D3DX_FILTER_DITHER;
    }

    d3dx_validate_filter(*filter)
}

pub unsafe extern "C" fn get_bool(type_0: D3DXPARAMETER_TYPE, data: *const core::ffi::c_void) -> BOOL {
    match type_0 as core::ffi::c_uint {
        D3DXPT_FLOAT | D3DXPT_INT | D3DXPT_BOOL => {
            return (*(data as *mut DWORD) != 0) as core::ffi::c_int;
        }
        D3DXPT_VOID => {
            return *(data as *mut BOOL);
        }
        _ => {
            return (FALSE) as BOOL;
        }
    }
}

pub unsafe extern "C" fn get_int(type_0: D3DXPARAMETER_TYPE, data: *const core::ffi::c_void) -> core::ffi::c_int {
    match type_0 as core::ffi::c_uint {
        D3DXPT_FLOAT => {
            return *(data as *mut core::ffi::c_float) as core::ffi::c_int;
        }
        D3DXPT_INT | D3DXPT_VOID => {
            return *(data as *mut core::ffi::c_int);
        }
        D3DXPT_BOOL => {
            return get_bool(type_0, data) as core::ffi::c_int;
        }
        _ => {
            return 0;
        }
    }
}

pub unsafe extern "C" fn get_float(type_0: D3DXPARAMETER_TYPE, data: *const core::ffi::c_void) -> f32 {
    match type_0 as u32 {
        D3DXPT_FLOAT | D3DXPT_VOID => *(data as *const f32),
        D3DXPT_INT => *(data as *const i32) as f32,
        D3DXPT_BOOL => get_bool(type_0, data) as f32,
        _ => 0.0f32,
    }
}

pub unsafe extern "C" fn set_number(
    outdata: *mut core::ffi::c_void,
    outtype: D3DXPARAMETER_TYPE,
    indata: *const core::ffi::c_void,
    intype: D3DXPARAMETER_TYPE,
) {
    if outtype as u32 == intype as u32 {
        *(outdata as *mut DWORD) = *(indata as *mut DWORD);
        return;
    }
    match outtype as u32 {
        D3DXPT_FLOAT => {
            *(outdata as *mut f32) = get_float(intype, indata);
        }
        D3DXPT_BOOL => {
            *(outdata as *mut BOOL) = get_bool(intype, indata);
        }
        D3DXPT_INT => {
            *(outdata as *mut i32) = get_int(intype, indata);
        }
        _ => {
            *(outdata as *mut DWORD) = 0;
        }
    }
}

pub unsafe extern "C" fn is_param_type_sampler(type_0: D3DXPARAMETER_TYPE) -> BOOL {
    return (type_0 as u32 == D3DXPT_SAMPLER as u32
        || type_0 as u32 == D3DXPT_SAMPLER1D as u32
        || type_0 as u32 == D3DXPT_SAMPLER2D as u32
        || type_0 as u32 == D3DXPT_SAMPLER3D as u32
        || type_0 as u32 == D3DXPT_SAMPLERCUBE as u32) as BOOL;
}

pub unsafe extern "C" fn make_pow2(num: u32) -> u32 {
    let mut index: DWORD = 0;
    return if num != 0 && BitScanReverse(&raw mut index, num.wrapping_sub(1)) != 0 {
        1 << index.wrapping_add(1)
    } else {
        1
    };
}

pub unsafe extern "C" fn is_top_level_parameter(param: *mut d3dx_parameter) -> BOOL {
    return (core::ptr::addr_of_mut!((*(*param).top_level_param).param) == param) as BOOL;
}

pub unsafe extern "C" fn top_level_parameter_from_parameter(
    param: *mut d3dx_parameter,
) -> *mut d3dx_top_level_parameter {
    return CONTAINING_RECORD!(param, d3dx_top_level_parameter, param);
}

pub unsafe extern "C" fn next_update_version(version_counter: *mut ULONG64) -> ULONG64 {
    *version_counter = (*version_counter).wrapping_add(1);
    return *version_counter;
}

pub unsafe extern "C" fn is_top_level_param_dirty(
    param: *mut d3dx_top_level_parameter,
    update_version: ULONG64,
) -> BOOL {
    let mut shared_data: *mut d3dx_shared_data = core::ptr::null_mut();
    shared_data = (*param).shared_data;
    if !shared_data.is_null() {
        return (update_version < (*shared_data).update_version) as BOOL;
    } else {
        return (update_version < (*param).update_version) as BOOL;
    }
}

pub unsafe extern "C" fn is_param_dirty(param: *mut d3dx_parameter, update_version: ULONG64) -> BOOL {
    return is_top_level_param_dirty((*param).top_level_param, update_version);
}
