// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_19AAB522C8FD: [u16; 7] = [0x004Cu16, 0x004F, 0x0047, 0x0031, 0x0030, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_4FD33DCDE470: [u16; 2] = [0x0045u16, 0x0000];
pub static RUSTCONV_WSTR_69432E60987E: [u16; 4] = [0x004Cu16, 0x004E, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_97316F3708D8: [u16; 5] = [0x004Cu16, 0x004E, 0x0031, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_BCD654FC8641: [u16; 6] = [0x004Cu16, 0x004F, 0x0047, 0x0032, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_C8D33D6E4C2E: [u16; 6] = [0x0053u16, 0x0051, 0x0052, 0x0054, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_D8AF905E1033: [u16; 8] = [0x0053u16, 0x0051, 0x0052, 0x0054, 0x0031, 0x005F, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_DA6E9A58284B: [u16; 3] = [0x0050u16, 0x0049, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_04F672AEC369: [u16; 5] = [0x0061u16, 0x0063, 0x006F, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_0FFAC408E4A1: [u16; 6] = [0x0072u16, 0x006F, 0x0075, 0x006E, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_1FCFC7EBB3B5: [u16; 4] = [0x0073u16, 0x0069, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_39CDE01DDB1B: [u16; 4] = [0x0074u16, 0x0061, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_5C2D8B9BC6BB: [u16; 5] = [0x0061u16, 0x0074, 0x0061, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_63EC7830B1C3: [u16; 5] = [0x0061u16, 0x0073, 0x0069, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_64B1CA29DC2A: [u16; 5] = [0x0073u16, 0x0071, 0x0072, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_6DADDDFE964E: [u16; 6] = [0x0066u16, 0x006C, 0x006F, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_6DE3AA6210C8: [u16; 4] = [0x006Cu16, 0x006F, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_7538BF4C857F: [u16; 5] = [0x0063u16, 0x0065, 0x0069, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_927C1F9E6B24: [u16; 4] = [0x0065u16, 0x0078, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_AD2D8935B0AD: [u16; 4] = [0x0063u16, 0x006F, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_B60FDD981A58: [u16; 4] = [0x0061u16, 0x0062, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_C09CDD9DB8BA: [u16; 6] = [0x0061u16, 0x0074, 0x0061, 0x006E, 0x0032, 0x0000];
pub static RUSTCONV_C2R_WSTR_D24C18ED630D: [u16; 7] = [0x0072u16, 0x0061, 0x006E, 0x0064, 0x006F, 0x006D, 0x0000];
pub static RUSTCONV_C2R_WSTR_E1A736CB31A2: [u16; 4] = [0x006Du16, 0x0069, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_F2555C8284E5: [u16; 4] = [0x0070u16, 0x006F, 0x0077, 0x0000];
pub static RUSTCONV_C2R_WSTR_FBD7BC8A2EAA: [u16; 4] = [0x006Du16, 0x0061, 0x0078, 0x0000];

static mut Math_props: [builtin_prop_t; 18] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_B60FDD981A58.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_abs
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_04F672AEC369.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_acos
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_63EC7830B1C3.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_asin
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_5C2D8B9BC6BB.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_atan
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_C09CDD9DB8BA.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_atan2
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_7538BF4C857F.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_ceil
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_AD2D8935B0AD.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_cos
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_927C1F9E6B24.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_exp
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_6DADDDFE964E.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_floor
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_6DE3AA6210C8.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_log
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_FBD7BC8A2EAA.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_max
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_E1A736CB31A2.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_min
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_F2555C8284E5.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_pow
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_D24C18ED630D.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_random
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: PROPF_METHOD as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_0FFAC408E4A1.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_round
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_1FCFC7EBB3B5.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_sin
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_64B1CA29DC2A.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_sqrt
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_39CDE01DDB1B.as_ptr() as *const WCHAR,
            invoke: Some(
                Math_tan
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
    ]
};

static mut Math_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_MATH,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 18]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Math_props as *const builtin_prop_t,
        destructor: None,
        addref: None,
        release: None,
        on_put: None,
        lookup_prop: None,
        next_prop: None,
        prop_get: None,
        prop_put: None,
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: None,
    };
unsafe extern "C" fn Math_abs(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut d: f64 = 0.0;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), &mut d as *mut f64);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(if d < 0.0 { -d } else { d });
    }
    return S_OK;
}
unsafe extern "C" fn Math_acos(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: f64 = 0.0;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), core::ptr::addr_of_mut!(x));
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(if x < -1.0f64 || x > 1.0f64 { NAN } else { acos(x) });
    }
    return S_OK;
}
unsafe extern "C" fn Math_asin(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut x: ::core::ffi::c_double = 0.;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), &raw mut x);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(if x < -1.0f64 || x > 1.0f64 {
            NAN
        } else {
            asin(x)
        });
    }
    return S_OK;
}
unsafe extern "C" fn Math_atan(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: DOUBLE = 0.0;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0), &mut x);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(atan(x));
    }
    return S_OK;
}
unsafe extern "C" fn Math_atan2(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: ::core::ffi::c_double = 0.0;
    let mut y: ::core::ffi::c_double = 0.0;
    let mut hres: HRESULT;

    if argc < 2 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.add(0 as usize), &mut y);
    if hres < 0 {
        return hres;
    }

    hres = to_number(ctx, *argv.add(1 as usize), &mut x);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(atan2(y, x));
    }
    return S_OK;
}
unsafe extern "C" fn Math_ceil(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: DOUBLE = 0.0;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), core::ptr::addr_of_mut!(x));
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(ceil(x));
    }
    return S_OK;
}
unsafe extern "C" fn Math_cos(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut x: DOUBLE = 0.0;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), &raw mut x);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(cos(x));
    }
    S_OK
}
unsafe extern "C" fn Math_exp(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut x: f64 = 0.0;
    let mut hres: HRESULT = 0;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(
        ctx,
        *argv.offset(0 as isize),
        core::ptr::addr_of_mut!(x),
    );
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(exp(x));
    }
    return S_OK;
}
unsafe extern "C" fn Math_floor(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: f64 = 0.0;
    let mut hres: HRESULT = 0;
    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }
    hres = to_number(ctx, *argv.offset(0 as isize), &raw mut x);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(floor(x));
    }
    return S_OK;
}
unsafe extern "C" fn Math_log(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: DOUBLE = 0.0;
    let mut hres: HRESULT;
    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }
    hres = to_number(ctx, *argv.offset(0 as isize), &mut x);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(if x < -0.0 { NAN } else { log(x) });
    }
    return S_OK;
}
unsafe extern "C" fn Math_max(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: u32,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut max: DOUBLE;
    let mut d: DOUBLE;
    let mut i: DWORD;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(-INFINITY);
        }
        return S_OK;
    }

    max = 0.0;
    hres = to_number(ctx, *argv.add(0 as usize), &mut max);
    if hres < 0 {
        return hres;
    }

    i = 1;
    while i < argc {
        d = 0.0;
        hres = to_number(ctx, *argv.add(i as usize), &mut d);
        if hres < 0 {
            return hres;
        }

        if d > max || isnan!(d) != 0 {
            max = d;
        }
        i = i.wrapping_add(1);
    }

    if !r.is_null() {
        *r = jsval_number(max);
    }
    S_OK
}
unsafe extern "C" fn Math_min(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut min: DOUBLE = 0.;
    let mut d: DOUBLE = 0.;
    let mut i: DWORD = 0;
    let mut hres: HRESULT = 0;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(INFINITY);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), &raw mut min);
    if hres < 0 {
        return hres;
    }

    i = 1;
    while i < argc as DWORD {
        hres = to_number(ctx, *argv.offset(i as isize), &raw mut d);
        if hres < 0 {
            return hres;
        }

        if d < min || (isnan!(d) != 0) {
            min = d;
        }
        i = i.wrapping_add(1);
    }

    if !r.is_null() {
        *r = jsval_number(min);
    }
    return S_OK;
}
unsafe extern "C" fn Math_pow(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut x: DOUBLE = 0.0;
    let mut y: DOUBLE = 0.0;
    let mut hres: HRESULT;

    if argc < 2 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), &mut x);
    if hres < 0 {
        return hres;
    }

    hres = to_number(ctx, *argv.offset(1 as isize), &mut y);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(pow(x, y));
    }
    S_OK
}
unsafe extern "C" fn Math_random(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: UINT = 0;
    if RtlGenRandom(&raw mut x as PVOID, ::core::mem::size_of::<UINT>() as ULONG) == 0 {
        return E_UNEXPECTED;
    }
    if !r.is_null() {
        *r = jsval_number(x as DOUBLE / UINT_MAX as DOUBLE);
    }
    S_OK
}
unsafe extern "C" fn Math_round(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: DOUBLE = 0.0;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), core::ptr::addr_of_mut!(x));
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(floor(x + 0.5));
    }
    return S_OK;
}
unsafe extern "C" fn Math_sin(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: DOUBLE = 0.0;
    let mut hres: HRESULT;
    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }
    hres = to_number(ctx, *argv.add(0 as usize), &mut x);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(sin(x));
    }
    S_OK
}
unsafe extern "C" fn Math_sqrt(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: DOUBLE = 0.0;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.offset(0 as isize), &mut x);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(sqrt(x));
    }
    return S_OK;
}
unsafe extern "C" fn Math_tan(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut x: ::core::ffi::c_double = 0.0;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_number(ctx, *argv.add(0 as usize), &mut x);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(tan(x));
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_math(ctx: *mut script_ctx_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut math: *mut jsdisp_t = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint;
    let mut hres: HRESULT;

    let constants: [(*const u16, DOUBLE); 8] = [
        (RUSTCONV_WSTR_4FD33DCDE470.as_ptr(), M_E),
        (RUSTCONV_WSTR_97316F3708D8.as_ptr(), M_LN10),
        (RUSTCONV_WSTR_69432E60987E.as_ptr(), M_LN2),
        (RUSTCONV_WSTR_BCD654FC8641.as_ptr(), M_LOG2E),
        (RUSTCONV_WSTR_19AAB522C8FD.as_ptr(), M_LOG10E),
        (RUSTCONV_WSTR_DA6E9A58284B.as_ptr(), M_PI),
        (RUSTCONV_WSTR_D8AF905E1033.as_ptr(), M_SQRT1_2),
        (RUSTCONV_WSTR_C8D33D6E4C2E.as_ptr(), M_SQRT2),
    ];

    math = calloc(1, (core::mem::size_of::<jsdisp_t>()) as _) as *mut jsdisp_t;
    if math.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = init_dispex_from_constr(math, ctx, &raw const Math_info, (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_constr);
    if hres < 0 {
        free(math as *mut ::core::ffi::c_void);
        return hres;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(constants) as usize {
        hres = jsdisp_define_data_property(
            math,
            constants[i as usize].0,
            0,
            jsval_number(constants[i as usize].1),
        );
        if hres < 0 {
            jsdisp_release(math);
            return hres;
        }
        i = i.wrapping_add(1);
    }

    *ret = math;
    S_OK
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Jacek Caban for CodeWeavers
//  * Copyright 2009 Piotr Caban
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
// #ifdef __REACTOS__
// #define _USE_MATH_DEFINES
// #include <wine/config.h>
// #include <wine/port.h>
// #endif
//
// #include <math.h>
// #include <limits.h>
//
// #include "jscript.h"
// #include "ntsecapi.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// /* ECMA-262 3rd Edition    15.8.2.12 */
// static HRESULT Math_abs(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double d;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &d);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(d < 0.0 ? -d : d);
//     return S_OK;
// }
//
// static HRESULT Math_acos(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(x < -1.0 || x > 1.0 ? NAN : acos(x));
//     return S_OK;
// }
//
// static HRESULT Math_asin(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(x < -1.0 || x > 1.0 ? NAN : asin(x));
//     return S_OK;
// }
//
// static HRESULT Math_atan(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(atan(x));
//     return S_OK;
// }
//
// static HRESULT Math_atan2(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x, y;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(argc<2) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &y);
//     if(FAILED(hres))
//         return hres;
//
//     hres = to_number(ctx, argv[1], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(atan2(y, x));
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.8.2.6 */
// static HRESULT Math_ceil(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(ceil(x));
//     return S_OK;
// }
//
// static HRESULT Math_cos(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(cos(x));
//     return S_OK;
// }
//
// static HRESULT Math_exp(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(exp(x));
//     return S_OK;
// }
//
// static HRESULT Math_floor(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(floor(x));
//     return S_OK;
// }
//
// static HRESULT Math_log(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(x < -0.0 ? NAN : log(x));
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.8.2.11 */
// static HRESULT Math_max(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     DOUBLE max, d;
//     DWORD i;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(-INFINITY);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &max);
//     if(FAILED(hres))
//         return hres;
//
//     for(i=1; i < argc; i++) {
//         hres = to_number(ctx, argv[i], &d);
//         if(FAILED(hres))
//             return hres;
//
//         if(d > max || isnan(d))
//             max = d;
//     }
//
//     if(r)
//         *r = jsval_number(max);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.8.2.12 */
// static HRESULT Math_min(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     DOUBLE min, d;
//     DWORD i;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(INFINITY);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &min);
//     if(FAILED(hres))
//         return hres;
//
//     for(i=1; i < argc; i++) {
//         hres = to_number(ctx, argv[i], &d);
//         if(FAILED(hres))
//             return hres;
//
//         if(d < min || isnan(d))
//             min = d;
//     }
//
//     if(r)
//         *r = jsval_number(min);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.8.2.13 */
// static HRESULT Math_pow(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x, y;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(argc < 2) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     hres = to_number(ctx, argv[1], &y);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(pow(x, y));
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.8.2.14 */
// static HRESULT Math_random(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     UINT x;
//
//     TRACE("\n");
//
//     if(!RtlGenRandom(&x, sizeof(x)))
//         return E_UNEXPECTED;
//
//     if(r)
//         *r = jsval_number((double)x/(double)UINT_MAX);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.8.2.15 */
// static HRESULT Math_round(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(floor(x+0.5));
//     return S_OK;
// }
//
// static HRESULT Math_sin(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(sin(x));
//     return S_OK;
// }
//
// static HRESULT Math_sqrt(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(sqrt(x));
//     return S_OK;
// }
//
// static HRESULT Math_tan(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double x;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     hres = to_number(ctx, argv[0], &x);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(tan(x));
//     return S_OK;
// }
//
// static const builtin_prop_t Math_props[] = {
//     {L"abs",      Math_abs,      PROPF_METHOD|1},
//     {L"acos",     Math_acos,     PROPF_METHOD|1},
//     {L"asin",     Math_asin,     PROPF_METHOD|1},
//     {L"atan",     Math_atan,     PROPF_METHOD|1},
//     {L"atan2",    Math_atan2,    PROPF_METHOD|2},
//     {L"ceil",     Math_ceil,     PROPF_METHOD|1},
//     {L"cos",      Math_cos,      PROPF_METHOD|1},
//     {L"exp",      Math_exp,      PROPF_METHOD|1},
//     {L"floor",    Math_floor,    PROPF_METHOD|1},
//     {L"log",      Math_log,      PROPF_METHOD|1},
//     {L"max",      Math_max,      PROPF_METHOD|2},
//     {L"min",      Math_min,      PROPF_METHOD|2},
//     {L"pow",      Math_pow,      PROPF_METHOD|2},
//     {L"random",   Math_random,   PROPF_METHOD},
//     {L"round",    Math_round,    PROPF_METHOD|1},
//     {L"sin",      Math_sin,      PROPF_METHOD|1},
//     {L"sqrt",     Math_sqrt,     PROPF_METHOD|1},
//     {L"tan",      Math_tan,      PROPF_METHOD|1}
// };
//
// static const builtin_info_t Math_info = {
//     .class = JSCLASS_MATH,    .props_cnt = ARRAY_SIZE(Math_props),
//     .props = Math_props,
// };
//
// HRESULT create_math(script_ctx_t *ctx, jsdisp_t **ret)
// {
//     jsdisp_t *math;
//     unsigned i;
//     HRESULT hres;
//
//     struct {
//         const WCHAR *name;
//         DOUBLE val;
//     }constants[] = {
//         {L"E",        M_E},        /* ECMA-262 3rd Edition    15.8.1.1 */
//         {L"LN10",     M_LN10},     /* ECMA-262 3rd Edition    15.8.1.2 */
//         {L"LN2",      M_LN2},      /* ECMA-262 3rd Edition    15.8.1.3 */
//         {L"LOG2E",    M_LOG2E},    /* ECMA-262 3rd Edition    15.8.1.4 */
//         {L"LOG10E",   M_LOG10E},   /* ECMA-262 3rd Edition    15.8.1.5 */
//         {L"PI",       M_PI},       /* ECMA-262 3rd Edition    15.8.1.6 */
//         {L"SQRT1_2",  M_SQRT1_2},  /* ECMA-262 3rd Edition    15.8.1.7 */
//         {L"SQRT2",    M_SQRT2},    /* ECMA-262 3rd Edition    15.8.1.8 */
//     };
//
//     math = calloc(1, sizeof(jsdisp_t));
//     if(!math)
//         return E_OUTOFMEMORY;
//
//     hres = init_dispex_from_constr(math, ctx, &Math_info, ctx->object_constr);
//     if(FAILED(hres)) {
//         free(math);
//         return hres;
//     }
//
//     for(i=0; i < ARRAY_SIZE(constants); i++) {
//         hres = jsdisp_define_data_property(math, constants[i].name, 0,
//                                            jsval_number(constants[i].val));
//         if(FAILED(hres)) {
//             jsdisp_release(math);
//             return hres;
//         }
//     }
//
//     *ret = math;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
