use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const UIA_RUNTIME_ID_PREFIX: i32 = 42;
unsafe extern "C" fn get_global_interface_table(git: *mut *mut IGlobalInterfaceTable) -> HRESULT {
    let mut hr: HRESULT;
    hr = CoCreateInstance(
        &raw const CLSID_StdGlobalInterfaceTable,
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &raw const IID_IGlobalInterfaceTable,
        git as *mut LPVOID,
    );
    if hr < 0 {
        WARN!("Failed to get GlobalInterfaceTable, hr %#lx\n", hr);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn register_interface_in_git(iface: *mut IUnknown, riid: *const IID, ret_cookie: *mut DWORD) -> HRESULT {
    let mut git: *mut IGlobalInterfaceTable = core::ptr::null_mut();
    let mut git_cookie: DWORD = 0;
    let mut hr: HRESULT;

    *ret_cookie = 0;
    hr = get_global_interface_table(&mut git);
    if hr < 0 {
        return hr;
    }

    hr = IGlobalInterfaceTable_RegisterInterfaceInGlobal(git, iface, riid, &mut git_cookie);
    if hr < 0 {
        WARN!("Failed to register interface in GlobalInterfaceTable, hr %#lx\n", hr);
        return hr;
    }

    *ret_cookie = git_cookie;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn unregister_interface_in_git(git_cookie: DWORD) -> HRESULT {
    let mut git: *mut IGlobalInterfaceTable = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_global_interface_table(&mut git);
    if (hr) < 0 {
        return hr;
    }

    hr = IGlobalInterfaceTable_RevokeInterfaceFromGlobal(git, git_cookie);
    if (hr) < 0 {
        WARN!("Failed to revoke interface from GlobalInterfaceTable, hr %#lx\n", hr);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn get_interface_in_git(riid: *const IID, git_cookie: DWORD, ret_iface: *mut *mut IUnknown) -> HRESULT {
    let mut git: *mut IGlobalInterfaceTable = core::ptr::null_mut();
    let mut iface: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_global_interface_table(&mut git);
    if ((hr) < 0) {
        return hr;
    }

    hr = IGlobalInterfaceTable_GetInterfaceFromGlobal(
        git,
        git_cookie,
        riid,
        &mut iface as *mut *mut IUnknown as *mut *mut core::ffi::c_void,
    );
    if ((hr) < 0) {
        ERR!("Failed to get interface from Global Interface Table, hr %#lx\n", hr);
        return hr;
    }

    *ret_iface = iface;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn write_runtime_id_base(sa: *mut SAFEARRAY, hwnd: HWND) -> HRESULT {
    let rt_id: [::core::ffi::c_int; 2] = [UIA_RUNTIME_ID_PREFIX, HandleToUlong!(hwnd) as ::core::ffi::c_int];
    let mut hr: HRESULT;
    let mut idx: LONG;

    idx = 0;
    while idx < ARRAY_SIZE!(rt_id) as LONG {
        hr = SafeArrayPutElement(sa, &mut idx, (&raw const rt_id as *const ::core::ffi::c_int).offset(idx as isize) as *mut ::core::ffi::c_void);
        if hr < 0 {
            return hr;
        }
        idx += 1;
    }

    return S_OK;
}

unsafe extern "C" fn uia_condition_destroy(cond: *mut UiaCondition) {
    if cond.is_null() {
        return;
    }

    match (*cond).ConditionType as ::core::ffi::c_uint {
        2 => {
            let prop_cond: *mut UiaPropertyCondition = cond as *mut UiaPropertyCondition;

            VariantClear(&raw mut (*prop_cond).Value);
            ();
        }
        5 => {
            let not_cond: *mut UiaNotCondition = cond as *mut UiaNotCondition;

            uia_condition_destroy((*not_cond).pConditions);
            ();
        }
        3 | 4 => {
            let and_or_cond: *mut UiaAndOrCondition = cond as *mut UiaAndOrCondition;
            let mut i: ::core::ffi::c_int = 0;

            while i < (*and_or_cond).cConditions {
                uia_condition_destroy(*(*and_or_cond).ppConditions.offset(i as isize));
                i += 1;
            }
            free((*and_or_cond).ppConditions as *mut ::core::ffi::c_void);
            ();
        }
        _ => {}
    }

    free(cond as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn uia_condition_clone(dst: *mut *mut UiaCondition, src: *mut UiaCondition) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    *dst = core::ptr::null_mut();
    // The translation lowered every ConditionType_* label to `1` (all arms but the first
    // unreachable, so Property/Not/And/Or were never cloned); the C's names restored.
    match (*src).ConditionType {
        ConditionType_True | ConditionType_False => {
            *dst = calloc(1, core::mem::size_of::<UiaCondition>()) as *mut UiaCondition;
            if (*dst).is_null() {
                return E_OUTOFMEMORY;
            }

            (**dst).ConditionType = (*src).ConditionType;
        }

        ConditionType_Property => {
            let prop_cond: *mut UiaPropertyCondition =
                calloc(1, core::mem::size_of::<UiaPropertyCondition>()) as *mut UiaPropertyCondition;
            let src_cond: *mut UiaPropertyCondition = src as *mut UiaPropertyCondition;

            if prop_cond.is_null() {
                return E_OUTOFMEMORY;
            }

            *dst = prop_cond as *mut UiaCondition;
            (*prop_cond).ConditionType = ConditionType_Property;
            (*prop_cond).PropertyId = (*src_cond).PropertyId;
            (*prop_cond).Flags = (*src_cond).Flags;
            VariantInit(core::ptr::addr_of_mut!((*prop_cond).Value));
            hr = VariantCopy(
                core::ptr::addr_of_mut!((*prop_cond).Value),
                core::ptr::addr_of_mut!((*src_cond).Value),
            );
        }

        ConditionType_Not => {
            let not_cond: *mut UiaNotCondition =
                calloc(1, core::mem::size_of::<UiaNotCondition>()) as *mut UiaNotCondition;
            let src_cond: *mut UiaNotCondition = src as *mut UiaNotCondition;

            if not_cond.is_null() {
                return E_OUTOFMEMORY;
            }

            *dst = not_cond as *mut UiaCondition;
            (*not_cond).ConditionType = ConditionType_Not;
            hr = uia_condition_clone(
                core::ptr::addr_of_mut!((*not_cond).pConditions),
                (*src_cond).pConditions,
            );
        }

        ConditionType_And | ConditionType_Or => {
            let and_or_cond: *mut UiaAndOrCondition =
                calloc(1, core::mem::size_of::<UiaAndOrCondition>()) as *mut UiaAndOrCondition;
            let src_cond: *mut UiaAndOrCondition = src as *mut UiaAndOrCondition;
            let mut i: i32;

            if and_or_cond.is_null() {
                return E_OUTOFMEMORY;
            }

            *dst = and_or_cond as *mut UiaCondition;
            (*and_or_cond).ConditionType = (*src_cond).ConditionType;
            (*and_or_cond).ppConditions = calloc(
                (*src_cond).cConditions as usize,
                core::mem::size_of::<*mut UiaCondition>(),
            ) as *mut *mut UiaCondition;
            if (*and_or_cond).ppConditions.is_null() {
                hr = E_OUTOFMEMORY;
                // goto exit
            } else {
                (*and_or_cond).cConditions = (*src_cond).cConditions;
                i = 0;
                while i < (*src_cond).cConditions {
                    hr = uia_condition_clone(
                        (*and_or_cond).ppConditions.offset(i as isize),
                        *(*src_cond).ppConditions.offset(i as isize),
                    );
                    if hr < 0 {
                        break; // goto exit
                    }
                    i += 1;
                }
            }
        }

        _ => {
            WARN!(
                "Tried to clone condition with invalid type %d\n",
                (*src).ConditionType
            );
            return E_INVALIDARG;
        }
    }

    // exit:
    if hr < 0 {
        uia_condition_destroy(*dst);
        *dst = core::ptr::null_mut();
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn uia_cache_request_destroy(cache_req: *mut UiaCacheRequest) {
    uia_condition_destroy((*cache_req).pViewCondition);
    free(((*cache_req).pProperties).cast());
    free(((*cache_req).pPatterns).cast());
}
#[no_mangle]
pub unsafe extern "C" fn uia_cache_request_clone(dst: *mut UiaCacheRequest, src: *mut UiaCacheRequest) -> HRESULT {
    let mut hr: HRESULT;

    hr = uia_condition_clone(core::ptr::addr_of_mut!((*dst).pViewCondition), (*src).pViewCondition);
    if (hr < 0) {
        return hr;
    }

    (*dst).Scope = (*src).Scope;
    (*dst).automationElementMode = (*src).automationElementMode;
    if (*src).cProperties != 0 {
        (*dst).pProperties = calloc((*src).cProperties as usize, core::mem::size_of::<PROPERTYID>()) as *mut PROPERTYID;
        if (*dst).pProperties.is_null() {
            uia_cache_request_destroy(dst);
            return E_OUTOFMEMORY;
        }

        (*dst).cProperties = (*src).cProperties;
        memcpy((*dst).pProperties as *mut core::ffi::c_void, (*src).pProperties as *const core::ffi::c_void, core::mem::size_of::<PROPERTYID>().wrapping_mul((*dst).cProperties as usize));
    }

    if (*src).cPatterns != 0 {
        (*dst).pPatterns = calloc((*src).cPatterns as usize, core::mem::size_of::<PATTERNID>()) as *mut PATTERNID;
        if (*dst).pPatterns.is_null() {
            uia_cache_request_destroy(dst);
            return E_OUTOFMEMORY;
        }

        (*dst).cPatterns = (*src).cPatterns;
        memcpy((*dst).pPatterns as *mut core::ffi::c_void, (*src).pPatterns as *const core::ffi::c_void, core::mem::size_of::<PATTERNID>().wrapping_mul((*dst).cPatterns as usize));
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_safearray_dim_bounds(sa: *mut SAFEARRAY, dim: UINT, lbound: *mut LONG, elems: *mut LONG) -> HRESULT {
    let mut ubound: LONG = 0;
    let mut hr: HRESULT = 0;

    *elems = 0;
    *lbound = 0;
    hr = SafeArrayGetLBound(sa, dim, lbound);
    if ((FAILED!(hr)) != 0) {
        return hr;
    }

    hr = SafeArrayGetUBound(sa, dim, &mut ubound);
    if ((FAILED!(hr)) != 0) {
        return hr;
    }

    *elems = (ubound - (*lbound)) + 1;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_safearray_bounds(sa: *mut SAFEARRAY, lbound: *mut LONG, elems: *mut LONG) -> HRESULT {
    let mut dims: UINT;

    *elems = 0;
    *lbound = *elems;
    dims = SafeArrayGetDim(sa);
    if dims != 1 {
        WARN!("Invalid dimensions %d for safearray.\n", dims);
        return E_FAIL;
    }

    return get_safearray_dim_bounds(sa, 1, lbound, elems);
}
#[no_mangle]
pub unsafe extern "C" fn uia_compare_safearrays(sa1: *mut SAFEARRAY, sa2: *mut SAFEARRAY, prop_type: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: LONG;
    let mut idx: LONG;
    let mut lbound: [LONG; 2] = [0; 2];
    let mut elems: [LONG; 2] = [0; 2];
    let mut val: [::core::ffi::c_int; 2] = [0; 2];
    let mut hr: HRESULT;

    hr = get_safearray_bounds(sa1, &mut lbound[0], &mut elems[0]);
    if hr < 0 {
        ERR!("Failed to get safearray bounds from sa1 with hr %#lx\n", hr);
        return -1;
    }

    hr = get_safearray_bounds(sa2, &mut lbound[1], &mut elems[1]);
    if hr < 0 {
        ERR!("Failed to get safearray bounds from sa2 with hr %#lx\n", hr);
        return -1;
    }

    if elems[0] != elems[1] {
        return (elems[0] > elems[1]) as ::core::ffi::c_int
            - (elems[0] < elems[1]) as ::core::ffi::c_int;
    }

    if prop_type != UIAutomationType_IntArray as ::core::ffi::c_int {
        FIXME!("Array type %#x value comparison currently unimplemented.\n", prop_type);
        return -1;
    }

    i = 0;
    while i < elems[0] {
        idx = lbound[0] + i;
        hr = SafeArrayGetElement(
            sa1,
            &mut idx,
            (&mut val[0] as *mut ::core::ffi::c_int) as *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            ERR!("Failed to get element from sa1 with hr %#lx\n", hr);
            return -1;
        }

        idx = lbound[1] + i;
        hr = SafeArrayGetElement(
            sa2,
            &mut idx,
            (&mut val[1] as *mut ::core::ffi::c_int) as *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            ERR!("Failed to get element from sa2 with hr %#lx\n", hr);
            return -1;
        }

        if val[0] != val[1] {
            return (val[0] > val[1]) as ::core::ffi::c_int
                - (val[0] < val[1]) as ::core::ffi::c_int;
        }
        i += 1;
    }

    0
}
#[no_mangle]
pub unsafe extern "C" fn uia_hwnd_is_visible(hwnd: HWND) -> BOOL {
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    if IsWindowVisible(hwnd) == 0 {
        return (FALSE) as BOOL;
    }

    if GetWindowRect(hwnd, &mut rect) == 0 {
        return (FALSE) as BOOL;
    }

    if (rect.right - rect.left) <= 0 || (rect.bottom - rect.top) <= 0 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn uia_is_top_level_hwnd(mut hwnd: HWND) -> BOOL {
    return (GetAncestor(hwnd, GA_PARENT) == GetDesktopWindow()) as BOOL;
}

unsafe extern "C" fn uia_hwnd_map_hwnd_compare(key: *const c_void, entry: *const rb_entry) -> i32 {
    let hwnd_entry: *mut uia_hwnd_map_entry = (entry as *mut i8).offset(-(0 as isize)) as *mut uia_hwnd_map_entry;
    let hwnd: HWND = key as HWND;

    return ((*hwnd_entry).hwnd > hwnd) as i32 - ((*hwnd_entry).hwnd < hwnd) as i32;
}

unsafe extern "C" fn uia_hwnd_map_free(entry: *mut rb_entry, context: *mut core::ffi::c_void) {
    let hwnd_entry: *mut uia_hwnd_map_entry = (entry as *mut i8)
        .offset(-(0 as isize))
        as *mut uia_hwnd_map_entry;
    WINE_TRACE!("Removing hwnd %p from map %p\n", (*hwnd_entry).hwnd, context);
    free(hwnd_entry as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn uia_hwnd_map_check_hwnd(hwnd_map: *mut rb_tree, hwnd: HWND) -> BOOL {
    return !rb_get(hwnd_map, hwnd as *const ::core::ffi::c_void).is_null() as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn uia_hwnd_map_add_hwnd(hwnd_map: *mut rb_tree, hwnd: HWND) -> HRESULT {
    let mut entry: *mut uia_hwnd_map_entry = core::ptr::null_mut();

    if uia_hwnd_map_check_hwnd(hwnd_map, hwnd) != 0 {
        return S_OK;
    }

    entry = calloc(1, core::mem::size_of::<uia_hwnd_map_entry>()) as *mut uia_hwnd_map_entry;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }

    (*entry).hwnd = hwnd;
    rb_put(hwnd_map, hwnd as *const core::ffi::c_void, core::ptr::addr_of_mut!((*entry).entry));

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn uia_hwnd_map_remove_hwnd(hwnd_map: *mut rb_tree, hwnd: HWND) {
    let rb_entry: *mut rb_entry = rb_get(hwnd_map, hwnd as *const ::core::ffi::c_void);
    let mut entry: *mut uia_hwnd_map_entry;

    if rb_entry.is_null() {
        return;
    }

    entry = (rb_entry as *mut ::core::ffi::c_char).offset(-(core::mem::offset_of!(uia_hwnd_map_entry, entry) as isize))
        as *mut uia_hwnd_map_entry;
    rb_remove(hwnd_map, core::ptr::addr_of_mut!((*entry).entry));
    free(entry as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn uia_hwnd_map_init(hwnd_map: *mut rb_tree) {
    rb_init(hwnd_map, Some(uia_hwnd_map_hwnd_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int));
}
#[no_mangle]
pub unsafe extern "C" fn uia_hwnd_map_destroy(hwnd_map: *mut rb_tree) {
    rb_destroy(
        hwnd_map,
        Some(uia_hwnd_map_free as unsafe extern "C" fn(*mut rb_entry, *mut core::ffi::c_void)),
        hwnd_map as *mut core::ffi::c_void,
    );
}
