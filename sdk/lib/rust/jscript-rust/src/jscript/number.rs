// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_0284EAD1F777: [u16; 8] = [0x0028u16, 0x0065, 0x0025, 0x0063, 0x0025, 0x0064, 0x0029, 0x0000];
pub static RUSTCONV_WSTR_2EC0561DCE5B: [u16; 7] = [0x004Eu16, 0x0075, 0x006D, 0x0062, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_32434DC5B0F7: [u16; 2] = [0x002Cu16, 0x0000];
pub static RUSTCONV_WSTR_74E3E2012AD3: [u16; 5] = [0x0025u16, 0x002E, 0x0033, 0x0066, 0x0000];
pub static RUSTCONV_WSTR_C245AFF91259: [u16; 2] = [0x002Eu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_00E62D83CA0E: [u16; 12] = [
    0x0074u16, 0x006F, 0x0050, 0x0072, 0x0065, 0x0063, 0x0069, 0x0073, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2E44DA4CB508: [u16; 8] = [0x0074u16, 0x006F, 0x0046, 0x0069, 0x0078, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_2F8916E0AF2A: [u16; 15] = [
    0x0074u16, 0x006F, 0x004C, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x0053, 0x0074,
    0x0072, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_8DC34E6D02C8: [u16; 8] = [0x0076u16, 0x0061, 0x006C, 0x0075, 0x0065, 0x004F, 0x0066, 0x0000];
pub static RUSTCONV_C2R_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_C506D7FCBCF8: [u16; 14] = [
    0x0074u16, 0x006F, 0x0045, 0x0078, 0x0070, 0x006F, 0x006E, 0x0065, 0x006E, 0x0074,
    0x0069, 0x0061, 0x006C, 0x0000,
];

static mut Number_props: [builtin_prop_t; 6] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_C506D7FCBCF8.as_ptr() as *const WCHAR,
            invoke: Some(
                Number_toExponential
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
            name: RUSTCONV_C2R_WSTR_2E44DA4CB508.as_ptr() as *const WCHAR,
            invoke: Some(
                Number_toFixed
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
            name: RUSTCONV_C2R_WSTR_2F8916E0AF2A.as_ptr() as *const WCHAR,
            invoke: Some(
                Number_toLocaleString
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
            name: RUSTCONV_C2R_WSTR_00E62D83CA0E.as_ptr() as *const WCHAR,
            invoke: Some(
                Number_toPrecision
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
            name: RUSTCONV_C2R_WSTR_BA604A4F9B54.as_ptr() as *const WCHAR,
            invoke: Some(
                Number_toString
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
            name: RUSTCONV_C2R_WSTR_8DC34E6D02C8.as_ptr() as *const WCHAR,
            invoke: Some(
                Number_valueOf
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
    ]
};

static mut Number_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_NUMBER,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Number_props as *const builtin_prop_t,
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

static mut NumberInst_info: builtin_info_t = builtin_info_t {
    class: JSCLASS_NUMBER,
    call: None,
    props_cnt: 0,
    props: ::core::ptr::null::<builtin_prop_t>(),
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

#[repr(C)]
pub struct NumberInstance {
    pub dispex: jsdisp_t,
    pub value: DOUBLE,
}

pub type PNumberInstance = *mut NumberInstance;

pub const NUMBER_TOSTRING_BUF_SIZE: i32 = 64;

pub const NUMBER_DTOA_SIZE: i32 = 18;
unsafe extern "C" fn number_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut NumberInstance {
    (jsdisp as *mut u8).wrapping_sub(core::mem::offset_of!(NumberInstance, dispex)) as *mut NumberInstance
}
unsafe extern "C" fn numberval_this(vthis: jsval_t, ret: *mut DOUBLE) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    if is_number(vthis) != 0 {
        *ret = get_number(vthis) as DOUBLE;
    } else if is_object_instance(vthis) != 0
        && {
            jsdisp = to_jsdisp(get_object(vthis));
            !jsdisp.is_null()
        }
        && is_class(jsdisp, JSCLASS_NUMBER) != 0
    {
        *ret = (*number_from_jsdisp(jsdisp)).value;
    } else {
        return JS_E_NUMBER_EXPECTED;
    }
    S_OK
}
unsafe extern "C" fn number_to_str(d: f64, buf: *mut WCHAR, size: i32, dec_point: *mut i32) {
    let mut l: ULONGLONG;
    let mut i: i32;

    assert!(size >= 2 && size <= NUMBER_DTOA_SIZE && d >= 0 as f64);

    if d == 0 as f64 {
        *dec_point = 0;
    } else {
        *dec_point = floor(log10(d)) as i32;
    }
    l = (d * pow(10 as f64, (size - *dec_point - 1) as f64)) as ULONGLONG;

    if l % (10 as ULONGLONG) >= 5 as ULONGLONG {
        l = l / (10 as ULONGLONG) + 1 as ULONGLONG;
    } else {
        l /= 10 as ULONGLONG;
    }

    *buf.offset((size - 1) as isize) = 0 as WCHAR;
    i = size - 2;
    while i >= 0 {
        *buf.offset(i as isize) = ((b'0' as ULONGLONG) + l % (10 as ULONGLONG)) as WCHAR;
        l /= 10 as ULONGLONG;
        i -= 1;
    }

    if l != 0 {
        *dec_point += 1;
        memmove(
            buf.offset(1 as isize) as *mut core::ffi::c_void,
            buf as *const core::ffi::c_void,
            (size - 2) as usize,
        );
        *buf.offset(0 as isize) = ((b'0' as ULONGLONG) + l) as WCHAR;
    } else if *buf.offset(0 as isize) == '0' as WCHAR
        && *buf.offset(1 as isize) >= '1' as WCHAR
        && *buf.offset(1 as isize) <= '9' as WCHAR
    {
        *dec_point -= 1;
        memmove(
            buf as *mut core::ffi::c_void,
            buf.offset(1 as isize) as *const core::ffi::c_void,
            (size - 2) as usize,
        );
        *buf.offset((size - 2) as isize) = '0' as WCHAR;
    }
}
unsafe extern "C" fn number_to_fixed(mut val: f64, mut prec: i32) -> *mut jsstr_t {
    let mut buf: [WCHAR; (NUMBER_DTOA_SIZE as _)] = [0; (NUMBER_DTOA_SIZE as _)];
    let mut dec_point: i32 = 0;
    let mut size: i32 = 0;
    let mut buf_size: i32 = 0;
    let mut buf_pos: i32 = 0;
    let mut neg: BOOL = FALSE as BOOL;
    let mut ret: *mut jsstr_t = core::ptr::null_mut();
    let mut str: *mut WCHAR = core::ptr::null_mut();

    if val < 0 as f64 {
        neg = TRUE as BOOL;
        val = -val;
    }

    if val >= 1 as f64 {
        buf_size = (log10(val) + prec as f64 + 2 as f64) as i32;
    } else {
        buf_size = if prec != 0 {
            prec + 1 as i32
        } else {
            2 as i32
        };
    }
    if buf_size > NUMBER_DTOA_SIZE as i32 {
        buf_size = NUMBER_DTOA_SIZE as i32;
    }

    number_to_str(val, buf.as_mut_ptr(), buf_size, &raw mut dec_point);
    dec_point += 1;
    size = 0 as i32;
    if neg != 0 {
        size += 1;
    }
    if dec_point > 0 as i32 {
        size += dec_point;
    } else {
        size += 1;
    }
    if prec != 0 {
        size += prec + 1 as i32;
    }

    ret = jsstr_alloc_buf(size as u32, &raw mut str);
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    buf_pos = 0 as i32;
    size = buf_pos;
    if neg != 0 {
        *str.offset(size as isize) = '-' as WCHAR;
        size += 1;
    }
    if dec_point > 0 as i32 {
        while buf_pos < buf_size - 1 as i32 && dec_point != 0 {
            *str.offset(size as isize) = buf[buf_pos as usize];
            size += 1;
            buf_pos += 1;
            dec_point -= 1;
        }
    } else {
        *str.offset(size as isize) = '0' as WCHAR;
        size += 1;
    }
    while dec_point > 0 as i32 {
        *str.offset(size as isize) = '0' as WCHAR;
        size += 1;
        dec_point -= 1;
    }
    if prec != 0 {
        *str.offset(size as isize) = '.' as WCHAR;
        size += 1;

        while dec_point < 0 as i32 && prec != 0 {
            *str.offset(size as isize) = '0' as WCHAR;
            size += 1;
            dec_point += 1;
            prec -= 1;
        }
        while buf_pos < buf_size - 1 as i32 && prec != 0 {
            *str.offset(size as isize) = buf[buf_pos as usize];
            size += 1;
            buf_pos += 1;
            prec -= 1;
        }
        while prec != 0 {
            *str.offset(size as isize) = '0' as WCHAR;
            size += 1;
            prec -= 1;
        }
    }
    *str.offset(size as isize) = 0 as WCHAR;
    return ret;
}
unsafe extern "C" fn number_to_exponential(mut val: f64, mut prec: i32) -> *mut jsstr_t {
    let mut buf: [WCHAR; (NUMBER_DTOA_SIZE as _)] = [0; (NUMBER_DTOA_SIZE as _)];
    let mut pbuf: *mut WCHAR = core::ptr::null_mut();
    let mut dec_point: i32 = 0;
    let mut size: i32;
    let mut buf_size: i32;
    let mut exp_size: i32 = 1;
    let mut neg: BOOL = (FALSE) as BOOL;
    let mut ret: *mut jsstr_t;
    let mut str: *mut WCHAR = core::ptr::null_mut();

    if val < 0 as f64 {
        neg = (TRUE) as BOOL;
        val = -val;
    }

    buf_size = prec + 2;
    if buf_size < 2 || buf_size > NUMBER_DTOA_SIZE {
        buf_size = NUMBER_DTOA_SIZE;
    }
    number_to_str(val, buf.as_mut_ptr(), buf_size, &mut dec_point);
    buf_size -= 1;
    if prec == -1 {
        while buf_size > 1
            && buf[(buf_size - 1) as usize] == '0' as WCHAR
        {
            buf[(buf_size - 1) as usize] = 0;
            buf_size -= 1;
        }
    }

    size = 10;
    while dec_point >= size || dec_point <= -size {
        size *= 10;
        exp_size += 1;
    }

    if buf_size == 1 {
        size = buf_size + 2 + exp_size;
    } else if prec == -1 {
        size = buf_size + 3 + exp_size;
    } else {
        size = prec + 4 + exp_size;
    }
    if neg != 0 {
        size += 1;
    }

    ret = jsstr_alloc_buf(size as u32, &mut str as *mut *mut WCHAR);
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    size = 0;
    pbuf = buf.as_mut_ptr();
    if neg != 0 {
        *str.offset(size as isize) = '-' as WCHAR;
        size += 1;
    }
    *str.offset(size as isize) = *pbuf;
    pbuf = pbuf.offset(1);
    size += 1;
    if buf_size != 1 {
        *str.offset(size as isize) = '.' as WCHAR;
        size += 1;
        while *pbuf != 0 {
            *str.offset(size as isize) = *pbuf;
            pbuf = pbuf.offset(1);
            size += 1;
        }
        while prec > buf_size - 1 {
            *str.offset(size as isize) = '0' as WCHAR;
            size += 1;
            prec -= 1;
        }
    }
    *str.offset(size as isize) = 'e' as WCHAR;
    size += 1;
    if dec_point >= 0 {
        *str.offset(size as isize) = '+' as WCHAR;
        size += 1;
    } else {
        *str.offset(size as isize) = '-' as WCHAR;
        size += 1;
        dec_point = -dec_point;
    }
    size += exp_size;
    loop {
        size -= 1;
        *str.offset(size as isize) = ('0' as i32 + dec_point % 10) as WCHAR;
        dec_point /= 10;
        if !(dec_point > 0) {
            break;
        }
    }
    size += exp_size;
    *str.offset(size as isize) = 0;

    ret
}
unsafe extern "C" fn Number_toString(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut radix: INT = 10;
    let mut val: DOUBLE = 0.0;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = numberval_this(vthis, &raw mut val);
    if hres < 0 {
        return hres;
    }

    if argc != 0 && ((*ctx).version < SCRIPTLANGUAGEVERSION_ES5 || is_undefined(*argv.offset(0 as isize)) == 0) {
        hres = to_int32(ctx, *argv.offset(0 as isize), &raw mut radix);
        if hres < 0 {
            return hres;
        }

        if radix < 2 || radix > 36 {
            return JS_E_INVALIDARG;
        }
    }

    if radix == 10 || isfinite!(val) == 0 {
        hres = to_string(ctx, jsval_number(val), &raw mut str);
        if hres < 0 {
            return hres;
        }
    } else {
        let mut idx: INT = 0;
        let mut integ: DOUBLE = 0.0;
        let mut frac: DOUBLE = 0.0;
        let mut log_radix: DOUBLE = 0.0;
        let mut buf: [WCHAR; (NUMBER_TOSTRING_BUF_SIZE + 16) as usize] = [0; (NUMBER_TOSTRING_BUF_SIZE + 16) as usize];
        let mut exp: BOOL = (FALSE) as BOOL;

        if val < 0.0 {
            val = -val;
            buf[idx as usize] = '-' as WCHAR;
            idx += 1;
        }

        while 1 != 0 {
            integ = floor(val);
            frac = val - integ;

            if integ == 0.0 {
                buf[idx as usize] = '0' as WCHAR;
                idx += 1;
            }
            while integ >= 1.0 && idx < NUMBER_TOSTRING_BUF_SIZE {
                buf[idx as usize] = fmod(integ, radix as DOUBLE) as WCHAR;
                if buf[idx as usize] < 10 {
                    buf[idx as usize] += '0' as WCHAR;
                } else {
                    buf[idx as usize] += ('a' as WCHAR) - 10;
                }
                integ /= radix as DOUBLE;
                idx += 1;
            }

            if idx < NUMBER_TOSTRING_BUF_SIZE {
                let mut beg: INT = if buf[(0) as usize] == '-' as WCHAR { 1 } else { 0 };
                let mut end: INT = idx - 1;
                let mut wch: WCHAR = 0;

                while end > beg {
                    wch = buf[beg as usize];
                    buf[beg as usize] = buf[end as usize];
                    beg += 1;
                    buf[end as usize] = wch;
                    end -= 1;
                }
            }

            if idx != NUMBER_TOSTRING_BUF_SIZE {
                buf[idx as usize] = '.' as WCHAR;
                idx += 1;
            }

            while frac > 0.0 && idx < NUMBER_TOSTRING_BUF_SIZE {
                frac *= radix as DOUBLE;
                buf[idx as usize] = fmod(frac, radix as DOUBLE) as WCHAR;
                frac -= buf[idx as usize] as DOUBLE;
                if buf[idx as usize] < 10 {
                    buf[idx as usize] += '0' as WCHAR;
                } else {
                    buf[idx as usize] += ('a' as WCHAR) - 10;
                }
                idx += 1;
            }

            if idx == NUMBER_TOSTRING_BUF_SIZE && exp == 0 {
                exp = (TRUE) as BOOL;
                idx = if buf[(0) as usize] == '-' as WCHAR { 1 } else { 0 };
                log_radix = floor(log(val) / log(radix as DOUBLE));
                val *= pow(radix as DOUBLE, -log_radix);
                continue;
            }

            break;
        }

        while buf[(idx - 1) as usize] == '0' as WCHAR {
            idx -= 1;
        }
        if buf[(idx - 1) as usize] == '.' as WCHAR {
            idx -= 1;
        }

        if exp != 0 {
            if log_radix == 0.0 {
                buf[idx as usize] = 0;
            } else {
                let mut ch: WCHAR = 0;

                if log_radix < 0.0 {
                    log_radix = -log_radix;
                    ch = '-' as WCHAR;
                } else {
                    ch = '+' as WCHAR;
                }
                swprintf(buf.as_mut_ptr().offset(idx as isize), (ARRAY_SIZE!(buf) - ((idx as usize)) as u32) as _, RUSTCONV_WSTR_0284EAD1F777.as_ptr(), ch as INT, log_radix as INT);
            }
        } else {
            buf[idx as usize] = '\0' as WCHAR;
        }

        str = jsstr_alloc(buf.as_ptr());
        if str.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    if !r.is_null() {
        *r = jsval_string(str);
    } else {
        jsstr_release(str);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn localize_number(
    ctx: *mut script_ctx_t,
    val: DOUBLE,
    new_format: BOOL,
    ret: *mut *mut jsstr_t,
) -> HRESULT {
    let mut buf: [WCHAR; 316] = [0; 316];
    let mut decimal: [WCHAR; 8] = [0; 8];
    let mut thousands: [WCHAR; 8] = [0; 8];
    let mut numstr: *mut WCHAR = core::ptr::null_mut();
    let mut format: *mut NUMBERFMTW = core::ptr::null_mut();
    let mut format_buf: NUMBERFMTW = core::mem::zeroed();
    let lcid: LCID = (*ctx).lcid;
    let mut convlen: core::ffi::c_uint = 0;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut len: core::ffi::c_int = 0;

    if isfinite!(val) == 0 {
        return to_string(ctx, jsval_number(val as core::ffi::c_double), ret);
    }

    len = swprintf(
        buf.as_mut_ptr(),
        ARRAY_SIZE!(buf) as usize,
        RUSTCONV_WSTR_74E3E2012AD3.as_ptr(),
        val,
    );

    if new_format != 0 {
        let mut grouping: [WCHAR; 10] = [0; 10];

        format = core::ptr::addr_of_mut!(format_buf);
        (*format).NumDigits = 3 as UINT;
        loop {
            len -= 1;
            if buf[len as usize] != '0' as WCHAR {
                break;
            }
            (*format).NumDigits = (*format).NumDigits.wrapping_sub(1);
        }

        grouping[2 as usize] = '\0' as WCHAR;
        if GetLocaleInfoW(
            lcid,
            LOCALE_SGROUPING as LCTYPE,
            grouping.as_mut_ptr() as LPWSTR,
            ARRAY_SIZE!(grouping) as core::ffi::c_int,
        ) == 0
        {
            (*format).Grouping = 3 as UINT;
        } else {
            (*format).Grouping = (if grouping[2 as usize] as core::ffi::c_int
                == '2' as core::ffi::c_int
            {
                32 as core::ffi::c_int
            } else {
                grouping[0 as usize] as core::ffi::c_int
                    - '0' as core::ffi::c_int
            }) as UINT;
        }

        if GetLocaleInfoW(
            lcid,
            (LOCALE_ILZERO | LOCALE_RETURN_NUMBER) as LCTYPE,
            core::ptr::addr_of_mut!((*format).LeadingZero) as LPWSTR,
            2 as core::ffi::c_int,
        ) == 0
        {
            (*format).LeadingZero = 0 as UINT;
        }
        if GetLocaleInfoW(
            lcid,
            (LOCALE_INEGNUMBER | LOCALE_RETURN_NUMBER) as LCTYPE,
            core::ptr::addr_of_mut!((*format).NegativeOrder) as LPWSTR,
            2 as core::ffi::c_int,
        ) == 0
        {
            (*format).NegativeOrder = 1 as UINT;
        }

        (*format).lpDecimalSep = decimal.as_mut_ptr();
        if GetLocaleInfoW(
            lcid,
            LOCALE_SDECIMAL as LCTYPE,
            decimal.as_mut_ptr() as LPWSTR,
            ARRAY_SIZE!(decimal) as core::ffi::c_int,
        ) == 0
        {
            wcscpy(decimal.as_mut_ptr(), RUSTCONV_WSTR_C245AFF91259.as_ptr());
        }

        (*format).lpThousandSep = thousands.as_mut_ptr();
        if GetLocaleInfoW(
            lcid,
            LOCALE_STHOUSAND as LCTYPE,
            thousands.as_mut_ptr() as LPWSTR,
            ARRAY_SIZE!(thousands) as core::ffi::c_int,
        ) == 0
        {
            wcscpy(thousands.as_mut_ptr(), RUSTCONV_WSTR_32434DC5B0F7.as_ptr());
        }
    }

    convlen = GetNumberFormatW(
        lcid,
        0 as DWORD,
        buf.as_mut_ptr() as LPCWSTR,
        format,
        core::ptr::null_mut(),
        0 as core::ffi::c_int,
    ) as core::ffi::c_uint;
    if convlen == 0 {
        return E_OUTOFMEMORY;
    }
    str = jsstr_alloc_buf(
        convlen.wrapping_sub(1 as core::ffi::c_uint),
        core::ptr::addr_of_mut!(numstr),
    );
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    if GetNumberFormatW(
        lcid,
        0 as DWORD,
        buf.as_mut_ptr() as LPCWSTR,
        format,
        numstr as LPWSTR,
        convlen as core::ffi::c_int,
    ) == 0
    {
        jsstr_release(str);
        return E_OUTOFMEMORY;
    }

    *ret = str;
    S_OK
}
unsafe extern "C" fn Number_toLocaleString(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    let mut val: DOUBLE = 0.0;

    hres = numberval_this(vthis, &mut val);
    if hres < 0 {
        if hres == JS_E_NUMBER_EXPECTED && (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 {
            return throw_error(ctx, JS_E_WRONG_THIS, RUSTCONV_WSTR_2EC0561DCE5B.as_ptr());
        }
        return hres;
    }

    if !r.is_null() {
        hres = localize_number(ctx, val, ((*ctx).version >= SCRIPTLANGUAGEVERSION_ES5) as BOOL, &mut str);
        if hres < 0 {
            return hres;
        }
        *r = jsval_string(str);
    }
    S_OK
}
unsafe extern "C" fn Number_toFixed(mut ctx: *mut script_ctx_t, mut vthis: jsval_t, mut flags: WORD, mut argc: ::core::ffi::c_uint, mut argv: *mut jsval_t, mut r: *mut jsval_t) -> HRESULT {
    let mut val: DOUBLE = 0.0;
    let mut prec: INT = 0;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = numberval_this(vthis, &raw mut val);
    if hres < 0 {
        return hres;
    }

    if argc != 0 {
        hres = to_int32(ctx, *argv.offset(0 as isize), &raw mut prec);
        if hres < 0 {
            return hres;
        }

        if prec < 0 || prec > 20 {
            return JS_E_FRACTION_DIGITS_OUT_OF_RANGE;
        }
    }

    if (isfinite!(val) == 0) {
        hres = to_string(ctx, jsval_number(val), &raw mut str);
        if hres < 0 {
            return hres;
        }
    } else {
        str = number_to_fixed(val, prec);
        if str.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    if !r.is_null() {
        *r = jsval_string(str);
    } else {
        jsstr_release(str);
    }
    return S_OK;
}
unsafe extern "C" fn Number_toExponential(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut val: DOUBLE = 0.0;
    let mut prec: INT = 0;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = numberval_this(vthis, &mut val);
    if hres < 0 {
        return hres;
    }

    if argc != 0 {
        hres = to_int32(ctx, *argv.add(0 as usize), &mut prec);
        if hres < 0 {
            return hres;
        }

        if prec < 0 || prec > 20 {
            return JS_E_FRACTION_DIGITS_OUT_OF_RANGE;
        }
    }

    if (isfinite!(val) == 0) {
        hres = to_string(ctx, jsval_number(val), &mut str);
        if hres < 0 {
            return hres;
        }
    } else {
        if prec == 0 {
            prec -= 1;
        }
        str = number_to_exponential(val, prec);
        if str.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    if !r.is_null() {
        *r = jsval_string(str);
    } else {
        jsstr_release(str);
    }
    return S_OK;
}
unsafe extern "C" fn Number_toPrecision(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut prec: INT = 0;
    let mut size: INT;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut val: DOUBLE = 0.0;
    let mut hres: HRESULT;

    hres = numberval_this(vthis, &raw mut val);
    if hres < 0 {
        return hres;
    }

    if argc != 0 && ((*ctx).version < 2 || is_undefined(*argv.offset(0 as isize)) == 0) {
        hres = to_int32(ctx, *argv.offset(0 as isize), &raw mut prec);
        if hres < 0 {
            return hres;
        }

        if prec < 1 || prec > 21 {
            return JS_E_PRECISION_OUT_OF_RANGE;
        }
    }

    if isfinite!(val) == 0 || prec == 0 {
        hres = to_string(ctx, jsval_number(val), &raw mut str);
        if hres < 0 {
            return hres;
        }
    } else {
        if val != 0.0 {
            size = (floor(log10(if val > 0.0 { val } else { -val })) + 1.0) as INT;
        } else {
            size = 1;
        }

        if size > prec {
            str = number_to_exponential(val, prec - 1);
        } else {
            str = number_to_fixed(val, prec - size);
        }
        if str.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    if !r.is_null() {
        *r = jsval_string(str);
    } else {
        jsstr_release(str);
    }
    return S_OK;
}
unsafe extern "C" fn Number_valueOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut val: DOUBLE = 0.;
    hres = numberval_this(vthis, &raw mut val);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(val);
    }
    return S_OK;
}
unsafe extern "C" fn NumberConstr_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut n: f64 = 0.0;
    let mut hres: HRESULT;

    match (flags as core::ffi::c_int) as u32 {
        INVOKE_FUNC => {
            if argc == 0 {
                if !r.is_null() {
                    *r = jsval_number(0.0);
                }
                return S_OK;
            }

            hres = to_number(ctx, *argv.offset(0 as isize), &raw mut n);
            if hres < 0 {
                return hres;
            }

            if !r.is_null() {
                *r = jsval_number(n);
            }
        }

        DISPATCH_CONSTRUCT => {
            let mut obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();

            if argc != 0 {
                hres = to_number(ctx, *argv.offset(0 as isize), &raw mut n);
                if hres < 0 {
                    return hres;
                }
            } else {
                n = 0.0;
            }

            if !r.is_null() {
                hres = create_number(ctx, n, &raw mut obj);
                if hres < 0 {
                    return hres;
                }
                *r = jsval_obj(obj);
            }
        }

        _ => {
            FIXME!("unimplemented flags %x\n", flags as core::ffi::c_int);
            return E_NOTIMPL;
        }
    }

    S_OK
}
unsafe extern "C" fn alloc_number(
    ctx: *mut script_ctx_t,
    object_prototype: *mut jsdisp_t,
    ret: *mut *mut NumberInstance,
) -> HRESULT {
    let mut number: *mut NumberInstance = core::ptr::null_mut::<NumberInstance>();
    let mut hres: HRESULT = 0;
    number = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<NumberInstance>() as size_t) as _,
    ) as *mut NumberInstance;
    if number.is_null() {
        return E_OUTOFMEMORY;
    }
    if !object_prototype.is_null() {
        hres = init_dispex(
            core::ptr::addr_of_mut!((*number).dispex),
            ctx,
            core::ptr::addr_of!(Number_info),
            object_prototype,
        );
    } else {
        hres = init_dispex_from_constr(
            core::ptr::addr_of_mut!((*number).dispex),
            ctx,
            core::ptr::addr_of!(NumberInst_info),
            (*ctx).__bindgen_anon_1.__bindgen_anon_1.number_constr,
        );
    }
    if hres < (0 as HRESULT) {
        free(number as *mut core::ffi::c_void);
        return hres;
    }
    *ret = number;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_number_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut number: *mut NumberInstance = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = alloc_number(ctx, object_prototype, &raw mut number);
    if hres < 0 {
        return hres;
    }

    (*number).value = 0.0;
    hres = create_builtin_constructor(
        ctx,
        Some(NumberConstr_value),
        RUSTCONV_WSTR_2EC0561DCE5B.as_ptr(),
        core::ptr::null_mut(),
        PROPF_CONSTR | 1,
        &raw mut (*number).dispex,
        ret,
    );

    jsdisp_release(&raw mut (*number).dispex);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn create_number(ctx: *mut script_ctx_t, value: ::core::ffi::c_double, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut number: *mut NumberInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_number(ctx, core::ptr::null_mut(), &raw mut number);
    if hres < 0 {
        return hres;
    }

    (*number).value = value;

    *ret = core::ptr::addr_of_mut!((*number).dispex);
    return S_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Jacek Caban for CodeWeavers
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
// #include <wine/config.h>
// #include <wine/port.h>
// #endif
//
// #include <math.h>
// #include <locale.h>
// #include <assert.h>
//
// #include "jscript.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct {
//     jsdisp_t dispex;
//
//     double value;
// } NumberInstance;
//
// #define NUMBER_TOSTRING_BUF_SIZE 64
// #define NUMBER_DTOA_SIZE 18
//
// static inline NumberInstance *number_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, NumberInstance, dispex);
// }
//
// static inline HRESULT numberval_this(jsval_t vthis, DOUBLE *ret)
// {
//     jsdisp_t *jsdisp;
//     if(is_number(vthis))
//         *ret = get_number(vthis);
//     else if(is_object_instance(vthis) && (jsdisp = to_jsdisp(get_object(vthis))) && is_class(jsdisp, JSCLASS_NUMBER))
//         *ret = number_from_jsdisp(jsdisp)->value;
//     else
//         return JS_E_NUMBER_EXPECTED;
//     return S_OK;
// }
//
// static inline void number_to_str(double d, WCHAR *buf, int size, int *dec_point)
// {
//     ULONGLONG l;
//     int i;
//
//     /* TODO: this function should print doubles with bigger precision */
//     assert(size>=2 && size<=NUMBER_DTOA_SIZE && d>=0);
//
//     if(d == 0)
//         *dec_point = 0;
//     else
//         *dec_point = floor(log10(d));
//     l = d*pow(10, size-*dec_point-1);
//
//     if(l%10 >= 5)
//         l = l/10+1;
//     else
//         l /= 10;
//
//     buf[size-1] = 0;
//     for(i=size-2; i>=0; i--) {
//         buf[i] = '0'+l%10;
//         l /= 10;
//     }
//
//     /* log10 was wrong by 1 or rounding changed number of digits */
//     if(l) {
//         (*dec_point)++;
//         memmove(buf+1, buf, size-2);
//         buf[0] = '0'+l;
//     }else if(buf[0]=='0' && buf[1]>='1' && buf[1]<='9') {
//         (*dec_point)--;
//         memmove(buf, buf+1, size-2);
//         buf[size-2] = '0';
//     }
// }
//
// static inline jsstr_t *number_to_fixed(double val, int prec)
// {
//     WCHAR buf[NUMBER_DTOA_SIZE];
//     int dec_point, size, buf_size, buf_pos;
//     BOOL neg = FALSE;
//     jsstr_t *ret;
//     WCHAR *str;
//
//     TRACE("%lf %d\n", val, prec);
//
//     if(val < 0) {
//         neg = TRUE;
//         val = -val;
//     }
//
//     if(val >= 1)
//         buf_size = log10(val)+prec+2;
//     else
//         buf_size = prec ? prec+1 : 2;
//     if(buf_size > NUMBER_DTOA_SIZE)
//         buf_size = NUMBER_DTOA_SIZE;
//
//     number_to_str(val, buf, buf_size, &dec_point);
//     dec_point++;
//     size = 0;
//     if(neg)
//         size++;
//     if(dec_point > 0)
//         size += dec_point;
//     else
//         size++;
//     if(prec)
//         size += prec+1;
//
//     ret = jsstr_alloc_buf(size, &str);
//     if(!ret)
//         return NULL;
//
//     size = buf_pos = 0;
//     if(neg)
//         str[size++] = '-';
//     if(dec_point > 0) {
//         for(;buf_pos<buf_size-1 && dec_point; dec_point--)
//             str[size++] = buf[buf_pos++];
//     }else {
//         str[size++] = '0';
//     }
//     for(; dec_point>0; dec_point--)
//         str[size++] = '0';
//     if(prec) {
//         str[size++] = '.';
//
//         for(; dec_point<0 && prec; dec_point++, prec--)
//             str[size++] = '0';
//         for(; buf_pos<buf_size-1 && prec; prec--)
//             str[size++] = buf[buf_pos++];
//         for(; prec; prec--) {
//             str[size++] = '0';
//         }
//     }
//     str[size++] = 0;
//     return ret;
// }
//
// static inline jsstr_t *number_to_exponential(double val, int prec)
// {
//     WCHAR buf[NUMBER_DTOA_SIZE], *pbuf;
//     int dec_point, size, buf_size, exp_size = 1;
//     BOOL neg = FALSE;
//     jsstr_t *ret;
//     WCHAR *str;
//
//     if(val < 0) {
//         neg = TRUE;
//         val = -val;
//     }
//
//     buf_size = prec+2;
//     if(buf_size<2 || buf_size>NUMBER_DTOA_SIZE)
//         buf_size = NUMBER_DTOA_SIZE;
//     number_to_str(val, buf, buf_size, &dec_point);
//     buf_size--;
//     if(prec == -1)
//         for(; buf_size>1 && buf[buf_size-1]=='0'; buf_size--)
//             buf[buf_size-1] = 0;
//
//     size = 10;
//     while(dec_point>=size || dec_point<=-size) {
//         size *= 10;
//         exp_size++;
//     }
//
//     if(buf_size == 1)
//         size = buf_size+2+exp_size; /* 2 = strlen(e+) */
//     else if(prec == -1)
//         size = buf_size+3+exp_size; /* 3 = strlen(.e+) */
//     else
//         size = prec+4+exp_size; /* 4 = strlen(0.e+) */
//     if(neg)
//         size++;
//
//     ret = jsstr_alloc_buf(size, &str);
//     if(!ret)
//         return NULL;
//
//     size = 0;
//     pbuf = buf;
//     if(neg)
//         str[size++] = '-';
//     str[size++] = *pbuf++;
//     if(buf_size != 1) {
//         str[size++] = '.';
//         while(*pbuf)
//             str[size++] = *pbuf++;
//         for(; prec>buf_size-1; prec--)
//             str[size++] = '0';
//     }
//     str[size++] = 'e';
//     if(dec_point >= 0) {
//         str[size++] = '+';
//     }else {
//         str[size++] = '-';
//         dec_point = -dec_point;
//     }
//     size += exp_size;
//     do {
//         str[--size] = '0'+dec_point%10;
//         dec_point /= 10;
//     }while(dec_point>0);
//     size += exp_size;
//     str[size] = 0;
//
//     return ret;
// }
//
// /* ECMA-262 3rd Edition    15.7.4.2 */
// static HRESULT Number_toString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     INT radix = 10;
//     DOUBLE val;
//     jsstr_t *str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = numberval_this(vthis, &val);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc && (ctx->version < SCRIPTLANGUAGEVERSION_ES5 || !is_undefined(argv[0]))) {
//         hres = to_int32(ctx, argv[0], &radix);
//         if(FAILED(hres))
//             return hres;
//
//         if(radix < 2 || radix > 36)
//             return JS_E_INVALIDARG;
//     }
//
//     if(radix==10 || !isfinite(val)) {
//         hres = to_string(ctx, jsval_number(val), &str);
//         if(FAILED(hres))
//             return hres;
//     }else {
//         INT idx = 0;
//         DOUBLE integ, frac, log_radix = 0;
//         WCHAR buf[NUMBER_TOSTRING_BUF_SIZE+16];
//         BOOL exp = FALSE;
//
//         if(val<0) {
//             val = -val;
//             buf[idx++] = '-';
//         }
//
//         while(1) {
//             integ = floor(val);
//             frac = val-integ;
//
//             if(integ == 0)
//                 buf[idx++] = '0';
//             while(integ>=1 && idx<NUMBER_TOSTRING_BUF_SIZE) {
//                 buf[idx] = fmod(integ, radix);
//                 if(buf[idx]<10) buf[idx] += '0';
//                 else buf[idx] += 'a'-10;
//                 integ /= radix;
//                 idx++;
//             }
//
//             if(idx<NUMBER_TOSTRING_BUF_SIZE) {
//                 INT beg = buf[0]=='-'?1:0;
//                 INT end = idx-1;
//                 WCHAR wch;
//
//                 while(end > beg) {
//                     wch = buf[beg];
//                     buf[beg++] = buf[end];
//                     buf[end--] = wch;
//                 }
//             }
//
//             if(idx != NUMBER_TOSTRING_BUF_SIZE) buf[idx++] = '.';
//
//             while(frac>0 && idx<NUMBER_TOSTRING_BUF_SIZE) {
//                 frac *= radix;
//                 buf[idx] = fmod(frac, radix);
//                 frac -= buf[idx];
//                 if(buf[idx]<10) buf[idx] += '0';
//                 else buf[idx] += 'a'-10;
//                 idx++;
//             }
//
//             if(idx==NUMBER_TOSTRING_BUF_SIZE && !exp) {
//                 exp = TRUE;
//                 idx = (buf[0]=='-') ? 1 : 0;
//                 log_radix = floor(log(val)/log(radix));
//                 val *= pow(radix, -log_radix);
//                 continue;
//             }
//
//             break;
//         }
//
//         while(buf[idx-1] == '0') idx--;
//         if(buf[idx-1] == '.') idx--;
//
//         if(exp) {
//             if(log_radix==0)
//                 buf[idx] = 0;
//             else {
//                 WCHAR ch;
//
//                 if(log_radix<0) {
//                     log_radix = -log_radix;
//                     ch = '-';
//                 }
//                 else ch = '+';
//                 swprintf(&buf[idx], ARRAY_SIZE(buf) - idx, L"(e%c%d)", ch, (int)log_radix);
//             }
//         }
//         else buf[idx] = '\0';
//
//         str = jsstr_alloc(buf);
//         if(!str)
//             return E_OUTOFMEMORY;
//     }
//
//     if(r)
//         *r = jsval_string(str);
//     else
//         jsstr_release(str);
//     return S_OK;
// }
//
// HRESULT localize_number(script_ctx_t *ctx, DOUBLE val, BOOL new_format, jsstr_t **ret)
// {
//     WCHAR buf[316], decimal[8], thousands[8], *numstr;
//     NUMBERFMTW *format = NULL, format_buf;
//     LCID lcid = ctx->lcid;
// #ifndef __REACTOS__
//     _locale_t locale;
// #endif
//     unsigned convlen;
//     jsstr_t *str;
//     int len;
//
//     /* FIXME: Localize this */
//     if(!isfinite(val))
//         return to_string(ctx, jsval_number(val), ret);
//
//     /* Native never uses an exponent, even if the number is very large, it will in fact
//        return all the digits (with thousands separators). jscript.dll uses two digits for
//        fraction even if they are zero (likely default numDigits) and always returns them,
//        while mshtml's jscript uses 3 digits and trims trailing zeros (on same locale).
//        This is even for very small numbers, such as 0.0000999, which will simply be 0. */
// #ifdef __REACTOS__ /* FIXME: Inspect */
//     len = swprintf(buf, ARRAY_SIZE(buf), L"%.3f", val);
// #else
//     if(!(locale = _create_locale(LC_ALL, "C")))
//         return E_OUTOFMEMORY;
//     len = _swprintf_l(buf, ARRAY_SIZE(buf), L"%.3f", locale, val);
//     _free_locale(locale);
// #endif
//
//     if(new_format) {
//         WCHAR grouping[10];
//
//         format = &format_buf;
//         format->NumDigits = 3;
//         while(buf[--len] == '0')
//             format->NumDigits--;
//
//         /* same logic as VarFormatNumber */
//         grouping[2] = '\0';
//         if(!GetLocaleInfoW(lcid, LOCALE_SGROUPING, grouping, ARRAY_SIZE(grouping)))
//             format->Grouping = 3;
//         else
//             format->Grouping = (grouping[2] == '2' ? 32 : grouping[0] - '0');
//
//         if(!GetLocaleInfoW(lcid, LOCALE_ILZERO | LOCALE_RETURN_NUMBER, (WCHAR*)&format->LeadingZero, 2))
//             format->LeadingZero = 0;
//         if(!GetLocaleInfoW(lcid, LOCALE_INEGNUMBER | LOCALE_RETURN_NUMBER, (WCHAR*)&format->NegativeOrder, 2))
//             format->NegativeOrder = 1;
//         format->lpDecimalSep = decimal;
//         if(!GetLocaleInfoW(lcid, LOCALE_SDECIMAL, decimal, ARRAY_SIZE(decimal)))
//             wcscpy(decimal, L".");
//         format->lpThousandSep = thousands;
//         if(!GetLocaleInfoW(lcid, LOCALE_STHOUSAND, thousands, ARRAY_SIZE(thousands)))
//             wcscpy(thousands, L",");
//     }
//
//     if(!(convlen = GetNumberFormatW(lcid, 0, buf, format, NULL, 0)) ||
//        !(str = jsstr_alloc_buf(convlen - 1, &numstr)))
//         return E_OUTOFMEMORY;
//
//     if(!GetNumberFormatW(lcid, 0, buf, format, numstr, convlen)) {
//         jsstr_release(str);
//         return E_OUTOFMEMORY;
//     }
//
//     *ret = str;
//     return S_OK;
// }
//
// static HRESULT Number_toLocaleString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsstr_t *str;
//     HRESULT hres;
//     DOUBLE val;
//
//     TRACE("\n");
//
//     hres = numberval_this(vthis, &val);
//     if(FAILED(hres)) {
//         if(hres == JS_E_NUMBER_EXPECTED && ctx->version >= SCRIPTLANGUAGEVERSION_ES5)
//             return throw_error(ctx, JS_E_WRONG_THIS, L"Number");
//         return hres;
//     }
//
//     if(r) {
//         hres = localize_number(ctx, val, ctx->version >= SCRIPTLANGUAGEVERSION_ES5, &str);
//         if(FAILED(hres))
//             return hres;
//         *r = jsval_string(str);
//     }
//     return S_OK;
// }
//
// static HRESULT Number_toFixed(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     DOUBLE val;
//     INT prec = 0;
//     jsstr_t *str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = numberval_this(vthis, &val);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc) {
//         hres = to_int32(ctx, argv[0], &prec);
//         if(FAILED(hres))
//             return hres;
//
//         if(prec < 0 || prec > 20)
//             return JS_E_FRACTION_DIGITS_OUT_OF_RANGE;
//     }
//
//     if(!isfinite(val)) {
//         hres = to_string(ctx, jsval_number(val), &str);
//         if(FAILED(hres))
//             return hres;
//     }else {
//         str = number_to_fixed(val, prec);
//         if(!str)
//             return E_OUTOFMEMORY;
//     }
//
//     if(r)
//         *r = jsval_string(str);
//     else
//         jsstr_release(str);
//     return S_OK;
// }
//
// static HRESULT Number_toExponential(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     DOUBLE val;
//     INT prec = 0;
//     jsstr_t *str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = numberval_this(vthis, &val);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc) {
//         hres = to_int32(ctx, argv[0], &prec);
//         if(FAILED(hres))
//             return hres;
//
//         if(prec < 0 || prec > 20)
//             return JS_E_FRACTION_DIGITS_OUT_OF_RANGE;
//     }
//
//     if(!isfinite(val)) {
//         hres = to_string(ctx, jsval_number(val), &str);
//         if(FAILED(hres))
//             return hres;
//     }else {
//         if(!prec)
//             prec--;
//         str = number_to_exponential(val, prec);
//         if(!str)
//             return E_OUTOFMEMORY;
//     }
//
//     if(r)
//         *r = jsval_string(str);
//     else
//         jsstr_release(str);
//     return S_OK;
// }
//
// static HRESULT Number_toPrecision(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     INT prec = 0, size;
//     jsstr_t *str;
//     DOUBLE val;
//     HRESULT hres;
//
//     hres = numberval_this(vthis, &val);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc && (ctx->version < 2 || !is_undefined(argv[0]))) {
//         hres = to_int32(ctx, argv[0], &prec);
//         if(FAILED(hres))
//             return hres;
//
//         if(prec<1 || prec>21)
//             return JS_E_PRECISION_OUT_OF_RANGE;
//     }
//
//     if(!isfinite(val) || !prec) {
//         hres = to_string(ctx, jsval_number(val), &str);
//         if(FAILED(hres))
//             return hres;
//     }else {
//         if(val != 0)
//             size = floor(log10(val>0 ? val : -val)) + 1;
//         else
//             size = 1;
//
//         if(size > prec)
//             str = number_to_exponential(val, prec-1);
//         else
//             str = number_to_fixed(val, prec-size);
//         if(!str)
//             return E_OUTOFMEMORY;
//     }
//
//     if(r)
//         *r = jsval_string(str);
//     else
//         jsstr_release(str);
//     return S_OK;
// }
//
// static HRESULT Number_valueOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     HRESULT hres;
//     DOUBLE val;
//
//     TRACE("\n");
//
//     hres = numberval_this(vthis, &val);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(val);
//     return S_OK;
// }
//
// static const builtin_prop_t Number_props[] = {
//     {L"toExponential",       Number_toExponential,         PROPF_METHOD|1},
//     {L"toFixed",             Number_toFixed,               PROPF_METHOD},
//     {L"toLocaleString",      Number_toLocaleString,        PROPF_METHOD},
//     {L"toPrecision",         Number_toPrecision,           PROPF_METHOD|1},
//     {L"toString",            Number_toString,              PROPF_METHOD|1},
//     {L"valueOf",             Number_valueOf,               PROPF_METHOD}
// };
//
// static const builtin_info_t Number_info = {
//     .class     = JSCLASS_NUMBER,
//     .props_cnt = ARRAY_SIZE(Number_props),
//     .props     = Number_props,
// };
//
// static const builtin_info_t NumberInst_info = {
//     .class = JSCLASS_NUMBER,
// };
//
// static HRESULT NumberConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     double n;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case INVOKE_FUNC:
//         if(!argc) {
//             if(r)
//                 *r = jsval_number(0);
//             return S_OK;
//         }
//
//         hres = to_number(ctx, argv[0], &n);
//         if(FAILED(hres))
//             return hres;
//
//         if(r)
//             *r = jsval_number(n);
//         break;
//
//     case DISPATCH_CONSTRUCT: {
//         jsdisp_t *obj;
//
//         if(argc) {
//             hres = to_number(ctx, argv[0], &n);
//             if(FAILED(hres))
//                 return hres;
//         }else {
//             n = 0;
//         }
//
//         if(r) {
//             hres = create_number(ctx, n, &obj);
//             if(FAILED(hres))
//                 return hres;
//             *r = jsval_obj(obj);
//         }
//         break;
//     }
//     default:
//         FIXME("unimplemented flags %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static HRESULT alloc_number(script_ctx_t *ctx, jsdisp_t *object_prototype, NumberInstance **ret)
// {
//     NumberInstance *number;
//     HRESULT hres;
//
//     number = calloc(1, sizeof(NumberInstance));
//     if(!number)
//         return E_OUTOFMEMORY;
//
//     if(object_prototype)
//         hres = init_dispex(&number->dispex, ctx, &Number_info, object_prototype);
//     else
//         hres = init_dispex_from_constr(&number->dispex, ctx, &NumberInst_info, ctx->number_constr);
//     if(FAILED(hres)) {
//         free(number);
//         return hres;
//     }
//
//     *ret = number;
//     return S_OK;
// }
//
// HRESULT create_number_constr(script_ctx_t *ctx, jsdisp_t *object_prototype, jsdisp_t **ret)
// {
//     NumberInstance *number;
//     HRESULT hres;
//
//     hres = alloc_number(ctx, object_prototype, &number);
//     if(FAILED(hres))
//         return hres;
//
//     number->value = 0;
//     hres = create_builtin_constructor(ctx, NumberConstr_value, L"Number", NULL,
//             PROPF_CONSTR|1, &number->dispex, ret);
//
//     jsdisp_release(&number->dispex);
//     return hres;
// }
//
// HRESULT create_number(script_ctx_t *ctx, double value, jsdisp_t **ret)
// {
//     NumberInstance *number;
//     HRESULT hres;
//
//     hres = alloc_number(ctx, NULL, &number);
//     if(FAILED(hres))
//         return hres;
//
//     number->value = value;
//
//     *ret = &number->dispex;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
