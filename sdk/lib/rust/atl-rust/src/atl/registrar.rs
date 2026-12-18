// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1D3E9EBA88A8: [u16; 9] = [0x0052u16, 0x0045, 0x0047, 0x0049, 0x0053, 0x0054, 0x0052, 0x0059, 0x0000];
pub static RUSTCONV_WSTR_7F2CAE920F03: [u16; 12] = [
    0x0046u16, 0x006F, 0x0072, 0x0063, 0x0065, 0x0052, 0x0065, 0x006D, 0x006F, 0x0076,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_90FB0A1821FE: [u16; 7] = [0x0044u16, 0x0065, 0x006C, 0x0065, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_94C27DF7D9F4: [u16; 9] = [0x004Eu16, 0x006F, 0x0052, 0x0065, 0x006D, 0x006F, 0x0076, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_C5135685EDAE: [u16; 7] = [0x004Du16, 0x004F, 0x0044, 0x0055, 0x004C, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_CCF6085CF689: [u16; 4] = [0x0076u16, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_DCD1430B981B: [u16; 2] = [0x0025u16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub name: [WCHAR; 22],
    pub key: HKEY,
}

static mut root_keys: [C2RustUnnamed_18; 14] = unsafe {
    [
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0E\0Y\0_\0C\0L\0A\0S\0S\0E\0S\0_\0R\0O\0O\0T\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_CLASSES_ROOT,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0E\0Y\0_\0C\0U\0R\0R\0E\0N\0T\0_\0U\0S\0E\0R\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_CURRENT_USER,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0E\0Y\0_\0L\0O\0C\0A\0L\0_\0M\0A\0C\0H\0I\0N\0E\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_LOCAL_MACHINE,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0E\0Y\0_\0U\0S\0E\0R\0S\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_USERS,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(*b"H\0K\0E\0Y\0_\0P\0E\0R\0F\0O\0R\0M\0A\0N\0C\0E\0_\0D\0A\0T\0A\0\0\0"),
            key: HKEY_PERFORMANCE_DATA,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0E\0Y\0_\0D\0Y\0N\0_\0D\0A\0T\0A\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_DYN_DATA,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(*b"H\0K\0E\0Y\0_\0C\0U\0R\0R\0E\0N\0T\0_\0C\0O\0N\0F\0I\0G\0\0\0\0\0\0\0"),
            key: HKEY_CURRENT_CONFIG,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0C\0R\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_CLASSES_ROOT,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0C\0U\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_CURRENT_USER,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0L\0M\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_LOCAL_MACHINE,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0U\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_USERS,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0P\0D\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_PERFORMANCE_DATA,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0D\0D\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_DYN_DATA,
        },
        C2RustUnnamed_18 {
            name: ::core::mem::transmute::<
                [u8; 44],
                [WCHAR; 22],
            >(
                *b"H\0K\0C\0C\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            key: HKEY_CURRENT_CONFIG,
        },
    ]
};

// COBJMACROS: flag-only macro, no declaration emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(atl): debug-channel declaration handled by the crate's DPRINT macros.


#[repr(C)]
#[derive(Copy, Clone)]
pub struct RootKey {
    pub name: *const u16,
    pub key: HKEY,
}

unsafe impl Sync for RootKey {}

pub type rep_list = rep_list_str;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Registrar {
    pub IRegistrar_iface: IRegistrar,
    pub ref_: LONG,
    pub rep: *mut rep_list,
}

pub type PRegistrar = *mut Registrar;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct strbuf {
    pub str: LPOLESTR,
    pub alloc: DWORD,
    pub len: DWORD,
}

pub type Pstrbuf = *mut strbuf;

// static const IRegistrarVtbl RegistrarVtbl = {...};
// Skipped: COM vtable table, generated by vtbl_gen.py.

unsafe extern "C" fn impl_from_IRegistrar(iface: *mut IRegistrar) -> *mut Registrar {
    return CONTAINING_RECORD!(iface, Registrar, IRegistrar_iface);
}

unsafe extern "C" fn strbuf_init(buf: *mut strbuf) {
    (*buf).str = malloc((128 as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPOLESTR;
    (*buf).alloc = 128;
    (*buf).len = 0;
}

unsafe extern "C" fn strbuf_write(mut str: LPCOLESTR, buf: *mut strbuf, mut len: i32) {
    if len == -1 {
        len = lstrlenW(str as LPCWSTR);
    }
    if (*buf).len as i32 + len + 1 >= (*buf).alloc as i32 {
        (*buf).alloc = (((*buf).len as i32 + len) << 1) as DWORD;
        (*buf).str = realloc(
            (*buf).str as *mut core::ffi::c_void,
            ((*buf).alloc as usize) * core::mem::size_of::<WCHAR>(),
        ) as LPOLESTR;
    }
    memcpy(
        (*buf).str.offset((*buf).len as isize) as *mut core::ffi::c_void,
        str as *const core::ffi::c_void,
        (len as usize) * core::mem::size_of::<OLECHAR>(),
    );
    (*buf).len += len as DWORD;
    *(*buf).str.offset((*buf).len as isize) = '\0' as u16;
}

unsafe extern "C" fn xdigit_to_int(c: WCHAR) -> ::core::ffi::c_int {
    if '0' as ::core::ffi::c_int <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= '9' as ::core::ffi::c_int {
        return c as ::core::ffi::c_int - '0' as ::core::ffi::c_int;
    }
    if 'a' as ::core::ffi::c_int <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= 'f' as ::core::ffi::c_int {
        return c as ::core::ffi::c_int - 'a' as ::core::ffi::c_int + 10;
    }
    if 'A' as ::core::ffi::c_int <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= 'F' as ::core::ffi::c_int {
        return c as ::core::ffi::c_int - 'A' as ::core::ffi::c_int + 10;
    }
    return -1;
}

unsafe extern "C" fn get_word(str: *mut LPCOLESTR, buf: *mut strbuf) -> HRESULT {
    let mut iter: LPCOLESTR;
    let mut iter2: LPCOLESTR = *str;

    (*buf).len = 0;
    *(*buf).str.offset(0 as isize) = '\0' as OLECHAR;

    while iswspace((*iter2 as u32) as u16) != 0 {
        iter2 = iter2.offset(1);
    }
    iter = iter2;
    if *iter == 0 {
        *str = iter;
        return S_OK;
    }

    if *iter == '}' as OLECHAR || *iter == '=' as OLECHAR {
        let fresh = iter;
        iter = iter.offset(1);
        strbuf_write(fresh, buf, 1);
    } else if *iter == '\'' as OLECHAR {
        loop {
            iter2 = { iter = iter.offset(1); iter };
            iter = wcschr(iter, '\'' as OLECHAR);
            if iter.is_null() {
                WARN!("Unexpected end of script\n");
                *str = iter;
                return DISP_E_EXCEPTION;
            }
            if *iter.offset(1 as isize) != '\'' as OLECHAR {
                break;
            }
            iter = iter.offset(1);
            strbuf_write(iter2, buf, iter.offset_from(iter2) as i32);
        }
        strbuf_write(iter2, buf, iter.offset_from(iter2) as i32);
        iter = iter.offset(1);
    } else {
        while *iter != 0 && iswspace((*iter as u32) as u16) == 0 {
            iter = iter.offset(1);
        }
        strbuf_write(iter2, buf, iter.offset_from(iter2) as i32);
    }

    while iswspace((*iter as u32) as u16) != 0 {
        iter = iter.offset(1);
    }
    *str = iter;
    return S_OK;
}

unsafe extern "C" fn do_preprocess(
    This: *const Registrar,
    data: LPCOLESTR,
    buf: *mut strbuf,
) -> HRESULT {
    let mut iter: LPCOLESTR;
    let mut iter2: LPCOLESTR = data;
    let mut rep_iter: *mut rep_list;

    iter = wcschr(data as *const wchar_t, '%' as i32 as wchar_t) as LPCOLESTR;
    while !iter.is_null() {
        strbuf_write(iter2, buf, iter.offset_from(iter2) as core::ffi::c_int);

        iter = iter.offset(1);
        iter2 = iter;
        if *iter2 == 0 {
            return DISP_E_EXCEPTION;
        }
        iter = wcschr(iter2 as *const wchar_t, '%' as i32 as wchar_t) as LPCOLESTR;
        if iter.is_null() {
            return DISP_E_EXCEPTION;
        }

        if iter == iter2 {
            strbuf_write(RUSTCONV_WSTR_DCD1430B981B.as_ptr(), buf, 1);
        } else {
            rep_iter = (*This).rep;
            while !rep_iter.is_null() {
                if (*rep_iter).key_len as isize == iter.offset_from(iter2)
                    && wcsnicmp(iter2 as *const wchar_t, (*rep_iter).key as *const wchar_t, (*rep_iter).key_len as size_t) == 0
                {
                    break;
                }
                rep_iter = (*rep_iter).next as *mut rep_list;
            }
            if rep_iter.is_null() {
                WARN!(
                    "Could not find replacement: %s\n",
                    debugstr_wn(iter2 as *const WCHAR, iter.offset_from(iter2) as core::ffi::c_int)
                );
                return DISP_E_EXCEPTION;
            }

            strbuf_write((*rep_iter).item as LPCOLESTR, buf, -1);
        }

        iter = iter.offset(1);
        iter2 = iter;
        iter = wcschr(iter as *const wchar_t, '%' as i32 as wchar_t) as LPCOLESTR;
    }

    strbuf_write(iter2, buf, -1);

    return S_OK;
}

unsafe extern "C" fn do_process_key(
    pstr: *mut LPCOLESTR,
    parent_key: HKEY,
    buf: *mut strbuf,
    do_register: BOOL,
) -> HRESULT {
    let mut iter: LPCOLESTR = core::ptr::null();
    let mut hres: HRESULT = 0;
    let mut lres: LONG = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut name: strbuf = strbuf {
        str: core::ptr::null_mut(),
        alloc: 0,
        len: 0,
    };
    // The C's function-local `enum { NORMAL, NO_REMOVE, IS_VAL, FORCE_REMOVE, DO_DELETE }`.
    // Local, so they shadow the prelude's unrelated `NORMAL` (winmine's) rather than use it.
    const NORMAL: i32 = 0;
    // nolint: shadowed-c-define (registrar.c's local enum member; classpnp.h's NO_REMOVE is another symbol)
    const NO_REMOVE: i32 = 1;
    const IS_VAL: i32 = 2;
    const FORCE_REMOVE: i32 = 3;
    const DO_DELETE: i32 = 4;
    let mut key_type: i32 = NORMAL;

    iter = *pstr;
    hres = get_word(core::ptr::addr_of_mut!(iter), buf);
    if hres < 0 {
        return hres;
    }
    strbuf_init(core::ptr::addr_of_mut!(name));

    'outer: while *(*buf).str.offset(1 as isize) as core::ffi::c_int != 0
        || *(*buf).str.offset(0 as isize) as core::ffi::c_int
            != '}' as core::ffi::c_int
    {
        key_type = NORMAL;
        if lstrcmpiW((*buf).str as LPCWSTR, RUSTCONV_WSTR_94C27DF7D9F4.as_ptr()) == 0 {
            key_type = NO_REMOVE;
        } else if lstrcmpiW((*buf).str as LPCWSTR, RUSTCONV_WSTR_7F2CAE920F03.as_ptr()) == 0 {
            key_type = FORCE_REMOVE;
        } else if lstrcmpiW((*buf).str as LPCWSTR, RUSTCONV_WSTR_CCF6085CF689.as_ptr()) == 0 {
            key_type = IS_VAL;
        } else if lstrcmpiW((*buf).str as LPCWSTR, RUSTCONV_WSTR_90FB0A1821FE.as_ptr()) == 0 {
            key_type = DO_DELETE;
        }

        if key_type != NORMAL {
            hres = get_word(core::ptr::addr_of_mut!(iter), buf);
            if hres < 0 {
                break 'outer;
            }
        }

        if do_register != 0 {
            if key_type == IS_VAL {
                hkey = parent_key;
                strbuf_write(
                    (*buf).str as LPCOLESTR,
                    core::ptr::addr_of_mut!(name),
                    -1,
                );
            } else if key_type == DO_DELETE {
                RegDeleteTreeW(parent_key, (*buf).str as LPCWSTR);
            } else {
                if key_type == FORCE_REMOVE {
                    RegDeleteTreeW(parent_key, (*buf).str as LPCWSTR);
                }
                lres = RegCreateKeyW(
                    parent_key,
                    (*buf).str as LPCWSTR,
                    core::ptr::addr_of_mut!(hkey),
                ) as LONG;
                if lres != (ERROR_SUCCESS as LONG) {
                    WARN!("Could not create(open) key: %08lx\n", lres);
                    hres = HRESULT_FROM_WIN32!(lres as core::ffi::c_ulong);
                    break 'outer;
                }
            }
        } else if key_type != IS_VAL && key_type != DO_DELETE {
            strbuf_write(
                (*buf).str as LPCOLESTR,
                core::ptr::addr_of_mut!(name),
                -1,
            );
            lres = RegOpenKeyW(
                parent_key,
                (*buf).str as LPCWSTR,
                core::ptr::addr_of_mut!(hkey),
            ) as LONG;
            if lres != (ERROR_SUCCESS as LONG) {
                WARN!(
                    "Could not open key %s: %08lx\n",
                    debugstr_w(name.str as *const WCHAR),
                    lres
                );
            }
        }

        if key_type != DO_DELETE && *iter as core::ffi::c_int == '=' as core::ffi::c_int {
            iter = iter.offset(1);
            hres = get_word(core::ptr::addr_of_mut!(iter), buf);
            if hres < 0 {
                break 'outer;
            }
            if (*buf).len != 1 {
                WARN!(
                    "Wrong registry type: %s\n",
                    debugstr_w((*buf).str as *const WCHAR)
                );
                hres = DISP_E_EXCEPTION;
                break 'outer;
            }
            if do_register != 0 {
                'sw: {
                    // switch (buf->str[FACT_0030]); case labels 's' = 115, 'd' = 100, 'b' = 98
                    match *(*buf).str.offset(0 as isize) as core::ffi::c_int {
                        115 => {
                            hres = get_word(core::ptr::addr_of_mut!(iter), buf);
                            if hres < 0 {
                                break 'sw;
                            }
                            lres = RegSetValueExW(
                                hkey,
                                (if name.len != 0 {
                                    name.str
                                } else {
                                    core::ptr::null_mut()
                                }) as LPCWSTR,
                                0,
                                REG_SZ,
                                (*buf).str as PBYTE as *const BYTE,
                                ((lstrlenW((*buf).str as LPCWSTR)
                                    + 1)
                                    as usize)
                                    .wrapping_mul(core::mem::size_of::<WCHAR>())
                                    as DWORD,
                            ) as LONG;
                            if lres != (ERROR_SUCCESS as LONG) {
                                WARN!("Could set value of key: %08lx\n", lres);
                                hres = HRESULT_FROM_WIN32!(lres as core::ffi::c_ulong);
                                break 'sw;
                            }
                        }
                        100 => {
                            let mut dw: DWORD = 0;
                            hres = get_word(core::ptr::addr_of_mut!(iter), buf);
                            if hres < 0 {
                                break 'sw;
                            }
                            dw = wcstoul(
                                (*buf).str as *const WCHAR,
                                core::ptr::null_mut(),
                                10,
                            ) as DWORD;
                            lres = RegSetValueExW(
                                hkey,
                                (if name.len != 0 {
                                    name.str
                                } else {
                                    core::ptr::null_mut()
                                }) as LPCWSTR,
                                0,
                                REG_DWORD,
                                core::ptr::addr_of_mut!(dw) as PBYTE as *const BYTE,
                                core::mem::size_of::<DWORD>() as DWORD,
                            ) as LONG;
                            if lres != (ERROR_SUCCESS as LONG) {
                                WARN!("Could set value of key: %08lx\n", lres);
                                hres = HRESULT_FROM_WIN32!(lres as core::ffi::c_ulong);
                                break 'sw;
                            }
                        }
                        98 => {
                            let mut bytes: *mut BYTE = core::ptr::null_mut();
                            let mut count: DWORD = 0;
                            let mut i: DWORD = 0;
                            hres = get_word(core::ptr::addr_of_mut!(iter), buf);
                            if hres < 0 {
                                break 'sw;
                            }
                            count = ((lstrlenW((*buf).str as LPCWSTR)
                                + 1)
                                / 2) as DWORD;
                            bytes = malloc(count as usize) as *mut BYTE;
                            if bytes.is_null() {
                                hres = E_OUTOFMEMORY;
                                break 'sw;
                            }
                            i = 0;
                            'bl: while i < count
                                && *(*buf).str.offset((2 * i) as isize)
                                    as core::ffi::c_int
                                    != 0
                            {
                                let mut d1: core::ffi::c_int = 0;
                                let mut d2: core::ffi::c_int = 0;
                                d1 = xdigit_to_int(
                                    *(*buf).str.offset((2 * i) as isize)
                                        as WCHAR,
                                );
                                if d1 == -1 || {
                                    d2 = xdigit_to_int(*(*buf).str.offset(
                                        (2 * i + 1)
                                            as isize,
                                    ) as WCHAR);
                                    d2 == -1
                                } {
                                    hres = E_FAIL;
                                    break 'bl;
                                }
                                *bytes.offset(i as isize) =
                                    ((d1 << 4) | d2) as BYTE;
                                i = i.wrapping_add(1);
                            }
                            if hres >= 0 {
                                lres = RegSetValueExW(
                                    hkey,
                                    (if name.len != 0 {
                                        name.str
                                    } else {
                                        core::ptr::null_mut()
                                    }) as LPCWSTR,
                                    0,
                                    REG_BINARY,
                                    bytes as *const BYTE,
                                    count,
                                ) as LONG;
                                if lres != (ERROR_SUCCESS as LONG) {
                                    WARN!("Could not set value of key: 0x%08lx\n", lres);
                                    hres = HRESULT_FROM_WIN32!(lres as core::ffi::c_ulong);
                                }
                            }
                            free(bytes as *mut core::ffi::c_void);
                        }
                        _ => {
                            WARN!(
                                "Wrong resource type: %s\n",
                                debugstr_w((*buf).str as *const WCHAR)
                            );
                            hres = DISP_E_EXCEPTION;
                        }
                    }
                }
                if hres < 0 {
                    break 'outer;
                }
            } else {
                if *iter as core::ffi::c_int == '-' as core::ffi::c_int {
                    iter = iter.offset(1);
                }
                hres = get_word(core::ptr::addr_of_mut!(iter), buf);
                if hres < 0 {
                    break 'outer;
                }
            }
        } else if key_type == IS_VAL {
            WARN!("value not set!\n");
            hres = DISP_E_EXCEPTION;
            break 'outer;
        }

        if key_type != IS_VAL
            && key_type != DO_DELETE
            && *iter as core::ffi::c_int == '{' as core::ffi::c_int
            && iswspace(*iter.offset(1 as isize)) != 0
        {
            hres = get_word(core::ptr::addr_of_mut!(iter), buf);
            if hres < 0 {
                break 'outer;
            }
            hres = do_process_key(core::ptr::addr_of_mut!(iter), hkey, buf, do_register);
            if hres < 0 {
                break 'outer;
            }
        }

        if do_register == 0
            && (key_type == NORMAL || key_type == FORCE_REMOVE)
        {
            RegDeleteKeyW(parent_key, name.str as LPCWSTR);
        }

        if !hkey.is_null() && key_type != IS_VAL {
            RegCloseKey(hkey);
        }
        hkey = core::ptr::null_mut();
        name.len = 0;

        hres = get_word(core::ptr::addr_of_mut!(iter), buf);
        if hres < 0 {
            break 'outer;
        }
    }

    free(name.str as *mut core::ffi::c_void);
    if !hkey.is_null() && key_type != IS_VAL {
        RegCloseKey(hkey);
    }
    *pstr = iter;
    return hres;
}

unsafe extern "C" fn do_process_root_key(data: LPCOLESTR, do_register: BOOL) -> HRESULT {
    let mut iter: LPCOLESTR = data;
    let mut buf: strbuf = strbuf {
        str: core::ptr::null_mut::<OLECHAR>(),
        alloc: 0,
        len: 0,
    };
    let mut hres: HRESULT;
    let mut i: u32;

    strbuf_init(&raw mut buf);
    hres = get_word(&raw mut iter, &raw mut buf);
    'done: {
        if hres < 0 {
            break 'done;
        }

        while *iter != 0 {
            if buf.len == 0 {
                WARN!("ward.len == 0, failed\n");
                hres = DISP_E_EXCEPTION;
                break;
            }
            i = 0;
            while (i as usize) < ARRAY_SIZE!(root_keys) as usize {
                if lstrcmpiW(buf.str, root_keys[i as usize].name.as_ptr()) == 0 {
                    break;
                }
                i += 1;
            }
            if i as usize == ARRAY_SIZE!(root_keys) as usize {
                WARN!("Wrong root key name: %s\n", debugstr_w(buf.str));
                hres = DISP_E_EXCEPTION;
                break;
            }
            hres = get_word(&raw mut iter, &raw mut buf);
            if hres < 0 {
                break;
            }
            if *buf.str.offset(1) != 0
                || *buf.str.offset(0) != '{' as u16
            {
                WARN!("Failed, expected '{', got %s\n", debugstr_w(buf.str));
                hres = DISP_E_EXCEPTION;
                break;
            }
            hres = do_process_key(&raw mut iter, root_keys[i as usize].key, &raw mut buf, do_register);
            if hres < 0 {
                WARN!("Processing key failed: %08lx\n", hres);
                break;
            }
            hres = get_word(&raw mut iter, &raw mut buf);
            if hres < 0 {
                break;
            }
        }
    }

    free(buf.str as *mut core::ffi::c_void);
    hres
}

unsafe extern "C" fn string_register(This: *mut Registrar, data: LPCOLESTR, do_register: BOOL) -> HRESULT {
    let mut buf: strbuf = strbuf {
        str: core::ptr::null_mut::<OLECHAR>(),
        alloc: 0,
        len: 0,
    };
    let mut hres: HRESULT;

    strbuf_init(core::ptr::addr_of_mut!(buf));
    hres = do_preprocess(This, data, core::ptr::addr_of_mut!(buf));
    if hres < 0 {
        WARN!("preprocessing failed!\n");
        free(buf.str as *mut core::ffi::c_void);
        return hres;
    }

    hres = do_process_root_key(buf.str as LPCOLESTR, do_register);
    if (hres < 0) && do_register != 0 {
        do_process_root_key(buf.str as LPCOLESTR, (FALSE) as BOOL);
    }

    free(buf.str as *mut core::ffi::c_void);
    return hres;
}

unsafe extern "C" fn resource_register(This: *mut Registrar, resFileName: LPCOLESTR, szID: LPCOLESTR, szType: LPCOLESTR, do_register: BOOL) -> HRESULT {
    let mut hins: HINSTANCE;
    let mut src: HRSRC;
    let mut regstra: LPSTR;
    let mut regstrw: LPWSTR;
    let mut len: DWORD;
    let mut reslen: DWORD;
    let mut hres: HRESULT;

    hins = LoadLibraryExW(resFileName as LPCWSTR, NULL, LOAD_LIBRARY_AS_DATAFILE as DWORD);
    if !hins.is_null() {
        src = FindResourceW(hins as HMODULE, szID as LPCWSTR, szType as LPCWSTR);
        if !src.is_null() {
            regstra = LoadResource(hins, src) as LPSTR;
            reslen = SizeofResource(hins, src);
            if !regstra.is_null() {
                len = (MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    regstra as LPCSTR,
                    reslen as ::core::ffi::c_int,
                    core::ptr::null_mut::<WCHAR>(),
                    0 as ::core::ffi::c_int,
                ) + 1 as ::core::ffi::c_int) as DWORD;
                regstrw = calloc(len as size_t, core::mem::size_of::<WCHAR>() as size_t) as LPWSTR;
                MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    regstra as LPCSTR,
                    reslen as ::core::ffi::c_int,
                    regstrw,
                    len as ::core::ffi::c_int,
                );
                *regstrw.offset((len - 1 as DWORD) as isize) = '\0' as i32 as WCHAR;

                hres = string_register(This, regstrw as LPCOLESTR, do_register);

                free(regstrw as *mut ::core::ffi::c_void);
            } else {
                WARN!("could not load resource\n");
                hres = HRESULT_FROM_WIN32!(GetLastError());
            }
        } else {
            WARN!("Could not find source\n");
            hres = HRESULT_FROM_WIN32!(GetLastError());
        }
        FreeLibrary(hins as HMODULE);
    } else {
        WARN!("Could not load resource file\n");
        hres = HRESULT_FROM_WIN32!(GetLastError());
    }

    hres
}

unsafe extern "C" fn file_register(This: *mut Registrar, fileName: LPCOLESTR, do_register: BOOL) -> HRESULT {
    let mut file: HANDLE;
    let mut filelen: DWORD;
    let mut len: DWORD;
    let mut regstrw: LPWSTR;
    let mut regstra: LPSTR;
    let mut hres: HRESULT;

    file = CreateFileW(fileName as LPCWSTR, GENERIC_READ, FILE_SHARE_READ, core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(), OPEN_EXISTING as DWORD, 0 as DWORD, core::ptr::null_mut());
    if file != INVALID_HANDLE_VALUE {
        filelen = GetFileSize(file, core::ptr::null_mut::<DWORD>());
        regstra = malloc(filelen as size_t) as LPSTR;
        if ReadFile(file, regstra as PVOID, filelen, core::ptr::null_mut::<DWORD>(), core::ptr::null_mut::<_OVERLAPPED>()) != 0 {
            len = (MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, regstra as LPCSTR, filelen as ::core::ffi::c_int, core::ptr::null_mut::<WCHAR>(), 0 as ::core::ffi::c_int) + 1) as DWORD;
            regstrw = calloc(len as size_t, core::mem::size_of::<WCHAR>() as size_t) as LPWSTR;
            MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, regstra as LPCSTR, filelen as ::core::ffi::c_int, regstrw, len as ::core::ffi::c_int);
            *regstrw.offset(len.wrapping_sub(1 as DWORD) as isize) = '\0' as WCHAR;

            hres = string_register(This, regstrw as LPCOLESTR, do_register);

            free(regstrw as *mut ::core::ffi::c_void);
        } else {
            WARN!("Failed to read file %s\n", debugstr_w(fileName as *const WCHAR));
            hres = HRESULT_FROM_WIN32!(GetLastError());
        }
        free(regstra as *mut ::core::ffi::c_void);
        CloseHandle(file);
    } else {
        WARN!("Could not open file %s\n", debugstr_w(fileName as *const WCHAR));
        hres = HRESULT_FROM_WIN32!(GetLastError());
    }

    return hres;
}

unsafe extern "system" fn Registrar_QueryInterface(iface: *mut IRegistrar, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(&IID_IUnknown, riid)
        || IsEqualGUID!(&IID_IRegistrar, riid)
        || IsEqualGUID!(&IID_IRegistrarBase, riid)
    {
        IRegistrar_AddRef(iface);
        *ppvObject = iface as *mut core::ffi::c_void;
        return S_OK;
    }
    return E_NOINTERFACE;
}

unsafe extern "system" fn Registrar_AddRef(iface: *mut IRegistrar) -> ULONG {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;
    TRACE!("(%p) ->%ld\n", This, ref_);
    return ref_;
}

unsafe extern "system" fn Registrar_Release(iface: *mut IRegistrar) -> ULONG {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    let ref_: ULONG = (InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_))) as ULONG;

    if ref_ == 0 {
        IRegistrar_ClearReplacements(iface);
        free(This as *mut core::ffi::c_void);
    }
    ref_
}

unsafe extern "system" fn Registrar_AddReplacement(iface: *mut IRegistrar, Key: LPCOLESTR, item: LPCOLESTR) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    let mut len: i32;
    let mut new_rep: *mut rep_list;

    new_rep = malloc(core::mem::size_of::<rep_list>()) as *mut rep_list;

    (*new_rep).key_len = lstrlenW(Key as LPCWSTR);
    (*new_rep).key = malloc(
        (((*new_rep).key_len + 1) as usize)
            .wrapping_mul(core::mem::size_of::<OLECHAR>()),
    ) as LPOLESTR;
    memcpy(
        (*new_rep).key as *mut core::ffi::c_void,
        Key as *const core::ffi::c_void,
        (((*new_rep).key_len + 1) as usize)
            .wrapping_mul(core::mem::size_of::<OLECHAR>()),
    );

    len = lstrlenW(item as LPCWSTR) + 1;
    (*new_rep).item = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<OLECHAR>()),
    ) as LPOLESTR;
    memcpy(
        (*new_rep).item as *mut core::ffi::c_void,
        item as *const core::ffi::c_void,
        (len as usize).wrapping_mul(core::mem::size_of::<OLECHAR>()),
    );

    (*new_rep).next = (*This).rep as *mut rep_list_str;
    (*This).rep = new_rep;

    return S_OK;
}

unsafe extern "system" fn Registrar_ClearReplacements(iface: *mut IRegistrar) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    let mut iter: *mut rep_list;
    let mut iter2: *mut rep_list;

    if (*This).rep.is_null() {
        return S_OK;
    }

    iter = (*This).rep;
    while !iter.is_null() {
        iter2 = (*iter).next;
        free((*iter).key as *mut ::core::ffi::c_void);
        free((*iter).item as *mut ::core::ffi::c_void);
        free(iter as *mut ::core::ffi::c_void);
        iter = iter2;
    }

    (*This).rep = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "system" fn Registrar_ResourceRegisterSz(
    iface: *mut IRegistrar,
    resFileName: LPCOLESTR,
    szID: LPCOLESTR,
    szType: LPCOLESTR,
) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    return resource_register(This, resFileName, szID, szType, (TRUE) as BOOL);
}
unsafe extern "system" fn Registrar_ResourceUnregisterSz(
    iface: *mut IRegistrar,
    resFileName: LPCOLESTR,
    szID: LPCOLESTR,
    szType: LPCOLESTR,
) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    return resource_register(This, resFileName, szID, szType, (FALSE) as BOOL);
}
unsafe extern "system" fn Registrar_FileRegister(iface: *mut IRegistrar, fileName: LPCOLESTR) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    file_register(This, fileName, (TRUE) as BOOL)
}

unsafe extern "system" fn Registrar_FileUnregister(iface: *mut IRegistrar, fileName: LPCOLESTR) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    return file_register(This, fileName, (FALSE) as BOOL);
}

unsafe extern "system" fn Registrar_StringRegister(iface: *mut IRegistrar, data: LPCOLESTR) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    return string_register(This, data, (TRUE) as BOOL);
}

unsafe extern "system" fn Registrar_StringUnregister(iface: *mut IRegistrar, data: LPCOLESTR) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    return string_register(This, data, (FALSE) as BOOL);
}
unsafe extern "system" fn Registrar_ResourceRegister(iface: *mut IRegistrar, resFileName: LPCOLESTR, nID: UINT, szType: LPCOLESTR) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    return resource_register(This, resFileName, MAKEINTRESOURCEW!(nID), szType, (TRUE) as BOOL);
}
unsafe extern "system" fn Registrar_ResourceUnregister(
    iface: *mut IRegistrar,
    resFileName: LPCOLESTR,
    nID: UINT,
    szType: LPCOLESTR,
) -> HRESULT {
    let This: *mut Registrar = impl_from_IRegistrar(iface);
    return resource_register(
        This,
        resFileName,
        MAKEINTRESOURCEW!(nID),
        szType,
        (FALSE) as BOOL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn AtlCreateRegistrar(ret: *mut *mut IRegistrar) -> HRESULT {
    let mut registrar: *mut Registrar = core::ptr::null_mut::<Registrar>();
    registrar = calloc(1, core::mem::size_of::<Registrar>() as size_t) as *mut Registrar;
    if registrar.is_null() {
        return E_OUTOFMEMORY;
    }
    (*registrar).IRegistrar_iface.lpVtbl = core::ptr::addr_of!(RegistrarVtbl);
    (*registrar).ref_ = 1;
    *ret = core::ptr::addr_of_mut!((*registrar).IRegistrar_iface);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn AtlUpdateRegistryFromResourceD(
    inst: HINSTANCE,
    res: LPCOLESTR,
    bRegister: BOOL,
    pMapEntries: *mut _ATL_REGMAP_ENTRY,
    pReg: *mut IRegistrar,
) -> HRESULT {
    let mut iter: *const _ATL_REGMAP_ENTRY;
    let mut module_name: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut registrar: *mut IRegistrar = core::ptr::null_mut();
    let mut hres: HRESULT;

    if GetModuleFileNameW(inst, module_name.as_mut_ptr(), MAX_PATH) == 0 {
        return E_FAIL;
    }

    if !pReg.is_null() {
        registrar = pReg;
    } else {
        hres = AtlCreateRegistrar(&mut registrar);
        if hres < 0 {
            return hres;
        }
    }

    IRegistrar_AddReplacement(registrar, RUSTCONV_WSTR_C5135685EDAE.as_ptr(), module_name.as_mut_ptr());

    iter = pMapEntries;
    while !iter.is_null() && !(*iter).szKey.is_null() {
        IRegistrar_AddReplacement(registrar, (*iter).szKey, (*iter).szData);
        iter = iter.offset(1);
    }

    if bRegister != 0 {
        hres = IRegistrar_ResourceRegisterSz(registrar, module_name.as_mut_ptr(), res, RUSTCONV_WSTR_1D3E9EBA88A8.as_ptr());
    } else {
        hres = IRegistrar_ResourceUnregisterSz(registrar, module_name.as_mut_ptr(), res, RUSTCONV_WSTR_1D3E9EBA88A8.as_ptr());
    }

    if registrar != pReg {
        IRegistrar_Release(registrar);
    }
    hres
}

// COM vtable tables — generated from registrar.c by vtbl_gen.py
/// registrar.c:668 `static const IRegistrarVtbl RegistrarVtbl`  (slot order: rust:types_amd64.rs)
pub static RegistrarVtbl: IRegistrarVtbl = IRegistrarVtbl {
    QueryInterface: Some(Registrar_QueryInterface),
    AddRef: Some(Registrar_AddRef),
    Release: Some(Registrar_Release),
    AddReplacement: Some(Registrar_AddReplacement),
    ClearReplacements: Some(Registrar_ClearReplacements),
    ResourceRegisterSz: Some(Registrar_ResourceRegisterSz),
    ResourceUnregisterSz: Some(Registrar_ResourceUnregisterSz),
    FileRegister: Some(Registrar_FileRegister),
    FileUnregister: Some(Registrar_FileUnregister),
    StringRegister: Some(Registrar_StringRegister),
    StringUnregister: Some(Registrar_StringUnregister),
    ResourceRegister: Some(Registrar_ResourceRegister),
    ResourceUnregister: Some(Registrar_ResourceUnregister),
};
