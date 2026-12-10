// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::function::Function_get_code;
use crate::jscript::function::Function_invoke;
use crate::jscript::function::create_host_function;
use crate::jscript::jscript_main::get_dispatch_typeinfo;
use crate::jscript::error::handle_dispatch_exception;
use crate::jscript::engine::lookup_global_host;
use crate::jscript::compile::release_bytecode;
use crate::jscript::set::remove_weakmap_entry;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_5E5EAD504B3B: [u16; 10] = [0x0070u16, 0x0072, 0x006F, 0x0074, 0x006F, 0x0074, 0x0079, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_6D1476DC199D: [u16; 16] = [
    0x004Au16, 0x0053, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0054, 0x0079, 0x0070,
    0x0065, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_7F0570FD6CFD: [u16; 18] = [
    0x004Au16, 0x0053, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0020, 0x0054, 0x0079,
    0x0070, 0x0065, 0x0020, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut GUID_JScriptTypeInfo: GUID = _GUID {
    Data1: 0xc59c6b12 as ::core::ffi::c_uint,
    Data2: 0xf6c1 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut dispex_info: builtin_info_t = builtin_info_t {
    class: JSCLASS_NONE,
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

static mut HostObject_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_HOST,
        call: None,
        props_cnt: 0,
        props: ::core::ptr::null::<builtin_prop_t>(),
        destructor: None,
        addref: Some(HostObject_addref as unsafe extern "C" fn(*mut jsdisp_t) -> ULONG),
        release: Some(HostObject_release as unsafe extern "C" fn(*mut jsdisp_t) -> ULONG),
        on_put: None,
        lookup_prop: Some(
            HostObject_lookup_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    *const WCHAR,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        next_prop: Some(
            HostObject_next_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        prop_get: Some(
            HostObject_prop_get
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        prop_put: Some(
            HostObject_prop_put
                as unsafe extern "C" fn(*mut jsdisp_t, ::core::ffi::c_uint, jsval_t) -> HRESULT,
        ),
        prop_delete: Some(
            HostObject_prop_delete
                as unsafe extern "C" fn(*mut jsdisp_t, ::core::ffi::c_uint) -> HRESULT,
        ),
        prop_config: Some(
            HostObject_prop_config
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> HRESULT,
        ),
        to_string: Some(
            HostObject_to_string
                as unsafe extern "C" fn(*mut jsdisp_t, *mut *mut jsstr_t) -> HRESULT,
        ),
        gc_traverse: None,
    }
};

pub const __WINE_DEFAULT_DEBUG_CHANNEL: &str = "jscript";

pub const FDEX_VERSION_MASK: u32 = 0xf0000000;

pub const GOLDEN_RATIO: u32 = 0x9E3779B9;

pub type prop_type_t = i32;
pub const PROP_JSVAL: prop_type_t = 0;
pub const PROP_BUILTIN: prop_type_t = 1;
pub const PROP_PROTREF: prop_type_t = 2;
pub const PROP_ACCESSOR: prop_type_t = 3;
pub const PROP_DELETED: prop_type_t = 4;
pub const PROP_EXTERN: prop_type_t = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct dispex_prop_accessor_t {
    pub getter: *mut jsdisp_t,
    pub setter: *mut jsdisp_t,
}

#[repr(C)]
pub union dispex_prop_u {
    pub val: jsval_t,
    pub p: *const builtin_prop_t,
    pub ref_: DWORD,
    pub id: UINT32,
    pub accessor: dispex_prop_accessor_t,
}

#[repr(C)]
pub struct gc_stack_chunk {
    pub objects: [*mut jsdisp_t; 1020],
    pub prev: *mut gc_stack_chunk,
}

#[repr(C)]
pub struct typeinfo_func {
    pub prop: *mut dispex_prop_t,
    pub code: *mut function_code_t,
}

#[repr(C)]
pub struct ScriptTypeInfo {
    pub ITypeInfo_iface: ITypeInfo,
    pub ITypeComp_iface: ITypeComp,
    pub ref_: LONG,
    pub num_funcs: UINT32,
    pub num_vars: UINT32,
    pub funcs: *mut typeinfo_func,
    pub vars: *mut *mut dispex_prop_t,
    pub jsdisp: *mut jsdisp_t,
}

#[repr(C)]
pub struct HostObject {
    pub jsdisp: jsdisp_t,
    pub host_iface: *mut IWineJSDispatchHost,
}
unsafe extern "C" fn fix_protref_prop(mut jsdisp: *mut jsdisp_t, prop: *mut dispex_prop_t) {
    let mut ref_: DWORD = 0;
    if (*prop).type_ as ::core::ffi::c_uint
        != PROP_PROTREF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    ref_ = (*prop).u.ref_;
    loop {
        jsdisp = (*jsdisp).prototype;
        if jsdisp.is_null() {
            break;
        }
        if ref_ >= (*jsdisp).prop_cnt
            || (*(*jsdisp).props.offset(ref_ as isize)).type_ as ::core::ffi::c_uint
                == PROP_DELETED as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            break;
        }
        if (*(*jsdisp).props.offset(ref_ as isize)).type_ as ::core::ffi::c_uint
            != PROP_PROTREF as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return;
        }
        ref_ = (*(*jsdisp).props.offset(ref_ as isize)).u.ref_;
    }
    (*prop).type_ = PROP_DELETED;
}
unsafe extern "C" fn prop_to_id(This: *mut jsdisp_t, prop: *mut dispex_prop_t) -> DISPID {
    return (prop.offset_from((*This).props) as DISPID) + 1;
}
unsafe extern "C" fn get_prop(This: *mut jsdisp_t, id: DISPID) -> *mut dispex_prop_t {
    let idx: DWORD = (id as DWORD).wrapping_sub(1 as DWORD);

    if idx >= (*This).prop_cnt {
        return core::ptr::null_mut();
    }
    fix_protref_prop(This, (*This).props.add(idx as usize));

    if (*(*This).props.add(idx as usize)).type_ as u32 == PROP_DELETED as u32 {
        core::ptr::null_mut()
    } else {
        (*This).props.add(idx as usize)
    }
}
unsafe extern "C" fn is_function_prop(prop: *mut dispex_prop_t) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    if is_object_instance((*prop).u.val) != 0 {
        let jsdisp: *mut jsdisp_t = to_jsdisp(get_object((*prop).u.val));
        if !jsdisp.is_null() {
            ret = is_class(jsdisp, JSCLASS_FUNCTION);
        }
    }
    ret
}
unsafe extern "C" fn get_flags(This: *mut jsdisp_t, prop: *mut dispex_prop_t) -> DWORD {
    if (*prop).type_ as ::core::ffi::c_uint == PROP_PROTREF as ::core::ffi::c_uint {
        let mut parent: *mut dispex_prop_t = core::ptr::null_mut();

        if (*prop).u.ref_ < (*(*This).prototype).prop_cnt {
            parent = (*(*This).prototype).props.offset((*prop).u.ref_ as isize) as *mut dispex_prop_t;
        }

        if parent.is_null()
            || (*parent).type_ as ::core::ffi::c_uint == PROP_DELETED as ::core::ffi::c_uint
        {
            (*prop).type_ = PROP_DELETED;
            return 0 as DWORD;
        }

        return get_flags((*This).prototype, parent);
    }

    (*prop).flags
}
unsafe extern "C" fn find_builtin_prop(This: *mut jsdisp_t, name: *const WCHAR, case_insens: BOOL) -> *const builtin_prop_t {
    let mut min: core::ffi::c_int = 0;
    let mut max: core::ffi::c_int = (*(*This).builtin_info).props_cnt as core::ffi::c_int - 1;
    let mut i: core::ffi::c_int = 0;
    let mut r: core::ffi::c_int;
    let version: core::ffi::c_uint;

    'found: {
        if case_insens != 0 {
            i = min;
            while i <= max {
                if wcsicmp(name, (*(*(*This).builtin_info).props.offset(i as isize)).name) == 0 {
                    break 'found;
                }
                i += 1;
            }
            return core::ptr::null();
        }

        while min <= max {
            i = (min + max) / 2;

            r = wcscmp(name, (*(*(*This).builtin_info).props.offset(i as isize)).name);
            if r == 0 {
                break 'found;
            }

            if r < 0 {
                max = i - 1;
            } else {
                min = i + 1;
            }
        }

        return core::ptr::null();
    }

    /* Skip prop if it's available only in higher compatibility mode. */
    version = (((*(*(*This).builtin_info).props.offset(i as isize)).flags & (PROPF_VERSION_MASK as DWORD))
        >> (PROPF_VERSION_SHIFT as DWORD)) as core::ffi::c_uint;
    if version != 0 && version as DWORD > (*(*This).ctx).version {
        return core::ptr::null();
    }

    /* Skip prop if it's available only in HTML mode and we're not running in HTML mode. */
    if ((*(*(*This).builtin_info).props.offset(i as isize)).flags & (PROPF_HTML as DWORD)) != 0
        && (*(*This).ctx).html_mode == 0
    {
        return core::ptr::null();
    }

    (*(*This).builtin_info).props.offset(i as isize)
}
unsafe extern "C" fn string_hash(mut name: *const u16) -> ::core::ffi::c_uint {
    let mut h: ::core::ffi::c_uint = 0;
    while *name != 0 {
        h = (h >> (::core::mem::size_of::<::core::ffi::c_uint>() as u32 * 8 - 4))
            ^ (h << 4)
            ^ (towlower((*name as u32) as u16) as ::core::ffi::c_uint);
        name = name.add(1);
    }
    return h;
}
unsafe extern "C" fn get_props_idx(This: *mut jsdisp_t, hash: UINT32) -> UINT32 {
    hash.wrapping_mul(GOLDEN_RATIO) & (*This).buf_size.wrapping_sub(1)
}
unsafe extern "C" fn resize_props(This: *mut jsdisp_t) -> HRESULT {
    let mut props: *mut dispex_prop_t = ::core::ptr::null_mut::<dispex_prop_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut bucket: ::core::ffi::c_int = 0;

    if (*This).buf_size != (*This).prop_cnt {
        return S_FALSE;
    }

    props = realloc(
        (*This).props as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<dispex_prop_t>() as size_t)
            .wrapping_mul((*This).buf_size as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut dispex_prop_t;
    if props.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).buf_size = (*This).buf_size.wrapping_mul(2 as DWORD);
    (*This).props = props;

    i = 0 as ::core::ffi::c_int;
    while (i as DWORD) < (*This).buf_size {
        (*(*This).props.offset(i as isize)).bucket_head = !(0 as ::core::ffi::c_int);
        (*(*This).props.offset(i as isize)).bucket_next = !(0 as ::core::ffi::c_int);
        i += 1;
    }

    i = 0 as ::core::ffi::c_int;
    while (i as DWORD) < (*This).prop_cnt {
        props = (*This).props.offset(i as isize);

        bucket = get_props_idx(This, (*props).hash) as ::core::ffi::c_int;
        (*props).bucket_next = (*(*This).props.offset(bucket as isize)).bucket_head;
        (*(*This).props.offset(bucket as isize)).bucket_head = i;
        i += 1;
    }

    return S_OK;
}
unsafe extern "C" fn alloc_prop(This: *mut jsdisp_t, name: *const WCHAR, type_0: prop_type_t, flags: DWORD) -> *mut dispex_prop_t {
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut::<dispex_prop_t>();
    let mut bucket: ::core::ffi::c_uint = 0;

    if resize_props(This) < 0 {
        return core::ptr::null_mut::<dispex_prop_t>();
    }

    prop = (*This).props.offset((*This).prop_cnt as isize) as *mut dispex_prop_t;
    (*prop).name = wcsdup(name as *const wchar_t) as *mut WCHAR;
    if (*prop).name.is_null() {
        return core::ptr::null_mut::<dispex_prop_t>();
    }
    (*prop).type_ = type_0;
    (*prop).flags = flags;
    (*prop).hash = string_hash(name);

    bucket = get_props_idx(This, (*prop).hash);
    (*prop).bucket_next = (*(*This).props.offset(bucket as isize)).bucket_head;
    let fresh15 = (*This).prop_cnt;
    (*This).prop_cnt = (*This).prop_cnt.wrapping_add(1);
    (*(*This).props.offset(bucket as isize)).bucket_head = fresh15 as ::core::ffi::c_int;
    return prop;
}
unsafe extern "C" fn alloc_protref(This: *mut jsdisp_t, name: *const WCHAR, ref_: DWORD) -> *mut dispex_prop_t {
    let mut ret: *mut dispex_prop_t = core::ptr::null_mut::<dispex_prop_t>();
    ret = alloc_prop(This, name, PROP_PROTREF, 0);
    if ret.is_null() {
        return core::ptr::null_mut::<dispex_prop_t>();
    }
    (*ret).u.ref_ = ref_;
    return ret;
}
unsafe extern "C" fn lookup_dispex_prop(obj: *mut jsdisp_t, hash: UINT32, name: *const WCHAR, case_insens: BOOL) -> *mut dispex_prop_t {
    let mut bucket: UINT32;
    let mut pos: UINT32;
    let mut prev: UINT32 = !(0 as UINT32);

    bucket = get_props_idx(obj, hash);
    pos = (*(*obj).props.offset(bucket as isize)).bucket_head as UINT32;
    while pos != !(0 as UINT32) {
        if (if case_insens != 0 {
            wcsicmp(name, (*(*obj).props.offset(pos as isize)).name) == 0
        } else {
            wcscmp(name, (*(*obj).props.offset(pos as isize)).name) == 0
        }) {
            if prev != !(0 as UINT32) {
                (*(*obj).props.offset(prev as isize)).bucket_next =
                    (*(*obj).props.offset(pos as isize)).bucket_next;
                (*(*obj).props.offset(pos as isize)).bucket_next =
                    (*(*obj).props.offset(bucket as isize)).bucket_head;
                (*(*obj).props.offset(bucket as isize)).bucket_head = pos as _;
            }

            return (*obj).props.offset(pos as isize);
        }

        prev = pos;
        pos = (*(*obj).props.offset(pos as isize)).bucket_next as UINT32;
    }

    core::ptr::null_mut()
}
unsafe extern "C" fn update_external_prop(obj: *mut jsdisp_t, mut name: *const WCHAR, mut prop: *mut dispex_prop_t, desc: *const property_info, ret: *mut *mut dispex_prop_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    if !(*desc).name.is_null() {
        name = (*desc).name;
    }
    if (*desc).iid == 0 {
        if prop.is_null() {
            prop = alloc_prop(obj, name, PROP_DELETED, 0);
            if prop.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        (*prop).type_ = PROP_EXTERN;
        (*prop).u.id = (*desc).id as ::core::ffi::c_uint;
    } else if !prop.is_null() {
        *ret = prop;
        return S_OK;
    } else if ((*desc).flags & (PROPF_METHOD as UINT32)) != 0 {
        let mut func: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
        hres = create_host_function((*obj).ctx, desc, DISPATCH_METHOD, core::ptr::addr_of_mut!(func));
        if hres < 0 {
            return hres;
        }
        prop = alloc_prop(obj, name, PROP_JSVAL, 0);
        if prop.is_null() {
            return E_OUTOFMEMORY;
        }
        (*prop).u.val = jsval_obj(func);
    } else {
        let mut getter: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
        let mut setter: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
        hres = create_host_function((*obj).ctx, desc, DISPATCH_PROPERTYGET, core::ptr::addr_of_mut!(getter));
        if hres < 0 {
            return hres;
        }
        if ((*desc).flags & (PROPF_WRITABLE as UINT32)) != 0 {
            hres = create_host_function((*obj).ctx, desc, DISPATCH_PROPERTYPUT, core::ptr::addr_of_mut!(setter));
            if hres < 0 {
                jsdisp_release(getter);
                return hres;
            }
        }
        prop = alloc_prop(obj, name, PROP_ACCESSOR, 0);
        if prop.is_null() {
            return E_OUTOFMEMORY;
        }
        (*prop).u.accessor.getter = getter;
        (*prop).u.accessor.setter = setter;
    }

    (*prop).flags = (((*desc).flags & (PROPF_ALL as UINT32)) as DWORD);
    *ret = prop;
    return S_OK;
}
unsafe extern "C" fn find_external_prop(mut This: *mut jsdisp_t, mut name: *const WCHAR, mut case_insens: BOOL, mut prop: *mut dispex_prop_t, mut ret: *mut *mut dispex_prop_t) -> HRESULT {
    if (*(*This).builtin_info).lookup_prop.is_some() {
        let mut desc: property_info = property_info {
            id: 0,
            flags: 0,
            name: ::core::ptr::null::<WCHAR>(),
            index: 0,
            iid: 0,
        };
        let mut hres: HRESULT = 0;
        hres = (*(*This).builtin_info)
            .lookup_prop
            .unwrap_unchecked()(
            This,
            name,
            (if case_insens != 0 {
                fdexNameCaseInsensitive
            } else {
                fdexNameCaseSensitive
            }) as ::core::ffi::c_uint,
            &raw mut desc,
        );
        if hres != DISP_E_UNKNOWNNAME {
            if hres < 0 {
                return hres;
            }
            if !prop.is_null()
                && !desc.name.is_null()
                && wcscmp((*prop).name, desc.name as *const wchar_t) != 0
            {
                prop = lookup_dispex_prop(This, string_hash(desc.name), desc.name, case_insens);
                if !prop.is_null()
                    && (*prop).type_ as ::core::ffi::c_uint != PROP_EXTERN as ::core::ffi::c_uint
                    && (*prop).type_ as ::core::ffi::c_uint != PROP_DELETED as ::core::ffi::c_uint
                    && (*prop).type_ as ::core::ffi::c_uint != PROP_PROTREF as ::core::ffi::c_uint
                {
                    *ret = prop;
                    return S_OK;
                }
            }
            return update_external_prop(This, name, prop, &raw mut desc, ret);
        } else if !prop.is_null()
            && (*prop).type_ as ::core::ffi::c_uint == PROP_EXTERN as ::core::ffi::c_uint
        {
            (*prop).type_ = PROP_DELETED;
        }
    }
    *ret = prop;
    return S_OK;
}
unsafe extern "C" fn find_prop_name(mut This: *mut jsdisp_t, mut hash: UINT32, mut name: *const WCHAR, mut case_insens: BOOL, mut prop: *mut dispex_prop_t, mut ret: *mut *mut dispex_prop_t) -> HRESULT {
    let mut builtin: *const builtin_prop_t = core::ptr::null::<builtin_prop_t>();
    let mut hres: HRESULT = 0;
    if prop.is_null() {
        prop = lookup_dispex_prop(This, hash, name, case_insens);
    }
    if !prop.is_null() && (*prop).type_ != PROP_DELETED && (*prop).type_ != PROP_EXTERN {
        *ret = prop;
        return S_OK;
    }
    if prop.is_null() && {
        builtin = find_builtin_prop(This, name, case_insens);
        !builtin.is_null()
    } {
        let mut flags: UINT32 = (*builtin).flags;
        if (flags & PROPF_METHOD) != 0 {
            let mut obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
            hres = create_builtin_function(
                (*This).ctx,
                (*builtin).invoke,
                (*builtin).name,
                core::ptr::null::<builtin_info_t>(),
                flags as DWORD,
                core::ptr::null_mut::<jsdisp_t>(),
                &raw mut obj,
            );
            if hres < 0 {
                return hres;
            }
            prop = alloc_prop(
                This,
                (*builtin).name,
                PROP_JSVAL,
                ((flags & PROPF_ALL) | PROPF_WRITABLE | PROPF_CONFIGURABLE) as DWORD,
            );
            if prop.is_null() {
                jsdisp_release(obj);
                return E_OUTOFMEMORY;
            }
            (*prop).type_ = PROP_JSVAL;
            (*prop).u.val = jsval_obj(obj);
            *ret = prop;
            return S_OK;
        } else if (*builtin).setter.is_some() {
            flags |= PROPF_WRITABLE;
        }
        flags &= PROPF_ENUMERABLE | PROPF_WRITABLE | PROPF_CONFIGURABLE;
        prop = alloc_prop(This, (*builtin).name, PROP_BUILTIN, flags as DWORD);
        if prop.is_null() {
            return E_OUTOFMEMORY;
        }
        (*prop).u.p = builtin;
        *ret = prop;
        return S_OK;
    }
    return find_external_prop(This, name, case_insens, prop, ret);
}
unsafe extern "C" fn find_prop_name_prot(This: *mut jsdisp_t, hash: UINT32, name: *const WCHAR, case_insens: BOOL, own_prop: *mut dispex_prop_t, ret: *mut *mut dispex_prop_t) -> HRESULT {
    let mut prot_prop: *mut dispex_prop_t = core::ptr::null_mut::<dispex_prop_t>();
    let mut hres: HRESULT = 0;
    let mut own_prop = own_prop;
    hres = find_prop_name(This, hash, name, case_insens, own_prop, &raw mut own_prop);
    if hres < 0 {
        return hres;
    }
    if !own_prop.is_null() {
        if (*own_prop).type_ as core::ffi::c_uint == PROP_PROTREF as core::ffi::c_uint {
            prot_prop = (*(*This).prototype).props.offset((*own_prop).u.ref_ as isize) as *mut dispex_prop_t;
        } else if (*own_prop).type_ as core::ffi::c_uint != PROP_DELETED as core::ffi::c_uint {
            *ret = own_prop;
            return S_OK;
        }
    }

    if !(*This).prototype.is_null() {
        hres = find_prop_name_prot((*This).prototype, hash, name, case_insens, prot_prop, &raw mut prot_prop);
        if hres < 0 {
            return hres;
        }
        if !prot_prop.is_null() && (*prot_prop).type_ as core::ffi::c_uint != PROP_DELETED as core::ffi::c_uint {
            if !own_prop.is_null() && case_insens != 0 && wcscmp((*prot_prop).name, (*own_prop).name) != 0 {
                hres = find_prop_name(This, (*prot_prop).hash, (*prot_prop).name, (FALSE) as BOOL, core::ptr::null_mut::<dispex_prop_t>(), &raw mut own_prop);
                if hres < 0 {
                    return hres;
                }
                if !own_prop.is_null() && (*own_prop).type_ as core::ffi::c_uint != PROP_DELETED as core::ffi::c_uint {
                    *ret = own_prop;
                    return S_OK;
                }
            }
            if !own_prop.is_null() {
                (*own_prop).type_ = PROP_PROTREF;
                (*own_prop).u.ref_ = prot_prop.offset_from((*(*This).prototype).props) as core::ffi::c_longlong as DWORD;
            } else {
                own_prop = alloc_protref(This, (*prot_prop).name, prot_prop.offset_from((*(*This).prototype).props) as core::ffi::c_longlong as DWORD);
                if own_prop.is_null() {
                    return E_OUTOFMEMORY;
                }
            }
        } else if !own_prop.is_null() {
            (*own_prop).type_ = PROP_DELETED;
        }
    }

    *ret = own_prop;
    return S_OK;
}
unsafe extern "C" fn ensure_prop_name(This: *mut jsdisp_t, name: *const WCHAR, create_flags: DWORD, case_insens: BOOL, ret: *mut *mut dispex_prop_t) -> HRESULT {
    let mut prop: *mut dispex_prop_t = ::core::ptr::null_mut::<dispex_prop_t>();
    let mut hres: HRESULT = 0;
    hres = find_prop_name_prot(This, string_hash(name), name, case_insens, ::core::ptr::null_mut::<dispex_prop_t>(), &raw mut prop);
    if hres >= 0 && (prop.is_null() || (*prop).type_ == PROP_DELETED) {
        if prop.is_null() {
            prop = alloc_prop(This, name, PROP_DELETED, 0);
            if prop.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        if (*(*This).builtin_info).lookup_prop.is_some() {
            let mut desc: property_info = property_info {
                id: 0,
                flags: 0,
                name: ::core::ptr::null::<WCHAR>(),
                index: 0,
                iid: 0,
            };
            hres = (*(*This).builtin_info)
                .lookup_prop
                .unwrap_unchecked()(This, name, fdexNameEnsure as ::core::ffi::c_uint, &raw mut desc);
            if hres == S_OK {
                return update_external_prop(This, name, prop, &raw mut desc, ret);
            }
        }
        hres = S_OK;
        (*prop).type_ = PROP_JSVAL;
        (*prop).flags = create_flags;
        (*prop).u.val = jsval_undefined();
    }
    *ret = prop;
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_index_lookup(
    obj: *mut jsdisp_t,
    name: *const WCHAR,
    length: ::core::ffi::c_uint,
    desc: *mut property_info,
) -> HRESULT {
    let mut ptr: *const WCHAR = name;
    let mut idx: ::core::ffi::c_uint = 0;

    while is_digit(*ptr) != 0 {
        idx = idx
            .wrapping_mul(10)
            .wrapping_add((*ptr as ::core::ffi::c_int - '0' as ::core::ffi::c_int) as ::core::ffi::c_uint);
        if idx >= length {
            return DISP_E_UNKNOWNNAME;
        }
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        return DISP_E_UNKNOWNNAME;
    }

    (*desc).id = idx as UINT32;
    (*desc).flags = PROPF_ENUMERABLE;
    if (*(*obj).builtin_info).prop_put.is_some() {
        (*desc).flags |= PROPF_WRITABLE;
    }
    (*desc).name = core::ptr::null_mut();
    (*desc).index = idx as UINT32;
    (*desc).iid = 0;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_next_index(obj: *mut jsdisp_t, length: UINT32, id: UINT32, desc: *mut property_info) -> HRESULT {
    if id.wrapping_add(1 as UINT32) == length {
        return S_FALSE;
    }
    (*desc).id = id.wrapping_add(1 as UINT32) as UINT32;
    (*desc).flags = PROPF_ENUMERABLE as UINT32;
    if (*(*obj).builtin_info).prop_put.is_some() {
        (*desc).flags |= PROPF_WRITABLE as UINT32;
    }
    (*desc).name = core::ptr::null_mut();
    (*desc).index = (*desc).id;
    (*desc).iid = 0 as UINT32;
    return S_OK;
}
unsafe extern "C" fn get_this(dp: *mut DISPPARAMS) -> *mut IDispatch {
    let mut i: DWORD = 0 as DWORD;
    while i < (*dp).cNamedArgs as DWORD {
        if *(*dp).rgdispidNamedArgs.add(i as usize) == DISPID_THIS as DISPID {
            if V_VT!((*dp).rgvarg.add(i as usize)) == VT_DISPATCH as VARTYPE {
                return V_DISPATCH!((*dp).rgvarg.add(i as usize));
            }

            WINE_WARN!("This is not VT_DISPATCH\n");
            return core::ptr::null_mut::<IDispatch>();
        }
        i = i.wrapping_add(1);
    }

    WINE_TRACE!("no this passed\n");
    core::ptr::null_mut::<IDispatch>()
}
unsafe extern "C" fn convert_params(ctx: *mut script_ctx_t, dp: *const DISPPARAMS, buf: *mut jsval_t, argc: *mut ::core::ffi::c_uint, ret: *mut *mut jsval_t) -> HRESULT {
    let mut argv: *mut jsval_t = core::ptr::null_mut();
    let mut cnt: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut hres: HRESULT = 0;

    cnt = (*dp).cArgs.wrapping_sub((*dp).cNamedArgs) as ::core::ffi::c_uint;

    if cnt > 6 {
        argv = malloc(cnt as usize * core::mem::size_of::<jsval_t>()) as *mut jsval_t;
        if argv.is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        argv = buf;
    }

    i = 0;
    while i < cnt {
        hres = variant_to_jsval(
            ctx,
            (*dp).rgvarg.offset((*dp).cArgs as isize - i as isize - 1 as isize),
            argv.offset(i as isize),
        );
        if hres < 0 {
            while i != 0 {
                i = i.wrapping_sub(1);
                jsval_release(*argv.offset(i as isize));
            }
            if argv != buf {
                free(argv as *mut ::core::ffi::c_void);
            }
            return hres;
        }
        i = i.wrapping_add(1);
    }

    *argc = cnt;
    *ret = argv;
    return S_OK;
}
unsafe extern "C" fn prop_get(This: *mut jsdisp_t, jsthis: *mut IDispatch, mut prop: *mut dispex_prop_t, r: *mut jsval_t) -> HRESULT {
    let mut prop_obj: *mut jsdisp_t = This;
    let mut hres: HRESULT = 0;
    while (*prop).type_ as u32 == (PROP_PROTREF as u32) {
        prop_obj = (*prop_obj).prototype;
        prop = (*prop_obj).props.offset((*prop).u.ref_ as isize);
    }
    let ptype = (*prop).type_ as u32;
    if ptype == (PROP_BUILTIN as u32) {
        hres = (*(*prop).u.p).getter.unwrap_unchecked()((*This).ctx, prop_obj, r);
    } else if ptype == (PROP_JSVAL as u32) {
        hres = jsval_copy((*prop).u.val, r);
    } else if ptype == (PROP_ACCESSOR as u32) {
        if !(*prop).u.accessor.getter.is_null() {
            hres = jsdisp_call_value(
                (*prop).u.accessor.getter,
                jsval_disp(jsthis),
                DISPATCH_METHOD as WORD,
                0 as UINT32,
                core::ptr::null_mut(),
                r,
            );
        } else {
            *r = jsval_undefined();
            hres = S_OK;
        }
    } else if ptype == (PROP_EXTERN as u32) {
        hres = (*(*prop_obj).builtin_info).prop_get.unwrap_unchecked()(prop_obj, (*prop).u.id, r);
    } else {
        ERR!(b"type %d\n\0".as_ptr() as PCHAR, (*prop).type_ as UINT32);
        return E_FAIL;
    }

    if hres < 0 {
        TRACE!(b"fail %08lx\n\0".as_ptr() as PCHAR, hres);
        return hres;
    }

    TRACE!(
        b"%p.%s ret %s\n\0".as_ptr() as PCHAR,
        This,
        debugstr_w((*prop).name),
        debugstr_jsval(*r),
    );
    return hres;
}
unsafe extern "C" fn prop_put(This: *mut jsdisp_t, mut prop: *mut dispex_prop_t, mut val: jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    if (*prop).type_ as u32 == (PROP_PROTREF as u32) {
        let mut prop_iter: *mut dispex_prop_t = prop;
        let mut prototype_iter: *mut jsdisp_t = This;

        loop {
            prototype_iter = (*prototype_iter).prototype;
            prop_iter = (*prototype_iter).props.offset((*prop_iter).u.ref_ as isize);
            if !((*prop_iter).type_ as u32 == (PROP_PROTREF as u32)) {
                break;
            }
        }

        if (*prop_iter).type_ as u32 == (PROP_ACCESSOR as u32) {
            prop = prop_iter;
        }
    }

    match ((*prop).type_ as u32) as i32 {
        PROP_BUILTIN => {
            let Some(setter) = (*(*prop).u.p).setter else {
                TRACE!("getter with no setter\n");
                return S_OK;
            };
            return setter((*This).ctx, This, val);
        }
        PROP_PROTREF | PROP_DELETED => {
            if (*This).extensible == 0 {
                return S_OK;
            }
            (*prop).type_ = PROP_JSVAL as _;
            (*prop).flags = (PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE) as DWORD;
            (*prop).u.val = jsval_undefined();
        }
        PROP_JSVAL => {
            if ((*prop).flags & (PROPF_WRITABLE as DWORD)) == 0 {
                return S_OK;
            }
            jsval_release((*prop).u.val);
        }
        PROP_ACCESSOR => {
            if (*prop).u.accessor.setter.is_null() {
                TRACE!("no setter\n");
                return S_OK;
            }
            return jsdisp_call_value(
                (*prop).u.accessor.setter,
                jsval_obj(This),
                DISPATCH_METHOD as WORD,
                1,
                &raw mut val,
                core::ptr::null_mut(),
            );
        }
        PROP_EXTERN => {
            let Some(prop_put_fn) = (*(*This).builtin_info).prop_put else {
                TRACE!("no prop_put\n");
                return S_OK;
            };
            hres = prop_put_fn(This, (*prop).u.id, val);
            if hres != S_FALSE {
                return hres;
            }
            (*prop).type_ = PROP_JSVAL as _;
            (*prop).flags = (PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE) as DWORD;
            (*prop).u.val = jsval_undefined();
        }
        _ => {
            ERR!("type %d\n", (*prop).type_ as u32);
            return E_FAIL;
        }
    }

    TRACE!(
        "%p.%s = %s\n",
        This,
        debugstr_w((*prop).name),
        debugstr_jsval(val),
    );

    hres = jsval_copy(val, &raw mut (*prop).u.val);
    if hres < 0 {
        return hres;
    }

    if let Some(on_put) = (*(*This).builtin_info).on_put {
        on_put(This, (*prop).name);
    }

    return S_OK;
}
unsafe extern "C" fn invoke_prop_func(This: *mut jsdisp_t, jsthis: *mut IDispatch, prop: *mut dispex_prop_t, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t, caller: *mut IServiceProvider) -> HRESULT {
    let mut hres: HRESULT = 0;

    match ((*prop).type_ as UINT32) as i32 {
        PROP_BUILTIN => {
            return JS_E_FUNCTION_EXPECTED;
        }
        PROP_PROTREF => {
            return invoke_prop_func(
                (*This).prototype,
                if !jsthis.is_null() { jsthis } else { to_disp(This) },
                (*(*This).prototype).props.offset((*prop).u.ref_ as isize),
                flags,
                argc,
                argv,
                r,
                caller,
            );
        }
        PROP_JSVAL => {
            if is_object_instance((*prop).u.val) == 0 {
                return JS_E_FUNCTION_EXPECTED;
            }

            return disp_call_value_with_caller(
                (*This).ctx,
                get_object((*prop).u.val),
                jsval_disp(if !jsthis.is_null() { jsthis } else { to_disp(This) }),
                flags,
                argc,
                argv,
                r,
                caller,
            );
        }
        PROP_ACCESSOR | PROP_EXTERN => {
            let mut val: jsval_t = core::mem::zeroed::<jsval_t>();

            hres = prop_get(
                This,
                if !jsthis.is_null() { jsthis } else { to_disp(This) },
                prop,
                &raw mut val,
            );
            if hres < 0 {
                return hres;
            }

            if is_object_instance(val) != 0 {
                let jsfunc: *mut jsdisp_t = to_jsdisp(get_object(val));
                if jsfunc.is_null() || is_class(jsfunc, JSCLASS_FUNCTION) != 0 {
                    hres = disp_call_value_with_caller(
                        (*This).ctx,
                        get_object(val),
                        jsval_disp(if !jsthis.is_null() { jsthis } else { to_disp(This) }),
                        flags,
                        argc,
                        argv,
                        r,
                        caller,
                    );
                } else {
                    hres = JS_E_INVALID_PROPERTY;
                }
            } else {
                WARN!("value %s is not a function\n", debugstr_jsval(val));
                hres = JS_E_FUNCTION_EXPECTED;
            }

            jsval_release(val);
            return hres;
        }
        PROP_DELETED => {
            assert!(false);
        }
        _ => {}
    }

    return E_FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn builtin_set_const(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, value: jsval_t) -> HRESULT {
    let _ = (ctx, jsthis, value);
    return S_OK;
}
unsafe extern "C" fn fill_props(obj: *mut jsdisp_t) -> HRESULT {
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*(*obj).builtin_info).next_prop.is_some() {
        let mut desc: property_info = core::mem::zeroed();
        let mut id: ::core::ffi::c_uint = !(0) as ::core::ffi::c_uint;
        let mut buf: [WCHAR; 12] = [0; 12];

        loop {
            hres = (*(*obj).builtin_info)
                .next_prop
                .unwrap_unchecked()(obj, id, &raw mut desc);
            if hres < 0 {
                return hres;
            }
            if hres == S_FALSE {
                break;
            }

            if desc.name.is_null() {
                swprintf(
                    buf.as_mut_ptr(),
                    (ARRAYSIZE!(buf)) as _,
                    RUSTCONV_WSTR_69A283E639E4.as_ptr(),
                    desc.index,
                );
                desc.name = buf.as_mut_ptr();
            }

            prop = lookup_dispex_prop(
                obj,
                string_hash(desc.name),
                desc.name,
                (FALSE) as BOOL,
            );
            if prop.is_null() {
                hres = update_external_prop(
                    obj,
                    desc.name,
                    core::ptr::null_mut(),
                    &raw mut desc,
                    &raw mut prop,
                );
                if hres < 0 {
                    return hres;
                }
            }
            id = desc.id as ::core::ffi::c_uint;
        }
    }

    return S_OK;
}
unsafe extern "C" fn fill_protrefs(This: *mut jsdisp_t) -> HRESULT {
    let mut iter: *mut dispex_prop_t = ::core::ptr::null_mut::<dispex_prop_t>();
    let mut prop: *mut dispex_prop_t = ::core::ptr::null_mut::<dispex_prop_t>();
    let mut hres: HRESULT;

    hres = fill_props(This);
    if hres < 0 {
        return hres;
    }

    if (*This).prototype.is_null() {
        return S_OK;
    }

    hres = fill_protrefs((*This).prototype);
    if hres < 0 {
        return hres;
    }

    iter = (*(*This).prototype).props;
    while iter < (*(*This).prototype).props.offset((*(*This).prototype).prop_cnt as isize) {
        hres = find_prop_name(
            This,
            (*iter).hash,
            (*iter).name,
            (FALSE) as BOOL,
            ::core::ptr::null_mut::<dispex_prop_t>(),
            &raw mut prop,
        );
        if hres < 0 {
            return hres;
        }
        if prop.is_null()
            || (*prop).type_ as ::core::ffi::c_uint
                == PROP_DELETED as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if !prop.is_null() {
                (*prop).type_ = PROP_PROTREF;
                (*prop).flags = 0 as DWORD;
                (*prop).u.ref_ = iter.offset_from((*(*This).prototype).props)
                    as ::core::ffi::c_longlong as DWORD;
            } else {
                prop = alloc_protref(
                    This,
                    (*iter).name,
                    iter.offset_from((*(*This).prototype).props) as ::core::ffi::c_longlong
                        as DWORD,
                );
                if prop.is_null() {
                    return E_OUTOFMEMORY;
                }
            }
        }
        iter = iter.offset(1);
    }

    return S_OK;
}
unsafe extern "C" fn unlink_jsdisp(jsdisp: *mut jsdisp_t) {
    let mut prop: *mut dispex_prop_t = (*jsdisp).props;
    let end: *mut dispex_prop_t = prop.offset((*jsdisp).prop_cnt as isize);
    while prop < end {
        match ((*prop).type_ as core::ffi::c_uint) as i32 {
            PROP_DELETED => {
                prop = prop.offset(1);
                continue;
            }
            PROP_JSVAL => {
                jsval_release((*prop).u.val);
            }
            PROP_ACCESSOR => {
                if !(*prop).u.accessor.getter.is_null() {
                    jsdisp_release((*prop).u.accessor.getter);
                }
                if !(*prop).u.accessor.setter.is_null() {
                    jsdisp_release((*prop).u.accessor.setter);
                }
            }
            _ => {}
        }
        (*prop).type_ = PROP_DELETED;
        prop = prop.offset(1);
    }

    if !(*jsdisp).prototype.is_null() {
        jsdisp_release((*jsdisp).prototype);
        (*jsdisp).prototype = core::ptr::null_mut::<jsdisp_t>();
    }

    if let Some(gc_traverse) = (*(*jsdisp).builtin_info).gc_traverse {
        gc_traverse(
            core::ptr::null_mut::<gc_ctx>(),
            GC_TRAVERSE_UNLINK,
            jsdisp,
        );
    }
}
unsafe extern "C" fn gc_stack_push(gc_ctx: *mut gc_ctx, obj: *mut jsdisp_t) -> HRESULT {
    if (*gc_ctx).idx == 0 {
        if !(*gc_ctx).next.is_null() {
            (*gc_ctx).chunk = (*gc_ctx).next;
        } else {
            let mut prev: *mut gc_stack_chunk = core::ptr::null_mut::<gc_stack_chunk>();
            let mut tmp: *mut gc_stack_chunk =
                malloc(core::mem::size_of::<gc_stack_chunk>() as usize) as *mut gc_stack_chunk;
            if tmp.is_null() {
                return E_OUTOFMEMORY;
            }
            prev = (*gc_ctx).chunk;
            (*gc_ctx).chunk = tmp;
            (*(*gc_ctx).chunk).prev = prev;
        }
        (*gc_ctx).idx = ARRAY_SIZE!((*(*gc_ctx).chunk).objects) as ::core::ffi::c_uint;
        (*gc_ctx).next = core::ptr::null_mut::<gc_stack_chunk>();
    }
    (*gc_ctx).idx = (*gc_ctx).idx.wrapping_sub(1);
    (*(*gc_ctx).chunk).objects[(*gc_ctx).idx as usize] = obj;
    S_OK
}
unsafe extern "C" fn gc_stack_pop(gc_ctx: *mut gc_ctx) -> *mut jsdisp_t {
    let obj: *mut jsdisp_t = (*(*gc_ctx).chunk).objects[(*gc_ctx).idx as usize];

    (*gc_ctx).idx += 1;
    if (*gc_ctx).idx as usize == ARRAY_SIZE!((*(*gc_ctx).chunk).objects) as usize {
        free((*gc_ctx).next as *mut core::ffi::c_void);
        (*gc_ctx).next = (*gc_ctx).chunk;
        (*gc_ctx).chunk = (*(*gc_ctx).chunk).prev;
        (*gc_ctx).idx = 0;
    }
    obj
}
#[no_mangle]
pub unsafe extern "C" fn gc_run(ctx: *mut script_ctx_t) -> HRESULT {
    #[repr(C)]
    struct chunk {
        next: *mut chunk,
        ref_: [LONG; 1020],
    }
    let mut head: *mut chunk = core::ptr::null_mut();
    let mut chunk: *mut chunk = core::ptr::null_mut();
    let thread_data: *mut thread_data = (*ctx).thread_data;
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut obj2: *mut jsdisp_t = core::ptr::null_mut();
    let mut link: *mut jsdisp_t = core::ptr::null_mut();
    let mut link2: *mut jsdisp_t = core::ptr::null_mut();
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut props_end: *mut dispex_prop_t = core::ptr::null_mut();
    let mut gc_ctx: gc_ctx = gc_ctx {
        chunk: core::ptr::null_mut(),
        next: core::ptr::null_mut(),
        idx: 0,
    };
    let mut chunk_idx: u32 = 0;
    let mut hres: HRESULT = S_OK;
    let mut iter: *mut list = core::ptr::null_mut();

    if (*thread_data).gc_is_unlinking != 0 {
        return S_OK;
    }

    head = malloc(core::mem::size_of::<chunk>() as size_t) as *mut chunk;
    if head.is_null() {
        return E_OUTOFMEMORY;
    }
    (*head).next = core::ptr::null_mut();
    chunk = head;

    obj = LIST_ENTRY!((*thread_data).objects.next, jsdisp_t, entry);
    while &raw mut (*obj).entry != &raw mut (*thread_data).objects {
        if chunk_idx as usize == ARRAY_SIZE!((*chunk).ref_) as usize {
            (*chunk).next = malloc(core::mem::size_of::<chunk>() as size_t) as *mut chunk;
            if (*chunk).next.is_null() {
                loop {
                    chunk = (*head).next;
                    free(head as *mut ::core::ffi::c_void);
                    head = chunk;
                    if head.is_null() {
                        break;
                    }
                }
                return E_OUTOFMEMORY;
            }
            chunk = (*chunk).next;
            chunk_idx = 0;
            (*chunk).next = core::ptr::null_mut();
        }
        (*chunk).ref_[chunk_idx as usize] = (*obj).ref_;
        chunk_idx += 1;
        obj = LIST_ENTRY!((*obj).entry.next, jsdisp_t, entry);
    }

    obj = LIST_ENTRY!((*thread_data).objects.next, jsdisp_t, entry);
    'list2: while &raw mut (*obj).entry != &raw mut (*thread_data).objects {
        'list2_body: {
            if (*(*obj).builtin_info).addref.is_some() {
                (*obj).gc_marked = FALSE as BOOLEAN;
                break 'list2_body;
            }
            prop = (*obj).props;
            props_end = prop.add((*obj).prop_cnt as usize);
            'props: while prop < props_end {
                'prop: {
                    let ty = (*prop).type_ as u32;
                    if ty == (PROP_JSVAL as u32) {
                        if is_object_instance((*prop).u.val) != 0 && {
                            link = to_jsdisp(get_object((*prop).u.val));
                            !link.is_null()
                        } {
                            (*link).ref_ -= 1;
                        }
                    } else if ty == (PROP_ACCESSOR as u32) {
                        if !(*prop).u.accessor.getter.is_null() {
                            (*(*prop).u.accessor.getter).ref_ -= 1;
                        }
                        if !(*prop).u.accessor.setter.is_null() {
                            (*(*prop).u.accessor.setter).ref_ -= 1;
                        }
                    }
                }
                prop = prop.add(1);
            }
            if !(*obj).prototype.is_null() {
                (*(*obj).prototype).ref_ -= 1;
            }
            if let Some(f) = (*(*obj).builtin_info).gc_traverse {
                f(&raw mut gc_ctx, GC_TRAVERSE_SPECULATIVELY, obj);
            }
            (*obj).gc_marked = TRUE as BOOLEAN;
        }
        obj = LIST_ENTRY!((*obj).entry.next, jsdisp_t, entry);
    }

    obj = LIST_ENTRY!((*thread_data).objects.next, jsdisp_t, entry);
    'step2: while &raw mut (*obj).entry != &raw mut (*thread_data).objects {
        'step2_body: {
            if (*obj).ref_ == 0 || (*obj).gc_marked == 0 {
                break 'step2_body;
            }

            hres = gc_stack_push(&raw mut gc_ctx, core::ptr::null_mut());
            if hres < 0 {
                break 'step2;
            }

            obj2 = obj;
            'walk: loop {
                (*obj2).gc_marked = FALSE as BOOLEAN;

                prop = (*obj2).props;
                props_end = prop.add((*obj2).prop_cnt as usize);
                'props2: while prop < props_end {
                    'prop2: {
                        let ty = (*prop).type_ as u32;
                        if ty == (PROP_JSVAL as u32) {
                            if is_object_instance((*prop).u.val) == 0 {
                                break 'prop2;
                            }
                            link = to_jsdisp(get_object((*prop).u.val));
                            link2 = core::ptr::null_mut();
                        } else if ty == (PROP_ACCESSOR as u32) {
                            link = (*prop).u.accessor.getter;
                            link2 = (*prop).u.accessor.setter;
                        } else {
                            break 'prop2;
                        }
                        if !link.is_null() && (*link).gc_marked != 0 {
                            hres = gc_stack_push(&raw mut gc_ctx, link);
                            if hres < 0 {
                                break 'props2;
                            }
                        }
                        if !link2.is_null() && (*link2).gc_marked != 0 {
                            hres = gc_stack_push(&raw mut gc_ctx, link2);
                            if hres < 0 {
                                break 'props2;
                            }
                        }
                    }
                    prop = prop.add(1);
                }

                if hres < 0 {
                    break 'walk;
                }

                if !(*obj2).prototype.is_null() && (*(*obj2).prototype).gc_marked != 0 {
                    hres = gc_stack_push(&raw mut gc_ctx, (*obj2).prototype);
                    if hres < 0 {
                        break 'walk;
                    }
                }

                if let Some(f) = (*(*obj2).builtin_info).gc_traverse {
                    hres = f(&raw mut gc_ctx, GC_TRAVERSE, obj2);
                    if hres < 0 {
                        break 'walk;
                    }
                }

                if (*obj2).has_weak_refs != 0 {
                    let list: *mut list = &raw mut (*RB_ENTRY_VALUE!(
                        rb_get(&raw mut (*thread_data).weak_refs, obj2 as *const ::core::ffi::c_void),
                        weak_refs_entry,
                        entry
                    ))
                    .list;
                    let mut entry: *mut weakmap_entry = core::ptr::null_mut();

                    entry = LIST_ENTRY!((*list).next, weakmap_entry, weak_refs_entry);
                    'entries: while &raw mut (*entry).weak_refs_entry != list {
                        if (*(*entry).weakmap).gc_marked == 0
                            && is_object_instance((*entry).value) != 0
                            && {
                                link = to_jsdisp(get_object((*entry).value));
                                !link.is_null()
                            }
                        {
                            hres = gc_stack_push(&raw mut gc_ctx, link);
                            if hres < 0 {
                                break 'entries;
                            }
                        }
                        entry = LIST_ENTRY!((*entry).weak_refs_entry.next, weakmap_entry, weak_refs_entry);
                    }

                    if hres < 0 {
                        break 'walk;
                    }
                }

                loop {
                    obj2 = gc_stack_pop(&raw mut gc_ctx);
                    if !(!obj2.is_null() && (*obj2).gc_marked == 0) {
                        break;
                    }
                }
                if obj2.is_null() {
                    break 'walk;
                }
            }

            if hres < 0 {
                loop {
                    obj2 = gc_stack_pop(&raw mut gc_ctx);
                    if obj2.is_null() {
                        break;
                    }
                }
                break 'step2;
            }
        }
        obj = LIST_ENTRY!((*obj).entry.next, jsdisp_t, entry);
    }
    free(gc_ctx.next as *mut ::core::ffi::c_void);

    chunk = head;
    chunk_idx = 0;
    obj = LIST_ENTRY!((*thread_data).objects.next, jsdisp_t, entry);
    while &raw mut (*obj).entry != &raw mut (*thread_data).objects {
        (*obj).ref_ = (*chunk).ref_[chunk_idx as usize];
        chunk_idx += 1;
        if chunk_idx as usize == ARRAY_SIZE!((*chunk).ref_) as usize {
            let next: *mut chunk = (*chunk).next;
            free(chunk as *mut ::core::ffi::c_void);
            chunk = next;
            chunk_idx = 0;
        }
        obj = LIST_ENTRY!((*obj).entry.next, jsdisp_t, entry);
    }
    free(chunk as *mut ::core::ffi::c_void);

    if hres < 0 {
        return hres;
    }

    (*thread_data).gc_is_unlinking = TRUE as BOOL;

    iter = list_head(&raw mut (*thread_data).objects);
    while !iter.is_null() {
        obj = LIST_ENTRY!(iter, jsdisp_t, entry);
        if (*obj).gc_marked == 0 {
            iter = list_next(&raw mut (*thread_data).objects, iter);
        } else {
            jsdisp_addref(obj);
            unlink_jsdisp(obj);
            iter = list_next(&raw mut (*thread_data).objects, iter);
            jsdisp_release(obj);
        }
    }

    (*thread_data).gc_is_unlinking = FALSE as BOOL;
    (*thread_data).gc_last_tick = GetTickCount();
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn gc_process_linked_obj(gc_ctx: *mut gc_ctx, op: gc_traverse_op, obj: *mut jsdisp_t, link: *mut jsdisp_t, unlink_ref: *mut *mut ::core::ffi::c_void) -> HRESULT {
    if op == GC_TRAVERSE_UNLINK {
        *unlink_ref = core::ptr::null_mut();
        jsdisp_release(link);
        return S_OK;
    }
    if op == GC_TRAVERSE_SPECULATIVELY {
        (*link).ref_ -= 1;
    } else if (*link).gc_marked != 0 {
        return gc_stack_push(gc_ctx, link);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn gc_process_linked_val(gc_ctx: *mut gc_ctx, op: gc_traverse_op, obj: *mut jsdisp_t, link: *mut jsval_t) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    if op as core::ffi::c_uint == GC_TRAVERSE_UNLINK as core::ffi::c_int as core::ffi::c_uint {
        let val: jsval_t = *link;
        *link = jsval_undefined();
        jsval_release(val);
        return S_OK;
    }
    if is_object_instance(*link) == 0 || {
        jsdisp = to_jsdisp(get_object(*link));
        jsdisp.is_null()
    } {
        return S_OK;
    }
    if op as core::ffi::c_uint == GC_TRAVERSE_SPECULATIVELY as core::ffi::c_int as core::ffi::c_uint {
        (*jsdisp).ref_ -= 1;
    } else if (*jsdisp).gc_marked != 0 {
        return gc_stack_push(gc_ctx, jsdisp);
    }
    return S_OK;
}
unsafe extern "C" fn get_func_from_memid(typeinfo: *const ScriptTypeInfo, memid: MEMBERID) -> *mut typeinfo_func {
    let mut a: UINT = 0;
    let mut b: UINT = (*typeinfo).num_funcs;
    while a < b {
        let i: UINT = (a + b - 1) / 2;
        let func_memid: MEMBERID = prop_to_id(
            (*typeinfo).jsdisp,
            (*(*typeinfo).funcs.add(i as usize)).prop,
        ) as MEMBERID;
        if memid == func_memid {
            return (*typeinfo).funcs.add(i as usize);
        } else if memid < func_memid {
            b = i;
        } else {
            a = i + 1;
        }
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn get_var_from_memid(typeinfo: *const ScriptTypeInfo, memid: MEMBERID) -> *mut dispex_prop_t {
    let mut a: UINT = 0;
    let mut b: UINT = (*typeinfo).num_vars;

    while a < b {
        let i: UINT = a
            .wrapping_add(b)
            .wrapping_sub(1)
            .wrapping_div(2);
        let var_memid: MEMBERID = prop_to_id((*typeinfo).jsdisp, *(*typeinfo).vars.add(i as usize)) as MEMBERID;

        if memid == var_memid {
            return *(*typeinfo).vars.add(i as usize);
        } else if memid < var_memid {
            b = i;
        } else {
            a = i.wrapping_add(1);
        }
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn ScriptTypeInfo_from_ITypeInfo(iface: *mut ITypeInfo) -> *mut ScriptTypeInfo {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(ScriptTypeInfo, ITypeInfo_iface) as usize,
    ) as *mut ScriptTypeInfo
}
unsafe extern "C" fn ScriptTypeInfo_from_ITypeComp(iface: *mut ITypeComp) -> *mut ScriptTypeInfo {
    (iface as *mut u8).sub(core::mem::offset_of!(ScriptTypeInfo, ITypeComp_iface)) as *mut ScriptTypeInfo
}
unsafe extern "system" fn ScriptTypeInfo_QueryInterface(iface: *mut ITypeInfo, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) != false || IsEqualGUID!(&IID_ITypeInfo, riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).ITypeInfo_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_ITypeComp, riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).ITypeComp_iface) as *mut core::ffi::c_void;
    } else {
        WARN!(b"(%p)->(%s %p)\n\0".as_ptr() as PCHAR, This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn ScriptTypeInfo_AddRef(iface: *mut ITypeInfo) -> ULONG {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    ref_ as ULONG
}

unsafe extern "system" fn ScriptTypeInfo_Release(iface: *mut ITypeInfo) -> ULONG {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    if ref_ == 0 {
        let mut i: UINT = (*This).num_funcs;
        loop {
            let fresh = i;
            i = i.wrapping_sub(1);
            if fresh == 0 {
                break;
            }
            release_bytecode((*(*(*This).funcs.offset(i as isize)).code).bytecode);
        }
        jsdisp_release((*This).jsdisp);
        free((*This).funcs as *mut core::ffi::c_void);
        free((*This).vars as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }
    ref_ as ULONG
}

unsafe extern "system" fn ScriptTypeInfo_GetTypeAttr(iface: *mut ITypeInfo, ppTypeAttr: *mut *mut TYPEATTR) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut attr: *mut TYPEATTR;

    if ppTypeAttr.is_null() {
        return E_INVALIDARG;
    }

    attr = calloc((1 as size_t) as _, (::core::mem::size_of::<TYPEATTR>() as size_t) as _) as *mut TYPEATTR;
    if attr.is_null() {
        return E_OUTOFMEMORY;
    }

    (*attr).guid = GUID_JScriptTypeInfo;
    (*attr).lcid = LOCALE_USER_DEFAULT as LCID;
    (*attr).memidConstructor = MEMBERID_NIL as MEMBERID;
    (*attr).memidDestructor = MEMBERID_NIL as MEMBERID;
    (*attr).cbSizeInstance = 4 as ULONG;
    (*attr).typekind = TKIND_DISPATCH;
    (*attr).cFuncs = (*This).num_funcs as WORD;
    (*attr).cVars = (*This).num_vars as WORD;
    (*attr).cImplTypes = 1 as WORD;
    (*attr).cbSizeVft = ::core::mem::size_of::<IDispatchVtbl>() as WORD;
    (*attr).cbAlignment = 4 as WORD;
    (*attr).wTypeFlags = TYPEFLAG_FDISPATCHABLE as WORD;
    (*attr).wMajorVerNum = JSCRIPT_MAJOR_VERSION as WORD;
    (*attr).wMinorVerNum = JSCRIPT_MINOR_VERSION as WORD;

    *ppTypeAttr = attr;
    return S_OK;
}

unsafe extern "system" fn ScriptTypeInfo_GetTypeComp(iface: *mut ITypeInfo, ppTComp: *mut *mut ITypeComp) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);

    if ppTComp.is_null() {
        return E_INVALIDARG;
    }

    *ppTComp = core::ptr::addr_of_mut!((*This).ITypeComp_iface);
    ITypeInfo_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn ScriptTypeInfo_GetFuncDesc(iface: *mut ITypeInfo, index: UINT, ppFuncDesc: *mut *mut FUNCDESC) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut func: *mut typeinfo_func = core::ptr::null_mut();
    let mut desc: *mut FUNCDESC = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint;

    if ppFuncDesc.is_null() {
        return E_INVALIDARG;
    }
    if index >= (*This).num_funcs {
        return TYPE_E_ELEMENTNOTFOUND;
    }
    func = (*This).funcs.offset(index as isize) as *mut typeinfo_func;

    desc = calloc(
        (1 as size_t) as _,
        ((::core::mem::size_of::<FUNCDESC>() as size_t).wrapping_add(
            (::core::mem::size_of::<ELEMDESC>() as size_t)
                .wrapping_mul((*(*func).code).param_cnt as size_t),
        )) as _,
    ) as *mut FUNCDESC;
    if desc.is_null() {
        return E_OUTOFMEMORY;
    }

    (*desc).memid = prop_to_id((*This).jsdisp, (*func).prop) as MEMBERID;
    (*desc).funckind = FUNC_DISPATCH;
    (*desc).invkind = INVOKE_FUNC;
    (*desc).callconv = CC_STDCALL;
    (*desc).cParams = (*(*func).code).param_cnt as SHORT;
    (*desc).elemdescFunc.tdesc.vt = VT_VARIANT as VARTYPE;

    if (*(*func).code).param_cnt != 0 {
        (*desc).lprgelemdescParam = desc.offset(1 as isize) as *mut ELEMDESC;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*(*func).code).param_cnt {
        (*(*desc).lprgelemdescParam.offset(i as isize)).tdesc.vt = VT_VARIANT as VARTYPE;
        i = i.wrapping_add(1);
    }

    *ppFuncDesc = desc;
    return S_OK;
}

unsafe extern "system" fn ScriptTypeInfo_GetVarDesc(iface: *mut ITypeInfo, index: UINT, ppVarDesc: *mut *mut VARDESC) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut desc: *mut VARDESC;

    if ppVarDesc.is_null() { return E_INVALIDARG; }
    if index >= (*This).num_vars { return TYPE_E_ELEMENTNOTFOUND; }

    desc = calloc(1, (core::mem::size_of::<VARDESC>()) as _) as *mut VARDESC;
    if desc.is_null() { return E_OUTOFMEMORY; }

    (*desc).memid = prop_to_id((*This).jsdisp, *(*This).vars.offset(index as isize)) as MEMBERID;
    (*desc).varkind = VAR_DISPATCH;
    (*desc).elemdescVar.tdesc.vt = VT_VARIANT;

    *ppVarDesc = desc;
    return S_OK;
}

unsafe extern "system" fn ScriptTypeInfo_GetNames(iface: *mut ITypeInfo, memid: MEMBERID, rgBstrNames: *mut BSTR, cMaxNames: UINT, pcNames: *mut UINT) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut func: *mut typeinfo_func = core::ptr::null_mut();
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut var: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: UINT = 0;

    if rgBstrNames.is_null() || pcNames.is_null() {
        return E_INVALIDARG;
    }
    if memid <= 0 {
        return TYPE_E_ELEMENTNOTFOUND;
    }

    func = get_func_from_memid(This, memid);
    if func.is_null() {
        var = get_var_from_memid(This, memid);
        if var.is_null() {
            hr = get_dispatch_typeinfo(&mut disp_typeinfo);
            if hr < 0 {
                return hr;
            }

            return ITypeInfo_GetNames(disp_typeinfo, memid, rgBstrNames, cMaxNames, pcNames);
        }
    }

    *pcNames = 0;
    if cMaxNames == 0 {
        return S_OK;
    }

    *rgBstrNames.add(0) = SysAllocString(if !func.is_null() {
        (*(*func).prop).name
    } else {
        (*var).name
    });
    if (*rgBstrNames.add(0)).is_null() {
        return E_OUTOFMEMORY;
    }
    i = i.wrapping_add(1);

    if !func.is_null() {
        let num: UINT = min!(cMaxNames, (*(*func).code).param_cnt.wrapping_add(1));

        while i < num {
            let slot: *mut BSTR = rgBstrNames.add(i as usize);
            *slot = SysAllocString(
                *(*(*func).code).params.add(i.wrapping_sub(1) as usize) as *const OLECHAR,
            );
            if (*slot).is_null() {
                loop {
                    i = i.wrapping_sub(1);
                    SysFreeString(*rgBstrNames.add(i as usize));
                    if i == 0 {
                        break;
                    }
                }
                return E_OUTOFMEMORY;
            }
            i = i.wrapping_add(1);
        }
    }

    *pcNames = i;
    return S_OK;
}

unsafe extern "system" fn ScriptTypeInfo_GetRefTypeOfImplType(iface: *mut ITypeInfo, index: UINT, pRefType: *mut HREFTYPE) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);

    if pRefType.is_null() {
        return E_INVALIDARG;
    }
    if index != 0 {
        return TYPE_E_ELEMENTNOTFOUND;
    }

    *pRefType = 1;
    return S_OK;
}

unsafe extern "system" fn ScriptTypeInfo_GetImplTypeFlags(iface: *mut ITypeInfo, index: UINT, pImplTypeFlags: *mut INT) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let _ = This;

    if pImplTypeFlags.is_null() {
        return E_INVALIDARG;
    }
    if index != 0 {
        return TYPE_E_ELEMENTNOTFOUND;
    }

    *pImplTypeFlags = 0;
    return S_OK;
}

unsafe extern "system" fn ScriptTypeInfo_GetIDsOfNames(
    mut iface: *mut ITypeInfo,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut pMemId: *mut MEMBERID,
) -> HRESULT {
    let mut This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut name: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = S_OK as HRESULT;
    let mut i: core::ffi::c_int = 0;
    let mut j: core::ffi::c_int = 0;
    let mut arg: core::ffi::c_int = 0;
    WINE_TRACE!("(%p)->(%p %u %p)\n", This, rgszNames, cNames, pMemId);
    if rgszNames.is_null() || cNames == 0 || pMemId.is_null() {
        return E_INVALIDARG as HRESULT;
    }
    i = 0 as core::ffi::c_int;
    while (i as UINT) < cNames {
        *pMemId.offset(i as isize) = MEMBERID_NIL as MEMBERID;
        i += 1;
    }
    name = *rgszNames.offset(0 as isize) as *const WCHAR;
    i = 0 as core::ffi::c_int;
    while (i as UINT) < (*This).num_funcs {
        let mut func: *mut typeinfo_func = (*This).funcs.offset(i as isize) as *mut typeinfo_func;
        if wcsicmp(name as *const wchar_t, (*(*func).prop).name) != 0 {
            i += 1;
        } else {
            *pMemId.offset(0 as isize) =
                prop_to_id((*This).jsdisp, (*func).prop) as MEMBERID;
            j = 1 as core::ffi::c_int;
            while (j as UINT) < cNames {
                name = *rgszNames.offset(j as isize) as *const WCHAR;
                arg = (*(*func).code).param_cnt as core::ffi::c_int;
                loop {
                    arg -= 1;
                    if !(arg >= 0 as core::ffi::c_int) {
                        break;
                    }
                    if wcsicmp(
                        name as *const wchar_t,
                        *(*(*func).code).params.offset(arg as isize) as *const wchar_t,
                    ) == 0
                    {
                        break;
                    }
                }
                if arg >= 0 as core::ffi::c_int {
                    *pMemId.offset(j as isize) = arg as MEMBERID;
                } else {
                    hr = DISP_E_UNKNOWNNAME as HRESULT;
                }
                j += 1;
            }
            return hr;
        }
    }
    i = 0 as core::ffi::c_int;
    while (i as UINT) < (*This).num_vars {
        let mut var: *mut dispex_prop_t = *(*This).vars.offset(i as isize);
        if wcsicmp(name as *const wchar_t, (*var).name) != 0 {
            i += 1;
        } else {
            *pMemId.offset(0 as isize) =
                prop_to_id((*This).jsdisp, var) as MEMBERID;
            return S_OK as HRESULT;
        }
    }
    hr = get_dispatch_typeinfo(&raw mut disp_typeinfo);
    if hr < 0 as HRESULT {
        return hr;
    }
    return ITypeInfo_GetIDsOfNames(disp_typeinfo, rgszNames, cNames, pMemId);
}

unsafe extern "system" fn ScriptTypeInfo_Invoke(iface: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if pvInstance.is_null() {
        return E_INVALIDARG;
    }
    if memid <= 0 {
        return TYPE_E_ELEMENTNOTFOUND;
    }

    if get_func_from_memid(This, memid).is_null() && get_var_from_memid(This, memid).is_null() {
        hr = get_dispatch_typeinfo(core::ptr::addr_of_mut!(disp_typeinfo));
        if hr < 0 {
            return hr;
        }

        return ITypeInfo_Invoke(disp_typeinfo, pvInstance, memid, wFlags, pDispParams,
            pVarResult, pExcepInfo, puArgErr);
    }

    hr = IUnknown_QueryInterface(pvInstance as *mut IUnknown, &raw const IID_IDispatch, &raw mut disp as *mut *mut ::core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    hr = IDispatch_Invoke(disp, memid as DISPID, &IID_NULL, LOCALE_USER_DEFAULT, wFlags,
        pDispParams, pVarResult, pExcepInfo, puArgErr);
    IDispatch_Release(disp);

    return hr;
}

unsafe extern "system" fn ScriptTypeInfo_GetDocumentation(iface: *mut ITypeInfo, memid: MEMBERID, pBstrName: *mut BSTR, pBstrDocString: *mut BSTR, pdwHelpContext: *mut DWORD, pBstrHelpFile: *mut BSTR) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut func: *mut typeinfo_func = core::ptr::null_mut();
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut var: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !pBstrDocString.is_null() {
        *pBstrDocString = core::ptr::null_mut();
    }
    if !pdwHelpContext.is_null() {
        *pdwHelpContext = 0;
    }
    if !pBstrHelpFile.is_null() {
        *pBstrHelpFile = core::ptr::null_mut();
    }

    if memid == MEMBERID_NIL {
        if !pBstrName.is_null() {
            *pBstrName = SysAllocString(RUSTCONV_WSTR_6D1476DC199D.as_ptr());
            if (*pBstrName).is_null() {
                return E_OUTOFMEMORY;
            }
        }
        if !pBstrDocString.is_null() {
            *pBstrDocString = SysAllocString(RUSTCONV_WSTR_7F0570FD6CFD.as_ptr());
            if (*pBstrDocString).is_null() {
                if !pBstrName.is_null() {
                    SysFreeString(*pBstrName);
                }
                return E_OUTOFMEMORY;
            }
        }
        return S_OK;
    }
    if memid <= 0 {
        return TYPE_E_ELEMENTNOTFOUND;
    }

    func = get_func_from_memid(This, memid);
    if func.is_null() {
        var = get_var_from_memid(This, memid);
        if var.is_null() {
            hr = get_dispatch_typeinfo(&mut disp_typeinfo);
            if hr < 0 {
                return hr;
            }

            return ITypeInfo_GetDocumentation(disp_typeinfo, memid, pBstrName, pBstrDocString, pdwHelpContext, pBstrHelpFile);
        }
    }

    if !pBstrName.is_null() {
        *pBstrName = SysAllocString(if !func.is_null() { (*(*func).prop).name } else { (*var).name });

        if (*pBstrName).is_null() {
            return E_OUTOFMEMORY;
        }
    }
    S_OK
}

unsafe extern "system" fn ScriptTypeInfo_GetDllEntry(iface: *mut ITypeInfo, memid: MEMBERID, invKind: INVOKEKIND, pBstrDllName: *mut BSTR, pBstrName: *mut BSTR, pwOrdinal: *mut WORD) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !pBstrDllName.is_null() {
        *pBstrDllName = core::ptr::null_mut();
    }
    if !pBstrName.is_null() {
        *pBstrName = core::ptr::null_mut();
    }
    if !pwOrdinal.is_null() {
        *pwOrdinal = 0 as WORD;
    }

    if get_func_from_memid(This, memid).is_null() && get_var_from_memid(This, memid).is_null() {
        hr = get_dispatch_typeinfo(&raw mut disp_typeinfo);
        if hr < 0 {
            return hr;
        }

        return ITypeInfo_GetDllEntry(disp_typeinfo, memid, invKind, pBstrDllName, pBstrName, pwOrdinal);
    }
    return TYPE_E_BADMODULEKIND;
}

unsafe extern "system" fn ScriptTypeInfo_GetRefTypeInfo(iface: *mut ITypeInfo, hRefType: HREFTYPE, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut hr: HRESULT;

    if ppTInfo.is_null() || (hRefType as INT) < 0 {
        return E_INVALIDARG;
    }

    if hRefType & !3 != 0 {
        return E_FAIL;
    }
    if hRefType & 1 != 0 {
        hr = get_dispatch_typeinfo(ppTInfo);
        if hr < 0 {
            return hr;
        }
    } else {
        *ppTInfo = iface;
    }

    ITypeInfo_AddRef(*ppTInfo);
    return S_OK;
}

unsafe extern "system" fn ScriptTypeInfo_AddressOfMember(iface: *mut ITypeInfo, memid: MEMBERID, invKind: INVOKEKIND, ppv: *mut PVOID) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ppv.is_null() {
        return E_INVALIDARG;
    }
    *ppv = core::ptr::null_mut();

    if get_func_from_memid(This, memid).is_null() && get_var_from_memid(This, memid).is_null() {
        hr = get_dispatch_typeinfo(core::ptr::addr_of_mut!(disp_typeinfo));
        if hr < 0 {
            return hr;
        }

        return ITypeInfo_AddressOfMember(disp_typeinfo, memid, invKind, ppv);
    }
    TYPE_E_BADMODULEKIND
}

unsafe extern "system" fn ScriptTypeInfo_CreateInstance(iface: *mut ITypeInfo, pUnkOuter: *mut IUnknown, riid: REFIID, ppvObj: *mut PVOID) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);

    if ppvObj.is_null() {
        return E_INVALIDARG;
    }

    *ppvObj = core::ptr::null_mut();
    return TYPE_E_BADMODULEKIND;
}
unsafe extern "system" fn ScriptTypeInfo_GetMops(iface: *mut ITypeInfo, memid: MEMBERID, pBstrMops: *mut BSTR) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if pBstrMops.is_null() {
        return E_INVALIDARG;
    }

    if get_func_from_memid(This, memid).is_null() && get_var_from_memid(This, memid).is_null() {
        hr = get_dispatch_typeinfo(&mut disp_typeinfo);
        if hr < 0 {
            return hr;
        }

        return ITypeInfo_GetMops(disp_typeinfo, memid, pBstrMops);
    }

    *pBstrMops = core::ptr::null_mut();
    S_OK
}
unsafe extern "system" fn ScriptTypeInfo_GetContainingTypeLib(iface: *mut ITypeInfo, ppTLib: *mut *mut ITypeLib, pIndex: *mut UINT) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let _ = (This, ppTLib, pIndex);
    WINE_FIXME!("(%p)->(%p %p)\n", This, ppTLib, pIndex);
    return E_NOTIMPL;
}

unsafe extern "system" fn ScriptTypeInfo_ReleaseTypeAttr(iface: *mut ITypeInfo, pTypeAttr: *mut TYPEATTR) {
    let _This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);

    free(pTypeAttr as *mut core::ffi::c_void);
}

unsafe extern "system" fn ScriptTypeInfo_ReleaseFuncDesc(iface: *mut ITypeInfo, pFuncDesc: *mut FUNCDESC) {
    let _This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    free(pFuncDesc as *mut core::ffi::c_void);
}

unsafe extern "system" fn ScriptTypeInfo_ReleaseVarDesc(iface: *mut ITypeInfo, pVarDesc: *mut VARDESC) {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeInfo(iface);
    let _ = This;
    free(pVarDesc as *mut core::ffi::c_void);
}

unsafe extern "system" fn ScriptTypeComp_QueryInterface(iface: *mut ITypeComp, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeComp(iface);
    return ITypeInfo_QueryInterface(core::ptr::addr_of_mut!((*This).ITypeInfo_iface), riid, ppv);
}
unsafe extern "system" fn ScriptTypeComp_AddRef(iface: *mut ITypeComp) -> ULONG {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeComp(iface);
    ITypeInfo_AddRef(core::ptr::addr_of_mut!((*This).ITypeInfo_iface))
}

unsafe extern "system" fn ScriptTypeComp_Release(iface: *mut ITypeComp) -> ULONG {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeComp(iface);
    ITypeInfo_Release(core::ptr::addr_of_mut!((*This).ITypeInfo_iface))
}

unsafe extern "system" fn ScriptTypeComp_Bind(iface: *mut ITypeComp, szName: LPOLESTR, lHashVal: ULONG, wFlags: WORD, ppTInfo: *mut *mut ITypeInfo, pDescKind: *mut DESCKIND, pBindPtr: *mut BINDPTR) -> HRESULT {
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeComp(iface);
    let flags: UINT = if wFlags != 0 { wFlags as UINT } else { !(0 as UINT) };
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut disp_typecomp: *mut ITypeComp = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: UINT;

    if szName.is_null() || ppTInfo.is_null() || pDescKind.is_null() || pBindPtr.is_null() {
        return E_INVALIDARG;
    }

    i = 0 as UINT;
    while i < (*This).num_funcs {
        if wcsicmp(szName as *const WCHAR, (*(*(*This).funcs.add(i as usize)).prop).name as *const WCHAR) != 0 {
            i = i.wrapping_add(1);
            continue;
        }
        if flags & (INVOKE_FUNC as UINT) == 0 {
            return TYPE_E_TYPEMISMATCH;
        }

        hr = ITypeInfo_GetFuncDesc(core::ptr::addr_of_mut!((*This).ITypeInfo_iface), i, core::ptr::addr_of_mut!((*pBindPtr).lpfuncdesc));
        if hr < 0 {
            return hr;
        }

        *pDescKind = DESCKIND_FUNCDESC;
        *ppTInfo = core::ptr::addr_of_mut!((*This).ITypeInfo_iface);
        ITypeInfo_AddRef(*ppTInfo);
        return S_OK;
    }

    i = 0 as UINT;
    while i < (*This).num_vars {
        if wcsicmp(szName as *const WCHAR, (**(*This).vars.add(i as usize)).name as *const WCHAR) != 0 {
            i = i.wrapping_add(1);
            continue;
        }
        if flags & (INVOKE_PROPERTYGET as UINT) == 0 {
            return TYPE_E_TYPEMISMATCH;
        }

        hr = ITypeInfo_GetVarDesc(core::ptr::addr_of_mut!((*This).ITypeInfo_iface), i, core::ptr::addr_of_mut!((*pBindPtr).lpvardesc));
        if hr < 0 {
            return hr;
        }

        *pDescKind = DESCKIND_VARDESC;
        *ppTInfo = core::ptr::addr_of_mut!((*This).ITypeInfo_iface);
        ITypeInfo_AddRef(*ppTInfo);
        return S_OK;
    }

    /* Look into the inherited IDispatch */
    hr = get_dispatch_typeinfo(core::ptr::addr_of_mut!(disp_typeinfo));
    if hr < 0 {
        return hr;
    }

    hr = ITypeInfo_GetTypeComp(disp_typeinfo, core::ptr::addr_of_mut!(disp_typecomp));
    if hr < 0 {
        return hr;
    }

    hr = ITypeComp_Bind(disp_typecomp, szName, lHashVal, wFlags, ppTInfo, pDescKind, pBindPtr);
    ITypeComp_Release(disp_typecomp);
    return hr;
}

unsafe extern "system" fn ScriptTypeComp_BindType(iface: *mut ITypeComp, szName: LPOLESTR, lHashVal: ULONG, ppTInfo: *mut *mut ITypeInfo, ppTComp: *mut *mut ITypeComp) -> HRESULT {
    #[allow(unused_variables)]
    let This: *mut ScriptTypeInfo = ScriptTypeInfo_from_ITypeComp(iface);
    let mut disp_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut disp_typecomp: *mut ITypeComp = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if szName.is_null() || ppTInfo.is_null() || ppTComp.is_null() {
        return E_INVALIDARG;
    }

    hr = get_dispatch_typeinfo(&mut disp_typeinfo);
    if hr < 0 {
        return hr;
    }

    hr = ITypeInfo_GetTypeComp(disp_typeinfo, &mut disp_typecomp);
    if hr < 0 {
        return hr;
    }

    hr = ITypeComp_BindType(disp_typecomp, szName, lHashVal, ppTInfo, ppTComp);
    ITypeComp_Release(disp_typecomp);
    hr
}
unsafe extern "C" fn jsdisp_free(obj: *mut jsdisp_t) {
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut::<dispex_prop_t>();
    list_remove(&raw mut (*obj).entry);
    WINE_TRACE!("(%p)\n", obj);
    if (*obj).has_weak_refs != 0 {
        let entry_ptr: *mut rb_entry = rb_get(
            &raw mut (*(*(*obj).ctx).thread_data).weak_refs,
            obj as *const core::ffi::c_void,
        );
        let mut list: *mut list = &raw mut (*(entry_ptr as *mut weak_refs_entry)).list;
        loop {
            remove_weakmap_entry(
                ((*list).next as *mut core::ffi::c_char).offset(
                    -(core::mem::offset_of!(weakmap_entry, weak_refs_entry)
                        as core::ffi::c_ulonglong as isize),
                ) as *mut weakmap_entry,
            );
            if !((*obj).has_weak_refs != 0) {
                break;
            }
        }
    }
    prop = (*obj).props;
    while prop < (*obj).props.offset((*obj).prop_cnt as isize) {
        match ((*prop).type_ as core::ffi::c_uint) as i32 {
            PROP_JSVAL => {
                jsval_release((*prop).u.val);
            }
            PROP_ACCESSOR => {
                if !(*prop).u.accessor.getter.is_null() {
                    jsdisp_release((*prop).u.accessor.getter);
                }
                if !(*prop).u.accessor.setter.is_null() {
                    jsdisp_release((*prop).u.accessor.setter);
                }
            }
            _ => {}
        }
        free((*prop).name as *mut core::ffi::c_void);
        prop = prop.offset(1);
    }
    free((*obj).props as *mut core::ffi::c_void);
    script_release((*obj).ctx);
    if !(*obj).prototype.is_null() {
        jsdisp_release((*obj).prototype);
    }
    if let Some(destructor) = (*(*obj).builtin_info).destructor {
        destructor(obj);
    }
    free(obj as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_addref(obj: *mut jsdisp_t) -> *mut jsdisp_t {
    if let Some(addref) = (*(*obj).builtin_info).addref {
        addref(obj);
    } else {
        (*obj).ref_ += 1;
    }
    obj
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_release(obj: *mut jsdisp_t) -> ULONG {
    let mut ref_: ULONG;
    if let Some(release) = (*(*obj).builtin_info).release {
        return release(obj);
    }
    (*obj).ref_ -= 1;
    ref_ = (*obj).ref_ as ULONG;
    if ref_ == 0 {
        jsdisp_free(obj);
    }
    return ref_;
}
unsafe extern "C" fn impl_from_IWineJSDispatch(iface: *mut IWineJSDispatch) -> *mut jsdisp_t {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(jsdisp_t, IWineJSDispatch_iface) as usize,
    ) as *mut jsdisp_t
}

unsafe extern "system" fn DispatchEx_QueryInterface(iface: *mut IWineJSDispatch, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        TRACE!(b"(%p)->(IID_IUnknown %p)\n\0".as_ptr() as *const core::ffi::c_char, This, ppv);
        *ppv = &raw mut (*This).IWineJSDispatch_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatch, riid) != false {
        TRACE!(b"(%p)->(IID_IDispatch %p)\n\0".as_ptr() as *const core::ffi::c_char, This, ppv);
        *ppv = &raw mut (*This).IWineJSDispatch_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatchEx, riid) != false {
        TRACE!(b"(%p)->(IID_IDispatchEx %p)\n\0".as_ptr() as *const core::ffi::c_char, This, ppv);
        *ppv = &raw mut (*This).IWineJSDispatch_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWineJSDispatch, riid) != false {
        TRACE!(b"(%p)->(IID_IWineJSDispatch %p)\n\0".as_ptr() as *const core::ffi::c_char, This, ppv);
        *ppv = &raw mut (*This).IWineJSDispatch_iface as *mut core::ffi::c_void;
    } else {
        WARN!(b"(%p)->(%s %p)\n\0".as_ptr() as *const core::ffi::c_char, This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    jsdisp_addref(This);
    return S_OK;
}

unsafe extern "system" fn DispatchEx_AddRef(iface: *mut IWineJSDispatch) -> ULONG {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    if let Some(addref) = (*(*This).builtin_info).addref {
        return addref(This);
    }
    jsdisp_addref(This);
    (*This).ref_ as ULONG
}

unsafe extern "system" fn DispatchEx_Release(iface: *mut IWineJSDispatch) -> ULONG {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    return jsdisp_release(This);
}

unsafe extern "system" fn DispatchEx_GetTypeInfoCount(iface: *mut IWineJSDispatch, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn DispatchEx_GetTypeInfo(
    iface: *mut IWineJSDispatch,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut cur: *mut dispex_prop_t = core::ptr::null_mut();
    let mut end: *mut dispex_prop_t = core::ptr::null_mut();
    let mut typevar: *mut *mut dispex_prop_t = core::ptr::null_mut();
    let mut num_funcs: UINT = 0;
    let mut num_vars: UINT = 0;
    let mut typefunc: *mut typeinfo_func = core::ptr::null_mut();
    let mut func_code: *mut function_code_t;
    let mut typeinfo: *mut ScriptTypeInfo;
    let mut pos: UINT;

    if iTInfo != 0 {
        return DISP_E_BADINDEX;
    }

    prop = (*This).props;
    end = prop.add((*This).prop_cnt as usize);
    while prop != end {
        if !((*prop).type_ != PROP_JSVAL
            || ((*prop).flags & PROPF_ENUMERABLE) == 0)
        {
            pos = (*(*This)
                .props
                .add(get_props_idx(This, (*prop).hash) as usize))
            .bucket_head as UINT;
            while pos != !0 {
                cur = (*This).props.add(pos as usize);
                if (*prop).hash == (*cur).hash
                    && prop != cur
                    && (*cur).type_ == PROP_JSVAL
                    && ((*cur).flags & PROPF_ENUMERABLE) != 0
                    && wcsicmp((*prop).name, (*cur).name) == 0
                {
                    return TYPE_E_AMBIGUOUSNAME;
                }
                pos = (*cur).bucket_next as UINT;
            }

            if is_function_prop(prop) != 0 {
                if !Function_get_code(as_jsdisp(get_object(
                    (*prop).u.val,
                )))
                .is_null()
                {
                    num_funcs = num_funcs.wrapping_add(1);
                }
            } else {
                num_vars = num_vars.wrapping_add(1);
            }
        }
        prop = prop.add(1);
    }

    typeinfo = malloc(core::mem::size_of::<ScriptTypeInfo>() as size_t)
        as *mut ScriptTypeInfo;
    if typeinfo.is_null() {
        return E_OUTOFMEMORY;
    }

    (*typeinfo).ITypeInfo_iface.lpVtbl = &raw const ScriptTypeInfoVtbl;
    (*typeinfo).ITypeComp_iface.lpVtbl = &raw const ScriptTypeCompVtbl;
    (*typeinfo).ref_ = 1;
    (*typeinfo).num_vars = num_vars;
    (*typeinfo).num_funcs = num_funcs;
    (*typeinfo).jsdisp = This;

    (*typeinfo).funcs = malloc(
        (core::mem::size_of::<typeinfo_func>() as size_t).wrapping_mul(num_funcs as size_t),
    ) as *mut typeinfo_func;
    if (*typeinfo).funcs.is_null() {
        free(typeinfo as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*typeinfo).vars = malloc(
        (core::mem::size_of::<*mut dispex_prop_t>() as size_t).wrapping_mul(num_vars as size_t),
    ) as *mut *mut dispex_prop_t;
    if (*typeinfo).vars.is_null() {
        free((*typeinfo).funcs as *mut core::ffi::c_void);
        free(typeinfo as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    typefunc = (*typeinfo).funcs;
    typevar = (*typeinfo).vars;
    prop = (*This).props;
    while prop != end {
        if !((*prop).type_ != PROP_JSVAL
            || ((*prop).flags & PROPF_ENUMERABLE) == 0)
        {
            if is_function_prop(prop) != 0 {
                func_code = Function_get_code(as_jsdisp(
                    get_object((*prop).u.val),
                )) as *mut function_code_t;
                if !func_code.is_null() {
                    (*typefunc).prop = prop;
                    (*typefunc).code = func_code;
                    typefunc = typefunc.add(1);

                    bytecode_addref((*func_code).bytecode);
                }
            } else {
                *typevar = prop;
                typevar = typevar.add(1);
            }
        }
        prop = prop.add(1);
    }

    jsdisp_addref(This);

    *ppTInfo = &raw mut (*typeinfo).ITypeInfo_iface;
    S_OK
}

unsafe extern "system" fn DispatchEx_GetIDsOfNames(
    iface: *mut IWineJSDispatch,
    riid: *const GUID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut i: UINT;
    let mut hres: HRESULT;

    if cNames == 0 as UINT {
        return S_OK as HRESULT;
    }

    hres = jsdisp_get_id(
        This,
        *rgszNames.offset(0 as isize) as *const WCHAR,
        0 as DWORD,
        rgDispId,
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    /* DISPIDs for parameters don't seem to be supported */
    if cNames > 1 as UINT {
        i = 1 as UINT;
        while i < cNames {
            *rgDispId.offset(i as isize) = DISPID_UNKNOWN as DISPID;
            i = i.wrapping_add(1);
        }
        hres = DISP_E_UNKNOWNNAME as HRESULT;
    }

    return hres;
}

unsafe extern "system" fn DispatchEx_Invoke(iface: *mut IWineJSDispatch, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);

    return IDispatchEx_InvokeEx(to_dispex(This), dispIdMember, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, core::ptr::null_mut());
}

unsafe extern "system" fn DispatchEx_GetDispID(iface: *mut IWineJSDispatch, bstrName: BSTR, grfdex: DWORD, pid: *mut DISPID) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);

    if grfdex & !((fdexNameCaseSensitive | fdexNameCaseInsensitive | fdexNameEnsure | fdexNameImplicit) as DWORD | FDEX_VERSION_MASK) != 0 {
        WINE_FIXME!("Unsupported grfdex %lx\n", grfdex as u32);
        return E_NOTIMPL;
    }

    jsdisp_get_id(This, bstrName, grfdex, pid)
}
unsafe extern "C" fn delete_prop(obj: *mut jsdisp_t, prop: *mut dispex_prop_t, ret: *mut BOOL) -> HRESULT {
    if (*prop).type_ as ::core::ffi::c_uint == PROP_PROTREF as ::core::ffi::c_uint
        || (*prop).type_ as ::core::ffi::c_uint == PROP_DELETED as ::core::ffi::c_uint
    {
        *ret = TRUE as BOOL;
        return S_OK;
    }
    if ((*prop).flags & PROPF_CONFIGURABLE as DWORD) == 0 {
        *ret = FALSE as BOOL;
        return S_OK;
    }
    *ret = TRUE as BOOL;
    match ((*prop).type_ as ::core::ffi::c_uint) as i32 {
        PROP_JSVAL => {
            jsval_release((*prop).u.val);
        }
        PROP_ACCESSOR => {
            if !(*prop).u.accessor.getter.is_null() {
                jsdisp_release((*prop).u.accessor.getter);
            }
            if !(*prop).u.accessor.setter.is_null() {
                jsdisp_release((*prop).u.accessor.setter);
            }
        }
        PROP_EXTERN => {
            if (*(*obj).builtin_info).prop_delete.is_some() {
                let mut hres: HRESULT = 0;
                hres = (*(*obj).builtin_info)
                    .prop_delete
                    .unwrap_unchecked()(obj, (*prop).u.id);
                if hres < 0 {
                    return hres;
                }
            }
        }
        _ => {}
    }
    (*prop).type_ = PROP_DELETED;
    return S_OK;
}
unsafe extern "system" fn DispatchEx_DeleteMemberByName(iface: *mut IWineJSDispatch, bstrName: BSTR, grfdex: DWORD) -> HRESULT {
    let mut This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut prop: *mut dispex_prop_t = ::core::ptr::null_mut::<dispex_prop_t>();
    let mut b: BOOL = 0;
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %lx)\n", This, debugstr_w(bstrName as *const WCHAR), grfdex);
    if grfdex as ::core::ffi::c_ulong
        & !((fdexNameCaseSensitive | fdexNameCaseInsensitive | fdexNameEnsure | fdexNameImplicit)
            as ::core::ffi::c_ulong
            | FDEX_VERSION_MASK)
        != 0
    {
        WINE_FIXME!("Unsupported grfdex %lx\n", grfdex);
    }
    hres = find_prop_name(
        This,
        string_hash(bstrName as *const WCHAR),
        bstrName as *const WCHAR,
        (grfdex & fdexNameCaseInsensitive as DWORD) as BOOL,
        ::core::ptr::null_mut::<dispex_prop_t>(),
        &raw mut prop,
    );
    if hres < 0 {
        return hres;
    }
    if prop.is_null() {
        WINE_TRACE!("not found\n");
        return S_OK;
    }
    return delete_prop(This, prop, &raw mut b);
}

unsafe extern "system" fn DispatchEx_DeleteMemberByDispID(iface: *mut IWineJSDispatch, id: DISPID) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut prop: *mut dispex_prop_t;
    let mut b: BOOL = 0;

    prop = get_prop(This, id);
    if prop.is_null() {
        WARN!(b"invalid id\n\0".as_ptr() as PCHAR);
        return DISP_E_MEMBERNOTFOUND;
    }

    delete_prop(This, prop, &mut b as *mut BOOL)
}

unsafe extern "system" fn DispatchEx_GetMemberProperties(iface: *mut IWineJSDispatch, id: DISPID, grfdexFetch: DWORD, pgrfdex: *mut DWORD) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut prop: *mut dispex_prop_t;

    prop = get_prop(This, id);
    if prop.is_null() {
        return DISP_E_MEMBERNOTFOUND;
    }
    *pgrfdex = 0;

    if grfdexFetch != 0 {
        WINE_FIXME!("unimplemented flags %08lx\n", grfdexFetch as u32);
        return E_NOTIMPL;
    }

    return S_OK;
}

unsafe extern "system" fn DispatchEx_GetMemberName(iface: *mut IWineJSDispatch, id: DISPID, pbstrName: *mut BSTR) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut prop: *mut dispex_prop_t;
    prop = get_prop(This, id);
    if prop.is_null() {
        return DISP_E_MEMBERNOTFOUND;
    }
    *pbstrName = SysAllocString((*prop).name);
    if (*pbstrName).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn DispatchEx_GetNextDispID(iface: *mut IWineJSDispatch, grfdex: DWORD, id: DISPID, pid: *mut DISPID) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut hres: HRESULT = S_FALSE;
    let _ = grfdex;
    if id != (DISPID_VALUE as DISPID) {
        hres = jsdisp_next_prop(This, id, JSDISP_ENUM_ALL, pid);
    }
    if hres == S_FALSE {
        *pid = DISPID_STARTENUM;
    }
    hres
}
unsafe extern "system" fn DispatchEx_GetNameSpaceParent(iface: *mut IWineJSDispatch, ppunk: *mut *mut IUnknown) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let _ = ppunk;
    WINE_FIXME!("(%p)->(%p)\n", This, ppunk);
    return E_NOTIMPL;
}
unsafe extern "system" fn WineJSDispatch_Free(iface: *mut IWineJSDispatch) {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    jsdisp_free(This);
}

unsafe extern "system" fn WineJSDispatch_GetPropertyFlags(iface: *mut IWineJSDispatch, id: DISPID, ret: *mut UINT32) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let prop: *mut dispex_prop_t = get_prop(This, id);
    if prop.is_null()
        || (*prop).type_ as ::core::ffi::c_uint == PROP_DELETED as ::core::ffi::c_uint
        || (*prop).type_ as ::core::ffi::c_uint == PROP_PROTREF as ::core::ffi::c_uint
    {
        return DISP_E_MEMBERNOTFOUND;
    }
    *ret = ((*prop).flags & PROPF_PUBLIC_MASK as DWORD) as UINT32;
    return S_OK;
}

unsafe extern "system" fn WineJSDispatch_GetScriptGlobal(iface: *mut IWineJSDispatch, ret: *mut *mut IWineJSDispatchHost) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    if (*(*This).ctx).site.is_null() {
        return E_UNEXPECTED;
    }
    disp = lookup_global_host((*This).ctx);
    if disp.is_null() {
        return E_NOINTERFACE;
    }
    *ret = get_host_dispatch(disp);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn as_jsdisp(disp: *mut IDispatch) -> *mut jsdisp_t {
    assert!(((((*disp).lpVtbl as *const IDispatchVtbl == &raw const DispatchExVtbl as *const IDispatchVtbl) as ::core::ffi::c_int) != 0));
    return impl_from_IWineJSDispatch(disp as *mut IWineJSDispatch);
}
#[no_mangle]
pub unsafe extern "C" fn to_jsdisp(disp: *mut IDispatch) -> *mut jsdisp_t {
    if (*disp).lpVtbl != &raw const DispatchExVtbl as *mut IDispatchVtbl as *const IDispatchVtbl {
        return core::ptr::null_mut();
    }
    return impl_from_IWineJSDispatch(disp as *mut IWineJSDispatch);
}
#[no_mangle]
pub unsafe extern "C" fn init_dispex(dispex: *mut jsdisp_t, ctx: *mut script_ctx_t, builtin_info: *const builtin_info_t, prototype: *mut jsdisp_t) -> HRESULT {
    let mut i: ::core::ffi::c_uint;
    if GetTickCount().wrapping_sub((*(*ctx).thread_data).gc_last_tick) > 30000 as DWORD {
        gc_run(ctx);
    }
    (*dispex).IWineJSDispatch_iface.lpVtbl = &raw const DispatchExVtbl as *mut _;
    (*dispex).ref_ = 1 as LONG;
    (*dispex).builtin_info = builtin_info;
    (*dispex).extensible = TRUE as BOOLEAN;
    (*dispex).is_constructor = (((*builtin_info).class as ::core::ffi::c_uint) == (JSCLASS_FUNCTION as ::core::ffi::c_uint)) as ::core::ffi::c_int as BOOLEAN;
    (*dispex).prop_cnt = 0 as DWORD;
    (*dispex).buf_size = 4 as DWORD;
    (*dispex).props = calloc(
        (1 as size_t) as _,
        ((::core::mem::size_of::<dispex_prop_t>() as size_t).wrapping_mul((*dispex).buf_size as size_t)) as _,
    ) as *mut dispex_prop_t;
    if (*dispex).props.is_null() {
        return E_OUTOFMEMORY;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as DWORD) < (*dispex).buf_size {
        (*(*dispex).props.offset(i as isize)).bucket_head = !(0 as ::core::ffi::c_int);
        (*(*dispex).props.offset(i as isize)).bucket_next = !(0 as ::core::ffi::c_int);
        i = i.wrapping_add(1);
    }
    (*dispex).prototype = prototype;
    if !prototype.is_null() {
        jsdisp_addref(prototype);
    }
    script_addref(ctx);
    (*dispex).ctx = ctx;
    list_add_tail(
        core::ptr::addr_of_mut!((*(*ctx).thread_data).objects),
        core::ptr::addr_of_mut!((*dispex).entry),
    );
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dispex(ctx: *mut script_ctx_t, builtin_info: *const builtin_info_t, prototype: *mut jsdisp_t, dispex: *mut *mut jsdisp_t) -> HRESULT {
    let mut ret: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut hres: HRESULT;
    ret = calloc(1, (core::mem::size_of::<jsdisp_t>()) as _) as *mut jsdisp_t;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    hres = init_dispex(
        ret,
        ctx,
        if !builtin_info.is_null() {
            builtin_info
        } else {
            &raw const dispex_info
        },
        prototype,
    );
    if hres < 0 {
        free(ret as *mut core::ffi::c_void);
        return hres;
    }
    *dispex = ret;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn init_dispex_from_constr(dispex: *mut jsdisp_t, ctx: *mut script_ctx_t, builtin_info: *const builtin_info_t, constr: *mut jsdisp_t) -> HRESULT {
    let mut prot: *mut jsdisp_t = core::ptr::null_mut();
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = find_prop_name_prot(constr, string_hash(RUSTCONV_WSTR_5E5EAD504B3B.as_ptr()), RUSTCONV_WSTR_5E5EAD504B3B.as_ptr(), (FALSE) as BOOL, core::ptr::null_mut(), &raw mut prop);
    if hres >= 0 && !prop.is_null() && (*prop).type_ != PROP_DELETED {
        let mut val: jsval_t = core::mem::zeroed();

        hres = prop_get(constr, to_disp(constr), prop, &raw mut val);
        if hres < 0 {
            ERR!("Could not get prototype\n");
            return hres;
        }

        if is_object_instance(val) != 0 {
            prot = iface_to_jsdisp(get_object(val));
        } else {
            prot = jsdisp_addref((*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype);
        }

        jsval_release(val);
    }

    hres = init_dispex(dispex, ctx, builtin_info, prot);

    if !prot.is_null() {
        jsdisp_release(prot);
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn iface_to_jsdisp(iface: *mut IDispatch) -> *mut jsdisp_t {
    if (*iface).lpVtbl == &raw const DispatchExVtbl as *const IDispatchVtbl {
        jsdisp_addref(impl_from_IWineJSDispatch(iface as *mut IWineJSDispatch))
    } else {
        core::ptr::null_mut()
    }
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_get_id(jsdisp: *mut jsdisp_t, name: *const WCHAR, flags: DWORD, id: *mut DISPID) -> HRESULT {
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    if (*jsdisp).extensible as core::ffi::c_int != 0 && flags & fdexNameEnsure as DWORD != 0 {
        hres = ensure_prop_name(
            jsdisp,
            name,
            (PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE) as DWORD,
            (flags & fdexNameCaseInsensitive as DWORD) as BOOL,
            &raw mut prop,
        );
    } else {
        hres = find_prop_name_prot(
            jsdisp,
            string_hash(name),
            name,
            (flags & fdexNameCaseInsensitive as DWORD) as BOOL,
            core::ptr::null_mut(),
            &raw mut prop,
        );
    }
    if hres < 0 {
        return hres;
    }
    if !prop.is_null() && (*prop).type_ as core::ffi::c_uint != PROP_DELETED as core::ffi::c_uint {
        *id = prop_to_id(jsdisp, prop);
        return S_OK;
    }
    WINE_TRACE!("not found %s\n", debugstr_w(name));
    *id = DISPID_UNKNOWN as DISPID;
    return DISP_E_UNKNOWNNAME;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_get_idx_id(jsdisp: *mut jsdisp_t, idx: DWORD, id: *mut DISPID) -> HRESULT {
    let mut name: [WCHAR; 11] = [0; 11];
    swprintf(name.as_mut_ptr(), (ARRAY_SIZE!(name)) as _, RUSTCONV_WSTR_69A283E639E4.as_ptr(), idx);
    return jsdisp_get_id(jsdisp, name.as_mut_ptr(), 0, id);
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_call_value(jsfunc: *mut jsdisp_t, vthis: jsval_t, mut flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;

    assert!(((flags as u32) & !((DISPATCH_METHOD | DISPATCH_CONSTRUCT | DISPATCH_JSCRIPT_INTERNAL_MASK) as u32)) == 0);

    if is_class(jsfunc, JSCLASS_FUNCTION) != 0 {
        hres = Function_invoke(jsfunc, vthis, flags, argc, argv, r);
    } else {
        if (*(*jsfunc).builtin_info).call.is_none() {
            WARN!(b"Not a function\n\0".as_ptr() as *const core::ffi::c_char);
            return JS_E_FUNCTION_EXPECTED;
        }

        if (*(*jsfunc).ctx).state == SCRIPTSTATE_UNINITIALIZED || (*(*jsfunc).ctx).state == SCRIPTSTATE_CLOSED {
            return E_UNEXPECTED;
        }

        flags &= !(DISPATCH_JSCRIPT_INTERNAL_MASK) as WORD;
        hres = (*(*jsfunc).builtin_info).call.unwrap_unchecked()(
            (*jsfunc).ctx, vthis, flags, argc, argv, r,
        );
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_call(disp: *mut jsdisp_t, id: DISPID, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut prop: *mut dispex_prop_t;

    prop = get_prop(disp, id);
    if prop.is_null() {
        return DISP_E_MEMBERNOTFOUND;
    }

    return invoke_prop_func(disp, to_disp(disp), prop, flags, argc, argv, r, &raw mut (*(*(*disp).ctx).jscaller).IServiceProvider_iface);
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_call_name(disp: *mut jsdisp_t, name: *const WCHAR, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = find_prop_name_prot(disp, string_hash(name), name, (FALSE) as BOOL, core::ptr::null_mut(), &raw mut prop);
    if hres < 0 {
        return hres;
    }

    if prop.is_null() || (*prop).type_ as ::core::ffi::c_uint == (PROP_DELETED as u32) {
        return JS_E_INVALID_PROPERTY;
    }

    return invoke_prop_func(disp, to_disp(disp), prop, flags, argc, argv, r, core::ptr::addr_of_mut!((*(*(*disp).ctx).jscaller).IServiceProvider_iface));
}
unsafe extern "C" fn disp_invoke(ctx: *mut script_ctx_t, disp: *mut IDispatch, id: DISPID, flags: WORD, params: *mut DISPPARAMS, r: *mut VARIANT, caller: *mut IServiceProvider) -> HRESULT {
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut hres: HRESULT;

    memset(&raw mut ei as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, ::core::mem::size_of::<EXCEPINFO>() as size_t);
    hres = IDispatch_QueryInterface(disp, &raw const IID_IDispatchEx, &raw mut dispex as *mut *mut ::core::ffi::c_void);
    if hres >= 0 {
        hres = IDispatchEx_InvokeEx(dispex, id, (*ctx).lcid, flags, params, r, &raw mut ei, caller);
        IDispatchEx_Release(dispex);
    } else {
        let mut err: UINT = 0;

        if flags == (DISPATCH_CONSTRUCT as WORD) {
            WARN!(b"IDispatch cannot be constructor\n\0".as_ptr() as PCHAR);
            return DISP_E_MEMBERNOTFOUND;
        }

        if (*params).cNamedArgs == 1 && *(*params).rgdispidNamedArgs.offset(0 as isize) == DISPID_THIS {
            (*params).cNamedArgs = 0;
            (*params).rgdispidNamedArgs = core::ptr::null_mut();
            (*params).cArgs = (*params).cArgs.wrapping_sub(1);
            (*params).rgvarg = (*params).rgvarg.offset(1);
        }

        TRACE!(b"using IDispatch\n\0".as_ptr() as PCHAR);
        hres = IDispatch_Invoke(disp, id, &raw const IID_NULL, (*ctx).lcid, flags, params, r, &raw mut ei, &raw mut err);
    }

    if hres == DISP_E_EXCEPTION {
        handle_dispatch_exception(ctx, &raw mut ei);
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn disp_call(ctx: *mut script_ctx_t, disp: *mut IDispatch, id: DISPID, mut flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, ret: *mut jsval_t) -> HRESULT {
    let mut buf: [VARIANT; 6] = core::mem::zeroed();
    let mut retv: VARIANT = core::mem::zeroed();
    let mut jsdisp: *mut jsdisp_t;
    let mut dp: DISPPARAMS = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint;
    let mut hres: HRESULT;

    jsdisp = iface_to_jsdisp(disp);
    if !jsdisp.is_null() && (*jsdisp).ctx == ctx {
        if (flags as ::core::ffi::c_int & (DISPATCH_PROPERTYPUT as i32)) != 0 {
            WINE_FIXME!("disp_call(propput) on builtin object\n");
            jsdisp_release(jsdisp);
            return E_FAIL;
        }

        if ctx != (*jsdisp).ctx {
            flags = (flags as ::core::ffi::c_int & (!DISPATCH_JSCRIPT_INTERNAL_MASK) as i32) as WORD;
        }
        hres = jsdisp_call(jsdisp, id, flags, argc, argv, ret);
        jsdisp_release(jsdisp);
        return hres;
    }
    if !jsdisp.is_null() {
        jsdisp_release(jsdisp);
    }

    flags = (flags as ::core::ffi::c_int & (!DISPATCH_JSCRIPT_INTERNAL_MASK) as i32) as WORD;
    if !ret.is_null() && argc != 0 {
        flags = (flags as ::core::ffi::c_int | (DISPATCH_PROPERTYGET as i32)) as WORD;
    }

    dp.cArgs = argc as UINT;

    if (flags as ::core::ffi::c_int & (DISPATCH_PROPERTYPUT as i32)) != 0 {
        static mut propput_dispid: DISPID = DISPID_PROPERTYPUT as DISPID;

        dp.cNamedArgs = 1 as UINT;
        dp.rgdispidNamedArgs = &raw mut propput_dispid;
    } else {
        dp.cNamedArgs = 0 as UINT;
        dp.rgdispidNamedArgs = ::core::ptr::null_mut::<DISPID>();
    }

    if dp.cArgs as usize > ARRAY_SIZE!(buf) as usize {
        dp.rgvarg = malloc(
            (argc as usize).wrapping_mul(core::mem::size_of::<VARIANT>()),
        ) as *mut VARIANTARG;
        if dp.rgvarg.is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        dp.rgvarg = &raw mut buf as *mut VARIANT as *mut VARIANTARG;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < argc {
        hres = jsval_to_variant(
            *argv.add(i as usize),
            dp.rgvarg
                .add(argc as usize)
                .sub(i as usize)
                .sub(1 as usize),
        );
        if hres < 0 as HRESULT {
            while i != 0 {
                i = i.wrapping_sub(1);
                VariantClear(
                    dp.rgvarg
                        .add(argc as usize)
                        .sub(i as usize)
                        .sub(1 as usize),
                );
            }
            if dp.rgvarg != &raw mut buf as *mut VARIANT as *mut VARIANTARG {
                free(dp.rgvarg as *mut ::core::ffi::c_void);
            }
            return hres;
        }
        i = i.wrapping_add(1);
    }

    (V_VT!(&raw mut retv)) = VT_EMPTY as VARTYPE;
    hres = disp_invoke(
        ctx,
        disp,
        id,
        flags,
        &raw mut dp,
        if !ret.is_null() {
            &raw mut retv
        } else {
            ::core::ptr::null_mut::<VARIANT>()
        },
        &raw mut (*(*ctx).jscaller).IServiceProvider_iface,
    );

    i = 0 as ::core::ffi::c_uint;
    while i < argc {
        VariantClear(
            dp.rgvarg
                .add(argc as usize)
                .sub(i as usize)
                .sub(1 as usize),
        );
        i = i.wrapping_add(1);
    }
    if dp.rgvarg != &raw mut buf as *mut VARIANT as *mut VARIANTARG {
        free(dp.rgvarg as *mut ::core::ffi::c_void);
    }

    if hres >= 0 as HRESULT && !ret.is_null() {
        hres = variant_to_jsval(ctx, &raw mut retv, ret);
    }
    VariantClear(&raw mut retv);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn disp_call_name(ctx: *mut script_ctx_t, disp: *mut IDispatch, name: *const WCHAR, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, ret: *mut jsval_t) -> HRESULT {
    let mut dispex: *mut IDispatchEx = ::core::ptr::null_mut::<IDispatchEx>();
    let mut jsdisp: *mut jsdisp_t = ::core::ptr::null_mut::<jsdisp_t>();
    let mut hres: HRESULT = 0;
    let mut id: DISPID = 0;
    let mut bstr: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    jsdisp = to_jsdisp(disp);
    if !jsdisp.is_null() && (*jsdisp).ctx == ctx {
        return jsdisp_call_name(jsdisp, name, flags, argc as UINT32, argv, ret);
    }
    bstr = SysAllocString(name as *const OLECHAR);
    if bstr.is_null() {
        return E_OUTOFMEMORY;
    }
    hres = IDispatch_QueryInterface(
        disp,
        &raw const IID_IDispatchEx,
        &raw mut dispex as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 && !dispex.is_null() {
        hres = IDispatchEx_GetDispID(
            dispex,
            bstr,
            make_grfdex(ctx, fdexNameCaseSensitive as DWORD),
            &raw mut id,
        );
        IDispatchEx_Release(dispex);
    } else {
        hres = IDispatch_GetIDsOfNames(
            disp,
            &raw const IID_NULL,
            &raw mut bstr,
            1 as UINT,
            0 as LCID,
            &raw mut id,
        );
    }
    SysFreeString(bstr);
    if hres < 0 {
        return hres;
    }

    return disp_call(ctx, disp, id, flags, argc, argv, ret);
}
#[no_mangle]
pub unsafe extern "C" fn disp_call_value_with_caller(ctx: *mut script_ctx_t, disp: *mut IDispatch, vthis: jsval_t, mut flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t, caller: *mut IServiceProvider) -> HRESULT {
    let mut buf: [VARIANT; 6 as usize] = core::mem::zeroed();
    let mut retv: VARIANT = core::mem::zeroed();
    let mut args: *mut VARIANT = buf.as_mut_ptr();
    let mut jsthis: *mut IDispatch = core::ptr::null_mut();
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut dp: DISPPARAMS = core::mem::zeroed();
    let mut i: UINT32;
    let mut hres: HRESULT = S_OK;

    static mut this_id: DISPID = DISPID_THIS as DISPID;

    assert!((flags & !((DISPATCH_METHOD | DISPATCH_CONSTRUCT | DISPATCH_JSCRIPT_INTERNAL_MASK) as WORD)) == 0);

    jsdisp = iface_to_jsdisp(disp);
    if !jsdisp.is_null() && (*jsdisp).ctx == ctx {
        hres = jsdisp_call_value(jsdisp, vthis, flags, argc, argv, r);
        jsdisp_release(jsdisp);
        return hres;
    }
    if !jsdisp.is_null() {
        jsdisp_release(jsdisp);
    }

    if is_object_instance(vthis) != 0
        && ((*ctx).version < SCRIPTLANGUAGEVERSION_ES5 as DWORD || {
            jsdisp = to_jsdisp(get_object(vthis));
            !jsdisp.is_null() && is_class(jsdisp, JSCLASS_OBJECT) != 0
        })
    {
        jsthis = get_object(vthis);
    } else {
        jsthis = core::ptr::null_mut();
    }

    flags &= !(DISPATCH_JSCRIPT_INTERNAL_MASK as WORD);
    if !r.is_null() && argc != 0 && flags == DISPATCH_METHOD as WORD {
        flags |= DISPATCH_PROPERTYGET as WORD;
    }

    if !jsthis.is_null() {
        dp.cArgs = argc.wrapping_add(1 as UINT32) as UINT;
        dp.cNamedArgs = 1 as UINT;
        dp.rgdispidNamedArgs = &raw mut this_id;
    } else {
        dp.cArgs = argc as UINT;
        dp.cNamedArgs = 0 as UINT;
        dp.rgdispidNamedArgs = core::ptr::null_mut();
    }

    if dp.cArgs as usize > ARRAY_SIZE!(buf) as usize && {
        args = malloc((dp.cArgs as size_t).wrapping_mul(core::mem::size_of::<VARIANT>() as size_t)) as *mut VARIANT;
        args.is_null()
    } {
        return E_OUTOFMEMORY;
    }
    dp.rgvarg = args as *mut VARIANTARG;

    if !jsthis.is_null() {
        (*dp.rgvarg).n1.n2.vt = VT_DISPATCH as VARTYPE;
        (*dp.rgvarg).n1.n2.n3.pdispVal = jsthis;
    }

    i = 0 as UINT32;
    while hres >= 0 as HRESULT && i < argc {
        hres = jsval_to_variant(
            *argv.offset(i as isize),
            dp.rgvarg
                .offset(dp.cArgs as isize)
                .offset(-(i as isize))
                .offset(-(1 as isize)),
        );
        i = i.wrapping_add(1);
    }

    if hres >= 0 as HRESULT {
        retv.n1.n2.vt = VT_EMPTY as VARTYPE;
        hres = disp_invoke(
            ctx,
            disp,
            DISPID_VALUE as DISPID,
            flags,
            &raw mut dp,
            if !r.is_null() {
                &raw mut retv
            } else {
                core::ptr::null_mut()
            },
            caller,
        );
    }

    i = 0 as UINT32;
    while i < argc {
        VariantClear(
            dp.rgvarg
                .offset(dp.cArgs as isize)
                .offset(-(i as isize))
                .offset(-(1 as isize)),
        );
        i = i.wrapping_add(1);
    }
    if args != buf.as_mut_ptr() {
        free(args as *mut core::ffi::c_void);
    }

    if hres < 0 as HRESULT {
        return hres;
    }
    if r.is_null() {
        return S_OK;
    }

    hres = variant_to_jsval(ctx, &raw mut retv, r);
    VariantClear(&raw mut retv);
    hres
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_propput(mut obj: *mut jsdisp_t, mut name: *const WCHAR, mut flags: DWORD, mut throw: BOOL, mut val: jsval_t) -> HRESULT {
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    if (*obj).extensible != 0 {
        hres = ensure_prop_name(obj, name, flags, (FALSE) as BOOL, &raw mut prop);
    } else {
        hres = find_prop_name(obj, string_hash(name), name, (FALSE) as BOOL, core::ptr::null_mut(), &raw mut prop);
    }
    if hres < 0 {
        return hres;
    }
    if prop.is_null() || ((*prop).type_ == PROP_DELETED && (*obj).extensible == 0) {
        return if throw != 0 { JS_E_INVALID_ACTION } else { S_OK };
    }
    return prop_put(obj, prop, val);
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_propput_name(mut obj: *mut jsdisp_t, mut name: *const WCHAR, mut val: jsval_t) -> HRESULT {
    return jsdisp_propput(obj, name, (PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE) as DWORD, (FALSE) as BOOL, val);
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_propput_idx(obj: *mut jsdisp_t, idx: DWORD, val: jsval_t) -> HRESULT {
    let mut buf: [WCHAR; 12] = [0; 12];

    swprintf(buf.as_mut_ptr(), (ARRAY_SIZE!(buf)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), idx);
    return jsdisp_propput(obj, buf.as_mut_ptr(), PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE, (TRUE) as BOOL, val);
}
#[no_mangle]
pub unsafe extern "C" fn disp_propput(ctx: *mut script_ctx_t, disp: *mut IDispatch, id: DISPID, val: jsval_t) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t;
    let mut hres: HRESULT;

    jsdisp = iface_to_jsdisp(disp);
    if !jsdisp.is_null() && (*jsdisp).ctx == ctx {
        let mut prop: *mut dispex_prop_t;

        prop = get_prop(jsdisp, id);
        if !prop.is_null() {
            hres = prop_put(jsdisp, prop, val);
        } else {
            hres = DISP_E_MEMBERNOTFOUND;
        }

        jsdisp_release(jsdisp);
    } else {
        let mut dispid: DISPID = DISPID_PROPERTYPUT;
        let mut flags: DWORD = DISPATCH_PROPERTYPUT;
        let mut var: VARIANT = core::mem::zeroed();
        let mut dp: DISPPARAMS = DISPPARAMS {
            rgvarg: &raw mut var,
            rgdispidNamedArgs: &raw mut dispid,
            cArgs: 1,
            cNamedArgs: 1,
        };

        if !jsdisp.is_null() {
            jsdisp_release(jsdisp);
        }
        hres = jsval_to_variant(val, &raw mut var);
        if hres < 0 {
            return hres;
        }

        if V_VT!(&raw mut var) == VT_DISPATCH {
            flags |= DISPATCH_PROPERTYPUTREF;
        }

        hres = disp_invoke(
            ctx,
            disp,
            id,
            flags as WORD,
            &raw mut dp,
            core::ptr::null_mut(),
            &raw mut (*(*ctx).jscaller).IServiceProvider_iface,
        );
        VariantClear(&raw mut var);
    }

    hres
}
#[no_mangle]
pub unsafe extern "C" fn disp_propput_name(mut ctx: *mut script_ctx_t, mut disp: *mut IDispatch, mut name: *const WCHAR, mut val: jsval_t) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut hres: HRESULT = 0;
    jsdisp = iface_to_jsdisp(disp);
    if jsdisp.is_null() || (*jsdisp).ctx != ctx {
        let mut dispex: *mut IDispatchEx = core::ptr::null_mut::<IDispatchEx>();
        let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();
        let mut id: DISPID = 0;
        if !jsdisp.is_null() {
            jsdisp_release(jsdisp);
        }
        str = SysAllocString(name as *const OLECHAR);
        if str.is_null() {
            return E_OUTOFMEMORY as HRESULT;
        }
        hres = IDispatch_QueryInterface(
            disp,
            &raw const IID_IDispatchEx,
            &raw mut dispex as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 as HRESULT {
            hres = IDispatchEx_GetDispID(
                dispex,
                str,
                make_grfdex(ctx, (fdexNameEnsure | fdexNameCaseSensitive) as DWORD),
                &raw mut id,
            );
            IDispatchEx_Release(dispex);
        } else {
            WINE_TRACE!("using IDispatch\n");
            hres = IDispatch_GetIDsOfNames(
                disp,
                &raw const IID_NULL,
                &raw mut str,
                1 as UINT,
                0 as LCID,
                &raw mut id,
            );
        }
        SysFreeString(str);
        if hres < 0 as HRESULT {
            return hres;
        }
        return disp_propput(ctx, disp, id, val);
    }
    hres = jsdisp_propput_name(jsdisp, name, val);
    jsdisp_release(jsdisp);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_propget_name(obj: *mut jsdisp_t, name: *const WCHAR, val: *mut jsval_t) -> HRESULT {
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = find_prop_name_prot(obj, string_hash(name), name, (FALSE) as BOOL, core::ptr::null_mut(), &mut prop);
    if hres < 0 {
        return hres;
    }
    if prop.is_null() || (*prop).type_ as ::core::ffi::c_uint == PROP_DELETED as ::core::ffi::c_uint {
        *val = jsval_undefined();
        return S_OK;
    }
    prop_get(obj, to_disp(obj), prop, val)
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_get_idx(obj: *mut jsdisp_t, idx: DWORD, r: *mut jsval_t) -> HRESULT {
    let mut name: [WCHAR; 12] = [0; 12];
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    swprintf(name.as_mut_ptr(), (ARRAY_SIZE!(name)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), idx);

    hres = find_prop_name_prot(
        obj,
        string_hash(name.as_mut_ptr()),
        name.as_mut_ptr(),
        (FALSE) as BOOL,
        core::ptr::null_mut(),
        &mut prop,
    );
    if hres < 0 {
        return hres;
    }

    if prop.is_null() || (*prop).type_ == PROP_DELETED {
        *r = jsval_undefined();
        return DISP_E_UNKNOWNNAME;
    }

    return prop_get(obj, to_disp(obj), prop, r);
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_propget(jsdisp: *mut jsdisp_t, id: DISPID, val: *mut jsval_t) -> HRESULT {
    let prop: *mut dispex_prop_t = get_prop(jsdisp, id);
    if prop.is_null() {
        return DISP_E_MEMBERNOTFOUND;
    }

    prop_get(jsdisp, to_disp(jsdisp), prop, val)
}
#[no_mangle]
pub unsafe extern "C" fn disp_propget(ctx: *mut script_ctx_t, disp: *mut IDispatch, id: DISPID, val: *mut jsval_t) -> HRESULT {
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0 as UINT,
        cNamedArgs: 0 as UINT,
    };
    let mut jsdisp: *mut jsdisp_t;
    let mut var: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    jsdisp = iface_to_jsdisp(disp);
    if !jsdisp.is_null() && (*jsdisp).ctx == ctx {
        hres = jsdisp_propget(jsdisp, id, val);
        jsdisp_release(jsdisp);
        return hres;
    }
    if !jsdisp.is_null() {
        jsdisp_release(jsdisp);
    }

    var.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = disp_invoke(
        ctx,
        disp,
        id,
        INVOKE_PROPERTYGET as WORD,
        &raw mut dp,
        &raw mut var,
        &raw mut (*(*ctx).jscaller).IServiceProvider_iface,
    );
    if hres >= 0 as HRESULT {
        hres = variant_to_jsval(ctx, &raw mut var, val);
        VariantClear(&raw mut var);
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_delete_idx(obj: *mut jsdisp_t, idx: DWORD) -> HRESULT {
    let mut buf: [WCHAR; 12] = [0; 12];
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut b: BOOL = 0;
    let mut hres: HRESULT;

    swprintf(buf.as_mut_ptr(), (ARRAY_SIZE!(buf)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), idx);

    hres = find_prop_name(
        obj,
        string_hash(buf.as_mut_ptr()),
        buf.as_mut_ptr(),
        (FALSE) as BOOL,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(prop),
    );
    if hres < 0 || prop.is_null() {
        return hres;
    }

    hres = delete_prop(obj, prop, core::ptr::addr_of_mut!(b));
    if hres < 0 {
        return hres;
    }
    if b != 0 { S_OK } else { JS_E_INVALID_ACTION }
}
#[no_mangle]
pub unsafe extern "C" fn disp_delete(disp: *mut IDispatch, id: DISPID, ret: *mut BOOL) -> HRESULT {
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut jsdisp: *mut jsdisp_t;
    let mut hres: HRESULT;

    jsdisp = iface_to_jsdisp(disp);
    if !jsdisp.is_null() {
        let mut prop: *mut dispex_prop_t;

        prop = get_prop(jsdisp, id);
        if !prop.is_null() {
            hres = delete_prop(jsdisp, prop, ret);
        } else {
            hres = DISP_E_MEMBERNOTFOUND;
        }

        jsdisp_release(jsdisp);
        return hres;
    }

    hres = IDispatch_QueryInterface(
        disp,
        &raw const IID_IDispatchEx,
        &raw mut dispex as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        *ret = (FALSE as i32);
        return S_OK;
    }

    hres = IDispatchEx_DeleteMemberByDispID(dispex, id);
    IDispatchEx_Release(dispex);
    if hres < 0 {
        return hres;
    }

    *ret = (hres == S_OK) as BOOL;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_next_prop(
    obj: *mut jsdisp_t,
    id: DISPID,
    enum_type: jsdisp_enum_type,
    ret: *mut DISPID,
) -> HRESULT {
    let mut iter: *mut dispex_prop_t = core::ptr::null_mut::<dispex_prop_t>();
    let mut idx: DWORD = id as DWORD;
    let mut hres: HRESULT;
    if id == DISPID_STARTENUM || idx >= (*obj).prop_cnt {
        hres = if enum_type as ::core::ffi::c_uint == JSDISP_ENUM_ALL as ::core::ffi::c_uint {
            fill_protrefs(obj)
        } else {
            fill_props(obj)
        };
        if hres < 0 {
            return hres;
        }
        if id == DISPID_STARTENUM {
            idx = 0;
        }
        if idx >= (*obj).prop_cnt {
            return S_FALSE;
        }
    }
    iter = (*obj).props.offset(idx as isize) as *mut dispex_prop_t;
    while iter < (*obj).props.offset((*obj).prop_cnt as isize) {
        if (*iter).type_ as ::core::ffi::c_uint == PROP_EXTERN as ::core::ffi::c_uint {
            let mut prop: *mut dispex_prop_t = core::ptr::null_mut::<dispex_prop_t>();
            hres = find_external_prop(obj, (*iter).name, (FALSE) as BOOL, iter, &raw mut prop);
            if hres < 0 || prop != iter {
                (*iter).type_ = PROP_DELETED as _;
            }
        }
        if (*iter).type_ as ::core::ffi::c_uint == PROP_DELETED as ::core::ffi::c_uint {
            iter = iter.offset(1);
            continue;
        }
        if enum_type as ::core::ffi::c_uint != JSDISP_ENUM_ALL as ::core::ffi::c_uint
            && (*iter).type_ as ::core::ffi::c_uint == PROP_PROTREF as ::core::ffi::c_uint
        {
            iter = iter.offset(1);
            continue;
        }
        if enum_type as ::core::ffi::c_uint != JSDISP_ENUM_OWN as ::core::ffi::c_uint
            && !((get_flags(obj, iter) & (PROPF_ENUMERABLE as DWORD)) != 0)
        {
            iter = iter.offset(1);
            continue;
        }
        *ret = prop_to_id(obj, iter);
        return S_OK;
    }
    if (*(*obj).ctx).html_mode != 0 {
        return jsdisp_next_prop(
            obj,
            prop_to_id(obj, iter.offset(-(1 as isize))),
            enum_type,
            ret,
        );
    }
    return S_FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn disp_delete_name(ctx: *mut script_ctx_t, disp: *mut IDispatch, name: *mut jsstr_t, ret: *mut BOOL) -> HRESULT {
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut bstr: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    let jsdisp: *mut jsdisp_t = iface_to_jsdisp(disp);
    if !jsdisp.is_null() {
        let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
        let ptr: *const WCHAR = jsstr_flatten(name);
        if ptr.is_null() {
            jsdisp_release(jsdisp);
            return E_OUTOFMEMORY;
        }

        hres = find_prop_name(
            jsdisp,
            string_hash(ptr),
            ptr,
            (FALSE) as BOOL,
            core::ptr::null_mut(),
            &raw mut prop,
        );
        if !prop.is_null() {
            hres = delete_prop(jsdisp, prop, ret);
        } else {
            *ret = TRUE as BOOL;
            hres = S_OK;
        }

        jsdisp_release(jsdisp);
        return hres;
    }

    bstr = SysAllocStringLen(core::ptr::null(), jsstr_length(name) as UINT);
    if bstr.is_null() {
        return E_OUTOFMEMORY;
    }
    jsstr_flush(name, bstr as *mut WCHAR);

    hres = IDispatch_QueryInterface(disp, &raw const IID_IDispatchEx, &raw mut dispex as *mut *mut core::ffi::c_void);
    if hres >= 0 {
        hres = IDispatchEx_DeleteMemberByName(
            dispex,
            bstr,
            make_grfdex(ctx, fdexNameCaseSensitive as DWORD),
        );
        if hres >= 0 {
            *ret = (hres == S_OK) as BOOL;
        }
        IDispatchEx_Release(dispex);
    } else {
        let mut id: DISPID = 0;

        hres = IDispatch_GetIDsOfNames(
            disp,
            &IID_NULL,
            &raw mut bstr,
            1 as UINT,
            0 as LCID,
            &raw mut id,
        );
        if hres >= 0 {
            /* Property exists and we can't delete it from pure IDispatch interface, so return false. */
            *ret = FALSE as BOOL;
        } else if hres == DISP_E_UNKNOWNNAME {
            /* Property doesn't exist, so nothing to delete */
            *ret = TRUE as BOOL;
            hres = S_OK;
        }
    }

    SysFreeString(bstr);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_get_own_property(
    mut obj: *mut jsdisp_t,
    mut name: *const WCHAR,
    mut flags_only: BOOL,
    mut desc: *mut property_desc_t,
) -> HRESULT {
    let mut prop: *mut dispex_prop_t = ::core::ptr::null_mut::<dispex_prop_t>();
    let mut hres: HRESULT = 0;
    hres = find_prop_name(
        obj,
        string_hash(name),
        name,
        (FALSE) as BOOL,
        ::core::ptr::null_mut::<dispex_prop_t>(),
        &raw mut prop,
    );
    if hres < 0 as HRESULT {
        return hres;
    }
    if prop.is_null() {
        return DISP_E_UNKNOWNNAME;
    }
    memset(
        desc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<property_desc_t>() as size_t,
    );
    match (*prop).type_ {
        PROP_BUILTIN | PROP_JSVAL | PROP_EXTERN => {
            (*desc).mask |= (PROPF_WRITABLE) as ::core::ffi::c_uint;
            (*desc).explicit_value = TRUE as BOOL;
            if flags_only == 0 {
                hres = prop_get(
                    obj,
                    to_disp(obj),
                    prop,
                    &raw mut (*desc).value,
                );
                if hres < 0 as HRESULT {
                    return hres;
                }
            }
        }
        PROP_ACCESSOR => {
            (*desc).explicit_setter = TRUE as BOOL;
            (*desc).explicit_getter = (*desc).explicit_setter;
            if flags_only == 0 {
                (*desc).getter = if !(*prop).u.accessor.getter.is_null() {
                    jsdisp_addref((*prop).u.accessor.getter)
                } else {
                    ::core::ptr::null_mut::<jsdisp_t>()
                };
                (*desc).setter = if !(*prop).u.accessor.setter.is_null() {
                    jsdisp_addref((*prop).u.accessor.setter)
                } else {
                    ::core::ptr::null_mut::<jsdisp_t>()
                };
            }
        }
        _ => return DISP_E_UNKNOWNNAME,
    }
    (*desc).flags = ((*prop).flags
        & (PROPF_ENUMERABLE | PROPF_WRITABLE | PROPF_CONFIGURABLE) as DWORD)
        as ::core::ffi::c_uint;
    (*desc).mask |= (PROPF_ENUMERABLE | PROPF_CONFIGURABLE) as ::core::ffi::c_uint;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_define_property(obj: *mut jsdisp_t, name: *const WCHAR, desc: *mut property_desc_t) -> HRESULT {
    let mut prop: *mut dispex_prop_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = find_prop_name(obj, string_hash(name), name, (FALSE) as BOOL, core::ptr::null_mut(), &raw mut prop);
    if hres < 0 {
        return hres;
    }
    if (prop.is_null() || (*prop).type_ == PROP_DELETED || (*prop).type_ == PROP_PROTREF) && (*obj).extensible == 0 {
        return throw_error((*obj).ctx, JS_E_OBJECT_NONEXTENSIBLE, name);
    }
    if prop.is_null() && {
        prop = alloc_prop(obj, name, PROP_DELETED, 0);
        prop.is_null()
    } {
        return E_OUTOFMEMORY;
    }
    if (*prop).type_ == PROP_DELETED || (*prop).type_ == PROP_PROTREF {
        (*prop).flags = (*desc).flags;
        if (*desc).explicit_getter != 0 || (*desc).explicit_setter != 0 {
            (*prop).type_ = PROP_ACCESSOR;
            (*prop).u.accessor.getter = if !(*desc).getter.is_null() {
                jsdisp_addref((*desc).getter)
            } else {
                core::ptr::null_mut()
            };
            (*prop).u.accessor.setter = if !(*desc).setter.is_null() {
                jsdisp_addref((*desc).setter)
            } else {
                core::ptr::null_mut()
            };
            WINE_TRACE!("%s = accessor { get: %p set: %p }\n", debugstr_w(name), (*prop).u.accessor.getter, (*prop).u.accessor.setter);
        } else {
            (*prop).type_ = PROP_JSVAL;
            if (*desc).explicit_value != 0 {
                hres = jsval_copy((*desc).value, &raw mut (*prop).u.val);
                if hres < 0 {
                    return hres;
                }
            } else {
                (*prop).u.val = jsval_undefined();
            }
            WINE_TRACE!("%s = %s\n", debugstr_w(name), debugstr_jsval((*prop).u.val));
        }
        return S_OK;
    }

    WINE_TRACE!("existing prop %s prop flags %lx desc flags %x desc mask %x\n", debugstr_w(name), (*prop).flags, (*desc).flags, (*desc).mask);

    if ((*prop).flags & PROPF_CONFIGURABLE) == 0 {
        if (((*desc).mask & PROPF_CONFIGURABLE) != 0 && ((*desc).flags & PROPF_CONFIGURABLE) != 0)
            || (((*desc).mask & PROPF_ENUMERABLE) != 0
                && (((*desc).flags & PROPF_ENUMERABLE) != ((*prop).flags & PROPF_ENUMERABLE)))
        {
            return throw_error((*obj).ctx, JS_E_NONCONFIGURABLE_REDEFINED, name);
        }
    }

    if (*desc).explicit_value != 0 || ((*desc).mask & PROPF_WRITABLE) != 0 {
        if (*prop).type_ == PROP_ACCESSOR {
            if ((*prop).flags & PROPF_CONFIGURABLE) == 0 {
                return throw_error((*obj).ctx, JS_E_NONCONFIGURABLE_REDEFINED, name);
            }
            if !(*prop).u.accessor.getter.is_null() {
                jsdisp_release((*prop).u.accessor.getter);
            }
            if !(*prop).u.accessor.setter.is_null() {
                jsdisp_release((*prop).u.accessor.setter);
            }

            (*prop).type_ = PROP_JSVAL;
            hres = jsval_copy((*desc).value, &raw mut (*prop).u.val);
            if hres < 0 {
                (*prop).u.val = jsval_undefined();
                return hres;
            }
        } else {
            if ((*prop).flags & PROPF_CONFIGURABLE) == 0 && ((*prop).flags & PROPF_WRITABLE) == 0 {
                if ((*desc).mask & PROPF_WRITABLE) != 0 && ((*desc).flags & PROPF_WRITABLE) != 0 {
                    return throw_error((*obj).ctx, JS_E_NONWRITABLE_MODIFIED, name);
                }
                if (*desc).explicit_value != 0 {
                    if (*prop).type_ == PROP_JSVAL {
                        let mut eq: BOOL = 0;
                        hres = jsval_strict_equal((*desc).value, (*prop).u.val, &raw mut eq);
                        if hres < 0 {
                            return hres;
                        }
                        if eq == 0 {
                            return throw_error((*obj).ctx, JS_E_NONWRITABLE_MODIFIED, name);
                        }
                    } else {
                    }
                }
            }
            if (*desc).explicit_value != 0 {
                if (*prop).type_ == PROP_JSVAL {
                    jsval_release((*prop).u.val);
                } else {
                    if (*prop).type_ == PROP_EXTERN && (*(*obj).builtin_info).prop_delete.is_some() {
                        hres = ((*(*obj).builtin_info).prop_delete.unwrap_unchecked())(obj, (*prop).u.id);
                        if hres < 0 {
                            return hres;
                        }
                    }
                    (*prop).type_ = PROP_JSVAL;
                }
                hres = jsval_copy((*desc).value, &raw mut (*prop).u.val);
                if hres < 0 {
                    (*prop).u.val = jsval_undefined();
                    return hres;
                }
            }
        }
    } else if (*desc).explicit_getter != 0 || (*desc).explicit_setter != 0 {
        if (*prop).type_ != PROP_ACCESSOR {
            if ((*prop).flags & PROPF_CONFIGURABLE) == 0 {
                return throw_error((*obj).ctx, JS_E_NONCONFIGURABLE_REDEFINED, name);
            }
            if (*prop).type_ == PROP_JSVAL {
                jsval_release((*prop).u.val);
            }
            (*prop).type_ = PROP_ACCESSOR;
            (*prop).u.accessor.setter = core::ptr::null_mut();
            (*prop).u.accessor.getter = core::ptr::null_mut();
        } else if ((*prop).flags & PROPF_CONFIGURABLE) == 0 {
            if ((*desc).explicit_getter != 0 && (*desc).getter != (*prop).u.accessor.getter)
                || ((*desc).explicit_setter != 0 && (*desc).setter != (*prop).u.accessor.setter)
            {
                return throw_error((*obj).ctx, JS_E_NONCONFIGURABLE_REDEFINED, name);
            }
        }

        if (*desc).explicit_getter != 0 {
            if !(*prop).u.accessor.getter.is_null() {
                jsdisp_release((*prop).u.accessor.getter);
                (*prop).u.accessor.getter = core::ptr::null_mut();
            }
            if !(*desc).getter.is_null() {
                (*prop).u.accessor.getter = jsdisp_addref((*desc).getter);
            }
        }
        if (*desc).explicit_setter != 0 {
            if !(*prop).u.accessor.setter.is_null() {
                jsdisp_release((*prop).u.accessor.setter);
                (*prop).u.accessor.setter = core::ptr::null_mut();
            }
            if !(*desc).setter.is_null() {
                (*prop).u.accessor.setter = jsdisp_addref((*desc).setter);
            }
        }
    }

    (*prop).flags = ((*prop).flags & !(*desc).mask) | ((*desc).flags & (*desc).mask);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_define_data_property(obj: *mut jsdisp_t, name: *const WCHAR, flags: UINT32, value: jsval_t) -> HRESULT {
    let mut prop_desc: property_desc_t = core::mem::zeroed();
    prop_desc.flags = flags;
    prop_desc.mask = flags;
    prop_desc.explicit_value = (TRUE as i32);
    prop_desc.value = value;
    jsdisp_define_property(obj, name, core::ptr::addr_of_mut!(prop_desc))
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_change_prototype(obj: *mut jsdisp_t, proto: *mut jsdisp_t) -> HRESULT {
    let mut iter: *mut jsdisp_t = core::ptr::null_mut();
    let mut i: DWORD = 0;
    if (*obj).prototype == proto {
        return S_OK;
    }
    if (*obj).extensible == 0 {
        return JS_E_CANNOT_CREATE_FOR_NONEXTENSIBLE;
    }
    iter = proto;
    while !iter.is_null() {
        if iter == obj {
            return JS_E_CYCLIC_PROTO_VALUE;
        }
        iter = (*iter).prototype;
    }
    if !(*obj).prototype.is_null() {
        while i < (*obj).prop_cnt {
            if (*(*obj).props.add(i as usize)).type_ == PROP_PROTREF {
                (*(*obj).props.add(i as usize)).type_ = PROP_DELETED;
            }
            i = i.wrapping_add(1);
        }
        jsdisp_release((*obj).prototype);
    }
    (*obj).prototype = proto;
    if !proto.is_null() {
        jsdisp_addref(proto);
    }
    S_OK
}
unsafe extern "C" fn set_prop_flags(obj: *mut jsdisp_t, prop: *mut dispex_prop_t, flags: UINT32) {
    if (*prop).type_ as ::core::ffi::c_uint == PROP_EXTERN as ::core::ffi::c_uint
        && (*(*obj).builtin_info).prop_config.is_some()
    {
        let hres: HRESULT = (*(*obj).builtin_info)
            .prop_config
            .unwrap_unchecked()(
            obj,
            (*prop).u.id,
            flags as ::core::ffi::c_uint,
        );
        if hres != S_OK {
            return;
        }
    }
    (*prop).flags = ((*prop).flags & !(PROPF_PUBLIC_MASK as DWORD)) | flags as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_freeze(obj: *mut jsdisp_t, seal: BOOL) {
    let mut i: ::core::ffi::c_uint;

    fill_props(obj);
    i = 0 as ::core::ffi::c_uint;
    while (i as DWORD) < (*obj).prop_cnt {
        let mut mask: ::core::ffi::c_uint = PROPF_CONFIGURABLE as ::core::ffi::c_uint;
        if seal == 0
            && ((*(*obj).props.add(i as usize)).type_ as ::core::ffi::c_uint)
                == (PROP_JSVAL as ::core::ffi::c_uint)
        {
            mask |= PROPF_WRITABLE as ::core::ffi::c_uint;
        }
        set_prop_flags(
            obj,
            (*obj).props.add(i as usize) as *mut dispex_prop_t,
            ((*(*obj).props.add(i as usize)).flags & PROPF_PUBLIC_MASK as DWORD & !(mask as DWORD))
                as UINT32,
        );
        i = i.wrapping_add(1);
    }

    (*obj).extensible = FALSE as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_is_frozen(obj: *mut jsdisp_t, sealed: BOOL) -> BOOL {
    let mut i: u32 = 0;
    if (*obj).extensible != 0 {
        return (FALSE) as BOOL;
    }
    fill_props(obj);

    while i < (*obj).prop_cnt {
        let p = (*obj).props.offset(i as isize);
        if (*p).type_ == PROP_JSVAL || (*p).type_ == PROP_EXTERN {
            if sealed == 0 && (*p).flags & PROPF_WRITABLE != 0 {
                return (FALSE) as BOOL;
            }
        } else if (*p).type_ != PROP_ACCESSOR {
            i = i.wrapping_add(1);
            continue;
        }
        if (*p).flags & PROPF_CONFIGURABLE != 0 {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn jsdisp_get_prop_name(obj: *mut jsdisp_t, id: DISPID, r: *mut *mut jsstr_t) -> HRESULT {
    let prop: *mut dispex_prop_t = get_prop(obj, id);

    if prop.is_null() {
        return DISP_E_MEMBERNOTFOUND;
    }

    *r = jsstr_alloc((*prop).name);
    if !(*r).is_null() { S_OK } else { E_OUTOFMEMORY }
}
unsafe extern "C" fn HostObject_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut HostObject {
    (jsdisp as *mut u8).sub(core::mem::offset_of!(HostObject, jsdisp)) as *mut HostObject
}
unsafe extern "C" fn HostObject_addref(jsdisp: *mut jsdisp_t) -> ULONG {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);
    return IWineJSDispatchHost_AddRef((*This).host_iface);
}
unsafe extern "C" fn HostObject_release(jsdisp: *mut jsdisp_t) -> ULONG {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);
    return IWineJSDispatchHost_Release((*This).host_iface);
}
unsafe extern "C" fn HostObject_lookup_prop(jsdisp: *mut jsdisp_t, name: *const WCHAR, flags: UINT32, desc: *mut property_info) -> HRESULT {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);

    return IWineJSDispatchHost_LookupProperty((*This).host_iface, name, flags, desc);
}
unsafe extern "C" fn HostObject_prop_get(jsdisp: *mut jsdisp_t, idx: UINT32, r: *mut jsval_t) -> HRESULT {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    v.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = IWineJSDispatchHost_GetProperty(
        (*This).host_iface,
        idx as DISPID,
        (*(*jsdisp).ctx).lcid,
        &mut v,
        &mut ei,
        &mut (*(*(*jsdisp).ctx).jscaller).IServiceProvider_iface,
    );
    if hres == DISP_E_EXCEPTION as HRESULT {
        handle_dispatch_exception((*jsdisp).ctx, &mut ei);
    }
    if hres < 0 as HRESULT {
        return hres;
    }

    hres = variant_to_jsval((*jsdisp).ctx, &mut v, r);
    VariantClear(&mut v);
    hres
}
unsafe extern "C" fn HostObject_prop_put(jsdisp: *mut jsdisp_t, idx: UINT32, v: jsval_t) -> HRESULT {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut var: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = jsval_to_variant(v, &raw mut var);
    if hres < 0 as HRESULT {
        return hres;
    }

    hres = IWineJSDispatchHost_SetProperty(
        (*This).host_iface,
        idx as _,
        (*(*jsdisp).ctx).lcid,
        &raw mut var,
        &raw mut ei,
        &raw mut (*(*(*jsdisp).ctx).jscaller).IServiceProvider_iface,
    );
    if hres == DISP_E_EXCEPTION as HRESULT {
        handle_dispatch_exception((*jsdisp).ctx, &raw mut ei);
    }
    VariantClear(&raw mut var);
    return hres;
}
unsafe extern "C" fn HostObject_next_prop(jsdisp: *mut jsdisp_t, id: UINT32, desc: *mut property_info) -> HRESULT {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);

    return IWineJSDispatchHost_NextProperty((*This).host_iface, id as DISPID, desc);
}
unsafe extern "C" fn HostObject_prop_delete(jsdisp: *mut jsdisp_t, id: UINT32) -> HRESULT {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);

    return IWineJSDispatchHost_DeleteProperty((*This).host_iface, id as DISPID);
}
unsafe extern "C" fn HostObject_prop_config(jsdisp: *mut jsdisp_t, id: ::core::ffi::c_uint, flags: ::core::ffi::c_uint) -> HRESULT {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);

    return IWineJSDispatchHost_ConfigureProperty((*This).host_iface, id as DISPID, flags as UINT32);
}
unsafe extern "C" fn HostObject_to_string(jsdisp: *mut jsdisp_t, ret: *mut *mut jsstr_t) -> HRESULT {
    let This: *mut HostObject = HostObject_from_jsdisp(jsdisp);
    let mut str: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IWineJSDispatchHost_ToString((*This).host_iface, core::ptr::addr_of_mut!(str));
    if hres < 0 {
        return hres;
    }

    *ret = jsstr_alloc(str as *const WCHAR);
    SysFreeString(str);
    if !(*ret).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_host_object(ctx: *mut script_ctx_t, host_iface: *mut IWineJSDispatchHost, prototype_iface: *mut IWineJSDispatch, flags: UINT32, ret: *mut *mut IWineJSDispatch) -> HRESULT {
    let mut host_obj: *mut HostObject = core::ptr::null_mut();
    let mut prototype: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    host_obj = calloc((1 as size_t) as _, (core::mem::size_of::<HostObject>() as size_t) as _) as *mut HostObject;
    if host_obj.is_null() {
        return E_OUTOFMEMORY;
    }
    if !prototype_iface.is_null() {
        prototype = impl_from_IWineJSDispatch(prototype_iface);
    } else {
        prototype = (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype;
    }
    hres = init_dispex(&raw mut (*host_obj).jsdisp, ctx, &raw const HostObject_info, prototype);
    if hres < 0 {
        free(host_obj as *mut core::ffi::c_void);
        return hres;
    }
    (*host_obj).host_iface = host_iface;
    if (flags & HOSTOBJ_CONSTRUCTOR) != 0 {
        (*host_obj).jsdisp.is_constructor = (TRUE as u8);
    }
    *ret = &raw mut (*host_obj).jsdisp.IWineJSDispatch_iface;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_host_dispatch(disp: *mut IDispatch) -> *mut IWineJSDispatchHost {
    let mut ret: *mut IWineJSDispatchHost = core::ptr::null_mut();
    let mut host_obj: *mut HostObject;
    let mut jsdisp: *mut jsdisp_t;

    jsdisp = to_jsdisp(disp);
    if jsdisp.is_null() {
        return core::ptr::null_mut();
    }
    if (*jsdisp).builtin_info != &raw const HostObject_info {
        return core::ptr::null_mut();
    }

    host_obj = HostObject_from_jsdisp(jsdisp);
    IWineJSDispatchHost_GetOuterDispatch((*host_obj).host_iface, &raw mut ret);
    ret
}

// COM vtable tables — generated from dispex.c by vtbl_gen.py
/// dispex.c:1729 `static const ITypeInfoVtbl ScriptTypeInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ScriptTypeInfoVtbl: ITypeInfoVtbl = ITypeInfoVtbl {
    QueryInterface: Some(ScriptTypeInfo_QueryInterface),
    AddRef: Some(ScriptTypeInfo_AddRef),
    Release: Some(ScriptTypeInfo_Release),
    GetTypeAttr: Some(ScriptTypeInfo_GetTypeAttr),
    GetTypeComp: Some(ScriptTypeInfo_GetTypeComp),
    GetFuncDesc: Some(ScriptTypeInfo_GetFuncDesc),
    GetVarDesc: Some(ScriptTypeInfo_GetVarDesc),
    GetNames: Some(ScriptTypeInfo_GetNames),
    GetRefTypeOfImplType: Some(ScriptTypeInfo_GetRefTypeOfImplType),
    GetImplTypeFlags: Some(ScriptTypeInfo_GetImplTypeFlags),
    GetIDsOfNames: Some(ScriptTypeInfo_GetIDsOfNames),
    Invoke: Some(ScriptTypeInfo_Invoke),
    GetDocumentation: Some(ScriptTypeInfo_GetDocumentation),
    GetDllEntry: Some(ScriptTypeInfo_GetDllEntry),
    GetRefTypeInfo: Some(ScriptTypeInfo_GetRefTypeInfo),
    AddressOfMember: Some(ScriptTypeInfo_AddressOfMember),
    CreateInstance: Some(ScriptTypeInfo_CreateInstance),
    GetMops: Some(ScriptTypeInfo_GetMops),
    GetContainingTypeLib: Some(ScriptTypeInfo_GetContainingTypeLib),
    ReleaseTypeAttr: Some(ScriptTypeInfo_ReleaseTypeAttr),
    ReleaseFuncDesc: Some(ScriptTypeInfo_ReleaseFuncDesc),
    ReleaseVarDesc: Some(ScriptTypeInfo_ReleaseVarDesc),
};

/// dispex.c:1853 `static const ITypeCompVtbl ScriptTypeCompVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ScriptTypeCompVtbl: ITypeCompVtbl = ITypeCompVtbl {
    QueryInterface: Some(ScriptTypeComp_QueryInterface),
    AddRef: Some(ScriptTypeComp_AddRef),
    Release: Some(ScriptTypeComp_Release),
    Bind: Some(ScriptTypeComp_Bind),
    BindType: Some(ScriptTypeComp_BindType),
};

/// dispex.c:2420 `static const IWineJSDispatchVtbl DispatchExVtbl`  (slot order: rust:types_amd64.rs)
pub static DispatchExVtbl: IWineJSDispatchVtbl = IWineJSDispatchVtbl {
    QueryInterface: Some(DispatchEx_QueryInterface),
    AddRef: Some(DispatchEx_AddRef),
    Release: Some(DispatchEx_Release),
    GetTypeInfoCount: Some(DispatchEx_GetTypeInfoCount),
    GetTypeInfo: Some(DispatchEx_GetTypeInfo),
    GetIDsOfNames: Some(DispatchEx_GetIDsOfNames),
    Invoke: Some(DispatchEx_Invoke),
    GetDispID: Some(DispatchEx_GetDispID),
    InvokeEx: Some(DispatchEx_InvokeEx),
    DeleteMemberByName: Some(DispatchEx_DeleteMemberByName),
    DeleteMemberByDispID: Some(DispatchEx_DeleteMemberByDispID),
    GetMemberProperties: Some(DispatchEx_GetMemberProperties),
    GetMemberName: Some(DispatchEx_GetMemberName),
    GetNextDispID: Some(DispatchEx_GetNextDispID),
    GetNameSpaceParent: Some(DispatchEx_GetNameSpaceParent),
    Free: Some(WineJSDispatch_Free),
    GetPropertyFlags: Some(WineJSDispatch_GetPropertyFlags),
    GetScriptGlobal: Some(WineJSDispatch_GetScriptGlobal),
};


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
// #include <assert.h>
//
// #include "jscript.h"
// #include "engine.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// static const GUID GUID_JScriptTypeInfo = {0xc59c6b12,0xf6c1,0x11cf,{0x88,0x35,0x00,0xa0,0xc9,0x11,0xe8,0xb2}};
//
// #define FDEX_VERSION_MASK 0xf0000000
// #define GOLDEN_RATIO 0x9E3779B9U
//
// typedef enum {
//     PROP_JSVAL,
//     PROP_BUILTIN,
//     PROP_PROTREF,
//     PROP_ACCESSOR,
//     PROP_DELETED,
//     PROP_EXTERN
// } prop_type_t;
//
// struct _dispex_prop_t {
//     WCHAR *name;
//     unsigned hash;
//     prop_type_t type;
//     DWORD flags;
//
//     union {
//         jsval_t val;
//         const builtin_prop_t *p;
//         DWORD ref;
//         unsigned id;
//         struct {
//             jsdisp_t *getter;
//             jsdisp_t *setter;
//         } accessor;
//     } u;
//
//     int bucket_head;
//     int bucket_next;
// };
//
// static void fix_protref_prop(jsdisp_t *jsdisp, dispex_prop_t *prop)
// {
//     DWORD ref;
//
//     if(prop->type != PROP_PROTREF)
//         return;
//     ref = prop->u.ref;
//
//     while((jsdisp = jsdisp->prototype)) {
//         if(ref >= jsdisp->prop_cnt || jsdisp->props[ref].type == PROP_DELETED)
//             break;
//         if(jsdisp->props[ref].type != PROP_PROTREF)
//             return;
//         ref = jsdisp->props[ref].u.ref;
//     }
//     prop->type = PROP_DELETED;
// }
//
// static inline DISPID prop_to_id(jsdisp_t *This, dispex_prop_t *prop)
// {
//     /* don't overlap with DISPID_VALUE */
//     return prop - This->props + 1;
// }
//
// static inline dispex_prop_t *get_prop(jsdisp_t *This, DISPID id)
// {
//     DWORD idx = id - 1;
//
//     if(idx >= This->prop_cnt)
//         return NULL;
//     fix_protref_prop(This, &This->props[idx]);
//
//     return This->props[idx].type == PROP_DELETED ? NULL : &This->props[idx];
// }
//
// static inline BOOL is_function_prop(dispex_prop_t *prop)
// {
//     BOOL ret = FALSE;
//
//     if (is_object_instance(prop->u.val))
//     {
//         jsdisp_t *jsdisp = to_jsdisp(get_object(prop->u.val));
//
//         if (jsdisp) ret = is_class(jsdisp, JSCLASS_FUNCTION);
//     }
//     return ret;
// }
//
// static DWORD get_flags(jsdisp_t *This, dispex_prop_t *prop)
// {
//     if(prop->type == PROP_PROTREF) {
//         dispex_prop_t *parent = NULL;
//
//         if(prop->u.ref < This->prototype->prop_cnt)
//             parent = &This->prototype->props[prop->u.ref];
//
//         if(!parent || parent->type == PROP_DELETED) {
//             prop->type = PROP_DELETED;
//             return 0;
//         }
//
//         return get_flags(This->prototype, parent);
//     }
//
//     return prop->flags;
// }
//
// static const builtin_prop_t *find_builtin_prop(jsdisp_t *This, const WCHAR *name, BOOL case_insens)
// {
//     int min = 0, max = This->builtin_info->props_cnt-1, i, r;
//     unsigned version;
//
//     if(case_insens) {
//         for(i = min; i <= max; i++)
//             if(!wcsicmp(name, This->builtin_info->props[i].name))
//                 goto found;
//         return NULL;
//     }
//
//     while(min <= max) {
//         i = (min+max)/2;
//
//         r = wcscmp(name, This->builtin_info->props[i].name);
//         if(!r)
//             goto found;
//
//         if(r < 0)
//             max = i-1;
//         else
//             min = i+1;
//     }
//
//     return NULL;
//
// found:
//     /* Skip prop if it's available only in higher compatibility mode. */
//     version = (This->builtin_info->props[i].flags & PROPF_VERSION_MASK) >> PROPF_VERSION_SHIFT;
//     if(version && version > This->ctx->version)
//         return NULL;
//
//     /* Skip prop if it's available only in HTML mode and we're not running in HTML mode. */
//     if((This->builtin_info->props[i].flags & PROPF_HTML) && !This->ctx->html_mode)
//         return NULL;
//
//     return This->builtin_info->props + i;
// }
//
// static inline unsigned string_hash(const WCHAR *name)
// {
//     unsigned h = 0;
//     for(; *name; name++)
//         h = (h>>(sizeof(unsigned)*8-4)) ^ (h<<4) ^ towlower(*name);
//     return h;
// }
//
// static inline unsigned get_props_idx(jsdisp_t *This, unsigned hash)
// {
//     return (hash*GOLDEN_RATIO) & (This->buf_size-1);
// }
//
// static inline HRESULT resize_props(jsdisp_t *This)
// {
//     dispex_prop_t *props;
//     int i, bucket;
//
//     if(This->buf_size != This->prop_cnt)
//         return S_FALSE;
//
//     props = realloc(This->props, sizeof(dispex_prop_t) * This->buf_size * 2);
//     if(!props)
//         return E_OUTOFMEMORY;
//     This->buf_size *= 2;
//     This->props = props;
//
//     for(i=0; i<This->buf_size; i++) {
//         This->props[i].bucket_head = ~0;
//         This->props[i].bucket_next = ~0;
//     }
//
//     for(i=0; i<This->prop_cnt; i++) {
//         props = This->props+i;
//
//         bucket = get_props_idx(This, props->hash);
//         props->bucket_next = This->props[bucket].bucket_head;
//         This->props[bucket].bucket_head = i;
//     }
//
//     return S_OK;
// }
//
// static inline dispex_prop_t* alloc_prop(jsdisp_t *This, const WCHAR *name, prop_type_t type, DWORD flags)
// {
//     dispex_prop_t *prop;
//     unsigned bucket;
//
//     if(FAILED(resize_props(This)))
//         return NULL;
//
//     prop = &This->props[This->prop_cnt];
//     prop->name = wcsdup(name);
//     if(!prop->name)
//         return NULL;
//     prop->type = type;
//     prop->flags = flags;
//     prop->hash = string_hash(name);
//
//     bucket = get_props_idx(This, prop->hash);
//     prop->bucket_next = This->props[bucket].bucket_head;
//     This->props[bucket].bucket_head = This->prop_cnt++;
//     return prop;
// }
//
// static dispex_prop_t *alloc_protref(jsdisp_t *This, const WCHAR *name, DWORD ref)
// {
//     dispex_prop_t *ret;
//
//     ret = alloc_prop(This, name, PROP_PROTREF, 0);
//     if(!ret)
//         return NULL;
//
//     ret->u.ref = ref;
//     return ret;
// }
//
// static dispex_prop_t *lookup_dispex_prop(jsdisp_t *obj, unsigned hash, const WCHAR *name, BOOL case_insens)
// {
//     unsigned bucket, pos, prev = ~0;
//
//     bucket = get_props_idx(obj, hash);
//     pos = obj->props[bucket].bucket_head;
//     while(pos != ~0) {
//         if(case_insens ? !wcsicmp(name, obj->props[pos].name) : !wcscmp(name, obj->props[pos].name)) {
//             if(prev != ~0) {
//                 obj->props[prev].bucket_next = obj->props[pos].bucket_next;
//                 obj->props[pos].bucket_next = obj->props[bucket].bucket_head;
//                 obj->props[bucket].bucket_head = pos;
//             }
//
//             return &obj->props[pos];
//         }
//
//         prev = pos;
//         pos = obj->props[pos].bucket_next;
//     }
//
//     return NULL;
// }
//
// static HRESULT update_external_prop(jsdisp_t *obj, const WCHAR *name, dispex_prop_t *prop, const struct property_info *desc, dispex_prop_t **ret)
// {
//     HRESULT hres;
//
//     if(desc->name)
//         name = desc->name;
//
//     if(!desc->iid) {
//         if(!prop && !(prop = alloc_prop(obj, name, PROP_DELETED, 0)))
//             return E_OUTOFMEMORY;
//         prop->type = PROP_EXTERN;
//         prop->u.id = desc->id;
//     }else if(prop) {
//         /* If a property for a host non-volatile already exists, it must have been deleted. */
//         *ret = prop;
//         return S_OK;
//     }else if(desc->flags & PROPF_METHOD) {
//         jsdisp_t *func;
//
//         hres = create_host_function(obj->ctx, desc, DISPATCH_METHOD, &func);
//         if(FAILED(hres))
//             return hres;
//
//         if(!(prop = alloc_prop(obj, name, PROP_JSVAL, 0)))
//             return E_OUTOFMEMORY;
//         prop->u.val = jsval_obj(func);
//     }else {
//         jsdisp_t *getter, *setter = NULL;
//
//         hres = create_host_function(obj->ctx, desc, DISPATCH_PROPERTYGET, &getter);
//         if(FAILED(hres))
//             return hres;
//
//         if(desc->flags & PROPF_WRITABLE) {
//             hres = create_host_function(obj->ctx, desc, DISPATCH_PROPERTYPUT, &setter);
//             if(FAILED(hres)) {
//                 jsdisp_release(getter);
//                 return hres;
//             }
//         }
//
//         if(!(prop = alloc_prop(obj, name, PROP_ACCESSOR, 0)))
//             return E_OUTOFMEMORY;
//         prop->u.accessor.getter = getter;
//         prop->u.accessor.setter = setter;
//     }
//
//     prop->flags = desc->flags & PROPF_ALL;
//     *ret = prop;
//     return S_OK;
// }
//
// static HRESULT find_external_prop(jsdisp_t *This, const WCHAR *name, BOOL case_insens, dispex_prop_t *prop, dispex_prop_t **ret)
// {
//     if(This->builtin_info->lookup_prop) {
//         struct property_info desc;
//         HRESULT hres;
//
//         hres = This->builtin_info->lookup_prop(This, name,
//                                                case_insens ? fdexNameCaseInsensitive : fdexNameCaseSensitive, &desc);
//         if(hres != DISP_E_UNKNOWNNAME) {
//             if(FAILED(hres))
//                 return hres;
//
//             if(prop && desc.name && wcscmp(prop->name, desc.name)) {
//                 prop = lookup_dispex_prop(This, string_hash(desc.name), desc.name, case_insens);
//                 if(prop && prop->type != PROP_EXTERN && prop->type != PROP_DELETED && prop->type != PROP_PROTREF) {
//                     *ret = prop;
//                     return S_OK;
//                 }
//             }
//
//             return update_external_prop(This, name, prop, &desc, ret);
//         }else if(prop && prop->type == PROP_EXTERN) {
//             prop->type = PROP_DELETED;
//         }
//     }
//
//     *ret = prop;
//     return S_OK;
// }
//
// static HRESULT find_prop_name(jsdisp_t *This, unsigned hash, const WCHAR *name, BOOL case_insens,
//                               dispex_prop_t *prop, dispex_prop_t **ret)
// {
//     const builtin_prop_t *builtin;
//     HRESULT hres;
//
//     if(!prop)
//         prop = lookup_dispex_prop(This, hash, name, case_insens);
//     if(prop && prop->type != PROP_DELETED && prop->type != PROP_EXTERN) {
//         *ret = prop;
//         return S_OK;
//     }
//
//     if(!prop && (builtin = find_builtin_prop(This, name, case_insens))) {
//         unsigned flags = builtin->flags;
//         if(flags & PROPF_METHOD) {
//             jsdisp_t *obj;
//
//             hres = create_builtin_function(This->ctx, builtin->invoke, builtin->name, NULL, flags, NULL, &obj);
//             if(FAILED(hres))
//                 return hres;
//
//             prop = alloc_prop(This, builtin->name, PROP_JSVAL, (flags & PROPF_ALL) | PROPF_WRITABLE | PROPF_CONFIGURABLE);
//             if(!prop) {
//                 jsdisp_release(obj);
//                 return E_OUTOFMEMORY;
//             }
//
//             prop->type = PROP_JSVAL;
//             prop->u.val = jsval_obj(obj);
//             *ret = prop;
//             return S_OK;
//         }else if(builtin->setter)
//             flags |= PROPF_WRITABLE;
//         flags &= PROPF_ENUMERABLE | PROPF_WRITABLE | PROPF_CONFIGURABLE;
//         prop = alloc_prop(This, builtin->name, PROP_BUILTIN, flags);
//         if(!prop)
//             return E_OUTOFMEMORY;
//
//         prop->u.p = builtin;
//         *ret = prop;
//         return S_OK;
//     }
//
//     return find_external_prop(This, name, case_insens, prop, ret);
// }
//
// static HRESULT find_prop_name_prot(jsdisp_t *This, unsigned hash, const WCHAR *name, BOOL case_insens,
//                                    dispex_prop_t *own_prop, dispex_prop_t **ret)
// {
//     dispex_prop_t *prot_prop = NULL;
//     HRESULT hres;
//
//     hres = find_prop_name(This, hash, name, case_insens, own_prop, &own_prop);
//     if(FAILED(hres))
//         return hres;
//     if(own_prop) {
//         if(own_prop->type == PROP_PROTREF) {
//             prot_prop = &This->prototype->props[own_prop->u.ref];
//         }else if(own_prop->type != PROP_DELETED) {
//             *ret = own_prop;
//             return S_OK;
//         }
//     }
//
//     if(This->prototype) {
//         hres = find_prop_name_prot(This->prototype, hash, name, case_insens, prot_prop, &prot_prop);
//         if(FAILED(hres))
//             return hres;
//         if(prot_prop && prot_prop->type != PROP_DELETED) {
//             if(own_prop && case_insens && wcscmp(prot_prop->name, own_prop->name)) {
//                 hres = find_prop_name(This, prot_prop->hash, prot_prop->name, FALSE, NULL, &own_prop);
//                 if(FAILED(hres))
//                     return hres;
//                 if(own_prop && own_prop->type != PROP_DELETED) {
//                     *ret = own_prop;
//                     return S_OK;
//                 }
//             }
//             if(own_prop) {
//                 own_prop->type = PROP_PROTREF;
//                 own_prop->u.ref = prot_prop - This->prototype->props;
//             }else {
//                 own_prop = alloc_protref(This, prot_prop->name, prot_prop - This->prototype->props);
//                 if(!own_prop)
//                     return E_OUTOFMEMORY;
//             }
//         }else if(own_prop) {
//             own_prop->type = PROP_DELETED;
//         }
//     }
//
//     *ret = own_prop;
//     return S_OK;
// }
//
// static HRESULT ensure_prop_name(jsdisp_t *This, const WCHAR *name, DWORD create_flags, BOOL case_insens, dispex_prop_t **ret)
// {
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     hres = find_prop_name_prot(This, string_hash(name), name, case_insens, NULL, &prop);
//     if(SUCCEEDED(hres) && (!prop || prop->type == PROP_DELETED)) {
//         TRACE("creating prop %s flags %lx\n", debugstr_w(name), create_flags);
//
//         if(!prop) {
//             prop = alloc_prop(This, name, PROP_DELETED, 0);
//             if(!prop)
//                 return E_OUTOFMEMORY;
//         }
//
//         if(This->builtin_info->lookup_prop) {
//             struct property_info desc;
//             hres = This->builtin_info->lookup_prop(This, name, fdexNameEnsure, &desc);
//             if(hres == S_OK)
//                 return update_external_prop(This, name, prop, &desc, ret);
//         }
//
//         hres = S_OK;
//         prop->type = PROP_JSVAL;
//         prop->flags = create_flags;
//         prop->u.val = jsval_undefined();
//     }
//
//     *ret = prop;
//     return hres;
// }
//
// HRESULT jsdisp_index_lookup(jsdisp_t *obj, const WCHAR *name, unsigned length, struct property_info *desc)
// {
//     const WCHAR *ptr;
//     unsigned idx = 0;
//
//     for(ptr = name; is_digit(*ptr); ptr++) {
//         idx = idx * 10 + (*ptr - '0');
//         if (idx >= length)
//             return DISP_E_UNKNOWNNAME;
//     }
//     if(*ptr)
//         return DISP_E_UNKNOWNNAME;
//
//     desc->id = idx;
//     desc->flags = PROPF_ENUMERABLE;
//     if(obj->builtin_info->prop_put)
//         desc->flags |= PROPF_WRITABLE;
//     desc->name = NULL;
//     desc->index = idx;
//     desc->iid = 0;
//     return S_OK;
// }
//
// HRESULT jsdisp_next_index(jsdisp_t *obj, unsigned length, unsigned id, struct property_info *desc)
// {
//     if(id + 1 == length)
//         return S_FALSE;
//
//     desc->id = id + 1;
//     desc->flags = PROPF_ENUMERABLE;
//     if(obj->builtin_info->prop_put)
//         desc->flags |= PROPF_WRITABLE;
//     desc->name = NULL;
//     desc->index = desc->id;
//     desc->iid = 0;
//     return S_OK;
// }
//
// static IDispatch *get_this(DISPPARAMS *dp)
// {
//     DWORD i;
//
//     for(i=0; i < dp->cNamedArgs; i++) {
//         if(dp->rgdispidNamedArgs[i] == DISPID_THIS) {
//             if(V_VT(dp->rgvarg+i) == VT_DISPATCH)
//                 return V_DISPATCH(dp->rgvarg+i);
//
//             WARN("This is not VT_DISPATCH\n");
//             return NULL;
//         }
//     }
//
//     TRACE("no this passed\n");
//     return NULL;
// }
//
// static HRESULT convert_params(script_ctx_t *ctx, const DISPPARAMS *dp, jsval_t *buf, unsigned *argc, jsval_t **ret)
// {
//     jsval_t *argv;
//     unsigned cnt;
//     unsigned i;
//     HRESULT hres;
//
//     cnt = dp->cArgs - dp->cNamedArgs;
//
//     if(cnt > 6) {
//         argv = malloc(cnt * sizeof(*argv));
//         if(!argv)
//             return E_OUTOFMEMORY;
//     }else {
//         argv = buf;
//     }
//
//     for(i = 0; i < cnt; i++) {
//         hres = variant_to_jsval(ctx, dp->rgvarg+dp->cArgs-i-1, argv+i);
//         if(FAILED(hres)) {
//             while(i--)
//                 jsval_release(argv[i]);
//             if(argv != buf)
//                 free(argv);
//             return hres;
//         }
//     }
//
//     *argc = cnt;
//     *ret = argv;
//     return S_OK;
// }
//
// static HRESULT prop_get(jsdisp_t *This, IDispatch *jsthis, dispex_prop_t *prop, jsval_t *r)
// {
//     jsdisp_t *prop_obj = This;
//     HRESULT hres;
//
//     while(prop->type == PROP_PROTREF) {
//         prop_obj = prop_obj->prototype;
//         prop = prop_obj->props + prop->u.ref;
//     }
//
//     switch(prop->type) {
//     case PROP_BUILTIN:
//         hres = prop->u.p->getter(This->ctx, prop_obj, r);
//         break;
//     case PROP_JSVAL:
//         hres = jsval_copy(prop->u.val, r);
//         break;
//     case PROP_ACCESSOR:
//         if(prop->u.accessor.getter) {
//             hres = jsdisp_call_value(prop->u.accessor.getter, jsval_disp(jsthis),
//                                      DISPATCH_METHOD, 0, NULL, r);
//         }else {
//             *r = jsval_undefined();
//             hres = S_OK;
//         }
//         break;
//     case PROP_EXTERN:
//         hres = prop_obj->builtin_info->prop_get(prop_obj, prop->u.id, r);
//         break;
//     default:
//         ERR("type %d\n", prop->type);
//         return E_FAIL;
//     }
//
//     if(FAILED(hres)) {
//         TRACE("fail %08lx\n", hres);
//         return hres;
//     }
//
//     TRACE("%p.%s ret %s\n", This, debugstr_w(prop->name), debugstr_jsval(*r));
//     return hres;
// }
//
// static HRESULT prop_put(jsdisp_t *This, dispex_prop_t *prop, jsval_t val)
// {
//     HRESULT hres;
//
//     if(prop->type == PROP_PROTREF) {
//         dispex_prop_t *prop_iter = prop;
//         jsdisp_t *prototype_iter = This;
//
//         do {
//             prototype_iter = prototype_iter->prototype;
//             prop_iter = prototype_iter->props + prop_iter->u.ref;
//         } while(prop_iter->type == PROP_PROTREF);
//
//         if(prop_iter->type == PROP_ACCESSOR)
//             prop = prop_iter;
//     }
//
//     switch(prop->type) {
//     case PROP_BUILTIN:
//         if(!prop->u.p->setter) {
//             TRACE("getter with no setter\n");
//             return S_OK;
//         }
//         return prop->u.p->setter(This->ctx, This, val);
//     case PROP_PROTREF:
//     case PROP_DELETED:
//         if(!This->extensible)
//             return S_OK;
//         prop->type = PROP_JSVAL;
//         prop->flags = PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE;
//         prop->u.val = jsval_undefined();
//         break;
//     case PROP_JSVAL:
//         if(!(prop->flags & PROPF_WRITABLE))
//             return S_OK;
//
//         jsval_release(prop->u.val);
//         break;
//     case PROP_ACCESSOR:
//         if(!prop->u.accessor.setter) {
//             TRACE("no setter\n");
//             return S_OK;
//         }
//         return jsdisp_call_value(prop->u.accessor.setter, jsval_obj(This), DISPATCH_METHOD, 1, &val, NULL);
//     case PROP_EXTERN:
//         if(!This->builtin_info->prop_put) {
//             TRACE("no prop_put\n");
//             return S_OK;
//         }
//         hres = This->builtin_info->prop_put(This, prop->u.id, val);
//         if(hres != S_FALSE)
//             return hres;
//         prop->type = PROP_JSVAL;
//         prop->flags = PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE;
//         prop->u.val = jsval_undefined();
//         break;
//     default:
//         ERR("type %d\n", prop->type);
//         return E_FAIL;
//     }
//
//     TRACE("%p.%s = %s\n", This, debugstr_w(prop->name), debugstr_jsval(val));
//
//     hres = jsval_copy(val, &prop->u.val);
//     if(FAILED(hres))
//         return hres;
//
//     if(This->builtin_info->on_put)
//         This->builtin_info->on_put(This, prop->name);
//
//     return S_OK;
// }
//
// static HRESULT invoke_prop_func(jsdisp_t *This, IDispatch *jsthis, dispex_prop_t *prop, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r, IServiceProvider *caller)
// {
//     HRESULT hres;
//
//     switch(prop->type) {
//     case PROP_BUILTIN:
//         return JS_E_FUNCTION_EXPECTED;
//     case PROP_PROTREF:
//         return invoke_prop_func(This->prototype, jsthis ? jsthis : to_disp(This),
//                                 This->prototype->props+prop->u.ref, flags, argc, argv, r, caller);
//     case PROP_JSVAL: {
//         if(!is_object_instance(prop->u.val)) {
//             FIXME("value %s is not a function\n", debugstr_jsval(prop->u.val));
//             return JS_E_FUNCTION_EXPECTED;
//         }
//
//         TRACE("call %s %p\n", debugstr_w(prop->name), get_object(prop->u.val));
//
//         return disp_call_value_with_caller(This->ctx, get_object(prop->u.val),
//                 jsval_disp(jsthis ? jsthis : to_disp(This)),
//                 flags, argc, argv, r, caller);
//     }
//     case PROP_ACCESSOR:
//     case PROP_EXTERN: {
//         jsval_t val;
//
//         hres = prop_get(This, jsthis ? jsthis : to_disp(This), prop, &val);
//         if(FAILED(hres))
//             return hres;
//
//         if(is_object_instance(val)) {
//             jsdisp_t *jsfunc = to_jsdisp(get_object(val));
//             if(!jsfunc || is_class(jsfunc, JSCLASS_FUNCTION))
//                 hres = disp_call_value_with_caller(This->ctx, get_object(val),
//                                                    jsval_disp(jsthis ? jsthis : to_disp(This)),
//                                                    flags, argc, argv, r, caller);
//             else
//                 hres = JS_E_INVALID_PROPERTY;
//         }else {
//             WARN("value %s is not a function\n", debugstr_jsval(val));
//             hres = JS_E_FUNCTION_EXPECTED;
//         }
//
//         jsval_release(val);
//         return hres;
//     }
//     case PROP_DELETED:
//         assert(0);
//         break;
//     }
//
//     return E_FAIL;
// }
//
// HRESULT builtin_set_const(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t value)
// {
//     TRACE("%p %s\n", jsthis, debugstr_jsval(value));
//     return S_OK;
// }
//
// static HRESULT fill_props(jsdisp_t *obj)
// {
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     if(obj->builtin_info->next_prop) {
//         struct property_info desc;
//         unsigned id = ~0;
//         WCHAR buf[12];
//
//         for(;;) {
//             hres = obj->builtin_info->next_prop(obj, id, &desc);
//             if(FAILED(hres))
//                 return hres;
//             if(hres == S_FALSE)
//                 break;
//
//             if(!desc.name) {
//                 swprintf(buf, ARRAYSIZE(buf), L"%u", desc.index);
//                 desc.name = buf;
//             }
//
//             prop = lookup_dispex_prop(obj, string_hash(desc.name), desc.name, FALSE);
//             if(!prop) {
//                 hres = update_external_prop(obj, desc.name, NULL, &desc, &prop);
//                 if(FAILED(hres))
//                     return hres;
//             }
//             id = desc.id;
//         }
//     }
//
//     return S_OK;
// }
//
// static HRESULT fill_protrefs(jsdisp_t *This)
// {
//     dispex_prop_t *iter, *prop;
//     HRESULT hres;
//
//     hres = fill_props(This);
//     if(FAILED(hres))
//         return hres;
//
//     if(!This->prototype)
//         return S_OK;
//
//     hres = fill_protrefs(This->prototype);
//     if(FAILED(hres))
//         return hres;
//
//     for(iter = This->prototype->props; iter < This->prototype->props+This->prototype->prop_cnt; iter++) {
//         hres = find_prop_name(This, iter->hash, iter->name, FALSE, NULL, &prop);
//         if(FAILED(hres))
//             return hres;
//         if(!prop || prop->type==PROP_DELETED) {
//             if(prop) {
//                 prop->type = PROP_PROTREF;
//                 prop->flags = 0;
//                 prop->u.ref = iter - This->prototype->props;
//             }else {
//                 prop = alloc_protref(This, iter->name, iter - This->prototype->props);
//                 if(!prop)
//                     return E_OUTOFMEMORY;
//             }
//         }
//     }
//
//     return S_OK;
// }
//
// static void unlink_jsdisp(jsdisp_t *jsdisp)
// {
//     dispex_prop_t *prop = jsdisp->props, *end;
//
//     for(end = prop + jsdisp->prop_cnt; prop < end; prop++) {
//         switch(prop->type) {
//         case PROP_DELETED:
//             continue;
//         case PROP_JSVAL:
//             jsval_release(prop->u.val);
//             break;
//         case PROP_ACCESSOR:
//             if(prop->u.accessor.getter)
//                 jsdisp_release(prop->u.accessor.getter);
//             if(prop->u.accessor.setter)
//                 jsdisp_release(prop->u.accessor.setter);
//             break;
//         default:
//             break;
//         }
//         prop->type = PROP_DELETED;
//     }
//
//     if(jsdisp->prototype) {
//         jsdisp_release(jsdisp->prototype);
//         jsdisp->prototype = NULL;
//     }
//
//     if(jsdisp->builtin_info->gc_traverse)
//         jsdisp->builtin_info->gc_traverse(NULL, GC_TRAVERSE_UNLINK, jsdisp);
// }
//
//
//
// /*
//  * To deal with circular refcounts, a basic Garbage Collector is used with a variant of the
//  * mark-and-sweep algorithm that doesn't require knowing or traversing any specific "roots".
//  * This works based on the assumption that circular references can only happen when objects
//  * end up pointing to each other, and each other alone, without any external refs.
//  *
//  * An "external ref" is a ref to the object that's not from any other object. Example of such
//  * refs can be local variables, the script ctx (which keeps a ref to the global object), etc.
//  *
//  * At a high level, there are 3 logical passes done on the entire list of objects:
//  *
//  * 1. Speculatively decrease refcounts of each linked-to-object from each object. This ensures
//  *    that the only remaining refcount on each object is the number of "external refs" to it.
//  *    At the same time, mark all of the objects so that they can be potentially collected.
//  *
//  * 2. For each object with a non-zero "external refcount", clear the mark from step 1, and
//  *    recursively traverse all linked objects from it, clearing their marks as well (regardless
//  *    of their refcount), stopping a given path when the object is unmarked (and then going back
//  *    up the GC stack). This basically unmarks all of the objects with "external refcounts"
//  *    and those accessible from them, and only the leaked dangling objects will still be marked.
//  *
//  * 3. For each object that is marked, unlink all of the objects linked from it, because they
//  *    are dangling in a circular refcount and not accessible. This should release them.
//  *
//  * During unlinking (GC_TRAVERSE_UNLINK), it is important that we unlink *all* linked objects
//  * from the object, to be certain that releasing the object later will not delete any other
//  * objects. Otherwise calculating the "next" object in the list becomes impossible.
//  *
//  * This collection process has to be done periodically, but can be pretty expensive so there
//  * has to be a balance between reclaiming dangling objects and performance.
//  *
//  */
// struct gc_stack_chunk {
//     jsdisp_t *objects[1020];
//     struct gc_stack_chunk *prev;
// };
//
// struct gc_ctx {
//     struct gc_stack_chunk *chunk;
//     struct gc_stack_chunk *next;
//     unsigned idx;
// };
//
// static HRESULT gc_stack_push(struct gc_ctx *gc_ctx, jsdisp_t *obj)
// {
//     if(!gc_ctx->idx) {
//         if(gc_ctx->next)
//             gc_ctx->chunk = gc_ctx->next;
//         else {
//             struct gc_stack_chunk *prev, *tmp = malloc(sizeof(*tmp));
//             if(!tmp)
//                 return E_OUTOFMEMORY;
//             prev = gc_ctx->chunk;
//             gc_ctx->chunk = tmp;
//             gc_ctx->chunk->prev = prev;
//         }
//         gc_ctx->idx = ARRAY_SIZE(gc_ctx->chunk->objects);
//         gc_ctx->next = NULL;
//     }
//     gc_ctx->chunk->objects[--gc_ctx->idx] = obj;
//     return S_OK;
// }
//
// static jsdisp_t *gc_stack_pop(struct gc_ctx *gc_ctx)
// {
//     jsdisp_t *obj = gc_ctx->chunk->objects[gc_ctx->idx];
//
//     if(++gc_ctx->idx == ARRAY_SIZE(gc_ctx->chunk->objects)) {
//         free(gc_ctx->next);
//         gc_ctx->next = gc_ctx->chunk;
//         gc_ctx->chunk = gc_ctx->chunk->prev;
//         gc_ctx->idx = 0;
//     }
//     return obj;
// }
//
// HRESULT gc_run(script_ctx_t *ctx)
// {
//     /* Save original refcounts in a linked list of chunks */
//     struct chunk
//     {
//         struct chunk *next;
//         LONG ref[1020];
//     } *head, *chunk;
//     struct thread_data *thread_data = ctx->thread_data;
//     jsdisp_t *obj, *obj2, *link, *link2;
//     dispex_prop_t *prop, *props_end;
//     struct gc_ctx gc_ctx = { 0 };
//     unsigned chunk_idx = 0;
//     HRESULT hres = S_OK;
//     struct list *iter;
//
//     /* Prevent recursive calls from side-effects during unlinking (e.g. CollectGarbage from host object's Release) */
//     if(thread_data->gc_is_unlinking)
//         return S_OK;
//
//     if(!(head = malloc(sizeof(*head))))
//         return E_OUTOFMEMORY;
//     head->next = NULL;
//     chunk = head;
//
//     /* 1. Save actual refcounts and decrease them speculatively as-if we unlinked the objects */
//     LIST_FOR_EACH_ENTRY(obj, &thread_data->objects, jsdisp_t, entry) {
//         if(chunk_idx == ARRAY_SIZE(chunk->ref)) {
//             if(!(chunk->next = malloc(sizeof(*chunk)))) {
//                 do {
//                     chunk = head->next;
//                     free(head);
//                     head = chunk;
//                 } while(head);
//                 return E_OUTOFMEMORY;
//             }
//             chunk = chunk->next; chunk_idx = 0;
//             chunk->next = NULL;
//         }
//         chunk->ref[chunk_idx++] = obj->ref;
//     }
//     LIST_FOR_EACH_ENTRY(obj, &thread_data->objects, jsdisp_t, entry) {
//         /* Skip objects with external reference counter */
//         if(obj->builtin_info->addref) {
//             obj->gc_marked = FALSE;
//             continue;
//         }
//         for(prop = obj->props, props_end = prop + obj->prop_cnt; prop < props_end; prop++) {
//             switch(prop->type) {
//             case PROP_JSVAL:
//                 if(is_object_instance(prop->u.val) && (link = to_jsdisp(get_object(prop->u.val))))
//                     link->ref--;
//                 break;
//             case PROP_ACCESSOR:
//                 if(prop->u.accessor.getter)
//                     prop->u.accessor.getter->ref--;
//                 if(prop->u.accessor.setter)
//                     prop->u.accessor.setter->ref--;
//                 break;
//             default:
//                 break;
//             }
//         }
//
//         if(obj->prototype)
//             obj->prototype->ref--;
//         if(obj->builtin_info->gc_traverse)
//             obj->builtin_info->gc_traverse(&gc_ctx, GC_TRAVERSE_SPECULATIVELY, obj);
//         obj->gc_marked = TRUE;
//     }
//
//     /* 2. Clear mark on objects with non-zero "external refcount" and all objects accessible from them */
//     LIST_FOR_EACH_ENTRY(obj, &thread_data->objects, jsdisp_t, entry) {
//         if(!obj->ref || !obj->gc_marked)
//             continue;
//
//         hres = gc_stack_push(&gc_ctx, NULL);
//         if(FAILED(hres))
//             break;
//
//         obj2 = obj;
//         do
//         {
//             obj2->gc_marked = FALSE;
//
//             for(prop = obj2->props, props_end = prop + obj2->prop_cnt; prop < props_end; prop++) {
//                 switch(prop->type) {
//                 case PROP_JSVAL:
//                     if(!is_object_instance(prop->u.val))
//                         continue;
//                     link = to_jsdisp(get_object(prop->u.val));
//                     link2 = NULL;
//                     break;
//                 case PROP_ACCESSOR:
//                     link = prop->u.accessor.getter;
//                     link2 = prop->u.accessor.setter;
//                     break;
//                 default:
//                     continue;
//                 }
//                 if(link && link->gc_marked) {
//                     hres = gc_stack_push(&gc_ctx, link);
//                     if(FAILED(hres))
//                         break;
//                 }
//                 if(link2 && link2->gc_marked) {
//                     hres = gc_stack_push(&gc_ctx, link2);
//                     if(FAILED(hres))
//                         break;
//                 }
//             }
//
//             if(FAILED(hres))
//                 break;
//
//             if(obj2->prototype && obj2->prototype->gc_marked) {
//                 hres = gc_stack_push(&gc_ctx, obj2->prototype);
//                 if(FAILED(hres))
//                     break;
//             }
//
//             if(obj2->builtin_info->gc_traverse) {
//                 hres = obj2->builtin_info->gc_traverse(&gc_ctx, GC_TRAVERSE, obj2);
//                 if(FAILED(hres))
//                     break;
//             }
//
//             /* For weak refs, traverse paths accessible from it via the WeakMaps, if the WeakMaps are alive at this point.
//                We need both the key and the WeakMap for the entry to actually be accessible (and thus traversed). */
//             if(obj2->has_weak_refs) {
//                 struct list *list = &RB_ENTRY_VALUE(rb_get(&thread_data->weak_refs, obj2), struct weak_refs_entry, entry)->list;
//                 struct weakmap_entry *entry;
//
//                 LIST_FOR_EACH_ENTRY(entry, list, struct weakmap_entry, weak_refs_entry) {
//                     if(!entry->weakmap->gc_marked && is_object_instance(entry->value) && (link = to_jsdisp(get_object(entry->value)))) {
//                         hres = gc_stack_push(&gc_ctx, link);
//                         if(FAILED(hres))
//                             break;
//                     }
//                 }
//
//                 if(FAILED(hres))
//                     break;
//             }
//
//             do obj2 = gc_stack_pop(&gc_ctx); while(obj2 && !obj2->gc_marked);
//         } while(obj2);
//
//         if(FAILED(hres)) {
//             do obj2 = gc_stack_pop(&gc_ctx); while(obj2);
//             break;
//         }
//     }
//     free(gc_ctx.next);
//
//     /* Restore */
//     chunk = head; chunk_idx = 0;
//     LIST_FOR_EACH_ENTRY(obj, &thread_data->objects, jsdisp_t, entry) {
//         obj->ref = chunk->ref[chunk_idx++];
//         if(chunk_idx == ARRAY_SIZE(chunk->ref)) {
//             struct chunk *next = chunk->next;
//             free(chunk);
//             chunk = next; chunk_idx = 0;
//         }
//     }
//     free(chunk);
//
//     if(FAILED(hres))
//         return hres;
//
//     /* 3. Remove all the links from the marked objects, since they are dangling */
//     thread_data->gc_is_unlinking = TRUE;
//
//     iter = list_head(&thread_data->objects);
//     while(iter) {
//         obj = LIST_ENTRY!(iter, jsdisp_t, entry);
//         if(!obj->gc_marked) {
//             iter = list_next(&thread_data->objects, iter);
//             continue;
//         }
//
//         /* Grab it since it gets removed when unlinked */
//         jsdisp_addref(obj);
//         unlink_jsdisp(obj);
//
//         /* Releasing unlinked object should not delete any other object,
//            so we can safely obtain the next pointer now */
//         iter = list_next(&thread_data->objects, iter);
//         jsdisp_release(obj);
//     }
//
//     thread_data->gc_is_unlinking = FALSE;
//     thread_data->gc_last_tick = GetTickCount();
//     return S_OK;
// }
//
// HRESULT gc_process_linked_obj(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *obj, jsdisp_t *link, void **unlink_ref)
// {
//     if(op == GC_TRAVERSE_UNLINK) {
//         *unlink_ref = NULL;
//         jsdisp_release(link);
//         return S_OK;
//     }
//
//     if(op == GC_TRAVERSE_SPECULATIVELY)
//         link->ref--;
//     else if(link->gc_marked)
//         return gc_stack_push(gc_ctx, link);
//     return S_OK;
// }
//
// HRESULT gc_process_linked_val(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *obj, jsval_t *link)
// {
//     jsdisp_t *jsdisp;
//
//     if(op == GC_TRAVERSE_UNLINK) {
//         jsval_t val = *link;
//         *link = jsval_undefined();
//         jsval_release(val);
//         return S_OK;
//     }
//
//     if(!is_object_instance(*link) || !(jsdisp = to_jsdisp(get_object(*link))))
//         return S_OK;
//     if(op == GC_TRAVERSE_SPECULATIVELY)
//         jsdisp->ref--;
//     else if(jsdisp->gc_marked)
//         return gc_stack_push(gc_ctx, jsdisp);
//     return S_OK;
// }
//
//
//
// struct typeinfo_func {
//     dispex_prop_t *prop;
//     function_code_t *code;
// };
//
// typedef struct {
//     ITypeInfo ITypeInfo_iface;
//     ITypeComp ITypeComp_iface;
//     LONG ref;
//
//     UINT num_funcs;
//     UINT num_vars;
//     struct typeinfo_func *funcs;
//     dispex_prop_t **vars;
//
//     jsdisp_t *jsdisp;
// } ScriptTypeInfo;
//
// static struct typeinfo_func *get_func_from_memid(const ScriptTypeInfo *typeinfo, MEMBERID memid)
// {
//     UINT a = 0, b = typeinfo->num_funcs;
//
//     while (a < b)
//     {
//         UINT i = (a + b - 1) / 2;
//         MEMBERID func_memid = prop_to_id(typeinfo->jsdisp, typeinfo->funcs[i].prop);
//
//         if (memid == func_memid)
//             return &typeinfo->funcs[i];
//         else if (memid < func_memid)
//             b = i;
//         else
//             a = i + 1;
//     }
//     return NULL;
// }
//
// static dispex_prop_t *get_var_from_memid(const ScriptTypeInfo *typeinfo, MEMBERID memid)
// {
//     UINT a = 0, b = typeinfo->num_vars;
//
//     while (a < b)
//     {
//         UINT i = (a + b - 1) / 2;
//         MEMBERID var_memid = prop_to_id(typeinfo->jsdisp, typeinfo->vars[i]);
//
//         if (memid == var_memid)
//             return typeinfo->vars[i];
//         else if (memid < var_memid)
//             b = i;
//         else
//             a = i + 1;
//     }
//     return NULL;
// }
//
// static inline ScriptTypeInfo *ScriptTypeInfo_from_ITypeInfo(ITypeInfo *iface)
// {
//     return CONTAINING_RECORD(iface, ScriptTypeInfo, ITypeInfo_iface);
// }
//
// static inline ScriptTypeInfo *ScriptTypeInfo_from_ITypeComp(ITypeComp *iface)
// {
//     return CONTAINING_RECORD(iface, ScriptTypeInfo, ITypeComp_iface);
// }
//
// static HRESULT WINAPI ScriptTypeInfo_QueryInterface(ITypeInfo *iface, REFIID riid, void **ppv)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     if (IsEqualGUID(&IID_IUnknown, riid) || IsEqualGUID(&IID_ITypeInfo, riid))
//         *ppv = &This->ITypeInfo_iface;
//     else if (IsEqualGUID(&IID_ITypeComp, riid))
//         *ppv = &This->ITypeComp_iface;
//     else
//     {
//         WARN("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
//         *ppv = NULL;
//         return E_NOINTERFACE;
//     }
//
//     TRACE("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
//     IUnknown_AddRef((IUnknown*)*ppv);
//     return S_OK;
// }
//
// static ULONG WINAPI ScriptTypeInfo_AddRef(ITypeInfo *iface)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     LONG ref = InterlockedIncrement(&This->ref);
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     return ref;
// }
//
// static ULONG WINAPI ScriptTypeInfo_Release(ITypeInfo *iface)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     LONG ref = InterlockedDecrement(&This->ref);
//     UINT i;
//
//     TRACE("(%p) ref=%ld\n", This, ref);
//
//     if (!ref)
//     {
//         for (i = This->num_funcs; i--;)
//             release_bytecode(This->funcs[i].code->bytecode);
//         jsdisp_release(This->jsdisp);
//         free(This->funcs);
//         free(This->vars);
//         free(This);
//     }
//     return ref;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetTypeAttr(ITypeInfo *iface, TYPEATTR **ppTypeAttr)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     TYPEATTR *attr;
//
//     TRACE("(%p)->(%p)\n", This, ppTypeAttr);
//
//     if (!ppTypeAttr) return E_INVALIDARG;
//
//     attr = calloc(1, sizeof(*attr));
//     if (!attr) return E_OUTOFMEMORY;
//
//     attr->guid = GUID_JScriptTypeInfo;
//     attr->lcid = LOCALE_USER_DEFAULT;
//     attr->memidConstructor = MEMBERID_NIL;
//     attr->memidDestructor = MEMBERID_NIL;
//     attr->cbSizeInstance = 4;
//     attr->typekind = TKIND_DISPATCH;
//     attr->cFuncs = This->num_funcs;
//     attr->cVars = This->num_vars;
//     attr->cImplTypes = 1;
//     attr->cbSizeVft = sizeof(IDispatchVtbl);
//     attr->cbAlignment = 4;
//     attr->wTypeFlags = TYPEFLAG_FDISPATCHABLE;
//     attr->wMajorVerNum = JSCRIPT_MAJOR_VERSION;
//     attr->wMinorVerNum = JSCRIPT_MINOR_VERSION;
//
//     *ppTypeAttr = attr;
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetTypeComp(ITypeInfo *iface, ITypeComp **ppTComp)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     TRACE("(%p)->(%p)\n", This, ppTComp);
//
//     if (!ppTComp) return E_INVALIDARG;
//
//     *ppTComp = &This->ITypeComp_iface;
//     ITypeInfo_AddRef(iface);
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetFuncDesc(ITypeInfo *iface, UINT index, FUNCDESC **ppFuncDesc)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     struct typeinfo_func *func;
//     FUNCDESC *desc;
//     unsigned i;
//
//     TRACE("(%p)->(%u %p)\n", This, index, ppFuncDesc);
//
//     if (!ppFuncDesc) return E_INVALIDARG;
//     if (index >= This->num_funcs) return TYPE_E_ELEMENTNOTFOUND;
//     func = &This->funcs[index];
//
//     /* Store the parameter array after the FUNCDESC structure */
//     desc = calloc(1, sizeof(*desc) + sizeof(ELEMDESC) * func->code->param_cnt);
//     if (!desc) return E_OUTOFMEMORY;
//
//     desc->memid = prop_to_id(This->jsdisp, func->prop);
//     desc->funckind = FUNC_DISPATCH;
//     desc->invkind = INVOKE_FUNC;
//     desc->callconv = CC_STDCALL;
//     desc->cParams = func->code->param_cnt;
//     desc->elemdescFunc.tdesc.vt = VT_VARIANT;
//
//     if (func->code->param_cnt) desc->lprgelemdescParam = (ELEMDESC*)(desc + 1);
//     for (i = 0; i < func->code->param_cnt; i++)
//         desc->lprgelemdescParam[i].tdesc.vt = VT_VARIANT;
//
//     *ppFuncDesc = desc;
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetVarDesc(ITypeInfo *iface, UINT index, VARDESC **ppVarDesc)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     VARDESC *desc;
//
//     TRACE("(%p)->(%u %p)\n", This, index, ppVarDesc);
//
//     if (!ppVarDesc) return E_INVALIDARG;
//     if (index >= This->num_vars) return TYPE_E_ELEMENTNOTFOUND;
//
//     desc = calloc(1, sizeof(*desc));
//     if (!desc) return E_OUTOFMEMORY;
//
//     desc->memid = prop_to_id(This->jsdisp, This->vars[index]);
//     desc->varkind = VAR_DISPATCH;
//     desc->elemdescVar.tdesc.vt = VT_VARIANT;
//
//     *ppVarDesc = desc;
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetNames(ITypeInfo *iface, MEMBERID memid, BSTR *rgBstrNames,
//         UINT cMaxNames, UINT *pcNames)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     struct typeinfo_func *func;
//     ITypeInfo *disp_typeinfo;
//     dispex_prop_t *var;
//     HRESULT hr;
//     UINT i = 0;
//
//     TRACE("(%p)->(%ld %p %u %p)\n", This, memid, rgBstrNames, cMaxNames, pcNames);
//
//     if (!rgBstrNames || !pcNames) return E_INVALIDARG;
//     if (memid <= 0) return TYPE_E_ELEMENTNOTFOUND;
//
//     func = get_func_from_memid(This, memid);
//     if (!func)
//     {
//         var = get_var_from_memid(This, memid);
//         if (!var)
//         {
//             hr = get_dispatch_typeinfo(&disp_typeinfo);
//             if (FAILED(hr)) return hr;
//
//             return ITypeInfo_GetNames(disp_typeinfo, memid, rgBstrNames, cMaxNames, pcNames);
//         }
//     }
//
//     *pcNames = 0;
//     if (!cMaxNames) return S_OK;
//
//     rgBstrNames[0] = SysAllocString(func ? func->prop->name : var->name);
//     if (!rgBstrNames[0]) return E_OUTOFMEMORY;
//     i++;
//
//     if (func)
//     {
//         unsigned num = min(cMaxNames, func->code->param_cnt + 1);
//
//         for (; i < num; i++)
//         {
//             if (!(rgBstrNames[i] = SysAllocString(func->code->params[i - 1])))
//             {
//                 do SysFreeString(rgBstrNames[--i]); while (i);
//                 return E_OUTOFMEMORY;
//             }
//         }
//     }
//
//     *pcNames = i;
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetRefTypeOfImplType(ITypeInfo *iface, UINT index, HREFTYPE *pRefType)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     TRACE("(%p)->(%u %p)\n", This, index, pRefType);
//
//     /* We only inherit from IDispatch */
//     if (!pRefType) return E_INVALIDARG;
//     if (index != 0) return TYPE_E_ELEMENTNOTFOUND;
//
//     *pRefType = 1;
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetImplTypeFlags(ITypeInfo *iface, UINT index, INT *pImplTypeFlags)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     TRACE("(%p)->(%u %p)\n", This, index, pImplTypeFlags);
//
//     if (!pImplTypeFlags) return E_INVALIDARG;
//     if (index != 0) return TYPE_E_ELEMENTNOTFOUND;
//
//     *pImplTypeFlags = 0;
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetIDsOfNames(ITypeInfo *iface, LPOLESTR *rgszNames, UINT cNames,
//         MEMBERID *pMemId)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     ITypeInfo *disp_typeinfo;
//     const WCHAR *name;
//     HRESULT hr = S_OK;
//     int i, j, arg;
//
//     TRACE("(%p)->(%p %u %p)\n", This, rgszNames, cNames, pMemId);
//
//     if (!rgszNames || !cNames || !pMemId) return E_INVALIDARG;
//
//     for (i = 0; i < cNames; i++) pMemId[i] = MEMBERID_NIL;
//     name = rgszNames[0];
//
//     for (i = 0; i < This->num_funcs; i++)
//     {
//         struct typeinfo_func *func = &This->funcs[i];
//
//         if (wcsicmp(name, func->prop->name)) continue;
//         pMemId[0] = prop_to_id(This->jsdisp, func->prop);
//
//         for (j = 1; j < cNames; j++)
//         {
//             name = rgszNames[j];
//             for (arg = func->code->param_cnt; --arg >= 0;)
//                 if (!wcsicmp(name, func->code->params[arg]))
//                     break;
//             if (arg >= 0)
//                 pMemId[j] = arg;
//             else
//                 hr = DISP_E_UNKNOWNNAME;
//         }
//         return hr;
//     }
//
//     for (i = 0; i < This->num_vars; i++)
//     {
//         dispex_prop_t *var = This->vars[i];
//
//         if (wcsicmp(name, var->name)) continue;
//         pMemId[0] = prop_to_id(This->jsdisp, var);
//         return S_OK;
//     }
//
//     /* Look into the inherited IDispatch */
//     hr = get_dispatch_typeinfo(&disp_typeinfo);
//     if (FAILED(hr)) return hr;
//
//     return ITypeInfo_GetIDsOfNames(disp_typeinfo, rgszNames, cNames, pMemId);
// }
//
// static HRESULT WINAPI ScriptTypeInfo_Invoke(ITypeInfo *iface, PVOID pvInstance, MEMBERID memid, WORD wFlags,
//         DISPPARAMS *pDispParams, VARIANT *pVarResult, EXCEPINFO *pExcepInfo, UINT *puArgErr)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     ITypeInfo *disp_typeinfo;
//     IDispatch *disp;
//     HRESULT hr;
//
//     TRACE("(%p)->(%p %ld %d %p %p %p %p)\n", This, pvInstance, memid, wFlags,
//           pDispParams, pVarResult, pExcepInfo, puArgErr);
//
//     if (!pvInstance) return E_INVALIDARG;
//     if (memid <= 0) return TYPE_E_ELEMENTNOTFOUND;
//
//     if (!get_func_from_memid(This, memid) && !get_var_from_memid(This, memid))
//     {
//         hr = get_dispatch_typeinfo(&disp_typeinfo);
//         if (FAILED(hr)) return hr;
//
//         return ITypeInfo_Invoke(disp_typeinfo, pvInstance, memid, wFlags, pDispParams,
//                                 pVarResult, pExcepInfo, puArgErr);
//     }
//
//     hr = IUnknown_QueryInterface((IUnknown*)pvInstance, &IID_IDispatch, (void**)&disp);
//     if (FAILED(hr)) return hr;
//
//     hr = IDispatch_Invoke(disp, memid, &IID_NULL, LOCALE_USER_DEFAULT, wFlags,
//                           pDispParams, pVarResult, pExcepInfo, puArgErr);
//     IDispatch_Release(disp);
//
//     return hr;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetDocumentation(ITypeInfo *iface, MEMBERID memid, BSTR *pBstrName,
//         BSTR *pBstrDocString, DWORD *pdwHelpContext, BSTR *pBstrHelpFile)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     struct typeinfo_func *func;
//     ITypeInfo *disp_typeinfo;
//     dispex_prop_t *var;
//     HRESULT hr;
//
//     TRACE("(%p)->(%ld %p %p %p %p)\n", This, memid, pBstrName, pBstrDocString, pdwHelpContext, pBstrHelpFile);
//
//     if (pBstrDocString) *pBstrDocString = NULL;
//     if (pdwHelpContext) *pdwHelpContext = 0;
//     if (pBstrHelpFile) *pBstrHelpFile = NULL;
//
//     if (memid == MEMBERID_NIL)
//     {
//         if (pBstrName && !(*pBstrName = SysAllocString(L"JScriptTypeInfo")))
//             return E_OUTOFMEMORY;
//         if (pBstrDocString &&
//             !(*pBstrDocString = SysAllocString(L"JScript Type Info")))
//         {
//             if (pBstrName) SysFreeString(*pBstrName);
//             return E_OUTOFMEMORY;
//         }
//         return S_OK;
//     }
//     if (memid <= 0) return TYPE_E_ELEMENTNOTFOUND;
//
//     func = get_func_from_memid(This, memid);
//     if (!func)
//     {
//         var = get_var_from_memid(This, memid);
//         if (!var)
//         {
//             hr = get_dispatch_typeinfo(&disp_typeinfo);
//             if (FAILED(hr)) return hr;
//
//             return ITypeInfo_GetDocumentation(disp_typeinfo, memid, pBstrName, pBstrDocString,
//                                               pdwHelpContext, pBstrHelpFile);
//         }
//     }
//
//     if (pBstrName)
//     {
//         *pBstrName = SysAllocString(func ? func->prop->name : var->name);
//
//         if (!*pBstrName)
//             return E_OUTOFMEMORY;
//     }
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetDllEntry(ITypeInfo *iface, MEMBERID memid, INVOKEKIND invKind,
//         BSTR *pBstrDllName, BSTR *pBstrName, WORD *pwOrdinal)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     ITypeInfo *disp_typeinfo;
//     HRESULT hr;
//
//     TRACE("(%p)->(%ld %d %p %p %p)\n", This, memid, invKind, pBstrDllName, pBstrName, pwOrdinal);
//
//     if (pBstrDllName) *pBstrDllName = NULL;
//     if (pBstrName) *pBstrName = NULL;
//     if (pwOrdinal) *pwOrdinal = 0;
//
//     if (!get_func_from_memid(This, memid) && !get_var_from_memid(This, memid))
//     {
//         hr = get_dispatch_typeinfo(&disp_typeinfo);
//         if (FAILED(hr)) return hr;
//
//         return ITypeInfo_GetDllEntry(disp_typeinfo, memid, invKind, pBstrDllName, pBstrName, pwOrdinal);
//     }
//     return TYPE_E_BADMODULEKIND;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetRefTypeInfo(ITypeInfo *iface, HREFTYPE hRefType, ITypeInfo **ppTInfo)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     HRESULT hr;
//
//     TRACE("(%p)->(%lx %p)\n", This, hRefType, ppTInfo);
//
//     if (!ppTInfo || (INT)hRefType < 0) return E_INVALIDARG;
//
//     if (hRefType & ~3) return E_FAIL;
//     if (hRefType & 1)
//     {
//         hr = get_dispatch_typeinfo(ppTInfo);
//         if (FAILED(hr)) return hr;
//     }
//     else
//         *ppTInfo = iface;
//
//     ITypeInfo_AddRef(*ppTInfo);
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_AddressOfMember(ITypeInfo *iface, MEMBERID memid, INVOKEKIND invKind, PVOID *ppv)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     ITypeInfo *disp_typeinfo;
//     HRESULT hr;
//
//     TRACE("(%p)->(%ld %d %p)\n", This, memid, invKind, ppv);
//
//     if (!ppv) return E_INVALIDARG;
//     *ppv = NULL;
//
//     if (!get_func_from_memid(This, memid) && !get_var_from_memid(This, memid))
//     {
//         hr = get_dispatch_typeinfo(&disp_typeinfo);
//         if (FAILED(hr)) return hr;
//
//         return ITypeInfo_AddressOfMember(disp_typeinfo, memid, invKind, ppv);
//     }
//     return TYPE_E_BADMODULEKIND;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_CreateInstance(ITypeInfo *iface, IUnknown *pUnkOuter, REFIID riid, PVOID *ppvObj)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     TRACE("(%p)->(%p %s %p)\n", This, pUnkOuter, debugstr_guid(riid), ppvObj);
//
//     if (!ppvObj) return E_INVALIDARG;
//
//     *ppvObj = NULL;
//     return TYPE_E_BADMODULEKIND;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetMops(ITypeInfo *iface, MEMBERID memid, BSTR *pBstrMops)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//     ITypeInfo *disp_typeinfo;
//     HRESULT hr;
//
//     TRACE("(%p)->(%ld %p)\n", This, memid, pBstrMops);
//
//     if (!pBstrMops) return E_INVALIDARG;
//
//     if (!get_func_from_memid(This, memid) && !get_var_from_memid(This, memid))
//     {
//         hr = get_dispatch_typeinfo(&disp_typeinfo);
//         if (FAILED(hr)) return hr;
//
//         return ITypeInfo_GetMops(disp_typeinfo, memid, pBstrMops);
//     }
//
//     *pBstrMops = NULL;
//     return S_OK;
// }
//
// static HRESULT WINAPI ScriptTypeInfo_GetContainingTypeLib(ITypeInfo *iface, ITypeLib **ppTLib, UINT *pIndex)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     FIXME("(%p)->(%p %p)\n", This, ppTLib, pIndex);
//
//     return E_NOTIMPL;
// }
//
// static void WINAPI ScriptTypeInfo_ReleaseTypeAttr(ITypeInfo *iface, TYPEATTR *pTypeAttr)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     TRACE("(%p)->(%p)\n", This, pTypeAttr);
//
//     free(pTypeAttr);
// }
//
// static void WINAPI ScriptTypeInfo_ReleaseFuncDesc(ITypeInfo *iface, FUNCDESC *pFuncDesc)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     TRACE("(%p)->(%p)\n", This, pFuncDesc);
//
//     free(pFuncDesc);
// }
//
// static void WINAPI ScriptTypeInfo_ReleaseVarDesc(ITypeInfo *iface, VARDESC *pVarDesc)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeInfo(iface);
//
//     TRACE("(%p)->(%p)\n", This, pVarDesc);
//
//     free(pVarDesc);
// }
//
// static const ITypeInfoVtbl ScriptTypeInfoVtbl = {
//     ScriptTypeInfo_QueryInterface,
//     ScriptTypeInfo_AddRef,
//     ScriptTypeInfo_Release,
//     ScriptTypeInfo_GetTypeAttr,
//     ScriptTypeInfo_GetTypeComp,
//     ScriptTypeInfo_GetFuncDesc,
//     ScriptTypeInfo_GetVarDesc,
//     ScriptTypeInfo_GetNames,
//     ScriptTypeInfo_GetRefTypeOfImplType,
//     ScriptTypeInfo_GetImplTypeFlags,
//     ScriptTypeInfo_GetIDsOfNames,
//     ScriptTypeInfo_Invoke,
//     ScriptTypeInfo_GetDocumentation,
//     ScriptTypeInfo_GetDllEntry,
//     ScriptTypeInfo_GetRefTypeInfo,
//     ScriptTypeInfo_AddressOfMember,
//     ScriptTypeInfo_CreateInstance,
//     ScriptTypeInfo_GetMops,
//     ScriptTypeInfo_GetContainingTypeLib,
//     ScriptTypeInfo_ReleaseTypeAttr,
//     ScriptTypeInfo_ReleaseFuncDesc,
//     ScriptTypeInfo_ReleaseVarDesc
// };
//
// static HRESULT WINAPI ScriptTypeComp_QueryInterface(ITypeComp *iface, REFIID riid, void **ppv)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeComp(iface);
//     return ITypeInfo_QueryInterface(&This->ITypeInfo_iface, riid, ppv);
// }
//
// static ULONG WINAPI ScriptTypeComp_AddRef(ITypeComp *iface)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeComp(iface);
//     return ITypeInfo_AddRef(&This->ITypeInfo_iface);
// }
//
// static ULONG WINAPI ScriptTypeComp_Release(ITypeComp *iface)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeComp(iface);
//     return ITypeInfo_Release(&This->ITypeInfo_iface);
// }
//
// static HRESULT WINAPI ScriptTypeComp_Bind(ITypeComp *iface, LPOLESTR szName, ULONG lHashVal, WORD wFlags,
//         ITypeInfo **ppTInfo, DESCKIND *pDescKind, BINDPTR *pBindPtr)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeComp(iface);
//     UINT flags = wFlags ? wFlags : ~0;
//     ITypeInfo *disp_typeinfo;
//     ITypeComp *disp_typecomp;
//     HRESULT hr;
//     UINT i;
//
//     TRACE("(%p)->(%s %08lx %d %p %p %p)\n", This, debugstr_w(szName), lHashVal,
//           wFlags, ppTInfo, pDescKind, pBindPtr);
//
//     if (!szName || !ppTInfo || !pDescKind || !pBindPtr)
//         return E_INVALIDARG;
//
//     for (i = 0; i < This->num_funcs; i++)
//     {
//         if (wcsicmp(szName, This->funcs[i].prop->name)) continue;
//         if (!(flags & INVOKE_FUNC)) return TYPE_E_TYPEMISMATCH;
//
//         hr = ITypeInfo_GetFuncDesc(&This->ITypeInfo_iface, i, &pBindPtr->lpfuncdesc);
//         if (FAILED(hr)) return hr;
//
//         *pDescKind = DESCKIND_FUNCDESC;
//         *ppTInfo = &This->ITypeInfo_iface;
//         ITypeInfo_AddRef(*ppTInfo);
//         return S_OK;
//     }
//
//     for (i = 0; i < This->num_vars; i++)
//     {
//         if (wcsicmp(szName, This->vars[i]->name)) continue;
//         if (!(flags & INVOKE_PROPERTYGET)) return TYPE_E_TYPEMISMATCH;
//
//         hr = ITypeInfo_GetVarDesc(&This->ITypeInfo_iface, i, &pBindPtr->lpvardesc);
//         if (FAILED(hr)) return hr;
//
//         *pDescKind = DESCKIND_VARDESC;
//         *ppTInfo = &This->ITypeInfo_iface;
//         ITypeInfo_AddRef(*ppTInfo);
//         return S_OK;
//     }
//
//     /* Look into the inherited IDispatch */
//     hr = get_dispatch_typeinfo(&disp_typeinfo);
//     if (FAILED(hr)) return hr;
//
//     hr = ITypeInfo_GetTypeComp(disp_typeinfo, &disp_typecomp);
//     if (FAILED(hr)) return hr;
//
//     hr = ITypeComp_Bind(disp_typecomp, szName, lHashVal, wFlags, ppTInfo, pDescKind, pBindPtr);
//     ITypeComp_Release(disp_typecomp);
//     return hr;
// }
//
// static HRESULT WINAPI ScriptTypeComp_BindType(ITypeComp *iface, LPOLESTR szName, ULONG lHashVal,
//         ITypeInfo **ppTInfo, ITypeComp **ppTComp)
// {
//     ScriptTypeInfo *This = ScriptTypeInfo_from_ITypeComp(iface);
//     ITypeInfo *disp_typeinfo;
//     ITypeComp *disp_typecomp;
//     HRESULT hr;
//
//     TRACE("(%p)->(%s %08lx %p %p)\n", This, debugstr_w(szName), lHashVal, ppTInfo, ppTComp);
//
//     if (!szName || !ppTInfo || !ppTComp)
//         return E_INVALIDARG;
//
//     /* Look into the inherited IDispatch */
//     hr = get_dispatch_typeinfo(&disp_typeinfo);
//     if (FAILED(hr)) return hr;
//
//     hr = ITypeInfo_GetTypeComp(disp_typeinfo, &disp_typecomp);
//     if (FAILED(hr)) return hr;
//
//     hr = ITypeComp_BindType(disp_typecomp, szName, lHashVal, ppTInfo, ppTComp);
//     ITypeComp_Release(disp_typecomp);
//     return hr;
// }
//
// static const ITypeCompVtbl ScriptTypeCompVtbl = {
//     ScriptTypeComp_QueryInterface,
//     ScriptTypeComp_AddRef,
//     ScriptTypeComp_Release,
//     ScriptTypeComp_Bind,
//     ScriptTypeComp_BindType
// };
//
// static void jsdisp_free(jsdisp_t *obj)
// {
//     dispex_prop_t *prop;
//
//     list_remove(&obj->entry);
//
//     TRACE("(%p)\n", obj);
//
//     if(obj->has_weak_refs) {
//         struct list *list = &RB_ENTRY_VALUE(rb_get(&obj->ctx->thread_data->weak_refs, obj), struct weak_refs_entry, entry)->list;
//         do {
//             remove_weakmap_entry(LIST_ENTRY!(list->next, struct weakmap_entry, weak_refs_entry));
//         } while(obj->has_weak_refs);
//     }
//
//     for(prop = obj->props; prop < obj->props+obj->prop_cnt; prop++) {
//         switch(prop->type) {
//         case PROP_JSVAL:
//             jsval_release(prop->u.val);
//             break;
//         case PROP_ACCESSOR:
//             if(prop->u.accessor.getter)
//                 jsdisp_release(prop->u.accessor.getter);
//             if(prop->u.accessor.setter)
//                 jsdisp_release(prop->u.accessor.setter);
//             break;
//         default:
//             break;
//         };
//         free(prop->name);
//     }
//     free(obj->props);
//     script_release(obj->ctx);
//     if(obj->prototype)
//         jsdisp_release(obj->prototype);
//
//     if(obj->builtin_info->destructor)
//         obj->builtin_info->destructor(obj);
//     free(obj);
// }
//
// jsdisp_t *jsdisp_addref(jsdisp_t *obj)
// {
//     if(obj->builtin_info->addref)
//         obj->builtin_info->addref(obj);
//     else
//         ++obj->ref;
//     return obj;
// }
//
// ULONG jsdisp_release(jsdisp_t *obj)
// {
//     ULONG ref;
//
//     if(obj->builtin_info->release)
//         return obj->builtin_info->release(obj);
//
//     ref = --obj->ref;
//     if(!ref)
//         jsdisp_free(obj);
//     return ref;
// }
//
// static inline jsdisp_t *impl_from_IWineJSDispatch(IWineJSDispatch *iface)
// {
//     return CONTAINING_RECORD(iface, jsdisp_t, IWineJSDispatch_iface);
// }
//
// static HRESULT WINAPI DispatchEx_QueryInterface(IWineJSDispatch *iface, REFIID riid, void **ppv)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//
//     if(IsEqualGUID(&IID_IUnknown, riid)) {
//         TRACE("(%p)->(IID_IUnknown %p)\n", This, ppv);
//         *ppv = &This->IWineJSDispatch_iface;
//     }else if(IsEqualGUID(&IID_IDispatch, riid)) {
//         TRACE("(%p)->(IID_IDispatch %p)\n", This, ppv);
//         *ppv = &This->IWineJSDispatch_iface;
//     }else if(IsEqualGUID(&IID_IDispatchEx, riid)) {
//         TRACE("(%p)->(IID_IDispatchEx %p)\n", This, ppv);
//         *ppv = &This->IWineJSDispatch_iface;
//     }else if(IsEqualGUID(&IID_IWineJSDispatch, riid)) {
//         TRACE("(%p)->(IID_IWineJSDispatch %p)\n", This, ppv);
//         *ppv = &This->IWineJSDispatch_iface;
//     }else {
//         WARN("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
//         *ppv = NULL;
//         return E_NOINTERFACE;
//     }
//
//     jsdisp_addref(This);
//     return S_OK;
// }
//
// static ULONG WINAPI DispatchEx_AddRef(IWineJSDispatch *iface)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     if(This->builtin_info->addref)
//         return This->builtin_info->addref(This);
//     jsdisp_addref(This);
//     return This->ref;
// }
//
// static ULONG WINAPI DispatchEx_Release(IWineJSDispatch *iface)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     return jsdisp_release(This);
// }
//
// static HRESULT WINAPI DispatchEx_GetTypeInfoCount(IWineJSDispatch *iface, UINT *pctinfo)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//
//     TRACE("(%p)->(%p)\n", This, pctinfo);
//
//     *pctinfo = 1;
//     return S_OK;
// }
//
// static HRESULT WINAPI DispatchEx_GetTypeInfo(IWineJSDispatch *iface, UINT iTInfo, LCID lcid,
//                                               ITypeInfo **ppTInfo)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     dispex_prop_t *prop, *cur, *end, **typevar;
//     UINT num_funcs = 0, num_vars = 0;
//     struct typeinfo_func *typefunc;
//     function_code_t *func_code;
//     ScriptTypeInfo *typeinfo;
//     unsigned pos;
//
//     TRACE("(%p)->(%u %lu %p)\n", This, iTInfo, lcid, ppTInfo);
//
//     if (iTInfo != 0) return DISP_E_BADINDEX;
//
//     for (prop = This->props, end = prop + This->prop_cnt; prop != end; prop++)
//     {
//         if (prop->type != PROP_JSVAL || !(prop->flags & PROPF_ENUMERABLE))
//             continue;
//
//         /* If two identifiers differ only by case, the TypeInfo fails */
//         pos = This->props[get_props_idx(This, prop->hash)].bucket_head;
//         while (pos != ~0)
//         {
//             cur = This->props + pos;
//
//             if (prop->hash == cur->hash && prop != cur &&
//                 cur->type == PROP_JSVAL && (cur->flags & PROPF_ENUMERABLE) &&
//                 !wcsicmp(prop->name, cur->name))
//             {
//                 return TYPE_E_AMBIGUOUSNAME;
//             }
//             pos = cur->bucket_next;
//         }
//
//         if (is_function_prop(prop))
//         {
//             if (Function_get_code(as_jsdisp(get_object(prop->u.val))))
//                 num_funcs++;
//         }
//         else num_vars++;
//     }
//
//     if (!(typeinfo = malloc(sizeof(*typeinfo))))
//         return E_OUTOFMEMORY;
//
//     typeinfo->ITypeInfo_iface.lpVtbl = &ScriptTypeInfoVtbl;
//     typeinfo->ITypeComp_iface.lpVtbl = &ScriptTypeCompVtbl;
//     typeinfo->ref = 1;
//     typeinfo->num_vars = num_vars;
//     typeinfo->num_funcs = num_funcs;
//     typeinfo->jsdisp = This;
//
//     typeinfo->funcs = malloc(sizeof(*typeinfo->funcs) * num_funcs);
//     if (!typeinfo->funcs)
//     {
//         free(typeinfo);
//         return E_OUTOFMEMORY;
//     }
//
//     typeinfo->vars = malloc(sizeof(*typeinfo->vars) * num_vars);
//     if (!typeinfo->vars)
//     {
//         free(typeinfo->funcs);
//         free(typeinfo);
//         return E_OUTOFMEMORY;
//     }
//
//     typefunc = typeinfo->funcs;
//     typevar = typeinfo->vars;
//     for (prop = This->props; prop != end; prop++)
//     {
//         if (prop->type != PROP_JSVAL || !(prop->flags & PROPF_ENUMERABLE))
//             continue;
//
//         if (is_function_prop(prop))
//         {
//             func_code = Function_get_code(as_jsdisp(get_object(prop->u.val)));
//             if (!func_code) continue;
//
//             typefunc->prop = prop;
//             typefunc->code = func_code;
//             typefunc++;
//
//             /* The function may be deleted, so keep a ref */
//             bytecode_addref(func_code->bytecode);
//         }
//         else
//             *typevar++ = prop;
//     }
//
//     /* Keep a ref to the props and their names */
//     jsdisp_addref(This);
//
//     *ppTInfo = &typeinfo->ITypeInfo_iface;
//     return S_OK;
// }
//
// static HRESULT WINAPI DispatchEx_GetIDsOfNames(IWineJSDispatch *iface, REFIID riid,
//                                                 LPOLESTR *rgszNames, UINT cNames, LCID lcid,
//                                                 DISPID *rgDispId)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     UINT i;
//     HRESULT hres;
//
//     TRACE("(%p)->(%s %p %u %lu %p)\n", This, debugstr_guid(riid), rgszNames, cNames,
//           lcid, rgDispId);
//
//     if(cNames == 0)
//         return S_OK;
//
//     hres = jsdisp_get_id(This, rgszNames[0], 0, rgDispId);
//     if(FAILED(hres))
//         return hres;
//
//     /* DISPIDs for parameters don't seem to be supported */
//     if(cNames > 1) {
//         for(i = 1; i < cNames; i++)
//             rgDispId[i] = DISPID_UNKNOWN;
//         hres = DISP_E_UNKNOWNNAME;
//     }
//
//     return hres;
// }
//
// static HRESULT WINAPI DispatchEx_Invoke(IWineJSDispatch *iface, DISPID dispIdMember,
//                                         REFIID riid, LCID lcid, WORD wFlags, DISPPARAMS *pDispParams,
//                             VARIANT *pVarResult, EXCEPINFO *pExcepInfo, UINT *puArgErr)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//
//     TRACE("(%p)->(%ld %s %ld %d %p %p %p %p)\n", This, dispIdMember, debugstr_guid(riid),
//           lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
//
//     return IDispatchEx_InvokeEx(to_dispex(This), dispIdMember, lcid, wFlags,
//             pDispParams, pVarResult, pExcepInfo, NULL);
// }
//
// static HRESULT WINAPI DispatchEx_GetDispID(IWineJSDispatch *iface, BSTR bstrName, DWORD grfdex, DISPID *pid)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//
//     TRACE("(%p)->(%s %lx %p)\n", This, debugstr_w(bstrName), grfdex, pid);
//
//     if(grfdex & ~(fdexNameCaseSensitive|fdexNameCaseInsensitive|fdexNameEnsure|fdexNameImplicit|FDEX_VERSION_MASK)) {
//         FIXME("Unsupported grfdex %lx\n", grfdex);
//         return E_NOTIMPL;
//     }
//
//     return jsdisp_get_id(This, bstrName, grfdex, pid);
// }
//
// static HRESULT WINAPI DispatchEx_InvokeEx(IWineJSDispatch *iface, DISPID id, LCID lcid, WORD wFlags, DISPPARAMS *pdp,
//         VARIANT *pvarRes, EXCEPINFO *pei, IServiceProvider *pspCaller)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     IServiceProvider *prev_caller;
//     dispex_prop_t *prop;
//     jsexcept_t ei;
//     HRESULT hres;
//
//     TRACE("(%p)->(%lx %lx %x %p %p %p %p)\n", This, id, lcid, wFlags, pdp, pvarRes, pei, pspCaller);
//
//     if(pvarRes)
//         V_VT(pvarRes) = VT_EMPTY;
//
//     prop = get_prop(This, id);
//     if(!prop && id != DISPID_VALUE) {
//         TRACE("invalid id\n");
//         return DISP_E_MEMBERNOTFOUND;
//     }
//
//     enter_script(This->ctx, &ei);
//
//     prev_caller = This->ctx->jscaller->caller;
//     This->ctx->jscaller->caller = pspCaller;
//     if(pspCaller)
//         IServiceProvider_AddRef(pspCaller);
//
//     switch(wFlags) {
//     case DISPATCH_METHOD|DISPATCH_PROPERTYGET:
//         wFlags = DISPATCH_METHOD;
//         /* fall through */
//     case DISPATCH_METHOD:
//     case DISPATCH_CONSTRUCT: {
//         jsval_t *argv, buf[6], r;
//         IDispatch *passed_this;
//         unsigned argc;
//
//         hres = convert_params(This->ctx, pdp, buf, &argc, &argv);
//         if(FAILED(hres))
//             break;
//
//         passed_this = get_this(pdp);
//         if(prop)
//             hres = invoke_prop_func(This, passed_this, prop, wFlags, argc, argv, pvarRes ? &r : NULL, pspCaller);
//         else
//             hres = jsdisp_call_value(This, passed_this ? jsval_disp(passed_this) : jsval_undefined(), wFlags, argc, argv, pvarRes ? &r : NULL);
//
//         while(argc--)
//             jsval_release(argv[argc]);
//         if(argv != buf)
//             free(argv);
//         if(SUCCEEDED(hres) && pvarRes) {
//             hres = jsval_to_variant(r, pvarRes);
//             jsval_release(r);
//         }
//         break;
//     }
//     case DISPATCH_PROPERTYGET: {
//         jsval_t r;
//
//         if(prop)
//             hres = prop_get(This, to_disp(This), prop, &r);
//         else {
//             hres = to_primitive(This->ctx, jsval_obj(This), &r, NO_HINT);
//             if(hres == JS_E_TO_PRIMITIVE)
//                 hres = DISP_E_MEMBERNOTFOUND;
//         }
//
//         if(SUCCEEDED(hres)) {
//             hres = jsval_to_variant(r, pvarRes);
//             jsval_release(r);
//         }
//         break;
//     }
//     case DISPATCH_PROPERTYPUTREF | DISPATCH_PROPERTYPUT:
//     case DISPATCH_PROPERTYPUTREF:
//     case DISPATCH_PROPERTYPUT: {
//         jsval_t val;
//         DWORD i;
//
//         if(!prop) {
//             hres = DISP_E_MEMBERNOTFOUND;
//             break;
//         }
//
//         for(i=0; i < pdp->cNamedArgs; i++) {
//             if(pdp->rgdispidNamedArgs[i] == DISPID_PROPERTYPUT)
//                 break;
//         }
//
//         if(i == pdp->cNamedArgs) {
//             TRACE("no value to set\n");
//             hres = DISP_E_PARAMNOTOPTIONAL;
//             break;
//         }
//
//         hres = variant_to_jsval(This->ctx, pdp->rgvarg+i, &val);
//         if(FAILED(hres))
//             break;
//
//         hres = prop_put(This, prop, val);
//         jsval_release(val);
//         break;
//     }
//     default:
//         FIXME("Unimplemented flags %x\n", wFlags);
//         hres = E_INVALIDARG;
//         break;
//     }
//
//     This->ctx->jscaller->caller = prev_caller;
//     if(pspCaller)
//         IServiceProvider_Release(pspCaller);
//     return leave_script(This->ctx, hres);
// }
//
// static HRESULT delete_prop(jsdisp_t *obj, dispex_prop_t *prop, BOOL *ret)
// {
//     if(prop->type == PROP_PROTREF || prop->type == PROP_DELETED) {
//         *ret = TRUE;
//         return S_OK;
//     }
//
//     if(!(prop->flags & PROPF_CONFIGURABLE)) {
//         *ret = FALSE;
//         return S_OK;
//     }
//
//     *ret = TRUE;
//
//     switch(prop->type) {
//     case PROP_JSVAL:
//         jsval_release(prop->u.val);
//         break;
//     case PROP_ACCESSOR:
//         if(prop->u.accessor.getter)
//             jsdisp_release(prop->u.accessor.getter);
//         if(prop->u.accessor.setter)
//             jsdisp_release(prop->u.accessor.setter);
//         break;
//     case PROP_EXTERN:
//         if(obj->builtin_info->prop_delete) {
//             HRESULT hres;
//             hres = obj->builtin_info->prop_delete(obj, prop->u.id);
//             if(FAILED(hres))
//                 return hres;
//         }
//         break;
//     default:
//         break;
//     }
//     prop->type = PROP_DELETED;
//     return S_OK;
// }
//
// static HRESULT WINAPI DispatchEx_DeleteMemberByName(IWineJSDispatch *iface, BSTR bstrName, DWORD grfdex)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     dispex_prop_t *prop;
//     BOOL b;
//     HRESULT hres;
//
//     TRACE("(%p)->(%s %lx)\n", This, debugstr_w(bstrName), grfdex);
//
//     if(grfdex & ~(fdexNameCaseSensitive|fdexNameCaseInsensitive|fdexNameEnsure|fdexNameImplicit|FDEX_VERSION_MASK))
//         FIXME("Unsupported grfdex %lx\n", grfdex);
//
//     hres = find_prop_name(This, string_hash(bstrName), bstrName, grfdex & fdexNameCaseInsensitive, NULL, &prop);
//     if(FAILED(hres))
//         return hres;
//     if(!prop) {
//         TRACE("not found\n");
//         return S_OK;
//     }
//
//     return delete_prop(This, prop, &b);
// }
//
// static HRESULT WINAPI DispatchEx_DeleteMemberByDispID(IWineJSDispatch *iface, DISPID id)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     dispex_prop_t *prop;
//     BOOL b;
//
//     TRACE("(%p)->(%lx)\n", This, id);
//
//     prop = get_prop(This, id);
//     if(!prop) {
//         WARN("invalid id\n");
//         return DISP_E_MEMBERNOTFOUND;
//     }
//
//     return delete_prop(This, prop, &b);
// }
//
// static HRESULT WINAPI DispatchEx_GetMemberProperties(IWineJSDispatch *iface, DISPID id, DWORD grfdexFetch, DWORD *pgrfdex)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     dispex_prop_t *prop;
//
//     TRACE("(%p)->(%lx %lx %p)\n", This, id, grfdexFetch, pgrfdex);
//
//     prop = get_prop(This, id);
//     if(!prop)
//         return DISP_E_MEMBERNOTFOUND;
//     *pgrfdex = 0;
//
//     if(grfdexFetch) {
//         FIXME("unimplemented flags %08lx\n", grfdexFetch);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static HRESULT WINAPI DispatchEx_GetMemberName(IWineJSDispatch *iface, DISPID id, BSTR *pbstrName)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     dispex_prop_t *prop;
//
//     TRACE("(%p)->(%lx %p)\n", This, id, pbstrName);
//
//     prop = get_prop(This, id);
//     if(!prop)
//         return DISP_E_MEMBERNOTFOUND;
//
//     *pbstrName = SysAllocString(prop->name);
//     if(!*pbstrName)
//         return E_OUTOFMEMORY;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI DispatchEx_GetNextDispID(IWineJSDispatch *iface, DWORD grfdex, DISPID id, DISPID *pid)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     HRESULT hres = S_FALSE;
//
//     TRACE("(%p)->(%lx %lx %p)\n", This, grfdex, id, pid);
//
//     if(id != DISPID_VALUE)
//         hres = jsdisp_next_prop(This, id, JSDISP_ENUM_ALL, pid);
//     if(hres == S_FALSE)
//         *pid = DISPID_STARTENUM;
//     return hres;
// }
//
// static HRESULT WINAPI DispatchEx_GetNameSpaceParent(IWineJSDispatch *iface, IUnknown **ppunk)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     FIXME("(%p)->(%p)\n", This, ppunk);
//     return E_NOTIMPL;
// }
//
// static void WINAPI WineJSDispatch_Free(IWineJSDispatch *iface)
// {
//    jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//    jsdisp_free(This);
// }
//
// static HRESULT WINAPI WineJSDispatch_GetPropertyFlags(IWineJSDispatch *iface, DISPID id, UINT32 *ret)
// {
//     jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//     dispex_prop_t *prop = get_prop(This, id);
//
//     if(!prop || prop->type == PROP_DELETED || prop->type == PROP_PROTREF)
//         return DISP_E_MEMBERNOTFOUND;
//
//     *ret = prop->flags & PROPF_PUBLIC_MASK;
//     return S_OK;
// }
//
// static HRESULT WINAPI WineJSDispatch_GetScriptGlobal(IWineJSDispatch *iface, IWineJSDispatchHost **ret)
// {
//    jsdisp_t *This = impl_from_IWineJSDispatch(iface);
//    IDispatch *disp;
//
//    if(!This->ctx->site)
//        return E_UNEXPECTED;
//
//    if(!(disp = lookup_global_host(This->ctx)))
//        return E_NOINTERFACE;
//
//    *ret = get_host_dispatch(disp);
//    return S_OK;
// }
//
// static IWineJSDispatchVtbl DispatchExVtbl = {
//     DispatchEx_QueryInterface,
//     DispatchEx_AddRef,
//     DispatchEx_Release,
//     DispatchEx_GetTypeInfoCount,
//     DispatchEx_GetTypeInfo,
//     DispatchEx_GetIDsOfNames,
//     DispatchEx_Invoke,
//     DispatchEx_GetDispID,
//     DispatchEx_InvokeEx,
//     DispatchEx_DeleteMemberByName,
//     DispatchEx_DeleteMemberByDispID,
//     DispatchEx_GetMemberProperties,
//     DispatchEx_GetMemberName,
//     DispatchEx_GetNextDispID,
//     DispatchEx_GetNameSpaceParent,
//     WineJSDispatch_Free,
//     WineJSDispatch_GetPropertyFlags,
//     WineJSDispatch_GetScriptGlobal,
// };
//
// jsdisp_t *as_jsdisp(IDispatch *disp)
// {
//     assert(disp->lpVtbl == (IDispatchVtbl*)&DispatchExVtbl);
//     return impl_from_IWineJSDispatch((IWineJSDispatch*)disp);
// }
//
// jsdisp_t *to_jsdisp(IDispatch *disp)
// {
//     if(disp->lpVtbl != (IDispatchVtbl*)&DispatchExVtbl)
//         return NULL;
//     return impl_from_IWineJSDispatch((IWineJSDispatch*)disp);
// }
//
// HRESULT init_dispex(jsdisp_t *dispex, script_ctx_t *ctx, const builtin_info_t *builtin_info, jsdisp_t *prototype)
// {
//     unsigned i;
//
//     /* FIXME: Use better heuristics to decide when to run the GC */
//     if(GetTickCount() - ctx->thread_data->gc_last_tick > 30000)
//         gc_run(ctx);
//
//     TRACE("%p (%p)\n", dispex, prototype);
//
//     dispex->IWineJSDispatch_iface.lpVtbl = &DispatchExVtbl;
//     dispex->ref = 1;
//     dispex->builtin_info = builtin_info;
//     dispex->extensible = TRUE;
//     dispex->is_constructor = builtin_info->class == JSCLASS_FUNCTION;
//     dispex->prop_cnt = 0;
//
//     dispex->props = calloc(1, sizeof(dispex_prop_t)*(dispex->buf_size=4));
//     if(!dispex->props)
//         return E_OUTOFMEMORY;
//
//     for(i = 0; i < dispex->buf_size; i++) {
//         dispex->props[i].bucket_head = ~0;
//         dispex->props[i].bucket_next = ~0;
//     }
//
//     dispex->prototype = prototype;
//     if(prototype)
//         jsdisp_addref(prototype);
//
//     script_addref(ctx);
//     dispex->ctx = ctx;
//
//     list_add_tail(&ctx->thread_data->objects, &dispex->entry);
//     return S_OK;
// }
//
// static const builtin_info_t dispex_info = { .class = JSCLASS_NONE };
//
// HRESULT create_dispex(script_ctx_t *ctx, const builtin_info_t *builtin_info, jsdisp_t *prototype, jsdisp_t **dispex)
// {
//     jsdisp_t *ret;
//     HRESULT hres;
//
//     ret = calloc(1, sizeof(jsdisp_t));
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     hres = init_dispex(ret, ctx, builtin_info ? builtin_info : &dispex_info, prototype);
//     if(FAILED(hres)) {
//         free(ret);
//         return hres;
//     }
//
//     *dispex = ret;
//     return S_OK;
// }
//
// HRESULT init_dispex_from_constr(jsdisp_t *dispex, script_ctx_t *ctx, const builtin_info_t *builtin_info, jsdisp_t *constr)
// {
//     jsdisp_t *prot = NULL;
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     hres = find_prop_name_prot(constr, string_hash(L"prototype"), L"prototype", FALSE, NULL, &prop);
//     if(SUCCEEDED(hres) && prop && prop->type!=PROP_DELETED) {
//         jsval_t val;
//
//         hres = prop_get(constr, to_disp(constr), prop, &val);
//         if(FAILED(hres)) {
//             ERR("Could not get prototype\n");
//             return hres;
//         }
//
//         if(is_object_instance(val))
//             prot = iface_to_jsdisp(get_object(val));
//         else
//             prot = jsdisp_addref(ctx->object_prototype);
//
//         jsval_release(val);
//     }
//
//     hres = init_dispex(dispex, ctx, builtin_info, prot);
//
//     if(prot)
//         jsdisp_release(prot);
//     return hres;
// }
//
// jsdisp_t *iface_to_jsdisp(IDispatch *iface)
// {
//     return iface->lpVtbl == (const IDispatchVtbl*)&DispatchExVtbl
//         ? jsdisp_addref( impl_from_IWineJSDispatch((IWineJSDispatch*)iface))
//         : NULL;
// }
//
// HRESULT jsdisp_get_id(jsdisp_t *jsdisp, const WCHAR *name, DWORD flags, DISPID *id)
// {
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     if(jsdisp->extensible && (flags & fdexNameEnsure))
//         hres = ensure_prop_name(jsdisp, name, PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                 flags & fdexNameCaseInsensitive, &prop);
//     else
//         hres = find_prop_name_prot(jsdisp, string_hash(name), name, flags & fdexNameCaseInsensitive, NULL, &prop);
//     if(FAILED(hres))
//         return hres;
//
//     if(prop && prop->type!=PROP_DELETED) {
//         *id = prop_to_id(jsdisp, prop);
//         return S_OK;
//     }
//
//     TRACE("not found %s\n", debugstr_w(name));
//     *id = DISPID_UNKNOWN;
//     return DISP_E_UNKNOWNNAME;
// }
//
// HRESULT jsdisp_get_idx_id(jsdisp_t *jsdisp, DWORD idx, DISPID *id)
// {
//     WCHAR name[11];
//
//     swprintf(name, ARRAY_SIZE(name), L"%u", idx);
//     return jsdisp_get_id(jsdisp, name, 0, id);
// }
//
// HRESULT jsdisp_call_value(jsdisp_t *jsfunc, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//
//     assert(!(flags & ~(DISPATCH_METHOD|DISPATCH_CONSTRUCT|DISPATCH_JSCRIPT_INTERNAL_MASK)));
//
//     if(is_class(jsfunc, JSCLASS_FUNCTION)) {
//         hres = Function_invoke(jsfunc, vthis, flags, argc, argv, r);
//     }else {
//         if(!jsfunc->builtin_info->call) {
//             WARN("Not a function\n");
//             return JS_E_FUNCTION_EXPECTED;
//         }
//
//         if(jsfunc->ctx->state == SCRIPTSTATE_UNINITIALIZED || jsfunc->ctx->state == SCRIPTSTATE_CLOSED)
//             return E_UNEXPECTED;
//
//         flags &= ~DISPATCH_JSCRIPT_INTERNAL_MASK;
//         hres = jsfunc->builtin_info->call(jsfunc->ctx, vthis, flags, argc, argv, r);
//     }
//     return hres;
// }
//
// HRESULT jsdisp_call(jsdisp_t *disp, DISPID id, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     dispex_prop_t *prop;
//
//     prop = get_prop(disp, id);
//     if(!prop)
//         return DISP_E_MEMBERNOTFOUND;
//
//     return invoke_prop_func(disp, to_disp(disp), prop, flags, argc, argv, r, &disp->ctx->jscaller->IServiceProvider_iface);
// }
//
// HRESULT jsdisp_call_name(jsdisp_t *disp, const WCHAR *name, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     hres = find_prop_name_prot(disp, string_hash(name), name, FALSE, NULL, &prop);
//     if(FAILED(hres))
//         return hres;
//
//     if(!prop || prop->type == PROP_DELETED)
//         return JS_E_INVALID_PROPERTY;
//
//     return invoke_prop_func(disp, to_disp(disp), prop, flags, argc, argv, r, &disp->ctx->jscaller->IServiceProvider_iface);
// }
//
// static HRESULT disp_invoke(script_ctx_t *ctx, IDispatch *disp, DISPID id, WORD flags, DISPPARAMS *params, VARIANT *r,
//         IServiceProvider *caller)
// {
//     IDispatchEx *dispex;
//     EXCEPINFO ei;
//     HRESULT hres;
//
//     memset(&ei, 0, sizeof(ei));
//     hres = IDispatch_QueryInterface(disp, &IID_IDispatchEx, (void**)&dispex);
//     if(SUCCEEDED(hres)) {
//         hres = IDispatchEx_InvokeEx(dispex, id, ctx->lcid, flags, params, r, &ei, caller);
//         IDispatchEx_Release(dispex);
//     }else {
//         UINT err = 0;
//
//         if(flags == DISPATCH_CONSTRUCT) {
//             WARN("IDispatch cannot be constructor\n");
//             return DISP_E_MEMBERNOTFOUND;
//         }
//
//         if(params->cNamedArgs == 1 && params->rgdispidNamedArgs[0] == DISPID_THIS) {
//             params->cNamedArgs = 0;
//             params->rgdispidNamedArgs = NULL;
//             params->cArgs--;
//             params->rgvarg++;
//         }
//
//         TRACE("using IDispatch\n");
//         hres = IDispatch_Invoke(disp, id, &IID_NULL, ctx->lcid, flags, params, r, &ei, &err);
//     }
//
//     if(hres == DISP_E_EXCEPTION)
//         handle_dispatch_exception(ctx, &ei);
//     return hres;
// }
//
// HRESULT disp_call(script_ctx_t *ctx, IDispatch *disp, DISPID id, WORD flags, unsigned argc, jsval_t *argv, jsval_t *ret)
// {
//     VARIANT buf[6], retv;
//     jsdisp_t *jsdisp;
//     DISPPARAMS dp;
//     unsigned i;
//     HRESULT hres;
//
//     jsdisp = iface_to_jsdisp(disp);
//     if(jsdisp && jsdisp->ctx == ctx) {
//         if(flags & DISPATCH_PROPERTYPUT) {
//             FIXME("disp_call(propput) on builtin object\n");
//             jsdisp_release(jsdisp);
//             return E_FAIL;
//         }
//
//         if(ctx != jsdisp->ctx)
//             flags &= ~DISPATCH_JSCRIPT_INTERNAL_MASK;
//         hres = jsdisp_call(jsdisp, id, flags, argc, argv, ret);
//         jsdisp_release(jsdisp);
//         return hres;
//     }
//     if(jsdisp)
//         jsdisp_release(jsdisp);
//
//     flags &= ~DISPATCH_JSCRIPT_INTERNAL_MASK;
//     if(ret && argc)
//         flags |= DISPATCH_PROPERTYGET;
//
//     dp.cArgs = argc;
//
//     if(flags & DISPATCH_PROPERTYPUT) {
//         static DISPID propput_dispid = DISPID_PROPERTYPUT;
//
//         dp.cNamedArgs = 1;
//         dp.rgdispidNamedArgs = &propput_dispid;
//     }else {
//         dp.cNamedArgs = 0;
//         dp.rgdispidNamedArgs = NULL;
//     }
//
//     if(dp.cArgs > ARRAY_SIZE(buf)) {
//         dp.rgvarg = malloc(argc * sizeof(VARIANT));
//         if(!dp.rgvarg)
//             return E_OUTOFMEMORY;
//     }else {
//         dp.rgvarg = buf;
//     }
//
//     for(i=0; i<argc; i++) {
//         hres = jsval_to_variant(argv[i], dp.rgvarg+argc-i-1);
//         if(FAILED(hres)) {
//             while(i--)
//                 VariantClear(dp.rgvarg+argc-i-1);
//             if(dp.rgvarg != buf)
//                 free(dp.rgvarg);
//             return hres;
//         }
//     }
//
//     V_VT(&retv) = VT_EMPTY;
//     hres = disp_invoke(ctx, disp, id, flags, &dp, ret ? &retv : NULL, &ctx->jscaller->IServiceProvider_iface);
//
//     for(i=0; i<argc; i++)
//         VariantClear(dp.rgvarg+argc-i-1);
//     if(dp.rgvarg != buf)
//         free(dp.rgvarg);
//
//     if(SUCCEEDED(hres) && ret)
//         hres = variant_to_jsval(ctx, &retv, ret);
//     VariantClear(&retv);
//     return hres;
// }
//
// HRESULT disp_call_name(script_ctx_t *ctx, IDispatch *disp, const WCHAR *name, WORD flags, unsigned argc, jsval_t *argv, jsval_t *ret)
// {
//     IDispatchEx *dispex;
//     jsdisp_t *jsdisp;
//     HRESULT hres;
//     DISPID id;
//     BSTR bstr;
//
//     if((jsdisp = to_jsdisp(disp)) && jsdisp->ctx == ctx)
//         return jsdisp_call_name(jsdisp, name, flags, argc, argv, ret);
//
//     if(!(bstr = SysAllocString(name)))
//         return E_OUTOFMEMORY;
//     hres = IDispatch_QueryInterface(disp, &IID_IDispatchEx, (void**)&dispex);
//     if(SUCCEEDED(hres) && dispex) {
//         hres = IDispatchEx_GetDispID(dispex, bstr, make_grfdex(ctx, fdexNameCaseSensitive), &id);
//         IDispatchEx_Release(dispex);
//     }else {
//         hres = IDispatch_GetIDsOfNames(disp, &IID_NULL, &bstr, 1, 0, &id);
//     }
//     SysFreeString(bstr);
//     if(FAILED(hres))
//         return hres;
//
//     return disp_call(ctx, disp, id, flags, argc, argv, ret);
// }
//
// HRESULT disp_call_value_with_caller(script_ctx_t *ctx, IDispatch *disp, jsval_t vthis, WORD flags, unsigned argc,
//         jsval_t *argv, jsval_t *r, IServiceProvider *caller)
// {
//     VARIANT buf[6], retv, *args = buf;
//     IDispatch *jsthis;
//     jsdisp_t *jsdisp;
//     DISPPARAMS dp;
//     unsigned i;
//     HRESULT hres = S_OK;
//
//     static DISPID this_id = DISPID_THIS;
//
//     assert(!(flags & ~(DISPATCH_METHOD|DISPATCH_CONSTRUCT|DISPATCH_JSCRIPT_INTERNAL_MASK)));
//
//     jsdisp = iface_to_jsdisp(disp);
//     if(jsdisp && jsdisp->ctx == ctx) {
//         hres = jsdisp_call_value(jsdisp, vthis, flags, argc, argv, r);
//         jsdisp_release(jsdisp);
//         return hres;
//     }
//     if(jsdisp)
//         jsdisp_release(jsdisp);
//
//     if(is_object_instance(vthis) && (ctx->version < SCRIPTLANGUAGEVERSION_ES5 ||
//        ((jsdisp = to_jsdisp(get_object(vthis))) && is_class(jsdisp, JSCLASS_OBJECT))))
//         jsthis = get_object(vthis);
//     else
//         jsthis = NULL;
//
//     flags &= ~DISPATCH_JSCRIPT_INTERNAL_MASK;
//     if(r && argc && flags == DISPATCH_METHOD)
//         flags |= DISPATCH_PROPERTYGET;
//
//     if(jsthis) {
//         dp.cArgs = argc + 1;
//         dp.cNamedArgs = 1;
//         dp.rgdispidNamedArgs = &this_id;
//     }else {
//         dp.cArgs = argc;
//         dp.cNamedArgs = 0;
//         dp.rgdispidNamedArgs = NULL;
//     }
//
//     if(dp.cArgs > ARRAY_SIZE(buf) && !(args = malloc(dp.cArgs * sizeof(VARIANT))))
//         return E_OUTOFMEMORY;
//     dp.rgvarg = args;
//
//     if(jsthis) {
//         V_VT(dp.rgvarg) = VT_DISPATCH;
//         V_DISPATCH(dp.rgvarg) = jsthis;
//     }
//
//     for(i=0; SUCCEEDED(hres) && i < argc; i++)
//         hres = jsval_to_variant(argv[i], dp.rgvarg+dp.cArgs-i-1);
//
//     if(SUCCEEDED(hres)) {
//         V_VT(&retv) = VT_EMPTY;
//         hres = disp_invoke(ctx, disp, DISPID_VALUE, flags, &dp, r ? &retv : NULL, caller);
//     }
//
//     for(i = 0; i < argc; i++)
//         VariantClear(dp.rgvarg + dp.cArgs - i - 1);
//     if(args != buf)
//         free(args);
//
//     if(FAILED(hres))
//         return hres;
//     if(!r)
//         return S_OK;
//
//     hres = variant_to_jsval(ctx, &retv, r);
//     VariantClear(&retv);
//     return hres;
// }
//
// HRESULT jsdisp_propput(jsdisp_t *obj, const WCHAR *name, DWORD flags, BOOL throw, jsval_t val)
// {
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     if(obj->extensible)
//         hres = ensure_prop_name(obj, name, flags, FALSE, &prop);
//     else
//         hres = find_prop_name(obj, string_hash(name), name, FALSE, NULL, &prop);
//     if(FAILED(hres))
//         return hres;
//     if(!prop || (prop->type == PROP_DELETED && !obj->extensible))
//         return throw ? JS_E_INVALID_ACTION : S_OK;
//
//     return prop_put(obj, prop, val);
// }
//
// HRESULT jsdisp_propput_name(jsdisp_t *obj, const WCHAR *name, jsval_t val)
// {
//     return jsdisp_propput(obj, name, PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE, FALSE, val);
// }
//
// HRESULT jsdisp_propput_idx(jsdisp_t *obj, DWORD idx, jsval_t val)
// {
//     WCHAR buf[12];
//
//     swprintf(buf, ARRAY_SIZE(buf), L"%d", idx);
//     return jsdisp_propput(obj, buf, PROPF_ENUMERABLE | PROPF_CONFIGURABLE | PROPF_WRITABLE, TRUE, val);
// }
//
// HRESULT disp_propput(script_ctx_t *ctx, IDispatch *disp, DISPID id, jsval_t val)
// {
//     jsdisp_t *jsdisp;
//     HRESULT hres;
//
//     jsdisp = iface_to_jsdisp(disp);
//     if(jsdisp && jsdisp->ctx == ctx) {
//         dispex_prop_t *prop;
//
//         prop = get_prop(jsdisp, id);
//         if(prop)
//             hres = prop_put(jsdisp, prop, val);
//         else
//             hres = DISP_E_MEMBERNOTFOUND;
//
//         jsdisp_release(jsdisp);
//     }else {
//         DISPID dispid = DISPID_PROPERTYPUT;
//         DWORD flags = DISPATCH_PROPERTYPUT;
//         VARIANT var;
//         DISPPARAMS dp  = {&var, &dispid, 1, 1};
//
//         if(jsdisp)
//             jsdisp_release(jsdisp);
//         hres = jsval_to_variant(val, &var);
//         if(FAILED(hres))
//             return hres;
//
//         if(V_VT(&var) == VT_DISPATCH)
//             flags |= DISPATCH_PROPERTYPUTREF;
//
//         hres = disp_invoke(ctx, disp, id, flags, &dp, NULL, &ctx->jscaller->IServiceProvider_iface);
//         VariantClear(&var);
//     }
//
//     return hres;
// }
//
// HRESULT disp_propput_name(script_ctx_t *ctx, IDispatch *disp, const WCHAR *name, jsval_t val)
// {
//     jsdisp_t *jsdisp;
//     HRESULT hres;
//
//     jsdisp = iface_to_jsdisp(disp);
//     if(!jsdisp || jsdisp->ctx != ctx) {
//         IDispatchEx *dispex;
//         BSTR str;
//         DISPID id;
//
//         if(jsdisp)
//             jsdisp_release(jsdisp);
//         if(!(str = SysAllocString(name)))
//             return E_OUTOFMEMORY;
//
//         hres = IDispatch_QueryInterface(disp, &IID_IDispatchEx, (void**)&dispex);
//         if(SUCCEEDED(hres)) {
//             hres = IDispatchEx_GetDispID(dispex, str, make_grfdex(ctx, fdexNameEnsure|fdexNameCaseSensitive), &id);
//             IDispatchEx_Release(dispex);
//         }else {
//             TRACE("using IDispatch\n");
//             hres = IDispatch_GetIDsOfNames(disp, &IID_NULL, &str, 1, 0, &id);
//         }
//         SysFreeString(str);
//         if(FAILED(hres))
//             return hres;
//
//         return disp_propput(ctx, disp, id, val);
//     }
//
//     hres = jsdisp_propput_name(jsdisp, name, val);
//     jsdisp_release(jsdisp);
//     return hres;
// }
//
// HRESULT jsdisp_propget_name(jsdisp_t *obj, const WCHAR *name, jsval_t *val)
// {
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     hres = find_prop_name_prot(obj, string_hash(name), name, FALSE, NULL, &prop);
//     if(FAILED(hres))
//         return hres;
//
//     if(!prop || prop->type==PROP_DELETED) {
//         *val = jsval_undefined();
//         return S_OK;
//     }
//
//     return prop_get(obj, to_disp(obj), prop, val);
// }
//
// HRESULT jsdisp_get_idx(jsdisp_t *obj, DWORD idx, jsval_t *r)
// {
//     WCHAR name[12];
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     swprintf(name, ARRAY_SIZE(name), L"%d", idx);
//
//     hres = find_prop_name_prot(obj, string_hash(name), name, FALSE, NULL, &prop);
//     if(FAILED(hres))
//         return hres;
//
//     if(!prop || prop->type==PROP_DELETED) {
//         *r = jsval_undefined();
//         return DISP_E_UNKNOWNNAME;
//     }
//
//     return prop_get(obj, to_disp(obj), prop, r);
// }
//
// HRESULT jsdisp_propget(jsdisp_t *jsdisp, DISPID id, jsval_t *val)
// {
//     dispex_prop_t *prop;
//
//     prop = get_prop(jsdisp, id);
//     if(!prop)
//         return DISP_E_MEMBERNOTFOUND;
//
//     return prop_get(jsdisp, to_disp(jsdisp), prop, val);
// }
//
// HRESULT disp_propget(script_ctx_t *ctx, IDispatch *disp, DISPID id, jsval_t *val)
// {
//     DISPPARAMS dp  = {NULL,NULL,0,0};
//     jsdisp_t *jsdisp;
//     VARIANT var;
//     HRESULT hres;
//
//     jsdisp = iface_to_jsdisp(disp);
//     if(jsdisp && jsdisp->ctx == ctx) {
//         hres = jsdisp_propget(jsdisp, id, val);
//         jsdisp_release(jsdisp);
//         return hres;
//     }
//     if(jsdisp)
//         jsdisp_release(jsdisp);
//
//     V_VT(&var) = VT_EMPTY;
//     hres = disp_invoke(ctx, disp, id, INVOKE_PROPERTYGET, &dp, &var, &ctx->jscaller->IServiceProvider_iface);
//     if(SUCCEEDED(hres)) {
//         hres = variant_to_jsval(ctx, &var, val);
//         VariantClear(&var);
//     }
//     return hres;
// }
//
// HRESULT jsdisp_delete_idx(jsdisp_t *obj, DWORD idx)
// {
//     WCHAR buf[12];
//     dispex_prop_t *prop;
//     BOOL b;
//     HRESULT hres;
//
//     swprintf(buf, ARRAY_SIZE(buf), L"%d", idx);
//
//     hres = find_prop_name(obj, string_hash(buf), buf, FALSE, NULL, &prop);
//     if(FAILED(hres) || !prop)
//         return hres;
//
//     hres = delete_prop(obj, prop, &b);
//     if(FAILED(hres))
//         return hres;
//     return b ? S_OK : JS_E_INVALID_ACTION;
// }
//
// HRESULT disp_delete(IDispatch *disp, DISPID id, BOOL *ret)
// {
//     IDispatchEx *dispex;
//     jsdisp_t *jsdisp;
//     HRESULT hres;
//
//     jsdisp = iface_to_jsdisp(disp);
//     if(jsdisp) {
//         dispex_prop_t *prop;
//
//         prop = get_prop(jsdisp, id);
//         if(prop)
//             hres = delete_prop(jsdisp, prop, ret);
//         else
//             hres = DISP_E_MEMBERNOTFOUND;
//
//         jsdisp_release(jsdisp);
//         return hres;
//     }
//
//     hres = IDispatch_QueryInterface(disp, &IID_IDispatchEx, (void**)&dispex);
//     if(FAILED(hres)) {
//         *ret = FALSE;
//         return S_OK;
//     }
//
//     hres = IDispatchEx_DeleteMemberByDispID(dispex, id);
//     IDispatchEx_Release(dispex);
//     if(FAILED(hres))
//         return hres;
//
//     *ret = hres == S_OK;
//     return S_OK;
// }
//
// HRESULT jsdisp_next_prop(jsdisp_t *obj, DISPID id, enum jsdisp_enum_type enum_type, DISPID *ret)
// {
//     dispex_prop_t *iter;
//     DWORD idx = id;
//     HRESULT hres;
//
//     if(id == DISPID_STARTENUM || idx >= obj->prop_cnt) {
//         hres = (enum_type == JSDISP_ENUM_ALL) ? fill_protrefs(obj) : fill_props(obj);
//         if(FAILED(hres))
//             return hres;
//         if(id == DISPID_STARTENUM)
//             idx = 0;
//         if(idx >= obj->prop_cnt)
//             return S_FALSE;
//     }
//
//     for(iter = &obj->props[idx]; iter < obj->props + obj->prop_cnt; iter++) {
//         if(iter->type == PROP_EXTERN) {
//             dispex_prop_t *prop;
//             hres = find_external_prop(obj, iter->name, FALSE, iter, &prop);
//             if(FAILED(hres) || prop != iter)
//                 iter->type = PROP_DELETED;
//         }
//         if(iter->type == PROP_DELETED)
//             continue;
//         if(enum_type != JSDISP_ENUM_ALL && iter->type == PROP_PROTREF)
//             continue;
//         if(enum_type != JSDISP_ENUM_OWN && !(get_flags(obj, iter) & PROPF_ENUMERABLE))
//             continue;
//         *ret = prop_to_id(obj, iter);
//         return S_OK;
//     }
//
//     if(obj->ctx->html_mode)
//         return jsdisp_next_prop(obj, prop_to_id(obj, iter - 1), enum_type, ret);
//
//     return S_FALSE;
// }
//
// HRESULT disp_delete_name(script_ctx_t *ctx, IDispatch *disp, jsstr_t *name, BOOL *ret)
// {
//     IDispatchEx *dispex;
//     jsdisp_t *jsdisp;
//     BSTR bstr;
//     HRESULT hres;
//
//     jsdisp = iface_to_jsdisp(disp);
//     if(jsdisp) {
//         dispex_prop_t *prop;
//         const WCHAR *ptr;
//
//         ptr = jsstr_flatten(name);
//         if(!ptr) {
//             jsdisp_release(jsdisp);
//             return E_OUTOFMEMORY;
//         }
//
//         hres = find_prop_name(jsdisp, string_hash(ptr), ptr, FALSE, NULL, &prop);
//         if(prop) {
//             hres = delete_prop(jsdisp, prop, ret);
//         }else {
//             *ret = TRUE;
//             hres = S_OK;
//         }
//
//         jsdisp_release(jsdisp);
//         return hres;
//     }
//
//     bstr = SysAllocStringLen(NULL, jsstr_length(name));
//     if(!bstr)
//         return E_OUTOFMEMORY;
//     jsstr_flush(name, bstr);
//
//     hres = IDispatch_QueryInterface(disp, &IID_IDispatchEx, (void**)&dispex);
//     if(SUCCEEDED(hres)) {
//         hres = IDispatchEx_DeleteMemberByName(dispex, bstr, make_grfdex(ctx, fdexNameCaseSensitive));
//         if(SUCCEEDED(hres))
//             *ret = hres == S_OK;
//         IDispatchEx_Release(dispex);
//     }else {
//         DISPID id;
//
//         hres = IDispatch_GetIDsOfNames(disp, &IID_NULL, &bstr, 1, 0, &id);
//         if(SUCCEEDED(hres)) {
//             /* Property exists and we can't delete it from pure IDispatch interface, so return false. */
//             *ret = FALSE;
//         }else if(hres == DISP_E_UNKNOWNNAME) {
//             /* Property doesn't exist, so nothing to delete */
//             *ret = TRUE;
//             hres = S_OK;
//         }
//     }
//
//     SysFreeString(bstr);
//     return hres;
// }
//
// HRESULT jsdisp_get_own_property(jsdisp_t *obj, const WCHAR *name, BOOL flags_only,
//                                 property_desc_t *desc)
// {
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     hres = find_prop_name(obj, string_hash(name), name, FALSE, NULL, &prop);
//     if(FAILED(hres))
//         return hres;
//
//     if(!prop)
//         return DISP_E_UNKNOWNNAME;
//
//     memset(desc, 0, sizeof(*desc));
//
//     switch(prop->type) {
//     case PROP_BUILTIN:
//     case PROP_JSVAL:
//     case PROP_EXTERN:
//         desc->mask |= PROPF_WRITABLE;
//         desc->explicit_value = TRUE;
//         if(!flags_only) {
//             hres = prop_get(obj, to_disp(obj), prop, &desc->value);
//             if(FAILED(hres))
//                 return hres;
//         }
//         break;
//     case PROP_ACCESSOR:
//         desc->explicit_getter = desc->explicit_setter = TRUE;
//         if(!flags_only) {
//             desc->getter = prop->u.accessor.getter
//                 ? jsdisp_addref(prop->u.accessor.getter) : NULL;
//             desc->setter = prop->u.accessor.setter
//                 ? jsdisp_addref(prop->u.accessor.setter) : NULL;
//         }
//         break;
//     default:
//         return DISP_E_UNKNOWNNAME;
//     }
//
//     desc->flags = prop->flags & (PROPF_ENUMERABLE | PROPF_WRITABLE | PROPF_CONFIGURABLE);
//     desc->mask |= PROPF_ENUMERABLE | PROPF_CONFIGURABLE;
//     return S_OK;
// }
//
// HRESULT jsdisp_define_property(jsdisp_t *obj, const WCHAR *name, property_desc_t *desc)
// {
//     dispex_prop_t *prop;
//     HRESULT hres;
//
//     hres = find_prop_name(obj, string_hash(name), name, FALSE, NULL, &prop);
//     if(FAILED(hres))
//         return hres;
//
//     if((!prop || prop->type == PROP_DELETED || prop->type == PROP_PROTREF) && !obj->extensible)
//         return throw_error(obj->ctx, JS_E_OBJECT_NONEXTENSIBLE, name);
//
//     if(!prop && !(prop = alloc_prop(obj, name, PROP_DELETED, 0)))
//        return E_OUTOFMEMORY;
//
//     if(prop->type == PROP_DELETED || prop->type == PROP_PROTREF) {
//         prop->flags = desc->flags;
//         if(desc->explicit_getter || desc->explicit_setter) {
//             prop->type = PROP_ACCESSOR;
//             prop->u.accessor.getter = desc->getter ? jsdisp_addref(desc->getter) : NULL;
//             prop->u.accessor.setter = desc->setter ? jsdisp_addref(desc->setter) : NULL;
//             TRACE("%s = accessor { get: %p set: %p }\n", debugstr_w(name),
//                   prop->u.accessor.getter, prop->u.accessor.setter);
//         }else {
//             prop->type = PROP_JSVAL;
//             if(desc->explicit_value) {
//                 hres = jsval_copy(desc->value, &prop->u.val);
//                 if(FAILED(hres))
//                     return hres;
//             }else {
//                 prop->u.val = jsval_undefined();
//             }
//             TRACE("%s = %s\n", debugstr_w(name), debugstr_jsval(prop->u.val));
//         }
//         return S_OK;
//     }
//
//     TRACE("existing prop %s prop flags %lx desc flags %x desc mask %x\n", debugstr_w(name),
//           prop->flags, desc->flags, desc->mask);
//
//     if(!(prop->flags & PROPF_CONFIGURABLE)) {
//         if(((desc->mask & PROPF_CONFIGURABLE) && (desc->flags & PROPF_CONFIGURABLE))
//            || ((desc->mask & PROPF_ENUMERABLE)
//                && ((desc->flags & PROPF_ENUMERABLE) != (prop->flags & PROPF_ENUMERABLE))))
//             return throw_error(obj->ctx, JS_E_NONCONFIGURABLE_REDEFINED, name);
//     }
//
//     if(desc->explicit_value || (desc->mask & PROPF_WRITABLE)) {
//         if(prop->type == PROP_ACCESSOR) {
//             if(!(prop->flags & PROPF_CONFIGURABLE))
//                 return throw_error(obj->ctx, JS_E_NONCONFIGURABLE_REDEFINED, name);
//             if(prop->u.accessor.getter)
//                 jsdisp_release(prop->u.accessor.getter);
//             if(prop->u.accessor.setter)
//                 jsdisp_release(prop->u.accessor.setter);
//
//             prop->type = PROP_JSVAL;
//             hres = jsval_copy(desc->value, &prop->u.val);
//             if(FAILED(hres)) {
//                 prop->u.val = jsval_undefined();
//                 return hres;
//             }
//         }else {
//             if(!(prop->flags & PROPF_CONFIGURABLE) && !(prop->flags & PROPF_WRITABLE)) {
//                 if((desc->mask & PROPF_WRITABLE) && (desc->flags & PROPF_WRITABLE))
//                     return throw_error(obj->ctx, JS_E_NONWRITABLE_MODIFIED, name);
//                 if(desc->explicit_value) {
//                     if(prop->type == PROP_JSVAL) {
//                         BOOL eq;
//                         hres = jsval_strict_equal(desc->value, prop->u.val, &eq);
//                         if(FAILED(hres))
//                             return hres;
//                         if(!eq)
//                             return throw_error(obj->ctx, JS_E_NONWRITABLE_MODIFIED, name);
//                     }else {
//                         FIXME("redefinition of property type %d\n", prop->type);
//                     }
//                 }
//             }
//             if(desc->explicit_value) {
//                 if(prop->type == PROP_JSVAL)
//                     jsval_release(prop->u.val);
//                 else {
//                     if(prop->type == PROP_EXTERN && obj->builtin_info->prop_delete) {
//                         hres = obj->builtin_info->prop_delete(obj, prop->u.id);
//                         if(FAILED(hres))
//                             return hres;
//                     }
//                     prop->type = PROP_JSVAL;
//                 }
//                 hres = jsval_copy(desc->value, &prop->u.val);
//                 if(FAILED(hres)) {
//                     prop->u.val = jsval_undefined();
//                     return hres;
//                 }
//             }
//         }
//     }else if(desc->explicit_getter || desc->explicit_setter) {
//         if(prop->type != PROP_ACCESSOR) {
//             if(!(prop->flags & PROPF_CONFIGURABLE))
//                 return throw_error(obj->ctx, JS_E_NONCONFIGURABLE_REDEFINED, name);
//             if(prop->type == PROP_JSVAL)
//                 jsval_release(prop->u.val);
//             prop->type = PROP_ACCESSOR;
//             prop->u.accessor.getter = prop->u.accessor.setter = NULL;
//         }else if(!(prop->flags & PROPF_CONFIGURABLE)) {
//             if((desc->explicit_getter && desc->getter != prop->u.accessor.getter)
//                || (desc->explicit_setter && desc->setter != prop->u.accessor.setter))
//                 return throw_error(obj->ctx, JS_E_NONCONFIGURABLE_REDEFINED, name);
//         }
//
//         if(desc->explicit_getter) {
//             if(prop->u.accessor.getter) {
//                 jsdisp_release(prop->u.accessor.getter);
//                 prop->u.accessor.getter = NULL;
//             }
//             if(desc->getter)
//                 prop->u.accessor.getter = jsdisp_addref(desc->getter);
//         }
//         if(desc->explicit_setter) {
//             if(prop->u.accessor.setter) {
//                 jsdisp_release(prop->u.accessor.setter);
//                 prop->u.accessor.setter = NULL;
//             }
//             if(desc->setter)
//                 prop->u.accessor.setter = jsdisp_addref(desc->setter);
//         }
//     }
//
//     prop->flags = (prop->flags & ~desc->mask) | (desc->flags & desc->mask);
//     return S_OK;
// }
//
// HRESULT jsdisp_define_data_property(jsdisp_t *obj, const WCHAR *name, unsigned flags, jsval_t value)
// {
//     property_desc_t prop_desc = { flags, flags, TRUE };
//     prop_desc.value = value;
//     return jsdisp_define_property(obj, name, &prop_desc);
// }
//
// HRESULT jsdisp_change_prototype(jsdisp_t *obj, jsdisp_t *proto)
// {
//     jsdisp_t *iter;
//     DWORD i;
//
//     if(obj->prototype == proto)
//         return S_OK;
//     if(!obj->extensible)
//         return JS_E_CANNOT_CREATE_FOR_NONEXTENSIBLE;
//
//     for(iter = proto; iter; iter = iter->prototype)
//         if(iter == obj)
//             return JS_E_CYCLIC_PROTO_VALUE;
//
//     if(obj->prototype) {
//         for(i = 0; i < obj->prop_cnt; i++)
//             if(obj->props[i].type == PROP_PROTREF)
//                 obj->props[i].type = PROP_DELETED;
//         jsdisp_release(obj->prototype);
//     }
//
//     obj->prototype = proto;
//     if(proto)
//         jsdisp_addref(proto);
//     return S_OK;
// }
//
// static void set_prop_flags(jsdisp_t *obj, dispex_prop_t *prop, UINT32 flags)
// {
//     if(prop->type == PROP_EXTERN && obj->builtin_info->prop_config) {
//         HRESULT hres = obj->builtin_info->prop_config(obj, prop->u.id, flags);
//         if(hres != S_OK)
//             return;
//     }
//     prop->flags = (prop->flags & ~PROPF_PUBLIC_MASK) | flags;
// }
//
// void jsdisp_freeze(jsdisp_t *obj, BOOL seal)
// {
//     unsigned int i;
//
//     fill_props(obj);
//     for(i = 0; i < obj->prop_cnt; i++) {
//         unsigned int mask = PROPF_CONFIGURABLE;
//         if(!seal && obj->props[i].type == PROP_JSVAL)
//             mask |= PROPF_WRITABLE;
//         set_prop_flags(obj, &obj->props[i], obj->props[i].flags & PROPF_PUBLIC_MASK & ~mask);
//     }
//
//     obj->extensible = FALSE;
// }
//
// BOOL jsdisp_is_frozen(jsdisp_t *obj, BOOL sealed)
// {
//     unsigned int i;
//
//     if(obj->extensible)
//         return FALSE;
//     fill_props(obj);
//
//     for(i = 0; i < obj->prop_cnt; i++) {
//         if(obj->props[i].type == PROP_JSVAL || obj->props[i].type == PROP_EXTERN) {
//             if(!sealed && (obj->props[i].flags & PROPF_WRITABLE))
//                 return FALSE;
//         }else if(obj->props[i].type != PROP_ACCESSOR)
//             continue;
//         if(obj->props[i].flags & PROPF_CONFIGURABLE)
//             return FALSE;
//     }
//
//     return TRUE;
// }
//
// HRESULT jsdisp_get_prop_name(jsdisp_t *obj, DISPID id, jsstr_t **r)
// {
//     dispex_prop_t *prop = get_prop(obj, id);
//
//     if(!prop)
//         return DISP_E_MEMBERNOTFOUND;
//
//     *r = jsstr_alloc(prop->name);
//     return *r ? S_OK : E_OUTOFMEMORY;
// }
//
// typedef struct {
//     jsdisp_t jsdisp;
//     IWineJSDispatchHost *host_iface;
// } HostObject;
//
// static inline HostObject *HostObject_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, HostObject, jsdisp);
// }
//
// static ULONG HostObject_addref(jsdisp_t *jsdisp)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//     return IWineJSDispatchHost_AddRef(This->host_iface);
// }
//
// static ULONG HostObject_release(jsdisp_t *jsdisp)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//     return IWineJSDispatchHost_Release(This->host_iface);
// }
//
// static HRESULT HostObject_lookup_prop(jsdisp_t *jsdisp, const WCHAR *name, unsigned  flags, struct property_info *desc)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//
//     return IWineJSDispatchHost_LookupProperty(This->host_iface, name, flags, desc);
// }
//
// static HRESULT HostObject_prop_get(jsdisp_t *jsdisp, unsigned idx, jsval_t *r)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//     EXCEPINFO ei = { 0 };
//     VARIANT v;
//     HRESULT hres;
//
//     V_VT(&v) = VT_EMPTY;
//     hres = IWineJSDispatchHost_GetProperty(This->host_iface, idx, jsdisp->ctx->lcid, &v, &ei,
//                                            &jsdisp->ctx->jscaller->IServiceProvider_iface);
//     if(hres == DISP_E_EXCEPTION)
//         handle_dispatch_exception(jsdisp->ctx, &ei);
//     if(FAILED(hres))
//         return hres;
//
//     hres = variant_to_jsval(jsdisp->ctx, &v, r);
//     VariantClear(&v);
//     return hres;
// }
//
// static HRESULT HostObject_prop_put(jsdisp_t *jsdisp, unsigned idx, jsval_t v)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//     EXCEPINFO ei = { 0 };
//     VARIANT var;
//     HRESULT hres;
//
//     hres = jsval_to_variant(v, &var);
//     if(FAILED(hres))
//         return hres;
//
//     hres = IWineJSDispatchHost_SetProperty(This->host_iface, idx, jsdisp->ctx->lcid, &var, &ei,
//                                            &jsdisp->ctx->jscaller->IServiceProvider_iface);
//     if(hres == DISP_E_EXCEPTION)
//         handle_dispatch_exception(jsdisp->ctx, &ei);
//     VariantClear(&var);
//     return hres;
// }
//
// static HRESULT HostObject_next_prop(jsdisp_t *jsdisp, unsigned id, struct property_info *desc)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//
//     return IWineJSDispatchHost_NextProperty(This->host_iface, id, desc);
// }
//
// static HRESULT HostObject_prop_delete(jsdisp_t *jsdisp, unsigned id)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//
//     return IWineJSDispatchHost_DeleteProperty(This->host_iface, id);
// }
//
// static HRESULT HostObject_prop_config(jsdisp_t *jsdisp, unsigned id, unsigned flags)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//
//     return IWineJSDispatchHost_ConfigureProperty(This->host_iface, id, flags);
// }
//
// static HRESULT HostObject_to_string(jsdisp_t *jsdisp, jsstr_t **ret)
// {
//     HostObject *This = HostObject_from_jsdisp(jsdisp);
//     BSTR str;
//     HRESULT hres;
//
//     hres = IWineJSDispatchHost_ToString(This->host_iface, &str);
//     if(FAILED(hres))
//         return hres;
//
//     *ret = jsstr_alloc(str);
//     SysFreeString(str);
//     return *ret ? S_OK : E_OUTOFMEMORY;
// }
//
// static const builtin_info_t HostObject_info = {
//     .class       = JSCLASS_HOST,
//     .addref      = HostObject_addref,
//     .release     = HostObject_release,
//     .lookup_prop = HostObject_lookup_prop,
//     .prop_get    = HostObject_prop_get,
//     .prop_put    = HostObject_prop_put,
//     .next_prop   = HostObject_next_prop,
//     .prop_delete = HostObject_prop_delete,
//     .prop_config = HostObject_prop_config,
//     .to_string   = HostObject_to_string,
// };
//
// HRESULT init_host_object(script_ctx_t *ctx, IWineJSDispatchHost *host_iface, IWineJSDispatch *prototype_iface,
//                          UINT32 flags, IWineJSDispatch **ret)
// {
//     HostObject *host_obj;
//     jsdisp_t *prototype;
//     HRESULT hres;
//
//     if(!(host_obj = calloc(1, sizeof(*host_obj))))
//         return E_OUTOFMEMORY;
//
//     if(prototype_iface)
//         prototype = impl_from_IWineJSDispatch(prototype_iface);
//     else
//         prototype = ctx->object_prototype;
//     hres = init_dispex(&host_obj->jsdisp, ctx, &HostObject_info, prototype);
//     if(FAILED(hres)) {
//         free(host_obj);
//         return hres;
//     }
//
//     host_obj->host_iface = host_iface;
//     if(flags & HOSTOBJ_CONSTRUCTOR)
//         host_obj->jsdisp.is_constructor = TRUE;
//     *ret = &host_obj->jsdisp.IWineJSDispatch_iface;
//     return S_OK;
// }
//
// IWineJSDispatchHost *get_host_dispatch(IDispatch *disp)
// {
//     IWineJSDispatchHost *ret;
//     HostObject *host_obj;
//     jsdisp_t *jsdisp;
//
//     if(!(jsdisp = to_jsdisp(disp)))
//         return NULL;
//     if(jsdisp->builtin_info != &HostObject_info)
//         return NULL;
//
//     host_obj = HostObject_from_jsdisp(jsdisp);
//     IWineJSDispatchHost_GetOuterDispatch(host_obj->host_iface, &ret);
//     return ret;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

// VARENUM values, typed VARTYPE (u16) as the Variant fields are. sdk/include/psdk/wtypes.idl:729-776.
// These shadow the prelude's `i32` clang-facts VT_* (a `match` on a u16 can only take u16 patterns).
#[allow(dead_code)] pub const VT_EMPTY: u16 = 0;
#[allow(dead_code)] pub const VT_NULL: u16 = 1;
#[allow(dead_code)] pub const VT_I2: u16 = 2;
#[allow(dead_code)] pub const VT_I4: u16 = 3;
#[allow(dead_code)] pub const VT_R4: u16 = 4;
#[allow(dead_code)] pub const VT_R8: u16 = 5;
#[allow(dead_code)] pub const VT_CY: u16 = 6;
#[allow(dead_code)] pub const VT_DATE: u16 = 7;
#[allow(dead_code)] pub const VT_BSTR: u16 = 8;
#[allow(dead_code)] pub const VT_DISPATCH: u16 = 9;
#[allow(dead_code)] pub const VT_BOOL: u16 = 11;
#[allow(dead_code)] pub const VT_VARIANT: u16 = 12;
#[allow(dead_code)] pub const VT_UNKNOWN: u16 = 13;
#[allow(dead_code)] pub const VT_I1: u16 = 16;
#[allow(dead_code)] pub const VT_UI1: u16 = 17;
#[allow(dead_code)] pub const VT_UI2: u16 = 18;
#[allow(dead_code)] pub const VT_UI4: u16 = 19;
#[allow(dead_code)] pub const VT_UI8: u16 = 21;
#[allow(dead_code)] pub const VT_INT: u16 = 22;
#[allow(dead_code)] pub const VT_ARRAY: u16 = 0x2000;
#[allow(dead_code)] pub const VT_BYREF: u16 = 0x4000;

// dll/win32/jscript/dispex.c:2133 DispatchEx_InvokeEx. The C `switch` is a labeled block here: a C `break`
// leaves the switch, so it becomes `break 'sw`. C's `case A|B:` falls through to `case A:` after
// `wFlags = DISPATCH_METHOD`, which is done as a guard before the match.
unsafe extern "system" fn DispatchEx_InvokeEx(
    iface: *mut IWineJSDispatch,
    id: DISPID,
    lcid: LCID,
    mut wFlags: WORD,
    pdp: *mut DISPPARAMS,
    pvarRes: *mut VARIANT,
    pei: *mut EXCEPINFO,
    pspCaller: *mut IServiceProvider,
) -> HRESULT {
    let This: *mut jsdisp_t = impl_from_IWineJSDispatch(iface);
    let mut prev_caller: *mut IServiceProvider;
    let mut prop: *mut dispex_prop_t;
    let mut ei: jsexcept_t = core::mem::zeroed();
    let mut hres: HRESULT;

    WINE_TRACE!("(%p)->(%lx %lx %x %p %p %p %p)\n", This, id, lcid, wFlags as c_uint, pdp, pvarRes, pei, pspCaller);

    if !pvarRes.is_null() {
        V_VT!(pvarRes) = VT_EMPTY;
    }

    prop = get_prop(This, id);
    if prop.is_null() && id != DISPID_VALUE as DISPID {
        WINE_TRACE!("invalid id\n");
        return DISP_E_MEMBERNOTFOUND;
    }

    enter_script((*This).ctx, &raw mut ei);

    prev_caller = (*(*(*This).ctx).jscaller).caller;
    (*(*(*This).ctx).jscaller).caller = pspCaller;
    if !pspCaller.is_null() {
        IServiceProvider_AddRef(pspCaller);
    }

    'sw: {
        if wFlags as DWORD == (DISPATCH_METHOD | DISPATCH_PROPERTYGET) {
            wFlags = DISPATCH_METHOD as WORD;
        }
        match wFlags as DWORD {
            DISPATCH_METHOD | DISPATCH_CONSTRUCT => {
                let mut buf: [jsval_t; 6] = core::mem::zeroed();
                let mut r: jsval_t = core::mem::zeroed();
                let mut argv: *mut jsval_t = core::ptr::null_mut();
                let mut argc: c_uint = 0;
                let passed_this: *mut IDispatch;

                hres = convert_params((*This).ctx, pdp, buf.as_mut_ptr(), &raw mut argc, &raw mut argv);
                if hres < 0 {
                    break 'sw;
                }

                passed_this = get_this(pdp);
                let rp: *mut jsval_t = if pvarRes.is_null() { core::ptr::null_mut() } else { &raw mut r };
                if !prop.is_null() {
                    hres = invoke_prop_func(This, passed_this, prop, wFlags, argc, argv, rp, pspCaller);
                } else {
                    let vthis: jsval_t = if !passed_this.is_null() {
                        jsval_disp(passed_this)
                    } else {
                        jsval_undefined()
                    };
                    hres = jsdisp_call_value(This, vthis, wFlags, argc, argv, rp);
                }

                while argc != 0 {
                    argc -= 1;
                    jsval_release(*argv.add(argc as usize));
                }
                if argv != buf.as_mut_ptr() {
                    free(argv as *mut c_void);
                }
                if hres >= 0 && !pvarRes.is_null() {
                    hres = jsval_to_variant(r, pvarRes);
                    jsval_release(r);
                }
                break 'sw;
            }
            DISPATCH_PROPERTYGET => {
                let mut r: jsval_t = core::mem::zeroed();

                if !prop.is_null() {
                    hres = prop_get(This, to_disp(This), prop, &raw mut r);
                } else {
                    hres = to_primitive((*This).ctx, jsval_obj(This), &raw mut r, NO_HINT);
                    if hres == JS_E_TO_PRIMITIVE {
                        hres = DISP_E_MEMBERNOTFOUND;
                    }
                }
                if hres >= 0 {
                    hres = jsval_to_variant(r, pvarRes);
                    jsval_release(r);
                }
                break 'sw;
            }
            // DISPATCH_PROPERTYPUTREF | DISPATCH_PROPERTYPUT (12), DISPATCH_PROPERTYPUTREF (8), DISPATCH_PROPERTYPUT (4)
            12 | DISPATCH_PROPERTYPUTREF | DISPATCH_PROPERTYPUT => {
                let mut val: jsval_t = core::mem::zeroed();
                let mut i: DWORD;

                if prop.is_null() {
                    hres = DISP_E_MEMBERNOTFOUND;
                    break 'sw;
                }

                i = 0;
                while i < (*pdp).cNamedArgs {
                    if *(*pdp).rgdispidNamedArgs.add(i as usize) == DISPID_PROPERTYPUT {
                        break;
                    }
                    i += 1;
                }

                if i == (*pdp).cNamedArgs {
                    WINE_TRACE!("no value to set\n");
                    hres = DISP_E_PARAMNOTOPTIONAL;
                    break 'sw;
                }

                hres = variant_to_jsval((*This).ctx, (*pdp).rgvarg.add(i as usize), &raw mut val);
                if hres < 0 {
                    break 'sw;
                }

                hres = prop_put(This, prop, val);
                jsval_release(val);
                break 'sw;
            }
            _ => {
                WINE_FIXME!("Unimplemented flags %x\n", wFlags as c_uint);
                hres = E_INVALIDARG;
                break 'sw;
            }
        }
    }

    (*(*(*This).ctx).jscaller).caller = prev_caller;
    if !pspCaller.is_null() {
        IServiceProvider_Release(pspCaller);
    }
    return leave_script((*This).ctx, hres);
}
