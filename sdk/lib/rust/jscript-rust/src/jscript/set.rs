// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_45672EF43D5C: [u16; 8] = [0x0057u16, 0x0065, 0x0061, 0x006B, 0x004D, 0x0061, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_492DC439BBF6: [u16; 4] = [0x004Du16, 0x0061, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_F14038C0D77F: [u16; 4] = [0x0053u16, 0x0065, 0x0074, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_08F79C40983C: [u16; 7] = [0x0064u16, 0x0065, 0x006C, 0x0065, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_09C488271038: [u16; 4] = [0x0061u16, 0x0064, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_174BB3B4DD88: [u16; 8] = [0x0066u16, 0x006F, 0x0072, 0x0045, 0x0061, 0x0063, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_2A22AB6861F3: [u16; 4] = [0x0068u16, 0x0061, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_2CFDEC158D4A: [u16; 6] = [0x0063u16, 0x006C, 0x0065, 0x0061, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_A9D51C582618: [u16; 5] = [0x0073u16, 0x0069, 0x007A, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_ECCE2E89923E: [u16; 4] = [0x0067u16, 0x0065, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_FCABAF3CA758: [u16; 4] = [0x0073u16, 0x0065, 0x0074, 0x0000];

static mut Map_prototype_props: [builtin_prop_t; 6] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_2CFDEC158D4A.as_ptr() as *const WCHAR,
            invoke: Some(
                Map_clear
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
            name: RUSTCONV_C2R_WSTR_08F79C40983C.as_ptr() as *const WCHAR,
            invoke: Some(
                Map_delete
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
            name: RUSTCONV_C2R_WSTR_174BB3B4DD88.as_ptr() as *const WCHAR,
            invoke: Some(
                Map_forEach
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
            name: RUSTCONV_C2R_WSTR_ECCE2E89923E.as_ptr() as *const WCHAR,
            invoke: Some(
                Map_get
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
            name: RUSTCONV_C2R_WSTR_2A22AB6861F3.as_ptr() as *const WCHAR,
            invoke: Some(
                Map_has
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
            name: RUSTCONV_C2R_WSTR_FCABAF3CA758.as_ptr() as *const WCHAR,
            invoke: Some(
                Map_set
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
    ]
};

static mut Map_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_A9D51C582618.as_ptr() as *const WCHAR,
        invoke: None,
        flags: 0 as DWORD,
        getter: Some(
            Map_get_size
                as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, *mut jsval_t) -> HRESULT,
        ),
        setter: Some(
            builtin_set_const
                as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
        ),
    }]
};

static mut Map_prototype_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_OBJECT,
        call: Some(
            Map_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Map_prototype_props as *const builtin_prop_t,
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

static mut Map_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_MAP,
        call: Some(
            Map_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 1]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Map_props as *const builtin_prop_t,
        destructor: Some(Map_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
        gc_traverse: Some(
            Map_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut Set_prototype_props: [builtin_prop_t; 5] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_09C488271038.as_ptr() as *const WCHAR,
            invoke: Some(
                Set_add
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
            name: RUSTCONV_C2R_WSTR_2CFDEC158D4A.as_ptr() as *const WCHAR,
            invoke: Some(
                Set_clear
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
            name: RUSTCONV_C2R_WSTR_08F79C40983C.as_ptr() as *const WCHAR,
            invoke: Some(
                Set_delete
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
            name: RUSTCONV_C2R_WSTR_174BB3B4DD88.as_ptr() as *const WCHAR,
            invoke: Some(
                Set_forEach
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
            name: RUSTCONV_C2R_WSTR_2A22AB6861F3.as_ptr() as *const WCHAR,
            invoke: Some(
                Set_has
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

static mut Set_prototype_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_OBJECT,
        call: Some(
            Set_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 5]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Set_prototype_props as *const builtin_prop_t,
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

static mut Set_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_SET,
        call: Some(
            Set_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 1]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Map_props as *const builtin_prop_t,
        destructor: Some(Map_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
        gc_traverse: Some(
            Map_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut WeakMap_prototype_props: [builtin_prop_t; 5] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_2CFDEC158D4A.as_ptr() as *const WCHAR,
            invoke: Some(
                WeakMap_clear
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
            name: RUSTCONV_C2R_WSTR_08F79C40983C.as_ptr() as *const WCHAR,
            invoke: Some(
                WeakMap_delete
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
            name: RUSTCONV_C2R_WSTR_ECCE2E89923E.as_ptr() as *const WCHAR,
            invoke: Some(
                WeakMap_get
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
            name: RUSTCONV_C2R_WSTR_2A22AB6861F3.as_ptr() as *const WCHAR,
            invoke: Some(
                WeakMap_has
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
            name: RUSTCONV_C2R_WSTR_FCABAF3CA758.as_ptr() as *const WCHAR,
            invoke: Some(
                WeakMap_set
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
    ]
};

static mut WeakMap_prototype_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_OBJECT,
        call: Some(
            WeakMap_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 5]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const WeakMap_prototype_props as *const builtin_prop_t,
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

static mut WeakMap_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_WEAKMAP,
        call: Some(
            WeakMap_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: 0,
        props: ::core::ptr::null::<builtin_prop_t>(),
        destructor: Some(WeakMap_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
        gc_traverse: Some(
            WeakMap_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    }
};


#[repr(C)]
pub struct MapInstance {
    pub dispex: jsdisp_t,
    pub map: wine_rb_tree,
    pub entries: list,
    pub size: usize,
}
pub type PMapInstance = *mut MapInstance;


#[repr(C)]
pub struct WeakMapInstance {
    pub dispex: jsdisp_t,
    pub map: rb_tree,
}
pub type PWeakMapInstance = *mut WeakMapInstance;
unsafe extern "C" fn jsval_map_compare(k: *const core::ffi::c_void, e: *const rb_entry) -> core::ffi::c_int {
    let entry: *const jsval_map_entry = WINE_RB_ENTRY_VALUE!(e, jsval_map_entry, entry);
    let key: *const jsval_t = k as *const jsval_t;

    if jsval_type((*entry).key) as u32 != jsval_type(*key) as u32 {
        return jsval_type((*entry).key) as core::ffi::c_int - jsval_type(*key) as core::ffi::c_int;
    }

    match jsval_type(*key) as u32 {
        JSV_UNDEFINED | JSV_NULL => return 0,
        JSV_OBJECT => {
            if get_object(*key) == get_object((*entry).key) {
                return 0;
            }
            return if get_object(*key) < get_object((*entry).key) {
                -1
            } else {
                1
            };
        }
        JSV_STRING => {
            return jsstr_cmp(get_string(*key), get_string((*entry).key));
        }
        JSV_NUMBER => {
            if isnan!(get_number(*key)) != 0 {
                return if isnan!(get_number((*entry).key)) != 0 {
                    0
                } else {
                    -1
                };
            }
            if isnan!(get_number((*entry).key)) != 0 {
                return 1;
            }

            /* native treats -0 differently than 0, so need to compare bitwise */
            let bits1: INT64 = core::mem::transmute::<f64, INT64>(get_number(*key));
            let bits2: INT64 = core::mem::transmute::<f64, INT64>(get_number((*entry).key));
            return if bits1 == bits2 {
                0
            } else if bits1 < bits2 {
                -1
            } else {
                1
            };
        }
        JSV_BOOL => {
            if get_bool(*key) == get_bool((*entry).key) {
                return 0;
            }
            return if get_bool(*key) != 0 {
                1
            } else {
                -1
            };
        }
        _ => {
            assert!(false);
            return 0;
        }
    }
}
unsafe extern "C" fn get_map_this(ctx: *mut script_ctx_t, vthis: jsval_t, ret: *mut *mut MapInstance) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    if is_object_instance(vthis) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }
    jsdisp = to_jsdisp(get_object(vthis));
    if jsdisp.is_null() || is_class(jsdisp, JSCLASS_MAP) == 0 {
        WARN!(b"not a Map object passed as 'this'\n\0".as_ptr() as PCHAR);
        return throw_error(ctx, JS_E_WRONG_THIS, RUSTCONV_WSTR_492DC439BBF6.as_ptr());
    }
    *ret = CONTAINING_RECORD!(jsdisp, MapInstance, dispex);
    return S_OK;
}
unsafe extern "C" fn get_set_this(ctx: *mut script_ctx_t, vthis: jsval_t, ret: *mut *mut MapInstance) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();

    if is_object_instance(vthis) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }
    jsdisp = to_jsdisp(get_object(vthis));
    if jsdisp.is_null() || is_class(jsdisp, JSCLASS_SET) == 0 {
        WARN!("not a Set object passed as 'this'\n");
        return throw_error(ctx, JS_E_WRONG_THIS, RUSTCONV_WSTR_F14038C0D77F.as_ptr());
    }

    *ret = CONTAINING_RECORD!(jsdisp, MapInstance, dispex);
    return S_OK;
}
unsafe extern "C" fn get_map_entry(map: *mut MapInstance, key: jsval_t) -> *mut jsval_map_entry {
    let mut key = key;
    let entry: *mut wine_rb_entry = wine_rb_get(&raw mut (*map).map, &raw mut key as *const core::ffi::c_void);
    if entry.is_null() {
        return core::ptr::null_mut();
    }
    (entry as *mut u8).sub(core::mem::offset_of!(jsval_map_entry, entry)) as *mut jsval_map_entry
}
unsafe extern "C" fn grab_map_entry(entry: *mut jsval_map_entry) {
    (*entry).ref_ = (*entry).ref_.wrapping_add(1);
}
unsafe extern "C" fn release_map_entry(entry: *mut jsval_map_entry) {
    (*entry).ref_ = (*entry).ref_.wrapping_sub(1);
    if (*entry).ref_ != 0 {
        return;
    }
    jsval_release((*entry).key);
    jsval_release((*entry).value);
    list_remove(core::ptr::addr_of_mut!((*entry).list_entry));
    free(entry as *mut core::ffi::c_void);
}
unsafe extern "C" fn delete_map_entry(map: *mut MapInstance, entry: *mut jsval_map_entry) {
    (*map).size = (*map).size.wrapping_sub(1);
    wine_rb_remove(core::ptr::addr_of_mut!((*map).map), core::ptr::addr_of_mut!((*entry).entry));
    (*entry).deleted = (TRUE as i32);
    release_map_entry(entry);
}
unsafe extern "C" fn set_map_entry(map: *mut MapInstance, key: jsval_t, value: jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut entry: *mut jsval_map_entry;
    let mut hres: HRESULT;
    entry = get_map_entry(map, key);
    if !entry.is_null() {
        let mut val: jsval_t = core::mem::zeroed();
        hres = jsval_copy(value, core::ptr::addr_of_mut!(val));
        if hres < 0 {
            return hres;
        }
        jsval_release((*entry).value);
        (*entry).value = val;
    } else {
        entry = calloc(1, (core::mem::size_of::<jsval_map_entry>()) as _) as *mut jsval_map_entry;
        if entry.is_null() {
            return E_OUTOFMEMORY;
        }
        hres = jsval_copy(key, core::ptr::addr_of_mut!((*entry).key));
        if hres >= 0 {
            hres = jsval_copy(value, core::ptr::addr_of_mut!((*entry).value));
            if hres < 0 {
                jsval_release((*entry).key);
            }
        }
        if hres < 0 {
            free(entry as *mut core::ffi::c_void);
            return hres;
        }
        grab_map_entry(entry);
        wine_rb_put(
            core::ptr::addr_of_mut!((*map).map),
            core::ptr::addr_of_mut!((*entry).key) as *const core::ffi::c_void,
            core::ptr::addr_of_mut!((*entry).entry),
        );
        list_add_tail(
            core::ptr::addr_of_mut!((*map).entries),
            core::ptr::addr_of_mut!((*entry).list_entry),
        );
        (*map).size = (*map).size.wrapping_add(1);
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn iterate_map(map: *mut MapInstance, ctx: *mut script_ctx_t, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut iter: *mut list = list_head(&raw mut (*map).entries);
    let mut context_this: jsval_t = jsval_undefined();
    let mut hres: HRESULT;

    if argc == 0 || is_object_instance(*argv.add(0 as usize)) == 0 {
        WINE_FIXME!("invalid callback %s\n", debugstr_jsval(if argc != 0 { *argv.add(0 as usize) } else { jsval_undefined() }));
        return E_FAIL;
    }

    if argc > 1 {
        context_this = *argv.add(1 as usize);
    }

    while !iter.is_null() {
        let mut entry: *mut jsval_map_entry = LIST_ENTRY!(iter, jsval_map_entry, list_entry) as *mut jsval_map_entry;
        let mut args: [jsval_t; 3] = core::mem::zeroed();
        let mut v: jsval_t = core::mem::zeroed();

        if (*entry).deleted != 0 {
            iter = list_next(&raw mut (*map).entries, iter);
            continue;
        }

        args[0 as usize] = (*entry).value;
        args[1 as usize] = (*entry).key;
        args[2 as usize] = jsval_obj(&raw mut (*map).dispex);
        grab_map_entry(entry);
        hres = disp_call_value(
            ctx,
            get_object(*argv.add(0 as usize)),
            context_this,
            DISPATCH_METHOD as WORD,
            ARRAY_SIZE!(args) as core::ffi::c_uint,
            args.as_mut_ptr(),
            &raw mut v,
        );
        iter = list_next(&raw mut (*map).entries, iter);
        release_map_entry(entry);
        if hres < 0 {
            return hres;
        }
        jsval_release(v);
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn Map_clear(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut entry: *mut jsval_map_entry = ::core::ptr::null_mut::<jsval_map_entry>();
    let mut entry2: *mut jsval_map_entry = ::core::ptr::null_mut::<jsval_map_entry>();
    let mut map: *mut MapInstance = ::core::ptr::null_mut::<MapInstance>();
    let mut hres: HRESULT;

    hres = get_map_this(ctx, vthis, &raw mut map);
    if hres < 0 {
        return hres;
    }

    entry = ((*map).entries.next as *mut u8)
        .sub(core::mem::offset_of!(jsval_map_entry, list_entry)) as *mut jsval_map_entry;
    entry2 = ((*entry).list_entry.next as *mut u8)
        .sub(core::mem::offset_of!(jsval_map_entry, list_entry)) as *mut jsval_map_entry;
    while core::ptr::addr_of_mut!((*entry).list_entry) != core::ptr::addr_of_mut!((*map).entries) {
        delete_map_entry(map, entry);
        entry = entry2;
        entry2 = ((*entry).list_entry.next as *mut u8)
            .sub(core::mem::offset_of!(jsval_map_entry, list_entry)) as *mut jsval_map_entry;
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn Map_delete(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: jsval_t = if argc >= 1 as ::core::ffi::c_uint {
        *argv.offset(0 as isize)
    } else {
        jsval_undefined()
    };
    let mut entry: *mut jsval_map_entry = core::ptr::null_mut();
    let mut map: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = get_map_this(ctx, vthis, core::ptr::addr_of_mut!(map));
    if hres < 0 as HRESULT {
        return hres;
    }

    entry = get_map_entry(map, key);
    if !entry.is_null() {
        delete_map_entry(map, entry);
    }
    if !r.is_null() {
        *r = jsval_bool(!entry.is_null() as ::core::ffi::c_int);
    }
    return S_OK as HRESULT;
}
unsafe extern "C" fn Map_forEach(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut map: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;
    let _ = flags;

    hres = get_map_this(ctx, vthis, core::ptr::addr_of_mut!(map));
    if hres < 0 {
        return hres;
    }

    return iterate_map(map, ctx, argc, argv, r);
}
unsafe extern "C" fn Map_get(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: jsval_t = if argc >= 1 {
        *argv.offset(0 as isize)
    } else {
        jsval_undefined()
    };
    let mut entry: *mut jsval_map_entry = core::ptr::null_mut();
    let mut map: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    hres = get_map_this(ctx, vthis, &raw mut map);
    if hres < 0 {
        return hres;
    }
    entry = get_map_entry(map, key);
    if entry.is_null() {
        if !r.is_null() {
            *r = jsval_undefined();
        }
        return S_OK;
    }
    if !r.is_null() {
        jsval_copy((*entry).value, r)
    } else {
        S_OK
    }
}
unsafe extern "C" fn Map_set(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: jsval_t = if argc >= 1 {
        *argv.offset(0 as isize)
    } else {
        jsval_undefined()
    };
    let value: jsval_t = if argc >= 2 {
        *argv.offset(1 as isize)
    } else {
        jsval_undefined()
    };
    let mut map: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_map_this(ctx, vthis, core::ptr::addr_of_mut!(map));
    if hres < 0 {
        return hres;
    }

    return set_map_entry(map, key, value, r);
}
unsafe extern "C" fn Map_has(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: jsval_t = if argc >= 1 {
        *argv.offset(0 as isize)
    } else {
        jsval_undefined()
    };
    let mut entry: *mut jsval_map_entry;
    let mut map: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_map_this(ctx, vthis, &raw mut map);
    if hres < 0 {
        return hres;
    }

    entry = get_map_entry(map, key);
    if !r.is_null() {
        *r = jsval_bool((!entry.is_null()) as ::core::ffi::c_int);
    }
    S_OK
}
unsafe extern "C" fn Map_get_size(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let map: *mut MapInstance = jsthis as *mut MapInstance;

    *r = jsval_number((*map).size as f64);
    return S_OK;
}

unsafe extern "C" fn Map_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: unsigned,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    WINE_FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "C" fn Map_destructor(dispex: *mut jsdisp_t) {
    let map: *mut MapInstance = dispex as *mut MapInstance;
    while list_empty(core::ptr::addr_of_mut!((*map).entries)) == 0 {
        let entry: *mut jsval_map_entry = (list_head(core::ptr::addr_of_mut!((*map).entries)) as *mut u8)
            .sub(core::mem::offset_of!(jsval_map_entry, list_entry)) as *mut jsval_map_entry;
        assert!((*entry).deleted == 0);
        release_map_entry(entry);
    }
}
unsafe extern "C" fn Map_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, dispex: *mut jsdisp_t) -> HRESULT {
    let map: *mut MapInstance = dispex as *mut MapInstance;
    let mut entry: *mut jsval_map_entry = core::ptr::null_mut();
    let mut entry2: *mut jsval_map_entry = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    if op == GC_TRAVERSE_UNLINK {
        entry = ((*map).entries.next as *mut u8)
            .offset(-(core::mem::offset_of!(jsval_map_entry, list_entry) as isize))
            as *mut jsval_map_entry;
        entry2 = ((*entry).list_entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(jsval_map_entry, list_entry) as isize))
            as *mut jsval_map_entry;
        while core::ptr::addr_of_mut!((*entry).list_entry) != core::ptr::addr_of_mut!((*map).entries) {
            release_map_entry(entry);
            entry = entry2;
            entry2 = ((*entry).list_entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(jsval_map_entry, list_entry) as isize))
                as *mut jsval_map_entry;
        }
        wine_rb_destroy(core::ptr::addr_of_mut!((*map).map), None, core::ptr::null_mut());
        return S_OK;
    }

    entry = ((*map).entries.next as *mut u8)
        .offset(-(core::mem::offset_of!(jsval_map_entry, list_entry) as isize))
        as *mut jsval_map_entry;
    while core::ptr::addr_of_mut!((*entry).list_entry) != core::ptr::addr_of_mut!((*map).entries) {
        hres = gc_process_linked_val(gc_ctx, op, dispex, core::ptr::addr_of_mut!((*entry).key));
        if hres < 0 {
            return hres;
        }
        hres = gc_process_linked_val(gc_ctx, op, dispex, core::ptr::addr_of_mut!((*entry).value));
        if hres < 0 {
            return hres;
        }
        entry = ((*entry).list_entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(jsval_map_entry, list_entry) as isize))
            as *mut jsval_map_entry;
    }
    return S_OK;
}
unsafe extern "C" fn Map_constructor(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    if flags == (DISPATCH_CONSTRUCT as WORD) {
        TRACE!(b"\n\0".as_ptr() as PCHAR);

        if r.is_null() {
            return S_OK;
        }
        let map: *mut MapInstance =
            calloc(1, (::core::mem::size_of::<MapInstance>()) as _)
                as *mut MapInstance;
        if map.is_null() {
            return E_OUTOFMEMORY;
        }

        let hres: HRESULT = init_dispex(
            &raw mut (*map).dispex,
            ctx,
            &raw const Map_info,
            (*ctx).__bindgen_anon_1.__bindgen_anon_1.map_prototype,
        );
        if hres < 0 {
            return hres;
        }

        wine_rb_init(&raw mut (*map).map, Some(jsval_map_compare));
        list_init(&raw mut (*map).entries);
        *r = jsval_obj(&raw mut (*map).dispex);
        return S_OK;
    }

    if flags == (DISPATCH_METHOD as WORD) {
        return throw_error(ctx, JS_E_WRONG_THIS, RUSTCONV_WSTR_492DC439BBF6.as_ptr());
    }

    FIXME!(
        b"unimplemented flags %x\n\0".as_ptr() as PCHAR,
        flags as ::core::ffi::c_uint,
    );
    E_NOTIMPL
}
unsafe extern "C" fn Set_add(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: jsval_t = if argc != 0 {
        *argv.offset(0 as isize)
    } else {
        jsval_undefined()
    };
    let mut set: *mut MapInstance = core::ptr::null_mut();
    let hres: HRESULT = get_set_this(ctx, vthis, &raw mut set);
    if hres < 0 {
        return hres;
    }

    return set_map_entry(set, key, key, r);
}
unsafe extern "C" fn Set_clear(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut entry: *mut jsval_map_entry = core::ptr::null_mut();
    let mut entry2: *mut jsval_map_entry = core::ptr::null_mut();
    let mut set: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_set_this(ctx, vthis, &mut set);
    if hres < 0 {
        return hres;
    }

    entry = ((*set).entries.next as *mut u8).offset(-(core::mem::offset_of!(jsval_map_entry, list_entry) as isize)) as *mut jsval_map_entry;
    entry2 = ((*entry).list_entry.next as *mut u8).offset(-(core::mem::offset_of!(jsval_map_entry, list_entry) as isize)) as *mut jsval_map_entry;
    while core::ptr::addr_of_mut!((*entry).list_entry) != core::ptr::addr_of_mut!((*set).entries) {
        delete_map_entry(set, entry);
        entry = entry2;
        entry2 = ((*entry).list_entry.next as *mut u8).offset(-(core::mem::offset_of!(jsval_map_entry, list_entry) as isize)) as *mut jsval_map_entry;
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn Set_delete(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: jsval_t = if argc != 0 {
        *argv.add(0 as usize)
    } else {
        jsval_undefined()
    };
    let mut entry: *mut jsval_map_entry = core::ptr::null_mut();
    let mut set: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_set_this(ctx, vthis, core::ptr::addr_of_mut!(set));
    if hres < 0 {
        return hres;
    }

    entry = get_map_entry(set, key);
    if !entry.is_null() {
        delete_map_entry(set, entry);
    }
    if !r.is_null() {
        *r = jsval_bool((!entry.is_null()) as ::core::ffi::c_int);
    }
    return S_OK;
}
unsafe extern "C" fn Set_forEach(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut set: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_set_this(ctx, vthis, &raw mut set);
    if hres < 0 {
        return hres;
    }

    return iterate_map(set, ctx, argc, argv, r);
}
unsafe extern "C" fn Set_has(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: jsval_t = if argc != 0 {
        *argv.add(0 as usize)
    } else {
        jsval_undefined()
    };
    let mut entry: *mut jsval_map_entry;
    let mut set: *mut MapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_set_this(ctx, vthis, &raw mut set);
    if hres < 0 as HRESULT {
        return hres;
    }

    entry = get_map_entry(set, key);
    if !r.is_null() {
        *r = jsval_bool((!entry.is_null()) as ::core::ffi::c_int);
    }
    return S_OK as HRESULT;
}

unsafe extern "C" fn Set_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: unsigned,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    WINE_FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "C" fn Set_constructor(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut set: *mut MapInstance = ::core::ptr::null_mut::<MapInstance>();
    let mut hres: HRESULT = 0;
    match (flags as ::core::ffi::c_int) as u32 {
        DISPATCH_CONSTRUCT => {
            WINE_TRACE!("\n");
            if r.is_null() {
                return S_OK;
            }
            set = calloc(1, (::core::mem::size_of::<MapInstance>() as size_t) as _)
                as *mut MapInstance;
            if set.is_null() {
                return E_OUTOFMEMORY;
            }
            hres = init_dispex(
                &raw mut (*set).dispex,
                ctx,
                &raw const Set_info,
                (*ctx).__bindgen_anon_1.__bindgen_anon_1.set_prototype,
            );
            if hres < 0 {
                return hres;
            }
            wine_rb_init(
                &raw mut (*set).map,
                Some(
                    jsval_map_compare
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const rb_entry,
                        ) -> ::core::ffi::c_int,
                ),
            );
            list_init(&raw mut (*set).entries);
            *r = jsval_obj(&raw mut (*set).dispex);
            return S_OK;
        }
        DISPATCH_METHOD => {
            return throw_error(ctx, JS_E_WRONG_THIS, RUSTCONV_WSTR_F14038C0D77F.as_ptr());
        }
        _ => {
            WINE_FIXME!("unimplemented flags %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    };
}

unsafe extern "C" fn weakmap_compare(k: *const core::ffi::c_void, e: *const rb_entry) -> core::ffi::c_int {
    let a: ULONG_PTR = k as ULONG_PTR;
    let b: ULONG_PTR = (*RB_ENTRY_VALUE!(e, weakmap_entry, entry)).key as ULONG_PTR;
    (a > b) as core::ffi::c_int - (a < b) as core::ffi::c_int
}
unsafe extern "C" fn get_weakmap_this(ctx: *mut script_ctx_t, vthis: jsval_t, ret: *mut *mut WeakMapInstance) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();

    if is_object_instance(vthis) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }
    jsdisp = to_jsdisp(get_object(vthis));
    if jsdisp.is_null() || is_class(jsdisp, JSCLASS_WEAKMAP) == 0 {
        WARN!(b"not a WeakMap object passed as 'this'\n\0".as_ptr() as PCHAR);
        throw_error(ctx, JS_E_WRONG_THIS, RUSTCONV_WSTR_45672EF43D5C.as_ptr());
        return DISP_E_EXCEPTION;
    }

    *ret = CONTAINING_RECORD!(jsdisp, WeakMapInstance, dispex);
    return S_OK;
}
unsafe extern "C" fn get_weakmap_entry(weakmap: *mut WeakMapInstance, key: *mut jsdisp_t) -> *mut weakmap_entry {
    let mut entry: *mut rb_entry = core::ptr::null_mut();
    entry = rb_get(core::ptr::addr_of_mut!((*weakmap).map), key as *const core::ffi::c_void);
    if entry.is_null() {
        return core::ptr::null_mut();
    }
    (entry as ULONG_PTR).wrapping_sub(core::mem::offset_of!(weakmap_entry, entry) as ULONG_PTR) as *mut weakmap_entry
}
#[no_mangle]
pub unsafe extern "C" fn remove_weakmap_entry(entry: *mut weakmap_entry) {
    let weakmap: *mut WeakMapInstance = (*entry).weakmap as *mut WeakMapInstance;
    let next: *mut list = (*entry).weak_refs_entry.next;

    if (*next).next != core::ptr::addr_of_mut!((*entry).weak_refs_entry) {
        list_remove(core::ptr::addr_of_mut!((*entry).weak_refs_entry));
    } else {
        let weak_refs_entry: *mut weak_refs_entry = (next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(weak_refs_entry, list)
                as core::ffi::c_ulonglong as isize),
        ) as *mut weak_refs_entry;
        (*(*entry).key).has_weak_refs = (FALSE as u8);
        rb_remove(
            core::ptr::addr_of_mut!((*(*(*(*entry).key).ctx).thread_data).weak_refs),
            core::ptr::addr_of_mut!((*weak_refs_entry).entry),
        );
        free(weak_refs_entry as *mut core::ffi::c_void);
    }
    rb_remove(
        core::ptr::addr_of_mut!((*weakmap).map),
        core::ptr::addr_of_mut!((*entry).entry),
    );
    jsval_release((*entry).value);
    free(entry as *mut core::ffi::c_void);
}
unsafe extern "C" fn WeakMap_clear(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut weakmap: *mut WeakMapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_weakmap_this(ctx, vthis, &raw mut weakmap);
    if hres < 0 {
        return hres;
    }

    while !(*weakmap).map.root.is_null() {
        remove_weakmap_entry(RB_ENTRY_VALUE!((*weakmap).map.root, weakmap_entry, entry));
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn WeakMap_delete(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let key: *mut jsdisp_t = if argc >= 1 && is_object_instance(*argv.offset((0) as isize)) != 0 {
        to_jsdisp(get_object(*argv.offset((0) as isize)))
    } else {
        core::ptr::null_mut()
    };
    let mut entry: *mut weakmap_entry = core::ptr::null_mut();
    let mut weakmap: *mut WeakMapInstance = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = get_weakmap_this(ctx, vthis, &raw mut weakmap);
    if hres < 0 {
        return hres;
    }

    entry = get_weakmap_entry(weakmap, key);
    if !entry.is_null() {
        remove_weakmap_entry(entry);
    }
    if !r.is_null() {
        *r = jsval_bool(!entry.is_null() as core::ffi::c_int);
    }
    return S_OK;
}
unsafe extern "C" fn WeakMap_get(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: *mut jsdisp_t = if argc >= 1 && is_object_instance(*argv.offset(0 as isize)) != 0 {
        to_jsdisp(get_object(*argv.offset(0 as isize)))
    } else {
        core::ptr::null_mut()
    };
    let mut entry: *mut weakmap_entry = core::ptr::null_mut();
    let mut weakmap: *mut WeakMapInstance = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = get_weakmap_this(ctx, vthis, core::ptr::addr_of_mut!(weakmap));
    if hres < 0 {
        return hres;
    }

    entry = get_weakmap_entry(weakmap, key);
    if entry.is_null() {
        if !r.is_null() {
            *r = jsval_undefined();
        }
        return S_OK;
    }

    return if !r.is_null() {
        jsval_copy((*entry).value, r)
    } else {
        S_OK
    };
}
unsafe extern "C" fn WeakMap_set(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut key: *mut jsdisp_t = if argc >= 1 && is_object_instance(*argv.offset(0 as isize)) != 0 {
        to_jsdisp(get_object(*argv.offset(0 as isize)))
    } else {
        core::ptr::null_mut()
    };
    let mut value: jsval_t = if argc >= 2 {
        *argv.offset(1 as isize)
    } else {
        jsval_undefined()
    };
    let mut entry: *mut weakmap_entry;
    let mut weakmap: *mut WeakMapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_weakmap_this(ctx, vthis, core::ptr::addr_of_mut!(weakmap));
    if hres < 0 {
        return hres;
    }

    if key.is_null() {
        return JS_E_KEY_NOT_OBJECT;
    }

    entry = get_weakmap_entry(weakmap, key);
    if !entry.is_null() {
        let mut val: jsval_t = core::mem::zeroed();
        hres = jsval_copy(value, core::ptr::addr_of_mut!(val));
        if hres < 0 {
            return hres;
        }

        jsval_release((*entry).value);
        (*entry).value = val;
    } else {
        let mut weak_refs_entry: *mut weak_refs_entry;

        entry = malloc(core::mem::size_of::<weakmap_entry>() as size_t) as *mut weakmap_entry;
        if entry.is_null() {
            return E_OUTOFMEMORY;
        }

        hres = jsval_copy(value, core::ptr::addr_of_mut!((*entry).value));
        if hres < 0 {
            free(entry as *mut core::ffi::c_void);
            return hres;
        }

        if (*key).has_weak_refs != 0 {
            weak_refs_entry = RB_ENTRY_VALUE!(
                rb_get(
                    core::ptr::addr_of_mut!((*(*ctx).thread_data).weak_refs),
                    key as *const core::ffi::c_void,
                ),
                weak_refs_entry,
                entry
            );
        } else {
            weak_refs_entry = malloc(core::mem::size_of::<weak_refs_entry>() as size_t) as *mut weak_refs_entry;
            if weak_refs_entry.is_null() {
                jsval_release((*entry).value);
                free(entry as *mut core::ffi::c_void);
                return E_OUTOFMEMORY;
            }
            rb_put(
                core::ptr::addr_of_mut!((*(*ctx).thread_data).weak_refs),
                key as *const core::ffi::c_void,
                core::ptr::addr_of_mut!((*weak_refs_entry).entry),
            );
            list_init(core::ptr::addr_of_mut!((*weak_refs_entry).list));
            (*key).has_weak_refs = TRUE as BOOLEAN;
        }
        list_add_tail(
            core::ptr::addr_of_mut!((*weak_refs_entry).list),
            core::ptr::addr_of_mut!((*entry).weak_refs_entry),
        );

        (*entry).key = key;
        (*entry).weakmap = core::ptr::addr_of_mut!((*weakmap).dispex);
        rb_put(
            core::ptr::addr_of_mut!((*weakmap).map),
            key as *const core::ffi::c_void,
            core::ptr::addr_of_mut!((*entry).entry),
        );
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn WeakMap_has(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let key: *mut jsdisp_t = if argc >= 1 && is_object_instance(*argv.add(0)) != 0 { to_jsdisp(get_object(*argv.add(0))) } else { core::ptr::null_mut() };
    let mut weakmap: *mut WeakMapInstance = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = get_weakmap_this(ctx, vthis, core::ptr::addr_of_mut!(weakmap));
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_bool((!get_weakmap_entry(weakmap, key).is_null()) as ::core::ffi::c_int);
    }
    S_OK
}

unsafe extern "C" fn WeakMap_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: unsigned,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    WINE_FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "C" fn WeakMap_destructor(dispex: *mut jsdisp_t) {
    let weakmap: *mut WeakMapInstance = dispex as *mut WeakMapInstance;
    while !(*weakmap).map.root.is_null() {
        remove_weakmap_entry(RB_ENTRY_VALUE!((*weakmap).map.root, weakmap_entry, entry));
    }
}
unsafe extern "C" fn WeakMap_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, dispex: *mut jsdisp_t) -> HRESULT {
    let weakmap: *mut WeakMapInstance = dispex as *mut WeakMapInstance;
    let mut entry: *mut weakmap_entry;
    let mut hres: HRESULT;
    if op == GC_TRAVERSE_UNLINK {
        while !(*weakmap).map.root.is_null() {
            remove_weakmap_entry(RB_ENTRY_VALUE!((*weakmap).map.root, weakmap_entry, entry));
        }
        return S_OK;
    }
    entry = (rb_head((*weakmap).map.root) as *mut u8).offset(-0isize) as *mut weakmap_entry;
    while !entry.is_null() {
        if !(op == GC_TRAVERSE && (*(*entry).key).gc_marked != 0) {
            hres = gc_process_linked_val(gc_ctx, op, dispex, &raw mut (*entry).value);
            if hres < 0 {
                return hres;
            }
        }
        entry = (rb_next(&raw mut (*entry).entry) as *mut u8).offset(-0isize) as *mut weakmap_entry;
    }
    S_OK
}
unsafe extern "C" fn WeakMap_constructor(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut weakmap: *mut WeakMapInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    match (flags) as u32 {
        DISPATCH_CONSTRUCT => {
            if r.is_null() {
                return S_OK;
            }
            weakmap = calloc(
                1,
                (core::mem::size_of::<WeakMapInstance>()) as _,
            ) as *mut WeakMapInstance;
            if weakmap.is_null() {
                return E_OUTOFMEMORY;
            }

            hres = init_dispex(
                core::ptr::addr_of_mut!((*weakmap).dispex),
                ctx,
                core::ptr::addr_of!(WeakMap_info),
                (*ctx).__bindgen_anon_1.__bindgen_anon_1.weakmap_prototype,
            );
            if hres < 0 {
                return hres;
            }

            rb_init(
                core::ptr::addr_of_mut!((*weakmap).map),
                Some(
                    weakmap_compare
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const rb_entry,
                        ) -> ::core::ffi::c_int,
                ),
            );
            *r = jsval_obj(core::ptr::addr_of_mut!((*weakmap).dispex));
            return S_OK;
        }

        DISPATCH_METHOD => {
            return throw_error(ctx, JS_E_WRONG_THIS, RUSTCONV_WSTR_45672EF43D5C.as_ptr());
        }

        _ => {
            WINE_FIXME!("unimplemented flags %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_set_constructor(ctx: *mut script_ctx_t) -> HRESULT {
    let mut constructor: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if ((*ctx).version) < SCRIPTLANGUAGEVERSION_ES6 {
        return S_OK;
    }

    hres = create_dispex(
        ctx,
        &raw const Set_prototype_info,
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype,
        &raw mut (*ctx).__bindgen_anon_1.__bindgen_anon_1.set_prototype,
    );
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(Set_constructor),
        RUSTCONV_WSTR_F14038C0D77F.as_ptr(),
        core::ptr::null_mut(),
        PROPF_CONSTR,
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.set_prototype,
        &raw mut constructor,
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_F14038C0D77F.as_ptr(),
        PROPF_CONFIGURABLE | PROPF_WRITABLE,
        jsval_obj(constructor),
    );
    jsdisp_release(constructor);
    if hres < 0 {
        return hres;
    }

    hres = create_dispex(
        ctx,
        &raw const Map_prototype_info,
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype,
        &raw mut (*ctx).__bindgen_anon_1.__bindgen_anon_1.map_prototype,
    );
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(Map_constructor),
        RUSTCONV_WSTR_492DC439BBF6.as_ptr(),
        core::ptr::null_mut(),
        PROPF_CONSTR,
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.map_prototype,
        &raw mut constructor,
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_492DC439BBF6.as_ptr(),
        PROPF_CONFIGURABLE | PROPF_WRITABLE,
        jsval_obj(constructor),
    );
    jsdisp_release(constructor);
    if hres < 0 {
        return hres;
    }

    hres = create_dispex(
        ctx,
        &raw const WeakMap_prototype_info,
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype,
        &raw mut (*ctx).__bindgen_anon_1.__bindgen_anon_1.weakmap_prototype,
    );
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(WeakMap_constructor),
        RUSTCONV_WSTR_45672EF43D5C.as_ptr(),
        core::ptr::null_mut(),
        PROPF_CONSTR,
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.weakmap_prototype,
        &raw mut constructor,
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_45672EF43D5C.as_ptr(),
        PROPF_CONFIGURABLE | PROPF_WRITABLE,
        jsval_obj(constructor),
    );
    jsdisp_release(constructor);
    return hres;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2021 Jacek Caban for CodeWeavers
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
// #include <assert.h>
// #include <math.h>
//
// #include "jscript.h"
//
// #include "wine/rbtree.h"
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct {
//     jsdisp_t dispex;
//     struct wine_rb_tree map;
//     struct list entries;
//     size_t size;
// } MapInstance;
//
// struct jsval_map_entry {
//     struct wine_rb_entry entry;
//     jsval_t key;
//     jsval_t value;
//
//     /*
//      * We need to maintain a list as well to support traversal in forEach.
//      * If the entry is removed while being processed by forEach, it's
//      * still kept in the list and released later, when it's safe.
//      */
//     struct list list_entry;
//     unsigned int ref;
//     BOOL deleted;
// };
//
// static int jsval_map_compare(const void *k, const struct wine_rb_entry *e)
// {
//     const struct jsval_map_entry *entry = WINE_RB_ENTRY_VALUE(e, const struct jsval_map_entry, entry);
//     const jsval_t *key = k;
//     union {
//         double d;
//         INT64 n;
//     } bits1, bits2;
//
//     if(jsval_type(entry->key) != jsval_type(*key))
//         return (int)jsval_type(entry->key) - (int)jsval_type(*key);
//
//     switch(jsval_type(*key)) {
//     case JSV_UNDEFINED:
//     case JSV_NULL:
//         return 0;
//     case JSV_OBJECT:
//         if(get_object(*key) == get_object(entry->key)) return 0;
//         return get_object(*key) < get_object(entry->key) ? -1 : 1;
//     case JSV_STRING:
//         return jsstr_cmp(get_string(*key), get_string(entry->key));
//     case JSV_NUMBER:
//         if(isnan(get_number(*key))) return isnan(get_number(entry->key)) ? 0 : -1;
//         if(isnan(get_number(entry->key))) return 1;
//
//         /* native treats -0 differently than 0, so need to compare bitwise */
//         bits1.d = get_number(*key);
//         bits2.d = get_number(entry->key);
//         return (bits1.n == bits2.n) ? 0 : (bits1.n < bits2.n ? -1 : 1);
//     case JSV_BOOL:
//         if(get_bool(*key) == get_bool(entry->key)) return 0;
//         return get_bool(*key) ? 1 : -1;
//     default:
//         assert(0);
//         return 0;
//     }
// }
//
// static HRESULT get_map_this(script_ctx_t *ctx, jsval_t vthis, MapInstance **ret)
// {
//     jsdisp_t *jsdisp;
//
//     if(!is_object_instance(vthis))
//         return JS_E_OBJECT_EXPECTED;
//     if(!(jsdisp = to_jsdisp(get_object(vthis))) || !is_class(jsdisp, JSCLASS_MAP)) {
//         WARN("not a Map object passed as 'this'\n");
//         return throw_error(ctx, JS_E_WRONG_THIS, L"Map");
//     }
//
//     *ret = CONTAINING_RECORD(jsdisp, MapInstance, dispex);
//     return S_OK;
// }
//
// static HRESULT get_set_this(script_ctx_t *ctx, jsval_t vthis, MapInstance **ret)
// {
//     jsdisp_t *jsdisp;
//
//     if(!is_object_instance(vthis))
//         return JS_E_OBJECT_EXPECTED;
//     if(!(jsdisp = to_jsdisp(get_object(vthis))) || !is_class(jsdisp, JSCLASS_SET)) {
//         WARN("not a Set object passed as 'this'\n");
//         return throw_error(ctx, JS_E_WRONG_THIS, L"Set");
//     }
//
//     *ret = CONTAINING_RECORD(jsdisp, MapInstance, dispex);
//     return S_OK;
// }
//
// static struct jsval_map_entry *get_map_entry(MapInstance *map, jsval_t key)
// {
//     struct wine_rb_entry *entry;
//     if(!(entry = wine_rb_get(&map->map, &key))) return NULL;
//     return CONTAINING_RECORD(entry, struct jsval_map_entry, entry);
// }
//
// static void grab_map_entry(struct jsval_map_entry *entry)
// {
//     entry->ref++;
// }
//
// static void release_map_entry(struct jsval_map_entry *entry)
// {
//     if(--entry->ref) return;
//     jsval_release(entry->key);
//     jsval_release(entry->value);
//     list_remove(&entry->list_entry);
//     free(entry);
// }
//
// static void delete_map_entry(MapInstance *map, struct jsval_map_entry *entry)
// {
//     map->size--;
//     wine_rb_remove(&map->map, &entry->entry);
//     entry->deleted = TRUE;
//     release_map_entry(entry);
// }
//
// static HRESULT set_map_entry(MapInstance *map, jsval_t key, jsval_t value, jsval_t *r)
// {
//     struct jsval_map_entry *entry;
//     HRESULT hres;
//
//     if((entry = get_map_entry(map, key))) {
//         jsval_t val;
//         hres = jsval_copy(value, &val);
//         if(FAILED(hres))
//             return hres;
//
//         jsval_release(entry->value);
//         entry->value = val;
//     }else {
//         if(!(entry = calloc(1, sizeof(*entry)))) return E_OUTOFMEMORY;
//
//         hres = jsval_copy(key, &entry->key);
//         if(SUCCEEDED(hres)) {
//             hres = jsval_copy(value, &entry->value);
//             if(FAILED(hres))
//                 jsval_release(entry->key);
//         }
//         if(FAILED(hres)) {
//             free(entry);
//             return hres;
//         }
//         grab_map_entry(entry);
//         wine_rb_put(&map->map, &entry->key, &entry->entry);
//         list_add_tail(&map->entries, &entry->list_entry);
//         map->size++;
//     }
//
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT iterate_map(MapInstance *map, script_ctx_t *ctx, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     struct list *iter = list_head(&map->entries);
//     jsval_t context_this = jsval_undefined();
//     HRESULT hres;
//
//     if(!argc || !is_object_instance(argv[0])) {
//         FIXME("invalid callback %s\n", debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//         return E_FAIL;
//     }
//
//     if(argc > 1)
//         context_this = argv[1];
//
//     while(iter) {
//         struct jsval_map_entry *entry = LIST_ENTRY!(iter, struct jsval_map_entry, list_entry);
//         jsval_t args[3], v;
//
//         if(entry->deleted) {
//             iter = list_next(&map->entries, iter);
//             continue;
//         }
//
//         args[0] = entry->value;
//         args[1] = entry->key;
//         args[2] = jsval_obj(&map->dispex);
//         grab_map_entry(entry);
//         hres = disp_call_value(ctx, get_object(argv[0]), context_this, DISPATCH_METHOD, ARRAY_SIZE(args), args, &v);
//         iter = list_next(&map->entries, iter);
//         release_map_entry(entry);
//         if(FAILED(hres))
//             return hres;
//         jsval_release(v);
//     }
//
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT Map_clear(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     struct jsval_map_entry *entry, *entry2;
//     MapInstance *map;
//     HRESULT hres;
//
//     hres = get_map_this(ctx, vthis, &map);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p\n", map);
//
//     LIST_FOR_EACH_ENTRY_SAFE(entry, entry2, &map->entries, struct jsval_map_entry, list_entry)
//         delete_map_entry(map, entry);
//
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT Map_delete(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t key = argc >= 1 ? argv[0] : jsval_undefined();
//     struct jsval_map_entry *entry;
//     MapInstance *map;
//     HRESULT hres;
//
//     hres = get_map_this(ctx, vthis, &map);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s)\n", map, debugstr_jsval(key));
//
//     if((entry = get_map_entry(map, key))) delete_map_entry(map, entry);
//     if(r) *r = jsval_bool(!!entry);
//     return S_OK;
// }
//
// static HRESULT Map_forEach(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     MapInstance *map;
//     HRESULT hres;
//
//     hres = get_map_this(ctx, vthis, &map);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s)\n", map, debugstr_jsval(argc >= 1 ? argv[0] : jsval_undefined()));
//
//     return iterate_map(map, ctx, argc, argv, r);
// }
//
// static HRESULT Map_get(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t key = argc >= 1 ? argv[0] : jsval_undefined();
//     struct jsval_map_entry *entry;
//     MapInstance *map;
//     HRESULT hres;
//
//     hres = get_map_this(ctx, vthis, &map);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s)\n", map, debugstr_jsval(key));
//
//     if(!(entry = get_map_entry(map, key))) {
//         if(r) *r = jsval_undefined();
//         return S_OK;
//     }
//
//     return r ? jsval_copy(entry->value, r) : S_OK;
// }
//
// static HRESULT Map_set(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t key = argc >= 1 ? argv[0] : jsval_undefined();
//     jsval_t value = argc >= 2 ? argv[1] : jsval_undefined();
//     MapInstance *map;
//     HRESULT hres;
//
//     hres = get_map_this(ctx, vthis, &map);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s %s)\n", map, debugstr_jsval(key), debugstr_jsval(value));
//
//     return set_map_entry(map, key, value, r);
// }
//
// static HRESULT Map_has(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t key = argc >= 1 ? argv[0] : jsval_undefined();
//     struct jsval_map_entry *entry;
//     MapInstance *map;
//     HRESULT hres;
//
//     hres = get_map_this(ctx, vthis, &map);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s)\n", map, debugstr_jsval(key));
//
//     entry = get_map_entry(map, key);
//     if(r) *r = jsval_bool(!!entry);
//     return S_OK;
// }
//
// static HRESULT Map_get_size(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     MapInstance *map = (MapInstance*)jsthis;
//
//     TRACE("%p\n", map);
//
//     *r = jsval_number(map->size);
//     return S_OK;
// }
//
// static HRESULT Map_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static void Map_destructor(jsdisp_t *dispex)
// {
//     MapInstance *map = (MapInstance*)dispex;
//
//     while(!list_empty(&map->entries)) {
//         struct jsval_map_entry *entry = LIST_ENTRY!(list_head(&map->entries),
//                                                    struct jsval_map_entry, list_entry);
//         assert(!entry->deleted);
//         release_map_entry(entry);
//     }
// }
//
// static HRESULT Map_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *dispex)
// {
//     MapInstance *map = (MapInstance*)dispex;
//     struct jsval_map_entry *entry, *entry2;
//     HRESULT hres;
//
//     if(op == GC_TRAVERSE_UNLINK) {
//         LIST_FOR_EACH_ENTRY_SAFE(entry, entry2, &map->entries, struct jsval_map_entry, list_entry)
//             release_map_entry(entry);
//         wine_rb_destroy(&map->map, NULL, NULL);
//         return S_OK;
//     }
//
//     LIST_FOR_EACH_ENTRY(entry, &map->entries, struct jsval_map_entry, list_entry) {
//         hres = gc_process_linked_val(gc_ctx, op, dispex, &entry->key);
//         if(FAILED(hres))
//             return hres;
//         hres = gc_process_linked_val(gc_ctx, op, dispex, &entry->value);
//         if(FAILED(hres))
//             return hres;
//     }
//     return S_OK;
// }
//
// static const builtin_prop_t Map_prototype_props[] = {
//     {L"clear",      Map_clear,     PROPF_METHOD},
//     {L"delete" ,    Map_delete,    PROPF_METHOD|1},
//     {L"forEach",    Map_forEach,   PROPF_METHOD|1},
//     {L"get",        Map_get,       PROPF_METHOD|1},
//     {L"has",        Map_has,       PROPF_METHOD|1},
//     {L"set",        Map_set,       PROPF_METHOD|2},
// };
//
// static const builtin_prop_t Map_props[] = {
//     {L"size",       NULL,0,        Map_get_size, builtin_set_const},
// };
//
// static const builtin_info_t Map_prototype_info = {
//     .class     = JSCLASS_OBJECT,
//     .call      = Map_value,
//     .props_cnt = ARRAY_SIZE(Map_prototype_props),
//     .props     = Map_prototype_props,
// };
//
// static const builtin_info_t Map_info = {
//     .class       = JSCLASS_MAP,
//     .call        = Map_value,
//     .props_cnt   = ARRAY_SIZE(Map_props),
//     .props       = Map_props,
//     .destructor  = Map_destructor,
//     .gc_traverse = Map_gc_traverse,
// };
//
// static HRESULT Map_constructor(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     MapInstance *map;
//     HRESULT hres;
//
//     switch(flags) {
//     case DISPATCH_CONSTRUCT:
//         TRACE("\n");
//
//         if(!r)
//             return S_OK;
//         if(!(map = calloc(1, sizeof(*map))))
//             return E_OUTOFMEMORY;
//
//         hres = init_dispex(&map->dispex, ctx, &Map_info, ctx->map_prototype);
//         if(FAILED(hres))
//             return hres;
//
//         wine_rb_init(&map->map, jsval_map_compare);
//         list_init(&map->entries);
//         *r = jsval_obj(&map->dispex);
//         return S_OK;
//
//     case DISPATCH_METHOD:
//         return throw_error(ctx, JS_E_WRONG_THIS, L"Map");
//
//     default:
//         FIXME("unimplemented flags %x\n", flags);
//         return E_NOTIMPL;
//     }
// }
//
// static HRESULT Set_add(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t key = argc ? argv[0] : jsval_undefined();
//     MapInstance *set;
//     HRESULT hres;
//
//     hres = get_set_this(ctx, vthis, &set);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s)\n", set, debugstr_jsval(key));
//
//     return set_map_entry(set, key, key, r);
// }
//
// static HRESULT Set_clear(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     struct jsval_map_entry *entry, *entry2;
//     MapInstance *set;
//     HRESULT hres;
//
//     hres = get_set_this(ctx, vthis, &set);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p\n", set);
//
//     LIST_FOR_EACH_ENTRY_SAFE(entry, entry2, &set->entries, struct jsval_map_entry, list_entry)
//         delete_map_entry(set, entry);
//
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT Set_delete(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t key = argc ? argv[0] : jsval_undefined();
//     struct jsval_map_entry *entry;
//     MapInstance *set;
//     HRESULT hres;
//
//     hres = get_set_this(ctx, vthis, &set);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s)\n", set, debugstr_jsval(key));
//
//     if((entry = get_map_entry(set, key))) delete_map_entry(set, entry);
//     if(r) *r = jsval_bool(!!entry);
//     return S_OK;
// }
//
// static HRESULT Set_forEach(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     MapInstance *set;
//     HRESULT hres;
//
//     hres = get_set_this(ctx, vthis, &set);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s)\n", set, debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//
//     return iterate_map(set, ctx, argc, argv, r);
// }
//
// static HRESULT Set_has(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t key = argc ? argv[0] : jsval_undefined();
//     struct jsval_map_entry *entry;
//     MapInstance *set;
//     HRESULT hres;
//
//     hres = get_set_this(ctx, vthis, &set);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%s)\n", set, debugstr_jsval(key));
//
//     entry = get_map_entry(set, key);
//     if(r) *r = jsval_bool(!!entry);
//     return S_OK;
// }
//
// static HRESULT Set_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static const builtin_prop_t Set_prototype_props[] = {
//     {L"add",        Set_add,       PROPF_METHOD|1},
//     {L"clear",      Set_clear,     PROPF_METHOD},
//     {L"delete" ,    Set_delete,    PROPF_METHOD|1},
//     {L"forEach",    Set_forEach,   PROPF_METHOD|1},
//     {L"has",        Set_has,       PROPF_METHOD|1},
// };
//
// static const builtin_info_t Set_prototype_info = {
//     .class     = JSCLASS_OBJECT,
//     .call      = Set_value,
//     .props_cnt = ARRAY_SIZE(Set_prototype_props),
//     .props     = Set_prototype_props,
// };
//
// static const builtin_info_t Set_info = {
//     .class       = JSCLASS_SET,
//     .call        = Set_value,
//     .props_cnt   = ARRAY_SIZE(Map_props),
//     .props       = Map_props,
//     .destructor  = Map_destructor,
//     .gc_traverse = Map_gc_traverse,
// };
//
// static HRESULT Set_constructor(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     MapInstance *set;
//     HRESULT hres;
//
//     switch(flags) {
//     case DISPATCH_CONSTRUCT:
//         TRACE("\n");
//
//         if(!r)
//             return S_OK;
//         if(!(set = calloc(1, sizeof(*set))))
//             return E_OUTOFMEMORY;
//
//         hres = init_dispex(&set->dispex, ctx, &Set_info, ctx->set_prototype);
//         if(FAILED(hres))
//             return hres;
//
//         wine_rb_init(&set->map, jsval_map_compare);
//         list_init(&set->entries);
//         *r = jsval_obj(&set->dispex);
//         return S_OK;
//
//     case DISPATCH_METHOD:
//         return throw_error(ctx, JS_E_WRONG_THIS, L"Set");
//
//     default:
//         FIXME("unimplemented flags %x\n", flags);
//         return E_NOTIMPL;
//     }
// }
//
// typedef struct {
//     jsdisp_t dispex;
//     struct rb_tree map;
// } WeakMapInstance;
//
// static int weakmap_compare(const void *k, const struct rb_entry *e)
// {
//     ULONG_PTR a = (ULONG_PTR)k, b = (ULONG_PTR)RB_ENTRY_VALUE(e, const struct weakmap_entry, entry)->key;
//     return (a > b) - (a < b);
// }
//
// static HRESULT get_weakmap_this(script_ctx_t *ctx, jsval_t vthis, WeakMapInstance **ret)
// {
//     jsdisp_t *jsdisp;
//
//     if(!is_object_instance(vthis))
//         return JS_E_OBJECT_EXPECTED;
//     if(!(jsdisp = to_jsdisp(get_object(vthis))) || !is_class(jsdisp, JSCLASS_WEAKMAP)) {
//         WARN("not a WeakMap object passed as 'this'\n");
//         throw_error(ctx, JS_E_WRONG_THIS, L"WeakMap");
//         return DISP_E_EXCEPTION;
//     }
//
//     *ret = CONTAINING_RECORD(jsdisp, WeakMapInstance, dispex);
//     return S_OK;
// }
//
// static struct weakmap_entry *get_weakmap_entry(WeakMapInstance *weakmap, jsdisp_t *key)
// {
//     struct rb_entry *entry;
//     if(!(entry = rb_get(&weakmap->map, key))) return NULL;
//     return CONTAINING_RECORD(entry, struct weakmap_entry, entry);
// }
//
// void remove_weakmap_entry(struct weakmap_entry *entry)
// {
//     WeakMapInstance *weakmap = (WeakMapInstance*)entry->weakmap;
//     struct list *next = entry->weak_refs_entry.next;
//
//     if(next->next != &entry->weak_refs_entry)
//         list_remove(&entry->weak_refs_entry);
//     else {
//         struct weak_refs_entry *weak_refs_entry = LIST_ENTRY!(next, struct weak_refs_entry, list);
//         entry->key->has_weak_refs = FALSE;
//         rb_remove(&entry->key->ctx->thread_data->weak_refs, &weak_refs_entry->entry);
//         free(weak_refs_entry);
//     }
//     rb_remove(&weakmap->map, &entry->entry);
//     jsval_release(entry->value);
//     free(entry);
// }
//
// static HRESULT WeakMap_clear(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     WeakMapInstance *weakmap;
//     HRESULT hres;
//
//     hres = get_weakmap_this(ctx, vthis, &weakmap);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p\n", weakmap);
//
//     while(weakmap->map.root)
//         remove_weakmap_entry(RB_ENTRY_VALUE(weakmap->map.root, struct weakmap_entry, entry));
//
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT WeakMap_delete(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *key = (argc >= 1 && is_object_instance(argv[0])) ? to_jsdisp(get_object(argv[0])) : NULL;
//     struct weakmap_entry *entry;
//     WeakMapInstance *weakmap;
//     HRESULT hres;
//
//     hres = get_weakmap_this(ctx, vthis, &weakmap);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%p)\n", weakmap, key);
//
//     if((entry = get_weakmap_entry(weakmap, key)))
//         remove_weakmap_entry(entry);
//     if(r) *r = jsval_bool(!!entry);
//     return S_OK;
// }
//
// static HRESULT WeakMap_get(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *key = (argc >= 1 && is_object_instance(argv[0])) ? to_jsdisp(get_object(argv[0])) : NULL;
//     struct weakmap_entry *entry;
//     WeakMapInstance *weakmap;
//     HRESULT hres;
//
//     hres = get_weakmap_this(ctx, vthis, &weakmap);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%p)\n", weakmap, key);
//
//     if(!(entry = get_weakmap_entry(weakmap, key))) {
//         if(r) *r = jsval_undefined();
//         return S_OK;
//     }
//
//     return r ? jsval_copy(entry->value, r) : S_OK;
// }
//
// static HRESULT WeakMap_set(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *key = (argc >= 1 && is_object_instance(argv[0])) ? to_jsdisp(get_object(argv[0])) : NULL;
//     jsval_t value = argc >= 2 ? argv[1] : jsval_undefined();
//     struct weakmap_entry *entry;
//     WeakMapInstance *weakmap;
//     HRESULT hres;
//
//     hres = get_weakmap_this(ctx, vthis, &weakmap);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%p %s)\n", weakmap, key, debugstr_jsval(value));
//
//     if(!key)
//         return JS_E_KEY_NOT_OBJECT;
//
//     if((entry = get_weakmap_entry(weakmap, key))) {
//         jsval_t val;
//         hres = jsval_copy(value, &val);
//         if(FAILED(hres))
//             return hres;
//
//         jsval_release(entry->value);
//         entry->value = val;
//     }else {
//         struct weak_refs_entry *weak_refs_entry;
//
//         if(!(entry = malloc(sizeof(*entry))))
//             return E_OUTOFMEMORY;
//
//         hres = jsval_copy(value, &entry->value);
//         if(FAILED(hres)) {
//             free(entry);
//             return hres;
//         }
//
//         if(key->has_weak_refs)
//             weak_refs_entry = RB_ENTRY_VALUE(rb_get(&ctx->thread_data->weak_refs, key), struct weak_refs_entry, entry);
//         else {
//             if(!(weak_refs_entry = malloc(sizeof(*weak_refs_entry)))) {
//                 jsval_release(entry->value);
//                 free(entry);
//                 return E_OUTOFMEMORY;
//             }
//             rb_put(&ctx->thread_data->weak_refs, key, &weak_refs_entry->entry);
//             list_init(&weak_refs_entry->list);
//             key->has_weak_refs = TRUE;
//         }
//         list_add_tail(&weak_refs_entry->list, &entry->weak_refs_entry);
//
//         entry->key = key;
//         entry->weakmap = &weakmap->dispex;
//         rb_put(&weakmap->map, key, &entry->entry);
//     }
//
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT WeakMap_has(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *key = (argc >= 1 && is_object_instance(argv[0])) ? to_jsdisp(get_object(argv[0])) : NULL;
//     WeakMapInstance *weakmap;
//     HRESULT hres;
//
//     hres = get_weakmap_this(ctx, vthis, &weakmap);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%p (%p)\n", weakmap, key);
//
//     if(r) *r = jsval_bool(!!get_weakmap_entry(weakmap, key));
//     return S_OK;
// }
//
// static HRESULT WeakMap_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static void WeakMap_destructor(jsdisp_t *dispex)
// {
//     WeakMapInstance *weakmap = (WeakMapInstance*)dispex;
//
//     while(weakmap->map.root)
//         remove_weakmap_entry(RB_ENTRY_VALUE(weakmap->map.root, struct weakmap_entry, entry));
// }
//
// static HRESULT WeakMap_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *dispex)
// {
//     WeakMapInstance *weakmap = (WeakMapInstance*)dispex;
//     struct weakmap_entry *entry;
//     HRESULT hres;
//
//     if(op == GC_TRAVERSE_UNLINK) {
//         while(weakmap->map.root)
//             remove_weakmap_entry(RB_ENTRY_VALUE(weakmap->map.root, struct weakmap_entry, entry));
//         return S_OK;
//     }
//
//     RB_FOR_EACH_ENTRY(entry, &weakmap->map, struct weakmap_entry, entry) {
//         /* Only traverse the values if the key turned out to be alive, which means it might not have traversed
//            the associated values with it from this WeakMap yet (because it wasn't considered alive back then).
//            We need both the key and the WeakMap for the entry to actually be accessible (and thus traversed). */
//         if(op == GC_TRAVERSE && entry->key->gc_marked)
//             continue;
//
//         hres = gc_process_linked_val(gc_ctx, op, dispex, &entry->value);
//         if(FAILED(hres))
//             return hres;
//     }
//     return S_OK;
// }
//
// static const builtin_prop_t WeakMap_prototype_props[] = {
//     {L"clear",      WeakMap_clear,     PROPF_METHOD},
//     {L"delete",     WeakMap_delete,    PROPF_METHOD|1},
//     {L"get",        WeakMap_get,       PROPF_METHOD|1},
//     {L"has",        WeakMap_has,       PROPF_METHOD|1},
//     {L"set",        WeakMap_set,       PROPF_METHOD|2},
// };
//
// static const builtin_info_t WeakMap_prototype_info = {
//     .class     = JSCLASS_OBJECT,
//     .call      = WeakMap_value,
//     .props_cnt = ARRAY_SIZE(WeakMap_prototype_props),
//     .props     = WeakMap_prototype_props,
// };
//
// static const builtin_info_t WeakMap_info = {
//     .class       = JSCLASS_WEAKMAP,
//     .call        = WeakMap_value,
//     .destructor  = WeakMap_destructor,
//     .gc_traverse = WeakMap_gc_traverse,
// };
//
// static HRESULT WeakMap_constructor(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     WeakMapInstance *weakmap;
//     HRESULT hres;
//
//     switch(flags) {
//     case DISPATCH_CONSTRUCT:
//         TRACE("\n");
//
//         if(!r)
//             return S_OK;
//         if(!(weakmap = calloc(1, sizeof(*weakmap))))
//             return E_OUTOFMEMORY;
//
//         hres = init_dispex(&weakmap->dispex, ctx, &WeakMap_info, ctx->weakmap_prototype);
//         if(FAILED(hres))
//             return hres;
//
//         rb_init(&weakmap->map, weakmap_compare);
//         *r = jsval_obj(&weakmap->dispex);
//         return S_OK;
//
//     case DISPATCH_METHOD:
//         return throw_error(ctx, JS_E_WRONG_THIS, L"WeakMap");
//
//     default:
//         FIXME("unimplemented flags %x\n", flags);
//         return E_NOTIMPL;
//     }
// }
//
// HRESULT init_set_constructor(script_ctx_t *ctx)
// {
//     jsdisp_t *constructor;
//     HRESULT hres;
//
//     if(ctx->version < SCRIPTLANGUAGEVERSION_ES6)
//         return S_OK;
//
//     hres = create_dispex(ctx, &Set_prototype_info, ctx->object_prototype, &ctx->set_prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, Set_constructor, L"Set", NULL,
//                                       PROPF_CONSTR, ctx->set_prototype, &constructor);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Set", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(constructor));
//     jsdisp_release(constructor);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_dispex(ctx, &Map_prototype_info, ctx->object_prototype, &ctx->map_prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, Map_constructor, L"Map", NULL,
//                                       PROPF_CONSTR, ctx->map_prototype, &constructor);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Map", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(constructor));
//     jsdisp_release(constructor);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_dispex(ctx, &WeakMap_prototype_info, ctx->object_prototype, &ctx->weakmap_prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, WeakMap_constructor, L"WeakMap", NULL,
//                                       PROPF_CONSTR, ctx->weakmap_prototype, &constructor);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"WeakMap", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(constructor));
//     jsdisp_release(constructor);
//     return hres;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
